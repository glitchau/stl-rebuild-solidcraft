//! The `rebuild` entry: a part extruded along one direction is rebuilt as the feature tree a
//! designer would draw (`features`), or, when that can't be read or misses the tolerance, as one
//! exact sketch and extrude per slab between its cap levels.

use serde_json::{Value, json};
use stlr_core::deviation::{self, OneWay, Tree};
use stlr_core::surface::{self, Surface};
use stlr_core::geom::{self, V3};
use stlr_core::index::Grid;
use stlr_core::mesh::Mesh;
use stlr_core::prism::{self, Prism};
use stlr_core::residual;
use stlr_core::sample::{self, Held};
use stlr_core::program;
use stlr_core::revolve;

use crate::craft::plugin::types::PluginError;
use crate::builder::Outcome;
use crate::compare::Agreed;
use crate::entries;
use crate::features;
use crate::multi;
use crate::same_mesh;
use crate::turned;
use crate::host;
use crate::intent::{self, Intent, Route};

/// The share of the surface that must be wall or cap along one direction for M1 to rebuild it.
pub const MIN_FIT: f64 = 0.9999;
/// The most slabs one rebuild makes (each is three or four host calls).
const MAX_SLABS: usize = 200;

pub struct Settings {
    pub tolerance: f64,
    /// Put rounded cap edges back as fillets (default on).
    pub round_edges: bool,
    pub body_name: String,
    pub keep_reference: bool,
}

impl Settings {
    pub fn from(params: &Value, file: &str) -> Result<Settings, PluginError> {
        let tolerance = params.get("tolerance").and_then(Value::as_f64).unwrap_or(0.05);
        if !(tolerance.is_finite() && (0.0001..=10.0).contains(&tolerance)) {
            return Err(host::invalid("tolerance", "give a tolerance from 0.0001 to 10 mm"));
        }
        let stem = file.rsplit(['/', '\\']).next().unwrap_or(file);
        let stem = stem.rsplit_once('.').map_or(stem, |(s, _)| s);
        let body_name = match params.get("name").and_then(Value::as_str).map(str::trim) {
            Some(n) if !n.is_empty() => n.to_string(),
            _ => stem.to_string(),
        };
        let keep_reference = params.get("keep_reference").and_then(Value::as_bool).unwrap_or(true);
        let round_edges = params.get("round_edges").and_then(Value::as_bool).unwrap_or(true);
        Ok(Settings { tolerance, round_edges, body_name, keep_reference })
    }
}

/// How the mesh reads as a prism, or why it doesn't, in words for the user.
pub fn plan(mesh: &Mesh, tolerance: f64) -> Result<(Prism, bool), String> {
    let merge = (tolerance * 0.1).max(1e-5);
    if let Some(found) = prism::best_with_rounds(mesh, merge, MIN_FIT) {
        return Ok(found);
    }
    let best = prism::directions(mesh).into_iter().next();
    Err(match best {
        Some(d) => format!(
            "this version rebuilds parts made by extruding along one direction; the best direction, {:?}, \
             covers {:.1}% of the surface (walls square to it and caps facing along it), and it needs 100%",
            round3(d.d),
            100.0 * d.fit
        ),
        None => "the mesh has no surface to work from".to_string(),
    })
}

/// Where `file.insert_mesh` finds the STL: in the folder field's folder, else in the `stl` grant.
pub fn insert_path(file: &str, folder: Option<&str>) -> String {
    match folder {
        Some(dir) => {
            let sep = if dir.contains('\\') { '\\' } else { '/' };
            format!("{}{sep}{}", dir.trim_end_matches(['/', '\\']), file.trim_start_matches(['/', '\\']))
        }
        None => format!("grant:{}/{}", host::STL_GRANT, file),
    }
}

pub fn round3(v: V3) -> V3 {
    v.map(|x| (x * 1e6).round() / 1e6 + 0.0)
}

/// The `rebuild` entry: the plugin's own choices, from the dialog's options.
pub fn rebuild(params: &Value) -> Result<Value, PluginError> {
    let intent = Intent {
        round_edges: params.get("round_edges").and_then(Value::as_bool).unwrap_or(true),
        ..Intent::default()
    };
    if !crate::designer::legacy(params) {
        return whole(params, intent, &Source::File);
    }
    run(params, intent, &Source::File)
}

/// How far a reply's solid is off the STL, both ways (1: no solid): the largest of the STL's area
/// beyond tolerance (its vertices measured), the STL's area whose stand-off points the solid holds
/// on the wrong side, the volume the two don't share over the STL's (an uncut slot shows only
/// in these two; decisions 216 and 221), and the rebuild's area beyond tolerance (a sheet of no
/// thickness shows only there; decision 13-p2.1).
pub fn off_share(reply: &Value) -> f64 {
    let check = &reply["check"];
    let stl_side = check["beyond_area"]["share"].as_f64().unwrap_or(1.0);
    let surface = check["both_ways"]["surface_off_share"].as_f64().unwrap_or(0.0);
    let volume = check["both_ways"]["volume_off_share"].as_f64().unwrap_or(0.0);
    let rebuilt_side = check["rebuilt_beyond_area"]["share"].as_f64().unwrap_or(0.0);
    // What only the check's own mesh made look off is off nowhere (decision 431-p3.1).
    let by_mesh = if check["confirmed"] == true && check["verdict"] == "within tolerance" { 0.0 } else { stl_side.max(rebuilt_side) };
    by_mesh.max(surface).max(volume).min(1.0)
}

/// How much of the STL's volume a tree may get wrong, both ways, and still be one to finish by
/// hand: most of the part is there (decision 160-p1.1).
const USABLE_OFF: f64 = 0.50;
/// Of it, how much may be material the STL doesn't have: a wrong feature is harder to put right
/// than a missing one. Not less, as a cut that is missing leaves extra material too. By volume:
/// one missing round is 5% of a small block's surface.
const USABLE_EXTRA: f64 = 0.25;

/// The shares of the STL's volume that a reply's solid lacks and that it has too much of.
fn volume_shares(reply: &Value) -> (f64, f64) {
    let both = &reply["check"]["both_ways"];
    let off = both["volume_off_share"].as_f64().unwrap_or(1.0);
    let (missing, extra) = (both["volume_missing_mm3"].as_f64().unwrap_or(0.0), both["volume_extra_mm3"].as_f64().unwrap_or(0.0));
    let extra = if missing + extra > 0.0 { off * extra / (missing + extra) } else { 0.0 };
    (off - extra, extra)
}

/// An unfinished tree with more than this share of the volume wrong says so before all else.
const FAR_OFF: f64 = 0.10;

/// An unfinished tree of at most this many features gives way to a solid of the routes that fits
/// and is as short: that one is as easy to edit, and whole (golden block-setback-corners).
const SHORT: usize = 5;

/// How much of the part is wrong in an unfinished tree that is far off, in plain words.
pub fn far_off(reply: &Value) -> Option<String> {
    let (missing, extra) = volume_shares(reply);
    (design(reply) == "unfinished" && missing + extra > FAR_OFF).then(|| amounts(missing, extra))
}

/// The shares of the volume that are missing and too much, in plain words.
fn amounts(missing: f64, extra: f64) -> String {
    let mut parts = Vec::new();
    if missing >= 0.005 {
        parts.push(format!("about {:.0}% of the part's volume is missing", 100.0 * missing));
    }
    if extra >= 0.005 {
        parts.push(format!("the model has extra material the STL doesn't have, about {:.0}% of the part's volume", 100.0 * extra));
    }
    if parts.is_empty() { "less than 1% of the part's volume is wrong".to_string() } else { parts.join(", and ") }
}

/// The first sentence of a reply whose solid the routes built outside the tolerance.
fn older_method(reply: &Value) -> String {
    let off = if reply["check"]["both_ways"]["volume_off_share"].is_number() {
        let (missing, extra) = volume_shares(reply);
        amounts(missing, extra)
    } else {
        format!("about {:.0}% of the STL's surface is off", 100.0 * off_share(reply))
    };
    // One as short as a designed tree is as easy to edit.
    let short = reply["features"].as_array().is_some_and(|f| f.len() <= SHORT);
    format!("This solid was built by an older method{}: {off}", if short { "" } else { " and is not an editable design tree" })
}

/// What is off in a solid of the routes that was kept: the places go in its `gaps` and are marked
/// in the design, as a designer tree's are (decision 160-p1.3). The solid stays as it is, also
/// where the places can't be found: the notes then say so.
fn name_places(reply: &mut Value, params: &Value, source: &Source) -> Result<(), PluginError> {
    if reply["verdict"].as_str() == Some("within tolerance") {
        reply["gaps"] = json!([]);
        return Ok(());
    }
    let mut notes = vec![older_method(reply)];
    match places_off(reply, params, source) {
        Ok((gaps, small)) => {
            if !gaps.is_empty() {
                let most = if gaps.len() == PLACES { " or more: `gaps` has the largest" } else { ", as `gaps` lists them" };
                notes.push(format!("the solid and the STL part in {} place(s){most}", gaps.len()));
            }
            if small > 0 {
                notes.push(format!("the solid and the STL {}part in {small} spot(s) too small to list", if gaps.is_empty() { "" } else { "also " }));
            }
            reply["gaps"] = json!(gaps);
        }
        Err(why) => notes.push(format!("where it is off could not be listed: {why}")),
    }
    if let Some(all) = reply["notes"].as_array_mut() {
        all.splice(0..0, notes.into_iter().map(Value::from));
    }
    // The notes in the design say what each gap is, so that is found first.
    *reply = crate::designer::say_rest(std::mem::take(reply), params, source);
    crate::marks::set(reply)
}

/// The gaps of a finished reply's solid, by comparing it with the STL again, and how many spots
/// were too small to list.
fn places_off(reply: &Value, params: &Value, source: &Source) -> Result<(Vec<Value>, u64), String> {
    if over_budget() {
        return Err("the run had used too much of its work".to_string());
    }
    let said = |e: PluginError| format!("{e:?}").chars().take(300).collect::<String>();
    let mesh = match source {
        Source::File => entries::load(params).map_err(said)?.0,
        Source::Body(name) => entries::load_mesh(name, params).map_err(said)?,
        Source::Part(_) => return Err(ONE_BODY.to_string()),
    };
    let (Some(body), Some(tolerance)) = (reply["body"].as_str(), reply["check"]["tolerance_mm"].as_f64()) else {
        return Err("there is no solid to compare".to_string());
    };
    let check = check_faces(&mesh, body, tolerance, &[], None).map_err(said)?;
    let places = check["places"].as_array().cloned().unwrap_or_default();
    let gaps = crate::designer::place_gaps(&places, 0).map_err(said)?;
    Ok((gaps.into_iter().map(|g| g.0).collect(), check["small_places"].as_u64().unwrap_or(0)))
}

/// Why a designer tree is no model for a person or an agent to finish; `None`: it is one. A
/// feature SolidCraft refused is not in it (its faces are a gap), so none of its features fails.
pub fn unusable(reply: &Value) -> Option<String> {
    if reply["body"].is_null() {
        return Some("no feature could be made, so there is no body".to_string());
    }
    let (missing, extra) = volume_shares(reply);
    let off = missing + extra;
    if off > USABLE_OFF {
        return Some(format!("{:.0}% of the STL's volume is missing or extra in it (at most {:.0}%)", 100.0 * off, 100.0 * USABLE_OFF));
    }
    (extra > USABLE_EXTRA).then(|| format!("it has {:.0}% more material than the STL in the wrong places (at most {:.0}%)", 100.0 * extra, 100.0 * USABLE_EXTRA))
}

/// What a designer tree is, for the reply's `design`: `complete` (within tolerance), `unfinished`
/// (usable, with its gaps to fill) or `not usable`. A tree that the check's own mesh made look off
/// is complete where nothing of that was real (`check.confirmed`, decision 160-p1.2).
pub fn design(reply: &Value) -> &'static str {
    if reply["verdict"].as_str() == Some("within tolerance") || reply["check"]["confirmed"] == true {
        "complete"
    } else if unusable(reply).is_none() {
        "unfinished"
    } else {
        "not usable"
    }
}

/// An unfinished tree's note: what to do with it.
fn unfinished(reply: &Value) -> String {
    let gaps = crate::designer::count(reply["gaps"].as_array().map_or(&[], Vec::as_slice));
    format!(
        "this design is unfinished: its features explain {:.0}% of the STL's surface, and `gaps` lists what is still missing: {gaps}. It can be finished by hand or by an agent, one gap at a time",
        100.0 * reply["explained_share"].as_f64().unwrap_or(0.0)
    )
}

/// A complete design's note, also where the check's own mesh is too coarse to show it.
pub fn complete(reply: &Value) -> String {
    if reply["verdict"].as_str() == Some("within tolerance") {
        return "the designer tree is within tolerance".to_string();
    }
    let stl_max = reply["check"]["deviation"]["stl_to_rebuilt"]["max_mm"].as_f64().unwrap_or(0.0);
    let confirmed = reply["check"]["confirmed_within_mm"].as_f64().unwrap_or(0.0);
    let counted = match reply["check"]["compare"]["counted"].as_u64() {
        Some(n) if n > 0 => format!(". SolidCraft's comparison of the two whole surfaces counts {n} region(s) as further off, in `check.compare`: look at those if the part must fit closely"),
        _ => String::new(),
    };
    // What a round of the STL lacks of its circle, between two of its corners, is no fault of the model.
    format!("the design is complete. The verdict is `outside tolerance` because the check measures a mesh of the model, which is coarser than the tolerance: SolidCraft was asked about every place in doubt, and the model itself is right at each. No corner of the STL is more than {stl_max:.3} mm off, and nothing else more than {confirmed:.3} mm, which is the tolerance and what the STL's flat facets leave off its rounds{counted}")
}

/// A reply of `build` with what came of the Program given, by [`design`]'s rule, as a rebuild's
/// reply says it (decision 160-p4e.1).
fn says_design(mut reply: Value) -> Value {
    let state = design(&reply);
    let note = match (state, unusable(&reply)) {
        ("complete", _) => complete(&reply),
        (_, Some(why)) => format!("this Program doesn't make a usable design: {why}"),
        _ => unfinished(&reply),
    };
    let far = far_off(&reply);
    reply["design"] = json!(state);
    if let Some(notes) = reply["notes"].as_array_mut() {
        notes.push(json!(note));
        if let Some(far) = far {
            notes.insert(0, json!(format!("Unfinished: {far}")));
        }
    }
    reply
}

/// A rebuild with all that is said about it, and the offer of a longer reading where it needs one.
fn whole(params: &Value, intent: Intent, source: &Source) -> Result<Value, PluginError> {
    let before = crate::choices::held()?;
    let reply = crate::designer::say_rest(combined(params, intent, source)?, params, source);
    crate::reading::record(&before)?;
    crate::reading::offer(&reply, params)?;
    crate::other_unit::offer(&before, &reply, params)?;
    Ok(reply)
}

/// The designer tree where it is usable, else the better of both pipelines (decisions 208 and
/// 160-p1.1): a usable tree is kept with its gaps, however near the routes would come, for a
/// person or an agent to finish. Without one, the route-based rebuild runs too (0.8.0's turned,
/// extrusion, sides and sections routes), and the solid nearer the STL is kept. Both are built
/// once: the designer tree waits behind a checkpoint (decision 315-p1.1).
fn combined(params: &Value, intent: Intent, source: &Source) -> Result<Value, PluginError> {
    let start = features::step("edit.checkpoint", json!({})).map_err(PluginError::Unsupported)?["checkpoint"].clone();
    let designer = crate::designer::rebuild(params, source)?;
    if designer["trees"].is_array() {
        // Several bodies, each with its own tree: the routes can't read one of them.
        features::step("edit.restore_checkpoint", json!({"checkpoint": start, "forget": true})).map_err(PluginError::Unsupported)?;
        return Ok(designer);
    }
    let d = off_share(&designer);
    if design(&designer) == "complete" {
        features::step("edit.restore_checkpoint", json!({"checkpoint": start, "forget": true})).map_err(PluginError::Unsupported)?;
        crate::choices::ask(&designer, params)?;
        return Ok(with_route(designer, "designer", d, None));
    }
    let why = unusable(&designer);
    let length = |r: &Value| r["features"].as_array().map_or(0, Vec::len);
    let long = length(&designer);
    // The routes read the STL again: not when the plugin's time runs out and there is a design.
    let late = !designer["body"].is_null() && host::is_late(stlr_core::time_up::Stage::Search);
    if settled(&designer) || late {
        features::step("edit.restore_checkpoint", json!({"checkpoint": start, "forget": true})).map_err(PluginError::Unsupported)?;
        let mut reply = with_route(designer, "designer", d, None);
        if late {
            say_cut(&mut reply, host::cut_short());
        }
        return Ok(reply);
    }
    let tree = crate::designer::checkpoint()?;
    crate::designer::go_back(&start, true)?;
    let routes = run(params, intent, source);
    let r = routes.as_ref().map_or(1.0, off_share);
    match routes {
        Ok(mut reply) if if why.is_none() { reply["verdict"] == "within tolerance" && length(&reply) <= long } else { r < d - 0.001 } => {
            reply["bodies"] = designer["bodies"].clone();
            crate::designer::forget(&tree)?;
            crate::designer::forget(&start)?;
            let mut reply = with_route(reply, "routes", d, Some(r));
            crate::entries::same_units(&mut reply, &designer);
            // The designer tree's notes went with it. This one still holds where the design is off
            // (decision 423-p6.1).
            if reply["verdict"] != "within tolerance" {
                say_cut(&mut reply, host::cut_short());
            }
            name_places(&mut reply, params, source)?;
            Ok(reply)
        }
        _ => {
            // The designer tree was nearer: back to it, as it was built.
            crate::designer::go_back(&tree, false)?;
            crate::designer::forget(&start)?;
            let mut kept = with_route(designer, "designer", d, why.is_some().then_some(r));
            if let (Some(why), Some(notes)) = (why, kept["notes"].as_array_mut()) {
                notes.insert(0, json!(format!("no usable design was found for this STL: {why}. What there is was kept, because the older routes came no nearer")));
            }
            Ok(kept)
        }
    }
}

/// Adds why the reading ended early (`cut`) to the reply's notes, once.
fn say_cut(reply: &mut Value, cut: Option<String>) {
    let Some(cut) = cut.map(Value::from) else { return };
    match reply["notes"].as_array_mut() {
        Some(notes) if notes.contains(&cut) => {}
        Some(notes) => notes.push(cut),
        None => reply["notes"] = json!([cut]),
    }
}

/// Whether a designer tree is kept without building the routes: it is complete, or usable and long.
/// A short one that is off can still lose to a routes' tree as short (decision 208).
fn settled(designer: &Value) -> bool {
    match design(designer) {
        "complete" => true,
        "unfinished" => designer["features"].as_array().map_or(0, Vec::len) > SHORT,
        _ => false,
    }
}

/// The reply, saying which pipeline made it and how far off each was.
fn with_route(mut reply: Value, route: &str, designer: f64, routes: Option<f64>) -> Value {
    let pct = |x: f64| (x * 1e4).round() / 1e2;
    let design = if route == "routes" { "routes" } else { design(&reply) };
    let unfinished = unfinished(&reply);
    let far = far_off(&reply).filter(|_| design == "unfinished");
    let complete = complete(&reply);
    reply["route"] = json!(route);
    reply["design"] = json!(design);
    reply["compared"] = json!({"designer_off_percent": pct(designer), "routes_off_percent": routes.map(pct)});
    if let Some(notes) = reply["notes"].as_array_mut() {
        notes.push(json!(match (route, routes) {
            ("routes", Some(r)) => format!("built by the routes (turned, extrusions, sides, sections): {}% of the STL's surface off both ways, against the designer tree's {}%", pct(r), pct(designer)),
            (_, Some(r)) => format!("the designer tree was kept: {}% of the STL's surface off both ways, against the routes' {}%", pct(designer), pct(r)),
            _ if design == "unfinished" => unfinished,
            _ => complete,
        }));
        if let Some(far) = far {
            notes.insert(0, json!(format!("Unfinished: {far}")));
        }
    }
    reply
}

/// Where the STL comes from: the file the parameters name, or a mesh body already in the design
/// (an STL the user opened or inserted in SolidCraft).
pub enum Source {
    File,
    Body(String),
    /// One of the STL's several bodies (issue #128), only for the designer tree.
    Part(Box<Part>),
}

/// One body of an STL that holds several.
pub struct Part {
    /// Its place among them, from 1: in its features' and parameters' names.
    pub place: usize,
    pub mesh: Mesh,
    /// What the rebuilt body is called.
    pub name: String,
    /// The whole STL's mesh body in the design.
    pub reference: String,
    /// Its share of the search's work.
    pub work: u64,
}

/// Why the routes don't build one body of several: they work from SolidCraft's sections of the
/// whole reference mesh (decision 128-p2.1).
const ONE_BODY: &str = "the routes read the whole STL, not one of its bodies";

/// What a mesh body is called once a run has read it.
const REFERENCE: &str = " (STL)";

/// What the part built from the mesh body `name` is called: an earlier run may have renamed it.
pub fn part_name(name: &str) -> &str {
    name.strip_suffix(REFERENCE).unwrap_or(name)
}

/// The mesh body among `bodies` that is `mesh`, corner for corner, as an earlier run left it
/// (decision 160-p4b.1). One of more triangles than a plugin can read is told by its measures and
/// by rays (decision 518-p2.1).
fn already_there(bodies: &[Value], mesh: &Mesh, params: &Value) -> Option<String> {
    let slack = same_mesh::slack(mesh);
    let near = |a: V3, b: V3| geom::norm(geom::sub(a, b)) <= slack;
    let same = |b: &Mesh| b.triangles.len() == mesh.triangles.len() && (0..mesh.triangles.len()).all(|t| b.corners(t).zip(mesh.corners(t)).is_some_and(|(x, y)| (0..3).all(|k| near(x[k], y[k]))));
    let corner = |v: &Value| serde_json::from_value::<V3>(v.clone()).ok();
    bodies
        .iter()
        .filter(|b| b["face_types"].as_object().is_some_and(|t| t.len() == 1 && t.contains_key("mesh")))
        // In its place too: a body can be moved with its component.
        .filter(|b| corner(&b["bbox"]["min"]).zip(corner(&b["bbox"]["max"])).is_some_and(|(lo, hi)| near(lo, mesh.stats().bbox_min) && near(hi, mesh.stats().bbox_max)))
        .filter_map(|b| Some((b["name"].as_str()?, b)))
        .find(|(name, measured)| {
            if measured["faces"].as_u64().is_none_or(|n| n > entries::MAX_BODY_TRIANGLES) {
                return same_mesh::is_same(measured, mesh);
            }
            entries::load_body(name).is_ok_and(|mut b| {
                // As the STL was when it was read.
                stlr_core::mend::mend(&mut b, crate::mended::near(params));
                crate::designer::outward(&mut b);
                same(&b)
            })
        })
        .map(|(name, _)| name.to_string())
}

/// `name`, or with the first number that makes it one `taken` hasn't.
pub fn free_name(name: String, taken: &[impl AsRef<str>]) -> String {
    let free = |n: &String| !taken.iter().any(|t| t.as_ref() == n);
    std::iter::once(name.clone()).chain((2..).map(|k| format!("{name} {k}"))).find(free).unwrap_or(name)
}

/// The STL in the design as the reference: the mesh body it is already, or the file inserted.
pub fn reference_mesh(params: &Value, source: &Source, file: &str, body_name: &str, mesh: &Mesh) -> Result<String, PluginError> {
    let mut taken = Value::Null;
    let reference = match source {
        Source::Part(part) => return Ok(part.reference.clone()),
        Source::Body(name) if part_name(name) != name => return Ok(name.clone()),
        Source::Body(name) => name.clone(),
        Source::File => {
            taken = host::run("document.inspect", &json!({"measure": true, "timeline": "summary", "bodies": true}))?["bodies"].take();
            if let Some(there) = already_there(taken.as_array().map_or(&[][..], Vec::as_slice), mesh, params) {
                return Ok(there);
            }
            let units = params.get("units").and_then(Value::as_str).unwrap_or("mm");
            let inserted = host::run("file.insert_mesh", &json!({"path": insert_path(file, entries::folder(params)), "units": units, "name": format!("Reference: {body_name}")}))?;
            inserted["created_bodies"][0].as_str().ok_or_else(|| host::invalid("file", "the STL inserted no mesh body"))?.to_string()
        }
    };
    // The mesh body is named after the file, which is the rebuilt body's default name too.
    let taken: Vec<&str> = taken.as_array().into_iter().flatten().filter_map(|b| b["name"].as_str()).collect();
    let name = free_name(format!("{body_name}{REFERENCE}"), &taken);
    let renamed = host::run("body.rename", &json!({"body": reference, "name": name}))?;
    Ok(renamed["name"].as_str().map_or(name, str::to_string))
}

/// The `rebuild_mesh` entry: rebuilds the mesh body picked (or the design's only one), with the
/// plugin's own choices. The STL was read by SolidCraft, from wherever the user browsed to.
pub fn rebuild_mesh(params: &Value) -> Result<Value, PluginError> {
    let body = entries::mesh_body(params)?;
    let intent = Intent {
        round_edges: params.get("round_edges").and_then(Value::as_bool).unwrap_or(true),
        ..Intent::default()
    };
    if !crate::designer::legacy(params) {
        let source = Source::Body(body);
        return whole(params, intent, &source);
    }
    run(params, intent, &Source::Body(body))
}

/// The `build` entry: exactly the recipe given (from `analyse` or a `rebuild` reply, perhaps
/// changed by an agent or a person).
pub fn build(params: &Value) -> Result<Value, PluginError> {
    let has = |k: &str| params.get(k).is_some_and(|v| !(v.is_null() || v.as_str().is_some_and(|s| s.trim().is_empty())));
    if !crate::designer::legacy(params) {
        if has("recipe") && !has("program") {
            return Err(host::invalid("recipe", "a recipe is for the retired routes (legacy_routes: true); build takes a Program (`program`), from analyse or a rebuild reply"));
        }
        if has("reading") {
            if has("program") {
                return Err(host::invalid("reading", "give a reading or a Program, not both: a reading is built as it was read"));
            }
            return crate::reading::build(params);
        }
        return crate::designer::build(params).map(says_design);
    }
    let recipe = params.get("recipe").ok_or_else(|| host::invalid("recipe", "give the recipe to build, from analyse or a rebuild reply"))?;
    let recipe = match recipe {
        Value::String(s) => serde_json::from_str(s).map_err(|e| host::invalid("recipe", format!("not JSON: {e}")))?,
        v => v.clone(),
    };
    run(params, Intent::parse(&recipe)?, &Source::File)
}

fn run(params: &Value, intent: Intent, source: &Source) -> Result<Value, PluginError> {
    let file = match source {
        Source::File => params.get("file").and_then(Value::as_str).unwrap_or("").trim().to_string(),
        Source::Body(name) => name.clone(),
        Source::Part(_) => return Err(PluginError::Unsupported(ONE_BODY.to_string())),
    };
    let mut settings = Settings::from(params, &file)?;
    if let Source::Body(name) = source {
        // The body's own name, whole: a mesh body's name is not a file name with an extension.
        if params.get("name").and_then(Value::as_str).map(str::trim).is_none_or(str::is_empty) {
            settings.body_name = part_name(name).to_string();
        }
        // The user's own mesh is never deleted, only hidden.
        settings.keep_reference = true;
    }
    settings.round_edges = intent.round_edges;
    if let Some(n) = &intent.body_name {
        settings.body_name = n.clone();
    }
    let tolerance = settings.tolerance;
    let mut reply = rebuild_with(params, settings, &intent, source)?;
    if let Some(o) = reply.as_object_mut() {
        o.insert("sketches".into(), json!("constrained"));
    }
    // Kept in the design, so the run can be read back and repeated.
    let saved = json!({
        "recipe": reply["recipe"].clone(),
        "file": if matches!(source, Source::File) { json!(file) } else { Value::Null },
        "mesh_body": if let Source::Body(n) = source { json!(n) } else { Value::Null },
        "tolerance_mm": tolerance,
        "verdict": reply["verdict"].clone(),
        "body": reply["body"].clone(),
        "reference": reply["reference"].clone(),
        "units": params["units"].clone(),
    });
    crate::marks::keep("last_run", saved).map_err(PluginError::Unsupported)?;
    // The notes of a run before it go; its own come once it is the solid kept (`name_places`).
    crate::marks::set(&mut reply)?;
    Ok(reply)
}

/// How a run builds the part: which route, along what, and with which other sides.
pub struct Choice {
    pub prism: Prism,
    pub axis: Option<revolve::Axis>,
    pub rounds: bool,
    /// Parts made from several sides: the other sides.
    pub sides: Option<Vec<prism::Direction>>,
    /// The main side was chosen by the recipe: don't try the others as the main one.
    pub fixed_main: bool,
    /// Stacked section extrudes along `prism`: the partial build (decision 161).
    pub sections: bool,
}

impl Choice {
    pub fn route(&self) -> Route {
        if self.sections {
            Route::Sections
        } else if self.sides.is_some() {
            Route::Sides
        } else if self.axis.is_some() {
            Route::Turned
        } else {
            Route::Extrusions
        }
    }

    pub fn direction(&self) -> V3 {
        self.axis.as_ref().map_or(self.prism.direction.d, |a| a.d)
    }
}

/// What the plugin would choose by itself: extruded along one direction exactly; else turned
/// about an axis; else extruded with rounded or chamfered cap edges; else made from a few sides.
pub fn choose_auto(mesh: &Mesh, tolerance: f64) -> Result<Choice, PluginError> {
    let merge = (tolerance * 0.1).max(1e-5);
    let exact = plan(mesh, tolerance).ok().filter(|(_, rounds)| !rounds);
    if let Some((prism, _)) = exact {
        return Ok(Choice { prism, axis: None, rounds: false, sides: None, fixed_main: false, sections: false });
    }
    if let Some(axis) = turned_axis(mesh) {
        let dir = prism::Direction { d: axis.d, fit: 0.0, cap_area: 0.0 };
        return Ok(Choice { prism: prism::slabs(mesh, dir, merge), axis: Some(axis), rounds: false, sides: None, fixed_main: false, sections: false });
    }
    let why = match plan(mesh, tolerance) {
        Ok((prism, rounds)) => return Ok(Choice { prism, axis: None, rounds, sides: None, fixed_main: false, sections: false }),
        Err(why) => why,
    };
    // Made from several sides: the directions that between them explain most of the surface,
    // the first built the 2.5D way.
    let (dirs, share) = prism::cover(mesh, 3);
    match dirs.split_first() {
        Some((main, others)) if !others.is_empty() && share >= MIN_SIDES && main.fit >= MIN_MAIN => Ok(Choice {
            prism: prism::slabs(mesh, main.clone(), merge),
            axis: None,
            rounds: false,
            sides: Some(others.to_vec()),
            fixed_main: false,
            sections: false,
        }),
        _ => Err(PluginError::Unsupported(format!(
            "{why}; nor is it turned about one axis, nor made from a few sides (they explain {:.1}% of the surface; this version needs {:.0}%)",
            100.0 * share,
            100.0 * MIN_SIDES
        ))),
    }
}

fn fmt_dir(d: V3) -> String {
    format!("[{:.4}, {:.4}, {:.4}]", d[0], d[1], d[2])
}

/// The choice a recipe asks for, when the STL allows it; refused, with the reason, when not. A
/// recipe can only pick among readings that pass the same thresholds the plugin uses itself.
pub fn choose(mesh: &Mesh, tolerance: f64, intent: &Intent) -> Result<Choice, PluginError> {
    let merge = (tolerance * 0.1).max(1e-5);
    let bad = |why: String| host::invalid("recipe", why);
    match intent.route {
        Route::Auto => choose_auto(mesh, tolerance),
        Route::Extrusions => {
            let Some(want) = intent.direction else {
                return plan(mesh, tolerance)
                    .map(|(prism, rounds)| Choice { prism, axis: None, rounds, sides: None, fixed_main: false, sections: false })
                    .map_err(PluginError::Unsupported);
            };
            let dirs: Vec<prism::Direction> = prism::directions(mesh).into_iter().take(CANDIDATES).collect();
            let offered: Vec<V3> = dirs.iter().map(|d| d.d).collect();
            let d = intent::match_direction(want, &offered)
                .ok_or_else(|| bad(format!("{} is not one of the directions analyse offers", fmt_dir(want))))?;
            let d = dirs.into_iter().find(|x| x.d == d).ok_or_else(|| bad("no such direction".into()))?;
            let exact = d.fit >= MIN_FIT;
            let prism = prism::slabs(mesh, d, merge);
            if prism.slabs.is_empty() {
                return Err(PluginError::Unsupported(format!("along {} the part has no levels", fmt_dir(prism.direction.d))));
            }
            let rounded = !exact && prism::fit_with_rounds(mesh, &prism) >= MIN_FIT;
            if !exact && !rounded {
                return Err(PluginError::Unsupported(format!(
                    "along {} only {:.2}% of the surface is walls and caps; extrusions need {:.2}%",
                    fmt_dir(prism.direction.d),
                    100.0 * prism.direction.fit,
                    100.0 * MIN_FIT
                )));
            }
            Ok(Choice { prism, axis: None, rounds: rounded, sides: None, fixed_main: true, sections: false })
        }
        Route::Turned => {
            let axes = turned_axes(mesh);
            let axis = match intent.direction {
                Some(want) => {
                    let offered: Vec<V3> = axes.iter().map(|a| a.d).collect();
                    let d = intent::match_direction(want, &offered)
                        .ok_or_else(|| bad(format!("{} is not an axis the part turns about", fmt_dir(want))))?;
                    axes.into_iter().find(|a| a.d == d)
                }
                None => axes.into_iter().next(),
            };
            let axis = axis.ok_or_else(|| {
                PluginError::Unsupported(format!("the part doesn't turn about one axis: at least {:.0}% of the surface must", 100.0 * MIN_TURNED))
            })?;
            let dir = prism::Direction { d: axis.d, fit: 0.0, cap_area: 0.0 };
            Ok(Choice { prism: prism::slabs(mesh, dir, merge), axis: Some(axis), rounds: false, sides: None, fixed_main: true, sections: false })
        }
        Route::Sections => Ok(sections_choice(mesh, intent.direction, merge)),
        Route::Sides => {
            let (dirs, share) = prism::cover(mesh, 3);
            if dirs.len() < 2 || share < MIN_SIDES {
                return Err(PluginError::Unsupported(format!(
                    "the part's sides explain {:.1}% of its surface; this version needs {:.0}% from at least two",
                    100.0 * share,
                    100.0 * MIN_SIDES
                )));
            }
            let k = match intent.direction {
                Some(want) => {
                    let offered: Vec<V3> = dirs.iter().map(|d| d.d).collect();
                    let d = intent::match_direction(want, &offered)
                        .ok_or_else(|| bad(format!("{} is not one of the part's sides", fmt_dir(want))))?;
                    dirs.iter().position(|x| x.d == d).unwrap_or(0)
                }
                None => 0,
            };
            let main = dirs[k].clone();
            if main.fit < MIN_MAIN {
                return Err(PluginError::Unsupported(format!(
                    "the side {} explains {:.1}% of the surface; the main side needs {:.0}%",
                    fmt_dir(main.d),
                    100.0 * main.fit,
                    100.0 * MIN_MAIN
                )));
            }
            let others = dirs.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, d)| d.clone()).collect();
            Ok(Choice { prism: prism::slabs(mesh, main, merge), axis: None, rounds: false, sides: Some(others), fixed_main: intent.direction.is_some(), sections: false })
        }
    }
}

/// A section every this share of the part's height at least, in a partial build.
const SECTION_STEPS: f64 = 16.0;

/// The partial build's choice: stacked sections along `d`, or along the best direction.
pub fn sections_choice(mesh: &Mesh, d: Option<V3>, merge: f64) -> Choice {
    let d = d.or_else(|| prism::directions(mesh).first().map(|x| x.d)).unwrap_or([0.0, 0.0, 1.0]);
    Choice { prism: sections_prism(mesh, d, merge), axis: None, rounds: false, sides: None, fixed_main: true, sections: true }
}

/// The slabs of a partial build along `d` (decision 161): between the part's cap levels and its
/// two ends, each with sloped or curved facets split so that none is thicker than a sixteenth of
/// the part's height (a slab is extruded from its middle section, so those become steps), at most
/// `MAX_SLABS` (the thinnest neighbours merged).
pub fn sections_prism(mesh: &Mesh, d: V3, merge: f64) -> Prism {
    let mut p = prism::slabs(mesh, prism::Direction { d, fit: 0.0, cap_area: 0.0 }, merge);
    let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for t in &mesh.triangles {
        for &v in t {
            if let Some(q) = mesh.vertices.get(v as usize) {
                let h = geom::dot(*q, d);
                lo = lo.min(h);
                hi = hi.max(h);
            }
        }
    }
    if lo.partial_cmp(&hi) != Some(std::cmp::Ordering::Less) {
        p.slabs.clear();
        return p;
    }
    let mut cuts: Vec<f64> = p.levels.iter().copied().filter(|h| *h > lo + merge && *h < hi - merge).collect();
    cuts.push(lo);
    cuts.push(hi);
    cuts.sort_by(f64::total_cmp);
    cuts.dedup_by(|a, b| (*a - *b).abs() <= merge);
    let step = (hi - lo) / SECTION_STEPS;
    // Whether the facets inside the heights `a`..`b` slope: one steeper than about 11°, or on
    // the whole leaning one way (a draft). The facets of a curved wall lean a few degrees either
    // way and cancel out. Only a sloped slab is split: two stacked extrudes of the same outline,
    // touching, are a join SolidCraft refuses ("not a closed solid"), which ends the run.
    let sloped = |a: f64, b: f64| -> bool {
        let (mut lean, mut area) = (0.0, 0.0);
        for t in 0..mesh.triangles.len() {
            let (Some((n, ar)), Some(c)) = (mesh.normal_area(t), mesh.corners(t)) else { continue };
            let hs = c.map(|q| geom::dot(q, d));
            let (tlo, thi) = (hs[0].min(hs[1]).min(hs[2]), hs[0].max(hs[1]).max(hs[2]));
            let up = geom::dot(n, d);
            if thi <= a + merge || tlo >= b - merge || up.abs() > 0.999 {
                continue;
            }
            if up.abs() > 0.2 {
                return true;
            }
            lean += ar * up;
            area += ar;
        }
        area > 0.0 && lean.abs() > 0.01 * area
    };
    let mut slabs: Vec<prism::Slab> = Vec::new();
    for w in cuts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let n = if sloped(a, b) { ((b - a) / step - 1e-9).ceil().max(1.0) as usize } else { 1 };
        for i in 0..n {
            slabs.push(prism::Slab { from: a + (b - a) * i as f64 / n as f64, to: a + (b - a) * (i + 1) as f64 / n as f64 });
        }
    }
    while slabs.len() > MAX_SLABS {
        let Some(i) = (0..slabs.len() - 1).min_by(|&i, &j| {
            (slabs[i].thickness() + slabs[i + 1].thickness()).total_cmp(&(slabs[j].thickness() + slabs[j + 1].thickness()))
        }) else {
            break;
        };
        let to = slabs[i + 1].to;
        slabs[i].to = to;
        slabs.remove(i + 1);
    }
    p.levels = cuts;
    p.slabs = slabs;
    p
}

/// The run's fuel so far, estimated from its work (decision 161): SolidCraft reports fuel only
/// when a run ends, so the plugin counts its two big costs, the triangles its nearest-point
/// searches test and the fits' residuals, weighted as a least-squares fit over the golden set
/// says (1,900 and 1,350 fuel each, plus 1.5e9 for the rest; within 30% for most parts).
pub fn fuel_estimate() -> f64 {
    1_900.0 * deviation::tests() as f64 + 1_350.0 * stlr_core::fit3d::work() as f64 + 1.5e9
}

/// Optional trials (other sides as the main one, other sides' features) stop past this much
/// estimated fuel, so the run ends with its best build so far inside the 1e13 the plugin asks for
/// (decision 207; three quarters of it, as 2.25e11 was of 3e11).
pub const TRIAL_FUEL: f64 = 7.5e12;

/// Whether optional trials should stop (see [`TRIAL_FUEL`]).
pub fn over_budget() -> bool {
    fuel_estimate() > TRIAL_FUEL
}

/// The most faces a partial build may have: the check meshes the body, and SolidCraft gives a
/// plugin at most 16,384 triangles (a refusal ends the run), about 3.5 a face at the coarsest.
const MAX_SECTION_FACES: u64 = 3_500;

/// How a check of a body with more than [`MAX_SECTION_FACES`] faces is refused: it is not
/// meshed, since even SolidCraft's coarsest mesh of it may pass the plugin's 16,384 triangles
/// (#22706), and that refusal would end the run. The rebuilds kept today have at most 2,600
/// faces (the user's Nut).
pub const TOO_MANY_FACES: &str = "too many faces to check";

/// Whether a check was refused for [`TOO_MANY_FACES`]: the caller drops that build and goes on.
pub fn too_many_faces(e: &PluginError) -> bool {
    matches!(e, PluginError::Unsupported(why) if why.starts_with(TOO_MANY_FACES))
}

/// `p` with each pair of neighbouring slabs merged (the last stays alone when the count is odd).
fn merged_halves(p: &Prism) -> Prism {
    let mut q = p.clone();
    q.slabs = p.slabs.chunks(2).map(|c| prism::Slab { from: c[0].from, to: c[c.len() - 1].to }).collect();
    q
}

/// What is still off after a build that misses the tolerance, in words: the share of the
/// surface, and the largest regions (decision 161).
fn still_off(check: &Value) -> Option<String> {
    if check["verdict"] == "within tolerance" {
        return None;
    }
    let area = &check["beyond_area"];
    let regions = check["regions"].as_array().cloned().unwrap_or_default();
    let count = check["region_count"].as_u64().unwrap_or(regions.len() as u64);
    let mut out = match area["share"].as_f64() {
        Some(share) => format!(
            "still off the STL: {:.2}% of its surface ({:.0} mm²) is beyond the tolerance, in {count} region(s)",
            100.0 * share,
            area["mm2"].as_f64().unwrap_or(0.0)
        ),
        None => format!("still off the STL in {count} region(s)"),
    };
    let what = |k: &str| match k {
        "missing" => "material the rebuild lacks",
        "extra" => "material the STL doesn't have",
        _ => "a surface out of place",
    };
    let largest: Vec<String> = regions
        .iter()
        .take(3)
        .map(|r| {
            let c = |i: usize| r["centroid"][i].as_f64().unwrap_or(f64::NAN);
            format!(
                "{} over {:.1} mm², up to {:.3} mm off, around ({:.1}, {:.1}, {:.1})",
                what(r["kind"].as_str().unwrap_or("")),
                r["area_mm2"].as_f64().unwrap_or(0.0),
                r["max_mm"].as_f64().unwrap_or(0.0),
                c(0),
                c(1),
                c(2)
            )
        })
        .collect();
    if !largest.is_empty() {
        out.push_str(&format!("; the largest: {}", largest.join("; ")));
    }
    if regions.is_empty() {
        let worst = check["deviation"]["stl_to_rebuilt"]["max_mm"].as_f64().unwrap_or(0.0).max(check["deviation"]["rebuilt_to_stl"]["max_mm"].as_f64().unwrap_or(0.0));
        out.push_str(&format!("; the worst point is {worst:.3} mm off"));
    }
    Some(out)
}

/// How many of the best directions are offered as extrusion candidates.
pub const CANDIDATES: usize = 4;

fn percent(share: f64) -> f64 {
    (100.0 * share * 1e4).round() / 1e4
}

/// The readings `analyse` offers, the plugin's own choice first, each with the recipe that
/// builds it.
pub fn candidates(mesh: &Mesh, tolerance: f64) -> Vec<Value> {
    let merge = (tolerance * 0.1).max(1e-5);
    let auto = choose_auto(mesh, tolerance).ok().map(|c| (c.route(), c.direction()));
    let mut out: Vec<(bool, Value)> = Vec::new();
    let mut push = |route: Route, d: V3, mut v: Value| {
        let is_auto = auto.is_some_and(|(r, a)| r == route && geom::dot(a, d) > 1.0 - 1e-12);
        let recipe = Intent { route, direction: Some(d), ..Intent::default() };
        v["route"] = json!(route.as_str());
        v["direction"] = json!(round3(d));
        v["plugin_choice"] = json!(is_auto);
        v["recipe"] = recipe.to_json();
        out.push((is_auto, v));
    };
    for d in prism::directions(mesh).into_iter().take(CANDIDATES) {
        let exact = d.fit >= MIN_FIT;
        let p = prism::slabs(mesh, d.clone(), merge);
        if p.slabs.is_empty() || p.slabs.len() > MAX_SLABS {
            continue;
        }
        let with_rounds = if exact { d.fit } else { prism::fit_with_rounds(mesh, &p) };
        if with_rounds < MIN_FIT {
            continue;
        }
        let summary = format!(
            "{} level(s) of extrusion{}",
            p.slabs.len(),
            if exact { "" } else { ", then rounded or chamfered cap edges" }
        );
        push(
            Route::Extrusions,
            d.d,
            json!({"summary": summary, "levels": p.levels.len(), "rounded_edges": !exact, "surface_explained_percent": percent(with_rounds)}),
        );
    }
    for a in turned_axes(mesh) {
        push(
            Route::Turned,
            a.d,
            json!({
                "summary": "a revolve about this axis, then holes, patterns and lugs",
                "axis_origin": round3(a.origin),
                "surface_explained_percent": percent(a.fit),
            }),
        );
    }
    let (dirs, share) = prism::cover(mesh, 3);
    if dirs.len() >= 2 && share >= MIN_SIDES {
        for (k, main) in dirs.iter().enumerate().filter(|(_, d)| d.fit >= MIN_MAIN) {
            let others: Vec<V3> = dirs.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, d)| round3(d.d)).collect();
            push(
                Route::Sides,
                main.d,
                json!({
                    "summary": format!("extrusions along this side, then pockets and holes from {} other side(s)", others.len()),
                    "other_sides": others,
                    "surface_explained_percent": percent(share),
                }),
            );
        }
    }
    out.sort_by_key(|(a, _)| !*a);
    out.into_iter().map(|(_, v)| v).collect()
}

fn rebuild_with(params: &Value, settings: Settings, intent: &Intent, source: &Source) -> Result<Value, PluginError> {
    let file = params.get("file").and_then(Value::as_str).unwrap_or("").trim().to_string();
    host::progress(0.0, "Reading the STL for the older way of building it");
    let mesh = match source {
        Source::File => entries::load(params)?.0,
        Source::Body(name) => entries::load_mesh(name, params)?,
        Source::Part(_) => return Err(PluginError::Unsupported(ONE_BODY.to_string())),
    };
    let stats = mesh.stats();
    if !stats.closed() {
        return Err(crate::mended::not_closed(&mesh));
    }
    if let Some(why) = entries::size_problem(&stats) {
        return Err(PluginError::Unsupported(why));
    }
    let merge = (settings.tolerance * 0.1).max(1e-5);
    // No refusals (decision 161): a part no route reads is built from stacked sections, a
    // partial build with notes on what is still off. A recipe's route is still refused.
    let mut partial_why: Option<String> = None;
    let chosen = match choose(&mesh, settings.tolerance, intent) {
        Ok(c) if c.prism.slabs.len() > MAX_SLABS && intent.route == Route::Auto => {
            partial_why = Some(format!("the part has {} levels along {}; the other routes build at most {MAX_SLABS}", c.prism.levels.len(), fmt_dir(c.prism.direction.d)));
            None
        }
        Ok(c) => Some(c),
        Err(PluginError::Unsupported(why)) if intent.route == Route::Auto => {
            partial_why = Some(why);
            None
        }
        Err(e) => return Err(e),
    };
    let Choice { prism, axis, rounds, sides, fixed_main, sections } = chosen.unwrap_or_else(|| sections_choice(&mesh, None, merge));
    if prism.slabs.len() > MAX_SLABS {
        return Err(PluginError::Unsupported(format!(
            "the part has {} levels; this version rebuilds at most {MAX_SLABS}",
            prism.levels.len()
        )));
    }

    host::progress(0.05, "Inserting the STL as the reference mesh");
    let reference = reference_mesh(params, source, &file, &settings.body_name, &mesh)?;

    let ctx = Context { mesh: &mesh, prism: &prism, reference: &reference, settings: &settings, rounds, fillets: true, keep_arcs: NO_ARCS };
    // The recipe that repeats this run: the route and direction actually used.
    let mut used = intent.clone();
    used.body_name = Some(settings.body_name.clone());
    // `checked`: the check already made of this body (names don't change the geometry).
    let finish = |mut built: Built, mode: &str, extra: Value, flex: bool, used: &Intent, checked: Option<Value>| -> Result<Value, PluginError> {
        let renames = intent::apply_names(intent, &mut built.features, &mut built.parameters)?;
        built.notes.extend(renames);
        let mut check = match checked {
            Some(c) => c,
            None => {
                host::progress(0.85, "Checking the rebuild against the STL");
                check(&mesh, &built.body, settings.tolerance)?
            }
        };
        check["compare"] = crate::compare::compare(&mesh, &crate::compare::ask(&built.body, &reference, settings.tolerance), settings.tolerance, &check);
        built.notes.extend(still_off(&check));
        let flex = if flex { crate::flex::flex(&crate::flex::named(&built.parameters), 0, &[])? } else { Value::Null };
        if settings.keep_reference {
            host::run("browser.visibility", &json!({"visible": false, "items": [reference]}))?;
        }
        host::progress(1.0, "Done");
        let mut out = json!({
            "body": built.body,
            "reference": if settings.keep_reference { json!(reference) } else { Value::Null },
            "mode": mode,
            "features": built.features,
            "parameters": built.parameters.iter().map(|(n, v)| json!({"name": n, "value": v, "unit": features::unit_of(n)})).collect::<Vec<_>>(),
            "notes": built.notes,
            "flex_test": flex,
            "verdict": check["verdict"].clone(),
            "check": check,
            "recipe": used.to_json(),
            // The run's compute so far, to compare with the fuel SolidCraft reports (decision 161).
            "work": {"triangle_tests": deviation::tests(), "fit_residuals": stlr_core::fit3d::work()},
        });
        if let (Some(o), Some(e)) = (out.as_object_mut(), extra.as_object()) {
            for (k, v) in e {
                o.insert(k.clone(), v.clone());
            }
        }
        Ok(out)
    };

    // A partial build: one section extrude per slab along `p`, whatever the sections read
    // (decision 161). `notes` say why no other route was used.
    let used_before = used.clone();
    let by_sections = |p: &Prism, mut notes: Vec<String>| -> Result<Value, PluginError> {
        // A body of more faces than SolidCraft can mesh for the check (model.mesh's 16,384
        // triangles, #22706; a threaded nut's 16 sections) is built again with fewer sections.
        let mut p = p.clone();
        let mut b = loop {
            let before = host::run("edit.checkpoint", &json!({}))?["checkpoint"].clone();
            let c = Context { prism: &p, rounds: false, fillets: false, keep_arcs: NO_ARCS, ..ctx };
            let b = build_slabs_with(&c)?;
            let faces = host::run("inspect.measure", &json!({"bodies": [b.body]}))?["bodies"][0]["faces"].as_u64().unwrap_or(0);
            let fewer = merged_halves(&p);
            if faces <= MAX_SECTION_FACES || fewer.slabs.len() == p.slabs.len() {
                host::run("edit.restore_checkpoint", &json!({"checkpoint": before, "forget": true}))?;
                break b;
            }
            host::run("edit.restore_checkpoint", &json!({"checkpoint": before}))?;
            notes.push(format!("{} sections made {faces} faces, more than the check can mesh: built again with {}", p.slabs.len(), fewer.slabs.len()));
            p = fewer;
        };
        notes.push(format!(
            "a partial build: {} section extrude(s) along {}, each the STL's section at its middle, so sloped walls, curved faces and features seen from other sides come out as steps",
            b.features.len(),
            fmt_dir(p.direction.d)
        ));
        let p = &p;
        b.notes.splice(0..0, notes);
        let mut u = used_before.clone();
        u.route = Route::Sections;
        u.direction = Some(p.direction.d);
        let levels: Vec<f64> = p.levels.iter().map(|h| round_len(*h)).collect();
        finish(b, "sections", json!({"direction": round3(p.direction.d), "levels_mm": levels}), false, &u, None)
    };
    if sections {
        let why = partial_why.map(|w| format!("no other route reads this part: {w}"));
        return by_sections(&prism, why.into_iter().collect());
    }

    // First the feature tree a designer would draw; if it can't be read or misses the tolerance,
    // go back and build one exact extrude per slab instead.
    if let Some(others) = &sides {
        // The main side first; unless the recipe fixed it, each other side as the main one when
        // its sections can't be read.
        let mut order: Vec<prism::Direction> = vec![prism.direction.clone()];
        order.extend(others.iter().cloned());
        let tries = if fixed_main { 1 } else { order.len() };
        // Build with side `k` as the main one: the built part, or why it couldn't be built (and
        // then nothing it made is left in the design).
        let attempt = |k: usize, allow_open: bool| -> Result<Result<Built, String>, PluginError> {
            let Some(main) = order.get(k).cloned() else { return Ok(Err(String::new())) };
            let rest: Vec<prism::Direction> = order.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, d)| d.clone()).collect();
            let main_prism = prism::slabs(&mesh, main, merge);
            // The main side's rounded corners as Fillet features, the ones SolidCraft refuses
            // kept as arcs (decisions 120-121, 126). The main side's cap edges rounded where the
            // STL is (WP0.7, decision 123).
            keeping_refused_arcs(|keep, fillets| {
                let c = Context { rounds: true, fillets, keep_arcs: keep, mesh: &mesh, prism: &main_prism, reference: &reference, settings: &settings };
                multi::build(&c, &rest, allow_open)
            })
        };
        let deviation = |c: &Value| -> f64 {
            let d = &c["deviation"];
            d["stl_to_rebuilt"]["max_mm"].as_f64().unwrap_or(f64::INFINITY).max(d["rebuilt_to_stl"]["max_mm"].as_f64().unwrap_or(f64::INFINITY))
        };
        // The first side that builds; when it misses the tolerance and the part is small, each
        // other side too, keeping the closest (golden clamp-block: its edge chamfers are only in
        // the outline seen from the side). A big part keeps its first build: each try of
        // second_box takes minutes.
        let mut last_err = String::new();
        // Why each side tried before the one kept could not be the main one.
        let mut failed: Vec<String> = Vec::new();
        // Maxima within the tolerance of each other are a tie, settled by the mean deviation
        // both ways: on the user's Dyson mount both sides' builds had their worst point at one
        // spot (4.6313 and 4.6314 mm), and a few microns there chose the build with 60% more
        // vertices off the STL (decision 156).
        let mean = |c: &Value| -> f64 {
            let d = &c["deviation"];
            d["stl_to_rebuilt"]["mean_mm"].as_f64().unwrap_or(f64::INFINITY) + d["rebuilt_to_stl"]["mean_mm"].as_f64().unwrap_or(f64::INFINITY)
        };
        let mut best: Option<(f64, f64, usize)> = None;
        let mut kept: Option<(usize, Built, Value)> = None;
        // Sides with slabs they could not read, tried only when no side reads whole (decision
        // 157); a recipe's fixed side is built whatever it reads.
        let mut deferred: Vec<usize> = Vec::new();
        for k in 0..tries {
            // Past the work budget, no more sides are tried as the main one: the best so far is
            // built again below (decision 161).
            if k > 0 && best.is_some() && over_budget() {
                failed.push(format!("the other sides were not tried as the main one: the run had used about {:.1e} of its 1e13 fuel", fuel_estimate()));
                break;
            }
            let before = host::run("edit.checkpoint", &json!({}))?["checkpoint"].clone();
            let built = match attempt(k, fixed_main)? {
                Ok(b) => b,
                Err(why) if why.starts_with(multi::OPEN_SLABS) => {
                    deferred.push(k);
                    last_err = why;
                    continue;
                }
                Err(why) => {
                    if let Some(d) = order.get(k) {
                        failed.push(format!("built from the {} side first, the part could not be made: {}", multi::axis_name(d.d), why.chars().take(300).collect::<String>()));
                    }
                    last_err = why;
                    continue;
                }
            };
            host::progress(0.8, "Checking the rebuild against the STL");
            let checked = match check(&mesh, &built.body, settings.tolerance) {
                Ok(c) => c,
                Err(e) if too_many_faces(&e) => {
                    if let (Some(d), PluginError::Unsupported(why)) = (order.get(k), &e) {
                        failed.push(format!("built from the {} side first, the part could not be checked: {why}", multi::axis_name(d.d)));
                    }
                    host::run("edit.restore_checkpoint", &json!({"checkpoint": before}))?;
                    continue;
                }
                Err(e) => return Err(e),
            };
            let (dev, m) = (deviation(&checked), mean(&checked));
            let tie = settings.tolerance;
            let improved = best.is_none_or(|(b, bm, _)| dev < b - tie || ((dev - b).abs() <= tie && m < bm));
            if improved {
                best = Some((dev, m, k));
            }
            let small = built.features.len() <= MAX_FEATURES_TO_RETRY;
            if checked["verdict"] == "within tolerance" || !small || (improved && k + 1 == tries) {
                kept = Some((k, built, checked));
                break;
            }
            // Try the next side from where this one started; the best is built again at the end.
            host::run("edit.restore_checkpoint", &json!({"checkpoint": before}))?;
        }
        // No side read whole: the first deferred one that builds, with its open slabs left out.
        if kept.is_none() && best.is_none() {
            for &k in &deferred {
                match attempt(k, true)? {
                    Ok(built) => {
                        let checked = check(&mesh, &built.body, settings.tolerance)?;
                        kept = Some((k, built, checked));
                        break;
                    }
                    Err(why) => {
                        if let Some(d) = order.get(k) {
                            failed.push(format!("built from the {} side first, the part could not be made: {}", multi::axis_name(d.d), why.chars().take(300).collect::<String>()));
                        }
                        last_err = why;
                    }
                }
            }
        } else {
            for &k in &deferred {
                if let Some(d) = order.get(k) {
                    failed.push(format!("the {} side was not used as the main one: some of its sections would not close, and another side's all do", multi::axis_name(d.d)));
                }
            }
        }
        let (k, built, checked) = match kept {
            Some(x) => x,
            None => {
                let Some((_, _, k)) = best else {
                    // No side builds as the main one: stacked sections along the first.
                    failed.push(format!("no side could be built as the main one: {}", last_err.chars().take(300).collect::<String>()));
                    return by_sections(&sections_prism(&mesh, prism.direction.d, merge), failed);
                };
                let built = attempt(k, fixed_main)?.map_err(PluginError::Unsupported)?;
                let checked = check(&mesh, &built.body, settings.tolerance)?;
                (k, built, checked)
            }
        };
        let mut built = built;
        built.notes.splice(0..0, failed);
        let main_used = order.get(k).cloned().unwrap_or_else(|| prism.direction.clone());
        used.route = Route::Sides;
        used.direction = Some(main_used.d);
        let rest = order.iter().map(|d| d.d).filter(|d| *d != main_used.d);
        let extra = json!({"directions": std::iter::once(main_used.d).chain(rest).map(round3).collect::<Vec<_>>()});
        return finish(built, "sides", extra, true, &used, Some(checked));
    }

    if let Some(axis) = &axis {
        let mut built = match keeping_refused_arcs(|keep, fillets| turned::build(&Context { fillets, keep_arcs: keep, ..ctx }, axis))? {
            Ok(b) => b,
            Err(why) => return by_sections(&sections_prism(&mesh, axis.d, merge), vec![format!("the turned build failed: {}", why.chars().take(300).collect::<String>())]),
        };
        // What isn't turned (a keyway, a flat, a cross hole) from the other sides, as on a part
        // made from sides: golden keyed-shaft and keyed-pulley. Kept only if closer to the STL.
        // The best directions square to the axis (the side picker can take the axis alone: a
        // keyed shaft extrudes along its axis whole).
        let others: Vec<prism::Direction> = prism::directions(&mesh).into_iter().filter(|d| geom::dot(d.d, axis.d).abs() < 0.01).take(2).collect();
        if !others.is_empty() {
            let main_prism = prism::slabs(&mesh, prism::Direction { d: axis.d, fit: 0.0, cap_area: 0.0 }, merge);
            let side_ctx = Context { rounds: false, fillets: false, keep_arcs: NO_ARCS, mesh: &mesh, prism: &main_prism, reference: &reference, settings: &settings };
            // Kept only if they build: else the turned part alone, with a note (decision 161).
            let before = host::run("edit.checkpoint", &json!({}))?["checkpoint"].clone();
            let saved = built.clone();
            match multi::add_sides(&side_ctx, &mut built, &others) {
                Ok(()) => {
                    host::run("edit.restore_checkpoint", &json!({"checkpoint": before, "forget": true}))?;
                }
                Err(why) => {
                    host::run("edit.restore_checkpoint", &json!({"checkpoint": before}))?;
                    built = saved;
                    built.notes.push(format!("what isn't turned could not be added from the other sides: {}", why.chars().take(300).collect::<String>()));
                }
            }
        }
        used.route = Route::Turned;
        used.direction = Some(axis.d);
        let extra = json!({"axis": {"origin": round3(axis.origin), "direction": axis.d, "turned_share": axis.fit}});
        return finish(built, "turned", extra, true, &used, None);
    }

    used.route = Route::Extrusions;
    used.direction = Some(prism.direction.d);
    let levels: Vec<f64> = prism.levels.iter().map(|h| round_len(*h)).collect();
    let checkpoint = host::run("edit.checkpoint", &json!({}))?["checkpoint"].clone();
    let why = match keeping_refused_arcs(|keep, fillets| features::build(&Context { fillets, keep_arcs: keep, ..ctx }))? {
        Ok(b) => {
            // With rounded edges the slab build can't do better (it has no rounds), so the
            // feature tree is kept whatever its check says.
            host::progress(0.8, "Checking the feature tree against the STL");
            let first = check(&mesh, &b.body, settings.tolerance)?;
            if first["verdict"] == "within tolerance" || ctx.rounds {
                let extra = json!({"direction": round3(prism.direction.d), "levels_mm": levels, "fallback_reason": Value::Null});
                return finish(b, "features", extra, true, &used, Some(first));
            }
            format!(
                "the feature tree was {:.4} mm from the STL, more than the tolerance",
                first["deviation"]["stl_to_rebuilt"]["max_mm"]
                    .as_f64()
                    .unwrap_or(f64::NAN)
                    .max(first["deviation"]["rebuilt_to_stl"]["max_mm"].as_f64().unwrap_or(f64::NAN))
            )
        }
        Err(why) => why,
    };
    host::run("edit.restore_checkpoint", &json!({"checkpoint": checkpoint}))?;
    let b = build_slabs(&ctx)?;
    let extra = json!({"direction": round3(prism.direction.d), "levels_mm": levels, "fallback_reason": why});
    finish(b, "slabs", extra, false, &used, None)
}

/// A part made from several sides with at most this many features is built from each of its
/// sides in turn when the first misses the tolerance (decision 78).
const MAX_FEATURES_TO_RETRY: usize = 20;

/// The share of the surface a part made from several sides must have explained by walls and caps
/// of its directions for this version to try it; the rest (rounds, text, free-form) is reported.
pub const MIN_SIDES: f64 = 0.7;
/// And its main direction alone at least this share (a frustum's sloped faces are walls of the
/// other two directions, but it is not made from sides).
pub const MIN_MAIN: f64 = 0.5;

/// The parts of the surface that turn about an axis: the best of the main directions' axes, when
/// at least 90% of the surface turns about it.
pub const MIN_TURNED: f64 = 0.9;

fn turned_axis(mesh: &Mesh) -> Option<revolve::Axis> {
    turned_axes(mesh).into_iter().next()
}

/// The axes the part turns about well enough, best first.
fn turned_axes(mesh: &Mesh) -> Vec<revolve::Axis> {
    let mut axes: Vec<revolve::Axis> = prism::directions(mesh)
        .into_iter()
        .take(3)
        .filter_map(|d| revolve::axis(mesh, d.d))
        .filter(|a| a.fit >= MIN_TURNED)
        .collect();
    axes.sort_by(|a, b| b.fit.total_cmp(&a.fit));
    axes
}

/// Builds with `make(keep, fillets)`, rounded corners as Fillet features, each tried safely
/// through `timeline.add` (SolidCraft 0.54, decisions 120-121, 126). The corners SolidCraft
/// refuses (reported as "fillet (not made)" with their `corners`) stay arcs in the sketches and
/// the part is built again, twice at most; after that, or when the build fails over a fillet or
/// the refused corners can't all be named, with every rounded corner an arc (`fillets` off), as
/// before. A refused fillet never leaves a sharp corner. Nothing a failed build made is left in
/// the design.
fn keeping_refused_arcs(mut make: impl FnMut([stlr_core::profile::P2; stlr_core::recipe::KEEP_ARCS], bool) -> Result<Built, String>) -> Result<Result<Built, String>, PluginError> {
    let mut checkpoint = host::run("edit.checkpoint", &json!({}))?["checkpoint"].clone();
    let mut keep = NO_ARCS;
    let mut kept = 0usize;
    let mut refusals: Vec<String> = Vec::new();
    for round in 0..3 {
        let all_arcs = round == 2;
        let mut built = make(keep, !all_arcs);
        // Each refusal: the corners SolidCraft refused (empty when unknown) and why.
        let refused: Vec<(f64, Vec<[f64; 2]>, String)> = match &built {
            Ok(b) => b
                .features
                .iter()
                .filter(|f| f["kind"] == "fillet (not made)")
                .map(|f| {
                    let corners = f["corners"].as_array().map(|a| a.iter().filter_map(|c| Some([c[0].as_f64()?, c[1].as_f64()?])).collect()).unwrap_or_default();
                    (f["radius_mm"].as_f64().unwrap_or(f64::NAN), corners, f["why"].as_str().unwrap_or("refused").to_string())
                })
                .collect(),
            Err(why) if why.contains("fillet") && !all_arcs => vec![(f64::NAN, Vec::new(), why.clone())],
            Err(_) => Vec::new(),
        };
        if refused.is_empty() || all_arcs {
            match &mut built {
                Ok(b) => {
                    if !refusals.is_empty() {
                        let how = if all_arcs { "every rounded corner stays an arc in the sketches" } else { "these rounded corners stay arcs in the sketches" };
                        b.notes.push(format!("{how}, refused by SolidCraft as fillets: {}", refusals.join("; ")));
                    }
                    host::run("edit.restore_checkpoint", &json!({"checkpoint": checkpoint, "forget": true}))?;
                }
                Err(_) => {
                    host::run("edit.restore_checkpoint", &json!({"checkpoint": checkpoint}))?;
                }
            }
            return Ok(built);
        }
        host::run("edit.restore_checkpoint", &json!({"checkpoint": checkpoint}))?;
        // Restoring uses the checkpoint up: a new one for the next try.
        checkpoint = host::run("edit.checkpoint", &json!({}))?["checkpoint"].clone();
        let wanted: usize = refused.iter().map(|(_, c, _)| c.len()).sum();
        let room = refused.iter().all(|(_, c, _)| !c.is_empty()) && kept + wanted <= keep.len();
        for (r, corners, why) in &refused {
            refusals.push(if corners.is_empty() { format!("R{r} ({why})") } else { format!("R{r} at {} corner(s) ({why})", corners.len()) });
            for c in corners.iter().filter(|_| room) {
                if let Some(slot) = keep.get_mut(kept) {
                    *slot = *c;
                    kept += 1;
                }
            }
        }
        if !room {
            // Can't name them all: straight to all arcs.
            let mut built = make(NO_ARCS, false);
            match &mut built {
                Ok(b) => {
                    b.notes.push(format!("every rounded corner stays an arc in the sketches, refused by SolidCraft as fillets: {}", refusals.join("; ")));
                    host::run("edit.restore_checkpoint", &json!({"checkpoint": checkpoint, "forget": true}))?;
                }
                Err(_) => {
                    host::run("edit.restore_checkpoint", &json!({"checkpoint": checkpoint}))?;
                }
            }
            return Ok(built);
        }
    }
    Ok(Err("unreachable".into()))
}

/// No corners kept as arcs.
pub use stlr_core::recipe::NO_ARCS;

/// What a rebuild works from.
#[derive(Clone, Copy)]
pub struct Context<'a> {
    /// The 2.5D reading needs its cap edges rounded afterwards.
    pub rounds: bool,
    /// Rounded outline corners as Fillet features (else arcs in the sketches).
    pub fillets: bool,
    /// Corners (in the sketch plane) that stay arcs even with `fillets` (NaN: unused).
    pub keep_arcs: [stlr_core::profile::P2; stlr_core::recipe::KEEP_ARCS],
    pub mesh: &'a Mesh,
    pub prism: &'a Prism,
    pub reference: &'a str,
    pub settings: &'a Settings,
}

/// What a build made.
#[derive(Clone)]
pub struct Built {
    pub body: String,
    pub features: Vec<Value>,
    pub parameters: Vec<(String, f64)>,
    pub notes: Vec<String>,
    /// The Program of the features the builder made, and what each made.
    pub log: crate::builder::Log,
}

/// M1's exact rebuild: one fitted sketch and one symmetric extrude per slab.
fn build_slabs(ctx: &Context) -> Result<Built, PluginError> {
    // Safe: a join SolidCraft refuses outside a trial ends the run (#25682), and the slabs are
    // the fallback when the feature tree misses (golden flange-oring-groove: a groove's slab's
    // join refused; threaded-rod-m10: a section that never closed; decision 165).
    build_slabs_with(ctx)
}

/// [`build_slabs`]: each slab extruded symmetrically from SolidCraft's fit of the STL's section
/// at its middle. A section with no closed region is left out, the first too (its extrude would
/// be refused, which ends the run); after the first, each join is a trial, so a join SolidCraft
/// refuses (two nearly equal outlines meeting: golden drafted-boss) leaves that slab out with a
/// note instead of ending the run (decision 161).
fn build_slabs_with(ctx: &Context) -> Result<Built, PluginError> {
    let prism = ctx.prism;
    let d = prism.direction.d;
    let mut features = Vec::new();
    let mut notes = Vec::new();
    let mut body = ctx.settings.body_name.clone();
    let mut params = crate::builder::Params::new(&ctx.settings.body_name, ctx.settings.tolerance);
    params.1.reference = ctx.reference.to_string();
    let count = prism.slabs.len();
    for (i, slab) in prism.slabs.iter().enumerate() {
        if host::cancelled() {
            return Err(PluginError::Cancelled);
        }
        host::progress(0.5 + 0.3 * i as f32 / count as f32, &format!("Slab {} of {count}", i + 1));
        let origin = geom::scale(d, slab.mid());
        if features::plane_misses(ctx.mesh, round3(origin), prism.x_dir, prism.y_dir, 0.5 * ctx.settings.tolerance) {
            notes.push(format!("slab {} has an empty section", i + 1));
            continue;
        }
        let first = features.is_empty();
        let sketch = program::Sketch { name: Some(format!("Section {}", i + 1)), section: true, ..program::Sketch::new(program::Plane::Frame { origin, x_dir: prism.x_dir, y_dir: prism.y_dir }, Vec::new()) };
        let extent = program::Extent { distance: Some(round_len(slab.thickness()).into()), direction: program::ExtentDirection::Symmetric, ..Default::default() };
        let operation = if first { program::Operation::New } else { program::Operation::Join };
        let op = program::Op::Extrude { sketch, extent, operation };
        match crate::builder::run(&mut params, &body, features::feature(&format!("Extrude {}", i + 1), op), Vec::new()).map_err(PluginError::Unsupported)? {
            Outcome::Made(done) => {
                if first {
                    // The name asked for may have been taken; keep the one the body got.
                    if let Some(name) = done.bodies.first() {
                        body = name.clone();
                    }
                }
                features.push(json!({
                    "sketch": format!("Section {}", i + 1),
                    "extrude": done.features[0],
                    "curves": done.curves,
                    "from_mm": round_len(slab.from),
                    "to_mm": round_len(slab.to),
                }));
            }
            Outcome::Empty => notes.push(format!("slab {} has an empty section", i + 1)),
            Outcome::Refused(why) => notes.push(format!("slab {} ({:.3} to {:.3} mm) was left out: SolidCraft refused to join it ({})", i + 1, slab.from, slab.to, why.chars().take(200).collect::<String>())),
            _ => notes.push(format!("slab {} was left out: its section has no region to extrude", i + 1)),
        }
    }
    if features.is_empty() {
        return Err(PluginError::Unsupported("no section of the STL had any material".into()));
    }
    Ok(Built { body, features, parameters: params.0, notes, log: params.1 })
}

/// Lengths in replies and feature fields: to 1e-6 mm, the STL's own float precision.
pub fn round_len(v: f64) -> f64 {
    (v * 1e6).round() / 1e6 + 0.0
}

/// What tells one mesh from another: its counts and first vertex.
pub type MeshKey = (usize, usize, [u64; 3]);

thread_local! {
    /// The STL's search tree, kept for the run: one run checks many builds of the same STL, and
    /// the fuel a plugin may use is limited (golden arch-rack ran out; decision 128).
    static STL_TREE: std::cell::RefCell<Option<(MeshKey, std::rc::Rc<Tree>)>> = const { std::cell::RefCell::new(None) };
}

thread_local! {
    /// The STL vertices' grid, kept for the run as the tree is.
    static STL_GRID: std::cell::RefCell<Option<(MeshKey, std::rc::Rc<Grid>)>> = const { std::cell::RefCell::new(None) };
}

/// A piece of the STL, its face model and the blends found in it.
pub type StlBlends = std::rc::Rc<(Mesh, stlr_core::faces::FaceModel, stlr_core::blends::Blends)>;

/// Which piece of which STL: the mesh's key and the piece's triangles.
type PieceKey = (MeshKey, Vec<usize>);

thread_local! {
    /// The last piece's face model and blends, kept for the run as the tree is: each route that
    /// rounds its edges asks for them, mostly for the same piece.
    static STL_BLENDS: std::cell::RefCell<Option<(PieceKey, StlBlends)>> = const { std::cell::RefCell::new(None) };
}

/// The face model of a piece of the STL holding `triangles` (sorted) and the blends found in it
/// (none when the model is incomplete). The routes of one run ask for nearly the same pieces
/// (golden arch-rack: three, 23 million residuals together), so a piece inside the last one
/// reuses its model, and any other is fitted with the last one's triangles added. All the fits
/// of a run share `budget`: once it is spent, every model is incomplete.
pub fn stl_blends(mesh: &Mesh, triangles: Vec<usize>, budget: u64) -> StlBlends {
    let key = mesh_key(mesh);
    STL_BLENDS.with(|cell| {
        let mut cell = cell.borrow_mut();
        let mut wanted = triangles;
        if let Some(((k, had), found)) = cell.as_ref()
            && *k == key
        {
            if wanted.iter().all(|t| had.binary_search(t).is_ok()) {
                return found.clone();
            }
            wanted.extend(had.iter().copied());
            wanted.sort_unstable();
            wanted.dedup();
        }
        let left = BLEND_WORK.with(|w| budget.saturating_sub(w.get()));
        let start = stlr_core::fit3d::work();
        let piece = mesh.subset(&wanted);
        let model = stlr_core::faces::faces_within(&piece, left);
        BLEND_WORK.with(|w| w.set(w.get() + stlr_core::fit3d::work().saturating_sub(start)));
        let found = if model.complete { stlr_core::blends::blends(&piece, &model) } else { stlr_core::blends::Blends::default() };
        let found = std::rc::Rc::new((piece, model, found));
        *cell = Some(((key, wanted), found.clone()));
        found
    })
}

thread_local! {
    /// The whole STL's face model for its walls (decision 163), kept for the run.
    static STL_FACES: std::cell::RefCell<Option<(MeshKey, std::rc::Rc<stlr_core::faces::FaceModel>)>> = const { std::cell::RefCell::new(None) };
}

/// The whole STL's face model, fitted once per run within `budget` of its own: [`stl_blends`]'
/// budget is the blends', and a whole coarse STL can spend all of it (the user's 20mm).
pub fn stl_faces(mesh: &Mesh, budget: u64) -> std::rc::Rc<stlr_core::faces::FaceModel> {
    let key = mesh_key(mesh);
    STL_FACES.with(|cell| {
        let mut cell = cell.borrow_mut();
        if let Some((k, model)) = cell.as_ref()
            && *k == key
        {
            return model.clone();
        }
        let model = std::rc::Rc::new(stlr_core::faces::faces_within(mesh, budget));
        *cell = Some((key, model.clone()));
        model
    })
}

thread_local! {
    /// The face-model work [`stl_blends`] has spent in this run.
    static BLEND_WORK: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

pub fn mesh_key(mesh: &Mesh) -> MeshKey {
    let first = mesh.vertices.first().copied().unwrap_or([0.0; 3]).map(f64::to_bits);
    (mesh.vertices.len(), mesh.triangles.len(), first)
}

/// A grid over `mesh`'s vertices (about 8 to a cell), built once per mesh: for finding the
/// vertices near a point without looking at all of them (WP0.5, decision 128).
pub fn stl_grid(mesh: &Mesh) -> std::rc::Rc<Grid> {
    let key = mesh_key(mesh);
    STL_GRID.with(|cell| {
        let mut cell = cell.borrow_mut();
        if let Some((k, grid)) = cell.as_ref()
            && *k == key
        {
            return grid.clone();
        }
        let grid = std::rc::Rc::new(Grid::new(&mesh.vertices, 8));
        *cell = Some((key, grid.clone()));
        grid
    })
}

/// The search tree over `mesh`'s triangles, built once per mesh (for nearest points only: its
/// triangles are split, so they are not the mesh's own).
pub fn stl_tree(mesh: &Mesh) -> std::rc::Rc<Tree> {
    let key = mesh_key(mesh);
    STL_TREE.with(|cell| {
        let mut cell = cell.borrow_mut();
        if let Some((k, tree)) = cell.as_ref()
            && *k == key
        {
            return tree.clone();
        }
        let tris: Vec<[V3; 3]> = (0..mesh.triangles.len()).filter_map(|t| mesh.corners(t)).collect();
        // Long thin facets split, as the rebuilt mesh's are (decision 91): an STL's strips along a
        // bar (arch-rack's rails) made each lookup visit nearly all of them. Splitting keeps the
        // surface, so every distance is the same.
        let stats = mesh.stats();
        let size = geom::norm(geom::sub(stats.bbox_max, stats.bbox_min));
        let tree = std::rc::Rc::new(Tree::new(deviation::split_long_all(tris, size / 40.0, 400_000)));
        *cell = Some((key, tree.clone()));
        tree
    })
}

/// Compare the rebuilt body with the STL: volume, and how far each surface is from the other.
///
/// - STL to rebuilt: every STL vertex lies on the part's true surface, so its distance to the
///   rebuilt body's exact faces is the rebuild's own error.
/// - Rebuilt to STL: catches material the STL doesn't have. The STL's facets cut inside curved
///   faces, so this direction is allowed the STL's own facet sag on top of the tolerance (the
///   largest distance from a facet's middle to the rebuilt surface, among facets whose corners
///   all lie within tolerance of it).
pub fn check(mesh: &Mesh, body: &str, tolerance: f64) -> Result<Value, PluginError> {
    check_with(mesh, body, tolerance, true, Listed::Nothing, None)
}

/// [`check`], whose reply also has `places`, everywhere the two solids part beyond tolerance, for a
/// design that may have what the gaps lacked. `faces` are those of the STL with a gap so far, each
/// by its triangles. The check's `still` says which of them the model really lacks, by more than
/// half their area: a gap has those already (decision 160-p1.2). What is off in the others is a
/// place like any. What is in doubt where SolidCraft found that the two surfaces `agreed` fits, and
/// SolidCraft isn't asked about it again (decision 431-p4.1).
pub fn check_faces(mesh: &Mesh, body: &str, tolerance: f64, faces: &[&[u32]], agreed: Option<&Agreed>) -> Result<Value, PluginError> {
    check_with(mesh, body, tolerance, true, Listed::Faces(faces, 0.5), agreed)
}

/// As [`check_faces`], for whole gaps, each by the triangles of all its faces: `still` says which
/// have anything off, `listed` how much ([`crate::amounts::put`]), and what is off in those is in no place.
pub fn check_gaps(mesh: &Mesh, body: &str, tolerance: f64, gaps: &[&[u32]], agreed: Option<&Agreed>) -> Result<Value, PluginError> {
    check_with(mesh, body, tolerance, true, Listed::Faces(gaps, 0.0), agreed)
}

/// What a check knows of the gaps there are already.
enum Listed<'a> {
    /// No places are asked for.
    Nothing,
    /// The faces that had one, to be looked at again, and the share of its area above which one is
    /// still off.
    Faces(&'a [&'a [u32]], f64),
}

/// [`check`] for a trial that only compares means and volumes (`multi::better`, the lugs'
/// score): without the STL's facet sag (it moves only what counts as beyond tolerance, not a
/// mean) and the residual regions. Most of a check's work on a big STL; a run of the
/// several-sides route makes many trials (golden arch-rack ran out of fuel; decision 128).
pub fn check_quick(mesh: &Mesh, body: &str, tolerance: f64) -> Result<Value, PluginError> {
    check_with(mesh, body, tolerance, false, Listed::Nothing, None)
}

/// Facets meeting at less than this bend are one smooth surface (a curved face's facets); more is
/// an edge of the part, which says nothing about how much a facet sags.
const SMOOTH_DEG: f64 = 30.0;

/// The most faces whose surfaces the check lists (see [`check_with`]).
const MAX_FACES_LISTED: u64 = 1500;

fn check_with(mesh: &Mesh, body: &str, tolerance: f64, full: bool, listed: Listed, agreed: Option<&Agreed>) -> Result<Value, PluginError> {
    let measured = host::run("inspect.measure", &json!({"bodies": [body]}))?;
    let volume = measured["bodies"][0]["volume_mm3"].as_f64().unwrap_or(f64::NAN);
    let stl_volume = mesh.stats().volume.abs();

    // `model.faces` lists about 300 bytes a face and a reply over 1 MiB ends the run (#25866): a
    // body of more faces (a partial build of a threaded nut) is measured on its mesh alone.
    let face_count = measured["bodies"][0]["faces"].as_u64().unwrap_or(0);
    if face_count > MAX_SECTION_FACES {
        return Err(PluginError::Unsupported(format!(
            "{TOO_MANY_FACES}: the rebuilt body has {face_count} faces, and SolidCraft meshes at most 16,384 triangles for a plugin"
        )));
    }
    let surfaces = if face_count > MAX_FACES_LISTED {
        Vec::new()
    } else {
        let faces = host::run("model.faces", &json!({"body": body}))?;
        surface::distinct(&surfaces(&faces))
    };
    // Before the trees below: its own holds the whole STL, and is gone again (decision 423-p4.1).
    let both_ways = if full { both_ways(mesh, body, tolerance, stl_volume)? } else { Value::Null };
    let stats = mesh.stats();
    let size = geom::norm(geom::sub(stats.bbox_max, stats.bbox_min));
    let (rebuilt_tris, chord) = rebuilt_mesh(body, tolerance, size)?;
    let rebuilt_tris = surface::split_on(&rebuilt_tris, &surfaces, size / 40.0, 200_000);
    // The STL's triangles are asked of the mesh one by one, and the model's of their tree: a copy
    // of a big STL is 8 MB (decision 423-p4.1).
    let facet = |t: usize| mesh.corners(t).unwrap_or_default();
    let facets = mesh.triangles.len();
    let rebuilt_tree = Tree::new(rebuilt_tris);
    let rebuilt_tris = rebuilt_tree.triangles();

    let exact = |p: V3| surface::distance(p, &rebuilt_tree, &surfaces, chord).map(|(d, _)| d);
    // Each vertex of the STL measured once (the deviation, the count measured by mesh and the
    // facet sag all use it).
    let mut used = vec![false; mesh.vertices.len()];
    for t in &mesh.triangles {
        for &v in t {
            if let Some(u) = used.get_mut(v as usize) {
                *u = true;
            }
        }
    }
    let measured: Vec<Option<(f64, bool)>> = mesh
        .vertices
        .iter()
        .zip(&used)
        .map(|(p, u)| if *u { surface::distance(*p, &rebuilt_tree, &surfaces, chord) } else { None })
        .collect();
    let by_mesh = measured.iter().filter(|m| m.is_some_and(|(_, exact)| !exact)).count();
    let stl_to_rebuilt = OneWay::of(mesh.vertices.iter().zip(&measured).filter_map(|(p, m)| Some((*p, m.as_ref()?.0))), tolerance);
    let within = |v: u32| measured.get(v as usize).copied().flatten().is_some_and(|(d, _)| d <= tolerance);
    // The STL's own facet sag: how far its facets' middles lie from the rebuild where their
    // corners are on it. Each facet's is bounded by how much it can sag at all, its length times
    // the bend to its smooth neighbours over 8 (a chord's sag on a circle): a flat facet has none.
    // Unbounded, one flat facet spanning a place the rebuild got wrong (the user's HYDRO_4, the
    // bottom ring 2% short) lifted the allowance to 2.5 mm and passed the rebuild.
    let beside = if full { mesh.neighbours() } else { Vec::new() };
    let bounds = if full { sag_bounds(mesh, &beside) } else { Vec::new() };
    let sag = mesh.triangles
        .iter()
        .zip(&bounds)
        .enumerate()
        .filter(|(_, (ids, _))| ids.iter().all(|v| within(*v)))
        .filter_map(|(t, (_, bound))| Some(exact(middle(&facet(t)))?.min(bound.0)))
        .fold(0.0, f64::max);
    // Measured from the rebuild's exact surfaces, not its facets: the mesh's chord then doesn't
    // count against it (HYDRO_5 went from 0.036 to 0.064 mm with a coarser mesh, decision 143).
    let rebuilt_points: Vec<V3> = deviation::vertices(rebuilt_tris).into_iter().map(|p| surface::onto(p, &surfaces, chord)).collect();
    let rebuilt_to_stl = deviation::one_way(&rebuilt_points, &stl_tree(mesh), tolerance + sag);
    // The rebuild's own area beyond tolerance: each of its facets (split to a fortieth of the
    // part) whose middle, on its exact surface, lies farther from the STL. A sheet of no
    // thickness has no volume and stands off no STL point, so only this side sees it (golden
    // boss-on-slope's floating boss; #13, decision 13-p2.1).
    let rebuilt_beyond = if full { rebuilt_beyond(rebuilt_tris, &surfaces, chord, &stl_tree(mesh), tolerance + sag) } else { (0.0, 0.0) };
    let ok = stl_to_rebuilt.max <= tolerance && rebuilt_to_stl.max <= tolerance + sag;
    let one = |w: &OneWay| {
        json!({
            "max_mm": w.max, "mean_mm": w.mean, "at": round3(w.at), "samples": w.samples, "beyond": w.beyond,
            "beyond_share": if w.samples > 0 { w.beyond as f64 / w.samples as f64 } else { 0.0 },
            "p50_mm": w.percentiles[0], "p95_mm": w.percentiles[1], "p99_mm": w.percentiles[2],
        })
    };
    // Where the STL is still off, grouped into regions: each STL vertex beyond the tolerance is
    // outside the rebuild (material missing) when it lies on the outer side of the nearest
    // rebuilt triangle (SolidCraft's meshes face outwards).
    let outside: Vec<bool> = mesh
        .vertices
        .iter()
        .zip(&measured)
        .map(|(p, m)| {
            full && m.is_some_and(|(d, _)| d > tolerance)
                && rebuilt_tree.nearest_triangle(*p).is_some_and(|(_, q, t)| {
                    rebuilt_tree.triangle(t).is_some_and(|[a, b, c]| {
                        let n = geom::cross(geom::sub(*b, *a), geom::sub(*c, *a));
                        geom::dot(geom::sub(*p, q), n) > 0.0
                    })
                })
        })
        .collect();
    let distances: Vec<Option<f64>> = measured.iter().map(|m| m.map(|(d, _)| d)).collect();
    let found = if full { residual::regions(mesh, &distances, &outside, tolerance) } else { Vec::new() };
    let regions: Vec<Value> = found
        .iter()
        .take(10)
        .map(|r| {
            json!({
                "kind": r.kind(), "vertices": r.vertices, "area_mm2": round_len(r.area), "max_mm": round_len(r.max),
                "at": round3(r.at), "centroid": round3(r.centroid), "box": {"min": round3(r.lo), "max": round3(r.hi)},
            })
        })
        .collect();
    // The whole area beyond tolerance, over every region (the reply lists only the largest ten):
    // how much of the part is still off, which a count of vertices overstates where a curved
    // face is finely meshed (perno stond: 38% of its vertices, 3.8% of its surface; decision 159).
    let area_of = |kind: Option<&str>| found.iter().filter(|r| kind.is_none_or(|k| r.kind() == k)).map(|r| r.area).sum::<f64>();
    let beyond_area = area_of(None) + 0.0; // an empty sum is -0.0
    let beyond_area_share = if stats.area > 0.0 { beyond_area / stats.area } else { 0.0 };
    let (mut small, mut within) = (0, tolerance);
    let mut still = vec![false; if let Listed::Faces(faces, _) = &listed { faces.len() } else { 0 }];
    // What is off in each listed face or gap: the area lacking material, that with too much, the most in mm.
    let mut amounts = vec![[0.0_f64; 3]; still.len()];
    // Where that is, with its area.
    let mut spots: Vec<Vec<(f64, V3)>> = vec![Vec::new(); still.len()];
    let places = match listed {
        Listed::Faces(..) if !ok => {
            let limit = tolerance + sag;
            // What each facet may be off: one long facet of a round lifts the allowance for itself,
            // not for a flat face elsewhere (decision 160-p4q.1).
            let limits: Vec<f64> = bounds.iter().map(|b| tolerance + sag.min(b.1)).collect();
            // Which side of the model a point of the STL lies on: outside it, the model lacks material.
            let beyond = |p: V3| {
                rebuilt_tree.nearest_triangle(p).and_then(|(_, q, t)| rebuilt_tree.triangle(t).map(|[a, b, c]| geom::dot(geom::sub(p, q), geom::cross(geom::sub(*b, *a), geom::sub(*c, *a))) > 0.0)).unwrap_or(false)
            };
            // The model's mesh lies up to its chord off the model, a point put on the wrong surface
            // as far again: what is off by less than three is asked of SolidCraft.
            let sure = |t: usize| limits[t] + 3.0 * chord;
            let sides = |t: usize, p: V3| either_side(mesh, &beside, t, p, limits[t]);
            // In doubt, and yet right: the two surfaces agree all over this triangle. Not where a corner
            // of the STL is off by the model's exact faces: SolidCraft's samples can miss one corner.
            let fine = |tri: &[V3; 3], by: f64| agreed.is_some_and(|a| a.at(tri, by));
            let corner_off = |t: usize| mesh.triangles[t].iter().any(|v| measured[*v as usize].is_some_and(|(d, exact)| exact && d > tolerance));
            // How far each triangle of the STL is off, where it is off at all. The measure allows for
            // the chord of the model's whole mesh: one that fits only by that, and not by the mesh's
            // own error there, is asked about too (decisions 160-p4s.1 and 160-p4t.1).
            let here = |t: usize| surface::distance_here(middle(&facet(t)), &rebuilt_tree, &surfaces);
            let mut lenient: Vec<(f64, usize)> = Vec::new();
            let mut offs: Vec<Option<f64>> = (0..facets).map(|t| {
                let corners = mesh.triangles[t].map(|v| distances[v as usize].unwrap_or(0.0));
                let mid = exact(middle(&facet(t))).unwrap_or(0.0);
                let fits = corners.iter().filter(|d| **d > limits[t]).count() < 2 && corners.iter().all(|d| *d <= sure(t)) && mid <= limits[t];
                let most = corners.iter().fold(mid, |m, d| m.max(*d));
                if most <= sure(t) && !corner_off(t) && fine(&facet(t), limits[t]) {
                    return None;
                }
                if fits && here(t).is_some_and(|d| d > limits[t]) {
                    lenient.extend(mesh.normal_area(t).map(|(_, area)| (area, t)));
                }
                (!fits).then_some(most)
            }).collect();
            for t in most_area(lenient, ASKED) {
                // As far as was measured, without the allowance: the gap's text gives this number.
                offs[t] = here(t);
            }
            let off_by = |t: usize| offs.get(t).copied().flatten();
            let listed = match listed {
                Listed::Nothing => Vec::new(),
                Listed::Faces(faces, share) => {
                    let mut doubts = Doubts::default();
                    let mut found: Vec<(usize, u32, f64)> = Vec::new();
                    let area = |t: u32| mesh.normal_area(t as usize).map_or(0.0, |n| n.1);
                    for (f, &t) in faces.iter().enumerate().flat_map(|(f, ts)| ts.iter().map(move |t| (f, t))) {
                        let Some(by) = off_by(t as usize) else { continue };
                        if by <= sure(t as usize) {
                            doubts.stand_off(found.len(), sides(t as usize, middle(&facet(t as usize))));
                        }
                        found.push((f, t, by));
                    }
                    let real = doubts.settle(body, found.len(), |p| mesh.contains(p))?;
                    for (&(f, t, by), _) in found.iter().zip(&real).filter(|(_, real)| **real) {
                        let missing = beyond(middle(&facet(t as usize)));
                        amounts[f][usize::from(!missing)] += area(t);
                        amounts[f][2] = amounts[f][2].max(by);
                        spots[f].push((area(t), farthest(&facet(t as usize), mesh.triangles[t as usize].map(|v| distances[v as usize].unwrap_or(0.0)), &exact)));
                    }
                    let mut listed = vec![false; facets];
                    for ((ts, of), still) in faces.iter().zip(&amounts).zip(&mut still) {
                        *still = of[0] + of[1] > share * ts.iter().map(|t| area(*t)).sum::<f64>();
                        ts.iter().filter(|t| *still && (**t as usize) < facets).for_each(|t| listed[*t as usize] = true);
                    }
                    listed
                }
            };
            let mut doubts = Doubts::default();
            let mut off: Vec<residual::Off> = Vec::new();
            // Where each off triangle of the STL is in the list; a listed one is in no place.
            let mut index: Vec<Option<usize>> = vec![None; facets];
            for t in (0..facets).filter(|t| !listed.get(*t).copied().unwrap_or(false)) {
                let Some(by) = off_by(t) else { continue };
                let tri = facet(t);
                index[t] = Some(off.len());
                if by <= sure(t) {
                    doubts.stand_off(off.len(), sides(t, middle(&tri)));
                }
                off.push(residual::Off { corners: tri, middle: middle(&tri), missing: beyond(middle(&tri)), stl: true, triangle: u32::try_from(t).ok(), beside: None, known: false });
            }
            // Of the mesh's own triangles: `stl_tree`'s are split, with other numbers.
            let stl = Tree::new((0..facets).map(facet).collect());
            for tri in rebuilt_tris {
                let mid = surface::onto(middle(tri), &surfaces, chord);
                let Some((d, q, t)) = stl.nearest_triangle(mid).filter(|n| n.0 > limits[n.2]) else { continue };
                if d <= sure(t) {
                    if !corner_off(t) && fine(tri, limits[t]) {
                        continue;
                    }
                    doubts.on_model(off.len(), mid);
                    doubts.stand_off(off.len(), sides(t, q));
                }
                off.push(residual::Off { corners: *tri, middle: mid, missing: mesh.contains(mid), stl: false, triangle: None, beside: index[t], known: listed.get(t).copied().unwrap_or(false) });
            }
            let real = doubts.settle(body, off.len(), |p| mesh.contains(p))?;
            let mut places = residual::places(&off, &real);
            // A corner a facet cuts is no feature: such spots are counted, not listed.
            let all = places.len();
            places.retain(|p| (0..3).any(|k| p.hi[k] - p.lo[k] > SPOT * tolerance));
            small = all - places.len();
            within = limit;
            named_places(body, &places, |p| surface::onto(rebuilt_tree.nearest_triangle(p).map_or(p, |n| n.1), &surfaces, chord))?
        }
        _ => Value::Null,
    };
    Ok(json!({
        "still": still,
        "listed": amounts.iter().zip(&spots).map(|([missing, extra, most], at)| json!([missing, extra, most, among(at).map(round3)])).collect::<Vec<_>>(),
        "both_ways": both_ways,
        "tolerance_mm": tolerance,
        "beyond_area": if full {
            json!({
                "mm2": round_len(beyond_area), "share": beyond_area_share, "stl_area_mm2": round_len(stats.area),
                "missing_mm2": round_len(area_of(Some("missing"))), "extra_mm2": round_len(area_of(Some("extra"))),
                "mixed_mm2": round_len(area_of(Some("mixed"))),
            })
        } else {
            Value::Null
        },
        "rebuilt_beyond_area": if full {
            json!({"mm2": round_len(rebuilt_beyond.0), "share": if rebuilt_beyond.1 > 0.0 { rebuilt_beyond.0 / rebuilt_beyond.1 } else { 0.0 }, "rebuilt_area_mm2": round_len(rebuilt_beyond.1)})
        } else {
            Value::Null
        },
        "volume_mm3": {"stl": stl_volume, "rebuilt": volume, "difference_percent": 100.0 * (volume - stl_volume) / stl_volume},
        "deviation": {
            "stl_to_rebuilt": one(&stl_to_rebuilt),
            "rebuilt_to_stl": one(&rebuilt_to_stl),
            "stl_facet_sag_mm": sag,
            "rebuilt_mesh_chord_mm": chord,
            "faces_measured_exactly": surfaces.len(),
            "points_measured_by_mesh": by_mesh,
        },
        "regions": regions,
        "region_count": found.len(),
        "places": places,
        "small_places": small,
        "confirmed_within_mm": within,
        "verdict": if ok { "within tolerance" } else { "outside tolerance" },
    }))
}

/// How far each facet of the STL can sag from the surface it stands for: its length times the bend to
/// its smooth neighbours over 8, a chord's sag on a circle. A flat facet has none. The second is for
/// a facet's own allowance: without end where a neighbour bends by 30 to 60 degrees, which is an edge
/// or a very coarse round, and nothing here tells the two apart.
pub fn sag_bounds(mesh: &Mesh, beside: &[[Option<u32>; 3]]) -> Vec<(f64, f64)> {
    let smooth = SMOOTH_DEG.to_radians();
    let of = |i: usize, t: &[V3; 3]| {
        let (n, _) = mesh.normal_area(i)?;
        let bends: Vec<f64> = beside.get(i)?.iter().flatten().filter_map(|u| mesh.normal_area(*u as usize)).map(|(m, _)| geom::dot(n, m).clamp(-1.0, 1.0).acos()).collect();
        let bend = bends.iter().copied().filter(|a| *a < smooth).fold(0.0, f64::max);
        let long = [(0, 1), (1, 2), (2, 0)].iter().map(|&(a, b)| geom::norm(geom::sub(t[a], t[b]))).fold(0.0, f64::max);
        let bound = long * bend / 8.0 + 1e-6;
        Some((bound, if bends.iter().any(|a| (smooth..2.0 * smooth).contains(a)) { f64::INFINITY } else { bound }))
    };
    (0..mesh.triangles.len()).map(|i| mesh.corners(i).and_then(|t| of(i, &t)).unwrap_or((0.0, f64::INFINITY))).collect()
}

/// Of a triangle's middle and corners, the point that is the most off: the middle unless a corner
/// is farther. `corners`: how far those are off.
fn farthest(t: &[V3; 3], corners: [f64; 3], exact: &impl Fn(V3) -> Option<f64>) -> V3 {
    let mid = middle(t);
    t.iter().zip(corners).fold((mid, exact(mid).unwrap_or(0.0)), |best, (p, d)| if d > best.1 { (*p, d) } else { best }).0
}

/// The one of some points that stands for them all: the nearest to their middle by area, which
/// itself can lie in empty air.
fn among(points: &[(f64, V3)]) -> Option<V3> {
    let all = points.iter().map(|p| p.0).sum::<f64>().max(1e-12);
    let centre = points.iter().fold([0.0; 3], |c, (a, p)| geom::add(c, geom::scale(*p, a / all)));
    let far = |p: V3| geom::norm(geom::sub(p, centre));
    points.iter().map(|p| p.1).min_by(|a, b| far(*a).total_cmp(&far(*b)))
}

fn middle(t: &[V3; 3]) -> V3 {
    geom::scale(geom::add(geom::add(t[0], t[1]), t[2]), 1.0 / 3.0)
}

/// The points `by` inside and outside the STL at `p`, a point of its triangle `t`. Nearer than `by`
/// to a sharp edge they are off both the walls that meet there, from the edge's nearest point, and
/// two more are inside the one and outside the other: straight off one wall, a point lies in the
/// plane of the other, where the least difference between a curved edge and the STL's chord of it
/// decides the side (decision 160-p4h.1).
fn either_side(mesh: &Mesh, beside: &[[Option<u32>; 3]], t: usize, p: V3, by: f64) -> Option<Vec<V3>> {
    let (n, _) = mesh.normal_area(t)?;
    let corners = mesh.corners(t)?;
    let edge = |k: usize| {
        let (m, _) = mesh.normal_area((*beside.get(t)?.get(k)?)? as usize)?;
        let bend = geom::dot(n, m);
        // Past 120 degrees the point off both walls is over twice as far away: a blade's edge.
        (bend < SMOOTH_DEG.to_radians().cos() && bend > -0.5).then_some(())?;
        let (a, b) = (corners[k], corners[(k + 1) % 3]);
        let ab = geom::sub(b, a);
        let foot = geom::add(a, geom::scale(ab, (geom::dot(geom::sub(p, a), ab) / geom::dot(ab, ab).max(1e-30)).clamp(0.0, 1.0)));
        // `by` off each wall: the first times either normal is 1, the second 1 and -1.
        let off = [geom::scale(geom::add(n, m), 1.0 / (1.0 + bend)), geom::scale(geom::sub(n, m), 1.0 / (1.0 - bend))];
        Some((geom::norm(geom::sub(p, foot)), foot, off))
    };
    let near = (0..3).filter_map(edge).filter(|e| e.0 < by).min_by(|a, b| a.0.total_cmp(&b.0));
    let (p, off) = near.map_or_else(|| (p, vec![n]), |(_, foot, off)| (foot, off.to_vec()));
    Some(off.iter().flat_map(|off| [geom::sub(p, geom::scale(*off, by)), geom::add(p, geom::scale(*off, by))]).collect())
}

/// Facets that look off by no more than the model's mesh may be: points for SolidCraft to say.
#[derive(Default)]
struct Doubts {
    points: Vec<V3>,
    /// The facet, and what its points (the next one, or two) must be for it to fit.
    of: Vec<(usize, Doubt)>,
}

#[derive(Clone, Copy, PartialEq)]
enum Doubt {
    /// One point: on the model it is off for certain, as it was measured from there.
    OnModel,
    /// So many points: two a tolerance either side of the STL, and at a sharp edge two more between
    /// its walls. Inside and outside, and the rest as in the STL, the model fits here.
    StandOff(usize),
}

impl Doubts {
    fn on_model(&mut self, facet: usize, p: V3) {
        self.points.push(p);
        self.of.push((facet, Doubt::OnModel));
    }

    fn stand_off(&mut self, facet: usize, sides: Option<Vec<V3>>) {
        let Some(sides) = sides else { return };
        self.of.push((facet, Doubt::StandOff(sides.len())));
        self.points.extend(sides);
    }

    /// Whether each of `count` facets is really off.
    fn settle(&self, body: &str, count: usize, in_stl: impl Fn(V3) -> bool) -> Result<Vec<bool>, PluginError> {
        let classes = if self.points.is_empty() { Vec::new() } else { features::classify(body, &self.points).map_err(PluginError::Unsupported)? };
        Ok(self.judge(&classes, count, in_stl))
    }

    /// `in_stl`: whether a point is in the STL's solid, asked only where a side is not what a plain
    /// face has: past a sharp edge, the point inside the face can be outside the part.
    fn judge(&self, classes: &[String], count: usize, in_stl: impl Fn(V3) -> bool) -> Vec<bool> {
        let (mut real, mut on) = (vec![true; count], vec![false; count]);
        let mut at = classes.iter().map(String::as_str).zip(&self.points);
        let same = |said: Option<(&str, &V3)>, side: &str| said.is_some_and(|(class, p)| class == side || class == "on" || (class == "inside") == in_stl(*p));
        for &(facet, doubt) in &self.of {
            match doubt {
                Doubt::OnModel => on[facet] = at.next().is_some_and(|a| a.0 == "on"),
                // One side alone "on" the surface is at the tolerance itself: it fits.
                Doubt::StandOff(count) => {
                    let (inner, outer) = (at.next(), at.next());
                    // No side is named for the points between the walls: the STL has it.
                    let between = (2..count).fold(true, |fits, _| same(at.next(), "on") && fits);
                    let fits = same(inner, "inside") && same(outer, "outside") && between;
                    real[facet] = on[facet] || !fits;
                }
            }
        }
        real
    }
}

/// The most triangles that are asked about only because the model's mesh is coarse there: two to
/// four points each, about as many as [`both_ways`] asks.
const ASKED: usize = 4000;

/// The `most` triangles of the largest area.
fn most_area(mut of: Vec<(f64, usize)>, most: usize) -> Vec<usize> {
    of.sort_by(|a, b| b.0.total_cmp(&a.0));
    of.into_iter().take(most).map(|x| x.1).collect()
}

/// A place smaller than this many tolerances every way is a spot.
const SPOT: f64 = 10.0;

/// The most places a check describes, the largest first.
pub const PLACES: usize = 100;

/// Places as gaps: where, how big, which way they are off, and for material the STL doesn't have,
/// the timeline feature whose face is there (`F5:top` is a face of feature 5).
fn named_places(body: &str, places: &[residual::Place], on_model: impl Fn(V3) -> V3) -> Result<Value, PluginError> {
    let places = &places[..places.len().min(PLACES)];
    let on: Vec<V3> = places.iter().map(|p| if p.on_stl { on_model(p.at) } else { p.at }).collect();
    // A little either side of the model's own faces: the same on both, it is a sheet of no thickness.
    let own: Vec<&residual::Place> = places.iter().filter(|p| !p.on_stl).collect();
    let sides: Vec<V3> = own.iter().flat_map(|p| [-0.01, 0.01].map(|s| geom::add(p.at, geom::scale(p.normal, s)))).collect();
    let sides = if sides.is_empty() { Vec::new() } else { features::classify(body, &sides).map_err(PluginError::Unsupported)? };
    let mut sides = sides.chunks(2).map(|c| c[0] == c[1] && matches!(c[0].as_str(), "inside" | "outside"));
    let faces = if on.is_empty() { Vec::new() } else { features::classified(body, &on).map_err(PluginError::Unsupported)? };
    Ok(places
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let made_by = faces.get(i).and_then(|c| c["face"].as_str()).and_then(|f| f.strip_prefix('F')).and_then(|f| f.split(':').next()).and_then(|f| f.parse::<u64>().ok());
            let sheet = !p.on_stl && sides.next() == Some(true) && faces.get(i).is_some_and(|c| c["class"] == "on");
            let kind = if sheet { "sheet" } else if p.missing >= 0.75 { "missing" } else if p.missing <= 0.25 { "extra" } else { "mixed" };
            json!({"kind": kind, "area_mm2": round_len(p.area), "at": round3(p.at), "bbox": {"min": round3(p.lo), "max": round3(p.hi)}, "made_by": made_by, "triangles": p.triangles})
        })
        .collect())
}

/// The area of `tris` whose facets' middles, put on the exact `surfaces`, lie farther than
/// `limit` from the STL (`tree`), and their whole area.
fn rebuilt_beyond(tris: &[[V3; 3]], surfaces: &[Surface], chord: f64, tree: &Tree, limit: f64) -> (f64, f64) {
    let (mut beyond, mut all) = (0.0, 0.0);
    for t in tris {
        let a = 0.5 * geom::norm(geom::cross(geom::sub(t[1], t[0]), geom::sub(t[2], t[0])));
        all += a;
        let mid = surface::onto(geom::scale(geom::add(geom::add(t[0], t[1]), t[2]), 1.0 / 3.0), surfaces, chord);
        if tree.nearest(mid).is_some_and(|(d, _)| d > limit) {
            beyond += a;
        }
    }
    (beyond + 0.0, all)
}

/// Facets sampled for the two-sided comparison (two points each), volume points, and the most
/// point-facet winding tests the volume points may cost.
const BOTH_WAYS_FACETS: usize = 1500;
/// Eight times the tester's: its volume share at 1,000 points moved by several percent when the
/// points moved, on parts that fill little of their box, and chose between trees by it (#10,
/// decision 243). SolidCraft classifies the points, so they cost little guest time.
const BOTH_WAYS_VOLUME: usize = 8000;
const BOTH_WAYS_BUDGET: f64 = 1.5e8;

/// The STL's test points (`stlr_core::sample`) classified against the body's exact faces: the
/// comparison both ways that the vertex check misses (an uncut slot, a missing boss; decision 216).
fn both_ways(mesh: &Mesh, body: &str, tolerance: f64, stl_volume: f64) -> Result<Value, PluginError> {
    let points = sample::points(mesh, tolerance, BOTH_WAYS_FACETS, BOTH_WAYS_VOLUME, BOTH_WAYS_BUDGET);
    let at: Vec<V3> = points.iter().map(|p| p.p).collect();
    let classes = features::classify(body, &at).map_err(PluginError::Unsupported)?;
    let held: Vec<Option<Held>> = classes.iter().map(|c| features::held(c)).collect();
    let c = sample::compare(&points, &held, stl_volume);
    Ok(json!({
        "points": points.len(),
        "surface_off_share": c.surface_share,
        "surface_missing_mm2": round_len(c.surface_missing),
        "surface_extra_mm2": round_len(c.surface_extra),
        "volume_missing_mm3": round_len(c.volume_missing),
        "volume_extra_mm3": round_len(c.volume_extra),
        "volume_off_share": c.volume_share,
    }))
}

/// The analytic surfaces among the faces `model.faces` lists: planes, cylinders, cones, spheres
/// and tori (splines and other faces are measured on the mesh).
fn surfaces(reply: &Value) -> Vec<Surface> {
    let v3 = |v: &Value| -> Option<V3> { Some([v[0].as_f64()?, v[1].as_f64()?, v[2].as_f64()?]) };
    reply["faces"]
        .as_array()
        .map(|faces| {
            faces
                .iter()
                .filter_map(|f| {
                    if let (Some(n), Some(p)) = (v3(&f["plane_normal"]), v3(&f["point"])) {
                        return Some(Surface::Plane { point: p, normal: geom::unit(n)? });
                    }
                    if let Some(c) = f.get("cylinder").filter(|c| c.is_object()) {
                        return Some(Surface::Cylinder { origin: v3(&c["origin"])?, axis: geom::unit(v3(&c["axis"])?)?, radius: c["radius"].as_f64()? });
                    }
                    if let Some(c) = f.get("cone").filter(|c| c.is_object()) {
                        let half_angle = c["half_angle_deg"].as_f64()?.to_radians();
                        return Some(Surface::Cone { apex: v3(&c["apex"])?, axis: geom::unit(v3(&c["axis"])?)?, half_angle });
                    }
                    if let Some(c) = f.get("sphere").filter(|c| c.is_object()) {
                        return Some(Surface::Sphere { centre: v3(&c["center"])?, radius: c["radius"].as_f64()? });
                    }
                    let c = f.get("torus").filter(|c| c.is_object())?;
                    Some(Surface::Torus { centre: v3(&c["center"])?, axis: geom::unit(v3(&c["axis"])?)?, major: c["major"].as_f64()?, minor: c["minor"].as_f64()? })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// SolidCraft's mesh of the rebuilt body, and the chord it was made with: as fine as is safe.
/// A refused request (over its 16,384-triangle limit) would end the whole run, so a coarse mesh
/// comes first, and the second chord is chosen from its triangle count: a mesh never grows faster
/// than one over the chord (both directions of a doubly curved face), so aiming at 12,000
/// triangles that way stays under the limit. The STL-to-rebuilt distances use the exact faces;
/// the chord decides which faces are near a point (near a fillet a finer one tells the fillet
/// from the face beside it) and how densely the rebuilt-to-STL direction is sampled.
fn rebuilt_mesh(body: &str, tolerance: f64, size: f64) -> Result<(Vec<[V3; 3]>, f64), PluginError> {
    // SolidCraft refuses a mesh over 16,384 triangles, and that refusal ends the run. Counts
    // don't follow the chord smoothly (perno stond: 23,838 from a straight-line guess;
    // boss-fillet-chamfer 18,160 and slot-round-and-chamfer 16,608 from guards predicting 15,000
    // with the chord ratio to the power 1.5, then 2). Nor does one small step keep it small: the
    // keyed shaft's exact body goes from 1,896 to 5,666 triangles between chords of 0.045 and
    // 0.038 mm, and from 7,696 to 19,196 a little finer (a 6,500 reply became 17,770 in the
    // plugin). So the chord is refined in small steps, at most 15% finer each, and only while the
    // last reply was under 2/7 of the budget: one step would have to multiply the count by 3.5
    // to go over.
    const BUDGET: f64 = 16_384.0;
    let coarse = (size * 2e-3).max(tolerance).clamp(0.001, 1.0);
    let target = (0.02 * tolerance).max(0.001);
    let mut chord = coarse;
    let mut tris = mesh_reply(body, chord)?;
    while chord > 1.01 * target && 3.5 * tris.len() as f64 <= BUDGET {
        // Where the straight-line guess (toward 8,000) is gentler, go there. Fewer triangles
        // check less (golden keyed-pulley's 0.6 mm keyway trim passed at about 5,000).
        let guess = (chord * tris.len() as f64 / 8_000.0).max(target);
        let next = guess.max(0.85 * chord);
        if next >= 0.99 * chord {
            break;
        }
        tris = mesh_reply(body, next)?;
        chord = next;
    }
    Ok((tris, chord))
}

fn mesh_reply(body: &str, chord: f64) -> Result<Vec<[V3; 3]>, PluginError> {
    let reply = host::run("model.mesh", &json!({"body": body, "tolerance": chord}))?;
    let positions: Vec<V3> = reply["positions"]
        .as_array()
        .map(|a| a.iter().filter_map(|p| Some([p[0].as_f64()?, p[1].as_f64()?, p[2].as_f64()?])).collect())
        .unwrap_or_default();
    Ok(reply["triangles"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|t| {
                    let i = |k: usize| t[k].as_u64().and_then(|i| positions.get(i as usize).copied());
                    Some([i(0)?, i(1)?, i(2)?])
                })
                .collect()
        })
        .unwrap_or_default())
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reading_cut_short_is_said_once_whichever_design_is_kept() {
        let cut = || Some("cut short".to_string());
        let mut routes = json!({"notes": ["an older method"]});
        say_cut(&mut routes, None);
        assert_eq!(routes["notes"], json!(["an older method"]));
        say_cut(&mut routes, cut());
        say_cut(&mut routes, cut());
        assert_eq!(routes["notes"], json!(["an older method", "cut short"]));
        let mut bare = json!({});
        say_cut(&mut bare, cut());
        assert_eq!(bare["notes"], json!(["cut short"]));
    }

    #[test]
    fn a_rebuilt_face_away_from_the_stl_counts_by_its_area() {
        // The STL: one unit square in z = 0. The rebuild: that square, and a sheet of 2 by 1 at
        // z = 6 (no volume, so only the rebuild's side sees it).
        let tree = Tree::new(vec![[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]], [[0.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]]]);
        let tris = vec![
            [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]],
            [[0.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
            [[0.0, 0.0, 6.0], [2.0, 0.0, 6.0], [2.0, 1.0, 6.0]],
            [[0.0, 0.0, 6.0], [2.0, 1.0, 6.0], [0.0, 1.0, 6.0]],
        ];
        let (beyond, all) = rebuilt_beyond(&tris, &[], 0.0, &tree, 0.05);
        assert!((beyond - 2.0).abs() < 1e-12 && (all - 3.0).abs() < 1e-12, "{beyond} of {all}");
    }

    #[test]
    fn only_the_facets_of_a_round_may_sag() {
        // A round bar of so many flat sides, 20 mm across and 5 mm high.
        let bar = |sides: usize| {
            let at = |i: usize, z: f64| { let a = std::f64::consts::TAU * (i % sides) as f64 / sides as f64; [10.0 * a.cos(), 10.0 * a.sin(), z] };
            let triangles = (0..sides).flat_map(|i| [
                [at(i, 0.0), at(i + 1, 0.0), at(i + 1, 5.0)], [at(i, 0.0), at(i + 1, 5.0), at(i, 5.0)],
                [[0.0, 0.0, 5.0], at(i, 5.0), at(i + 1, 5.0)], [[0.0, 0.0, 0.0], at(i + 1, 0.0), at(i, 0.0)],
            ]).collect();
            Mesh::weld(&stlr_core::stl::Soup { triangles, ascii: false }, 1e-9)
        };
        for (sides, coarse) in [(24, false), (8, true)] {
            let mesh = bar(sides);
            let bounds = sag_bounds(&mesh, &mesh.neighbours());
            for (t, (bound, own)) in bounds.iter().enumerate() {
                if mesh.normal_area(t).is_some_and(|n| n.0[2].abs() > 0.9) {
                    // The flat ends: the bar's side bends too much to be of one surface with them.
                    assert!(*bound < 1e-5 && *own < 1e-5, "{sides} sides, end facet {t}: {bound} {own}");
                } else if coarse {
                    assert!(*bound < 1e-5 && own.is_infinite(), "{sides} sides, side facet {t}: {bound} {own}");
                } else {
                    // At least the chord's own sag, 10 (1 - cos 7.5 degrees).
                    assert!(*bound > 0.0855 && bound == own, "{sides} sides, side facet {t}: {bound} {own}");
                }
            }
        }
    }

    #[test]
    fn a_gap_is_shown_at_a_point_that_is_off() {
        // Of a triangle, its corner that is off; of several places, one of them and no point between.
        let t = [[0.0, 0.0, 0.0], [3.0, 0.0, 0.0], [0.0, 3.0, 0.0]];
        assert_eq!(farthest(&t, [0.0, 0.4, 0.0], &|_| Some(0.1)), t[1]);
        assert_eq!(farthest(&t, [0.0, 0.4, 0.0], &|_| Some(0.5)), [1.0, 1.0, 0.0]);
        assert_eq!(among(&[(1.0, [0.0; 3]), (1.0, [10.0, 0.0, 0.0]), (4.0, [9.0, 0.0, 0.0])]), Some([9.0, 0.0, 0.0]));
        assert_eq!(among(&[]), None);
        // Where too many are in doubt, the largest are asked about.
        assert_eq!(most_area(vec![(1.0, 7), (3.0, 8), (2.0, 9)], 2), [8, 9]);
    }

    #[test]
    fn at_a_sharp_edge_both_walls_are_asked_about() {
        // The STL's block, and models of it whose top or side lies elsewhere.
        let block = |x: f64, z: f64| {
            let at = |i: usize| [if i & 1 > 0 { x } else { 0.0 }, if i & 2 > 0 { 10.0 } else { 0.0 }, if i & 4 > 0 { z } else { 0.0 }];
            let sides = [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]];
            let triangles = sides.iter().flat_map(|s| [[at(s[0]), at(s[1]), at(s[2])], [at(s[0]), at(s[2]), at(s[3])]]).collect();
            Mesh::weld(&stlr_core::stl::Soup { triangles, ascii: false }, 1e-9)
        };
        let stl = block(10.0, 10.0);
        let beside = stl.neighbours();
        let by = 0.05;
        let top = (0..stl.triangles.len()).find(|&t| stl.normal_area(t).is_some_and(|n| n.0[2] > 0.9) && stl.corners(t).is_some_and(|c| c.iter().filter(|p| p[0] == 10.0).count() == 2)).unwrap();
        let off = |p: V3, model: &Mesh| {
            let mut doubts = Doubts::default();
            doubts.stand_off(0, either_side(&stl, &beside, top, p, by));
            let said: Vec<String> = doubts.points.iter().map(|p| if model.contains(*p) { "inside" } else { "outside" }.to_string()).collect();
            doubts.judge(&said, 1, |p| stl.contains(p))[0]
        };
        // On the edge, and just inside it.
        for p in [[10.0, 5.0, 10.0], [9.99, 5.0, 10.0]] {
            // A wall off by less than the tolerance fits, whichever way: also the edge's own chord.
            for (x, z) in [(10.0, 10.0), (9.96, 10.0), (10.04, 10.0), (10.0, 9.96), (10.0, 10.04), (9.96, 9.96)] {
                assert!(!off(p, &block(x, z)), "{p:?}: {x} {z}");
            }
            // Off by more, either wall is off.
            for (x, z) in [(9.94, 10.0), (10.0, 9.94), (10.06, 10.0), (10.0, 10.06), (10.06, 10.06), (9.94, 9.94)] {
                assert!(off(p, &block(x, z)), "{p:?}: {x} {z}");
            }
        }
        // Away from the edges, straight off the face.
        let plain = either_side(&stl, &beside, top, [9.0, 5.0, 10.0], by).unwrap();
        assert_eq!(plain.len(), 2);
        assert!(plain.iter().zip([9.95, 10.05]).all(|(p, z)| geom::norm(geom::sub(*p, [9.0, 5.0, z])) < 1e-12));
    }

    #[test]
    fn a_facet_in_doubt_is_off_only_where_solidcraft_says_so() {
        let mut doubts = Doubts::default();
        let flat = || Some(vec![[0.0, 0.0, -0.05], [0.0, 0.0, 0.05]]);
        // 0: not asked. 1: the model has the STL's surface. 2: it lacks material there. 3: a point
        // put on the wrong surface, beside an STL that fits. 4: a point of the model itself.
        doubts.stand_off(1, flat());
        doubts.stand_off(2, flat());
        for facet in [3, 4] {
            doubts.on_model(facet, [0.0, 0.0, 0.3]);
            doubts.stand_off(facet, flat());
        }
        assert_eq!(doubts.points[0], [0.0, 0.0, -0.05]);
        let said = ["inside", "outside", "outside", "outside", "outside", "inside", "outside", "on", "inside", "outside"].map(String::from);
        assert_eq!(doubts.judge(&said, 5, |p| p[2] < 0.0), [true, false, true, false, true]);
        // Past a sharp edge the STL has nothing there either.
        assert_eq!(doubts.judge(&said, 5, |_| false), [true, false, false, false, true]);
    }

    #[test]
    fn a_tree_with_most_of_the_part_is_kept_unfinished() {
        let tree = |off: f64, missing: f64, extra: f64| json!({"body": "part", "verdict": "outside tolerance", "check": {"both_ways": {"volume_off_share": off, "volume_missing_mm3": missing, "volume_extra_mm3": extra}}});
        assert_eq!(design(&tree(0.37, 370.0, 0.0)), "unfinished");
        // Little of the part is there.
        assert_eq!(design(&tree(0.94, 940.0, 0.0)), "not usable");
        // As much off, but with material the STL doesn't have.
        assert_eq!(design(&tree(0.37, 70.0, 300.0)), "not usable");
        assert!(unusable(&tree(0.37, 70.0, 300.0)).is_some_and(|w| w.contains("30% more material")));
        // Far off, it says so first, what is missing apart from what is extra.
        assert_eq!(far_off(&tree(0.37, 370.0, 0.0)).as_deref(), Some("about 37% of the part's volume is missing"));
        assert_eq!(far_off(&tree(0.22, 150.0, 70.0)).as_deref(), Some("about 15% of the part's volume is missing, and the model has extra material the STL doesn't have, about 7% of the part's volume"));
        assert_eq!(far_off(&tree(0.07, 70.0, 0.0)), None);
        let mut far = tree(0.37, 370.0, 0.0);
        far["notes"] = json!(["another note"]);
        assert_eq!(with_route(far, "designer", 0.37, None)["notes"][0], "Unfinished: about 37% of the part's volume is missing");
        assert_eq!(design(&json!({"body": null, "verdict": "no body", "check": null})), "not usable");
        assert_eq!(design(&json!({"body": "part", "verdict": "within tolerance"})), "complete");
        let mut doubted = tree(0.003, 3.0, 0.0);
        doubted["check"]["confirmed"] = json!(true);
        assert_eq!(design(&doubted), "complete");
        // Such a design keeps the routes from being built, however short it is (issue #421).
        let of = |mut reply: Value, features: usize| {
            reply["features"] = json!(vec![1; features]);
            settled(&reply)
        };
        assert!(of(doubted, 2) && of(json!({"body": "part", "verdict": "within tolerance"}), 1));
        assert!(!of(tree(0.003, 3.0, 0.0), SHORT) && of(tree(0.003, 3.0, 0.0), SHORT + 1) && !of(tree(0.8, 800.0, 0.0), 20));
    }

    #[test]
    fn a_given_program_says_what_came_of_it() {
        let reply = |off: f64, confirmed: bool, gaps: Value| says_design(json!({"body": "part", "verdict": "outside tolerance", "explained_share": 0.9, "gaps": gaps, "notes": ["another note"], "check": {
            "both_ways": {"volume_off_share": off, "volume_missing_mm3": 1.0, "volume_extra_mm3": 0.0}, "confirmed": confirmed, "confirmed_within_mm": 0.063, "deviation": {"stl_to_rebuilt": {"max_mm": 0.004}},
        }}));
        let said = |r: &Value, i: usize| r["notes"][i].as_str().unwrap_or("").to_string();
        // The mesh of the check is too coarse for the verdict, and nothing was off.
        let done = reply(0.003, true, json!([]));
        assert!(done["design"] == "complete" && said(&done, 1).contains("No corner of the STL is more than 0.004 mm off, and nothing else more than 0.063 mm"));
        let part = reply(0.2, false, json!([{}, {}]));
        assert!(part["design"] == "unfinished" && said(&part, 0).starts_with("Unfinished: about 20%") && said(&part, 2).contains("still missing: 2 gap(s)"));
        let far = reply(0.6, false, json!([]));
        assert!(far["design"] == "not usable" && said(&far, 1).starts_with("this Program doesn't make a usable design: 60%"));
        let fits = says_design(json!({"body": "part", "verdict": "within tolerance", "notes": []}));
        assert!(fits["design"] == "complete" && said(&fits, 0) == "the designer tree is within tolerance");
    }

    #[test]
    fn a_solid_of_the_routes_says_first_what_it_is_and_how_far_off() {
        let of = |both: Value| older_method(&json!({"check": {"both_ways": both, "beyond_area": {"share": 0.2}}}));
        let start = "This solid was built by an older method and is not an editable design tree: ";
        assert_eq!(of(json!({"volume_off_share": 0.12, "volume_missing_mm3": 30.0, "volume_extra_mm3": 0.0})), format!("{start}about 12% of the part's volume is missing"));
        assert_eq!(of(json!({"volume_off_share": 0.004, "volume_missing_mm3": 1.0, "volume_extra_mm3": 1.0})), format!("{start}less than 1% of the part's volume is wrong"));
        assert_eq!(of(Value::Null), format!("{start}about 20% of the STL's surface is off"));
        assert_eq!(older_method(&json!({"features": [1, 2], "check": {"beyond_area": {"share": 0.2}}})), "This solid was built by an older method: about 20% of the STL's surface is off");
    }

    #[test]
    fn a_sheet_seen_only_from_the_rebuild_counts_against_its_tree() {
        let reply = json!({"check": {"beyond_area": {"share": 0.0}, "both_ways": {"surface_off_share": 0.0, "volume_off_share": 0.0}, "rebuilt_beyond_area": {"share": 0.02}}});
        assert!((off_share(&reply) - 0.02).abs() < 1e-12);
        // A reply from before the rebuild's side was measured counts as before.
        let reply = json!({"check": {"beyond_area": {"share": 0.01}, "both_ways": {"surface_off_share": 0.0, "volume_off_share": 0.0}}});
        assert!((off_share(&reply) - 0.01).abs() < 1e-12);
    }

    #[test]
    fn what_only_the_checks_mesh_made_look_off_is_no_share() {
        let reply = |verdict: &str, confirmed: bool| json!({"check": {"verdict": verdict, "confirmed": confirmed, "beyond_area": {"share": 0.0}, "both_ways": {"surface_off_share": 0.01, "volume_off_share": 0.0}, "rebuilt_beyond_area": {"share": 0.3}}});
        assert_eq!(off_share(&reply("within tolerance", true)), 0.01);
        assert_eq!(off_share(&reply("outside tolerance", true)), 0.3);
        assert_eq!(off_share(&reply("outside tolerance", false)), 0.3);
    }
}
