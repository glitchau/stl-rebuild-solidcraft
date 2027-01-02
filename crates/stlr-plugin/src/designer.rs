//! The designer pipeline (DESIGN.md §4, M1a): the STL's faces, its blends taken out, designer
//! features recognised and assembled into the tree that fits best (`stlr_core::assemble::search`), built here
//! one Program feature at a time through the builder, checked against the STL, and replied with
//! the tree, its parameters, the gaps and the Program.
//!
//! Nothing here fills a gap (decision 170): a feature SolidCraft refuses is left out, and the
//! faces it stood for join the gaps. The legacy routes (`rebuild.rs`) run only when asked for
//! with `legacy_routes: true` (decision 173), never as a fallback.


use serde_json::{Value, json};
use stlr_core::assemble::{self, Gap};
use stlr_core::evaluate::Tri;
use stlr_core::faces::FaceModel;
use stlr_core::geom::{self, V3};
use stlr_core::mesh::Mesh;
use stlr_core::missing;
use stlr_core::profile::Seg;
use stlr_core::program::{Feature, Op, Operation, Program};
use stlr_core::recognise::{Candidate, Shape};
use stlr_core::sample::{self, Held};
use stlr_core::time_up::Stage;

use crate::builder::{self, Outcome, Params};
use crate::choices;
use crate::craft::plugin::types::PluginError;
use crate::edge_sets;
use crate::entries;
use crate::features;
use crate::host;
use crate::rebuild::{self, Settings, Source, round3};
use crate::tries::{self, Blend, How};

/// The face model's work budget in this pipeline (fit residuals, `stlr_core::fit3d::work`): the
/// whole model is fitted once, and the planes and cylinders a prismatic part needs come first.
/// The plugin asks for SolidCraft's most fuel, 1e13, so the model is never cut short for fuel
/// (the user's request, decision 207): at up to 1,600 fuel a residual, 5 billion stay under
/// about 8e12, leaving the rest for building. The user's largest STL so far needs 107 million.
pub const FACE_WORK: u64 = 5_000_000_000;

/// The beam search's work budget in this pipeline (`stlr_core::assemble::search`, counted tester
/// work): every entry chooses its tree by the search, so `analyse` proposes the Program `rebuild`
/// builds. Set so the slowest golden and user STL stay inside the plugin's 30 s (decision 7-p2c.1).
pub const SEARCH_WORK: u64 = assemble::search::WORK;

/// Whether the parameters ask for the retired routes (decision 173).
pub fn legacy(params: &Value) -> bool {
    params.get("legacy_routes").and_then(Value::as_bool).unwrap_or(false)
}

fn r2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// A gap as the reply lists it.
pub fn gap_json(k: usize, g: &Gap, why: Option<&str>) -> Value {
    json!({
        "region": k,
        "area_mm2": r2(g.area),
        "faces": g.faces,
        "surfaces": g.kinds,
        "centre": round3(g.centre),
        "bbox": {"min": round3(g.min), "max": round3(g.max)},
        "why": why.or(g.why.as_deref()).unwrap_or("no designer feature explains these faces"),
    })
}

/// The gaps of the places where the model and the STL part (`rebuild::check_places`), after
/// `count` others, each with what the Program's leftover says of it.
pub fn place_gaps(places: &[Value], count: usize) -> Result<Vec<(Value, String)>, PluginError> {
    let mut ids: Vec<u64> = places.iter().filter_map(|p| p["made_by"].as_u64()).collect();
    ids.sort_unstable();
    ids.dedup();
    let made = if ids.is_empty() { Value::Null } else { host::run("timeline.inspect", &json!({"features": ids}))? };
    let name = |id: &Value| made["features"].as_array().into_iter().flatten().find(|f| f["id"] == *id && !id.is_null()).and_then(|f| f["name"].as_str());
    Ok(places.iter().enumerate().map(|(i, p)| {
        let why = place_text(p["kind"].as_str().unwrap_or(""), name(&p["made_by"]));
        (json!({"region": count + i, "area_mm2": p["area_mm2"], "faces": [], "at": p["at"], "bbox": p["bbox"], "off": p["kind"], "why": why, "triangles": p["triangles"]}), why)
    }).collect())
}

/// Takes out of a rebuild's `gaps` and `leftovers` the gaps where nothing is off, by the check's
/// `still`, and says which faces they had. The others stay as they were, with all their faces, and
/// so does one without faces, such as a knurl.
fn drop_filled(gaps: &mut Vec<Value>, leftovers: &mut Vec<stlr_core::program::Leftover>, still: &Value) -> std::collections::BTreeSet<u32> {
    let faces = |g: &Value| -> Vec<u32> { serde_json::from_value(g["faces"].clone()).unwrap_or_default() };
    let mut fits = std::collections::BTreeSet::new();
    let mut k = 0;
    gaps.retain(|g| {
        let of = faces(g);
        let stays = of.is_empty() || still[k] == true;
        k += 1;
        if !stays {
            fits.extend(of);
        }
        stays
    });
    for (k, gap) in gaps.iter_mut().enumerate() {
        gap["region"] = json!(k);
    }
    leftovers.retain(|l| l.faces.is_empty() || !l.faces.iter().all(|f| fits.contains(f)));
    fits
}

/// Whether a place is only the knurl's missing teeth, which have a gap of their own: `knurl` has the
/// STL's triangles that are the knurl's.
fn of_knurl(place: &Value, knurl: &[bool]) -> bool {
    let ours = |t: &Value| t.as_u64().is_some_and(|t| knurl.get(t as usize) == Some(&true));
    place["kind"] == "missing" && place["triangles"].as_array().is_some_and(|ts| !ts.is_empty() && ts.iter().all(ours))
}

/// Says in words what each gap is ([`missing::describe`]): `kind`, `on` and `text`, and `part_of`,
/// the region of the largest gap of the same missing feature. The features of `program` are those
/// the gaps can sit on, and one that has the shape already is named with what undoes it: `undone`.
/// Of missing features that are alike each says where the others are, and `alike` is the region of
/// the first of them.
fn say(gaps: &mut [Value], mesh: &Mesh, model: &FaceModel, program: &Program, tolerance: f64) {
    let whole = |v: &Value| -> Vec<u32> { v.as_array().into_iter().flatten().filter_map(Value::as_u64).map(|x| x as u32).collect() };
    let mut places: Vec<Vec<u32>> = Vec::new();
    let spots: Vec<missing::Spot> = gaps
        .iter_mut()
        .map(|g| {
            let mut faces = whole(&g["faces"]);
            // A place's faces: those it holds at least half of.
            let mut held: std::collections::BTreeMap<u32, usize> = std::collections::BTreeMap::new();
            let triangles = g.as_object_mut().and_then(|o| o.remove("triangles")).unwrap_or(Value::Null);
            let triangles = whole(&triangles);
            triangles.iter().filter_map(|&t| model.of.get(t as usize)).for_each(|&f| *held.entry(f).or_default() += 1);
            places.push(triangles);
            faces.extend(held.into_iter().filter(|(f, n)| model.faces.get(*f as usize).is_some_and(|x| 2 * n >= x.triangles.len())).map(|x| x.0));
            let corner = |v: &Value| serde_json::from_value::<V3>(v.clone()).ok();
            let of_faces = || geom::bounds(faces.iter().filter_map(|&f| model.faces.get(f as usize)).flat_map(|f| &f.triangles).filter_map(|&t| mesh.corners(t as usize)).flatten());
            let (lo, hi) = corner(&g["bbox"]["min"]).zip(corner(&g["bbox"]["max"])).or_else(of_faces).unwrap_or_default();
            let off = match g["off"].as_str() {
                Some("missing") => Some(missing::Off::Missing),
                Some("extra") => Some(missing::Off::Extra),
                Some("sheet") => Some(missing::Off::Sheet),
                Some(_) => Some(missing::Off::Mixed),
                None => None,
            };
            missing::Spot { off, feature: g["feature"].as_str().map(str::to_string), idle: g["why"].as_str().is_some_and(|w| w.ends_with(IDLE)), lo, hi, area: g["area_mm2"].as_f64().unwrap_or(0.0), faces }
        })
        .collect();
    // The features the solid has: one that SolidCraft refused undoes nothing.
    let mut built = program.clone();
    built.features.retain(|f| !spots.iter().any(|s| s.feature.as_deref() == Some(f.id.as_str())));
    let found = missing::describe(mesh, model, program, &spots);
    let sets = missing::alike(model, &spots, &found);
    for (i, m) in found.iter().enumerate() {
        let set = sets.iter().find(|set| set.contains(&i));
        let Some(&first) = m.spots.first() else { continue };
        let undone = spots[first].off.and_then(|off| {
            let mut triangles: Vec<u32> = m.spots.iter().flat_map(|&s| places[s].iter().copied()).collect();
            let area = |t: u32| mesh.normal_area(t as usize).map_or(0.0, |n| n.1);
            triangles.sort_by(|a, b| area(*b).total_cmp(&area(*a)));
            // Just off the STL, where the model is wrong: in its material or out of it.
            let by = OFF_BY * tolerance * if off == missing::Off::Missing { -1.0 } else { 1.0 };
            let bit = |&t: &u32| {
                let ((n, area), [a, b, c]) = mesh.normal_area(t as usize).zip(mesh.corners(t as usize))?;
                let middle = geom::scale(geom::add(geom::add(a, b), c), 1.0 / 3.0);
                Some(missing::Bit { at: geom::add(middle, geom::scale(n, by)), area, face: model.of.get(t as usize).copied() })
            };
            let bits: Vec<missing::Bit> = triangles.iter().take(BITS).filter_map(bit).collect();
            Some((off, missing::undone(&built, &bits, off, tolerance)?))
        });
        for &s in &m.spots {
            gaps[s]["kind"] = json!(m.kind);
            gaps[s]["on"] = json!(m.on);
            gaps[s]["text"] = json!(m.text);
            gaps[s]["part_of"] = json!(first);
            if let Some((off, u)) = &undone {
                gaps[s]["text"] = json!(format!("{}; {}", m.text, u.text(*off)));
                gaps[s]["undone"] = json!({"feature": u.had, "by": u.by});
            }
            if let Some(set) = set {
                gaps[s]["text"] = json!(format!("{}; {}", gaps[s]["text"].as_str().unwrap_or(&m.text), missing::others(&spots, &found, set, i)));
                gaps[s]["alike"] = json!(found[set[0]].spots[0]);
            }
        }
    }
    // A knurl has no faces to be described by: the reading says what it is.
    for g in gaps.iter_mut().filter(|g| g["surfaces"] == json!(["knurl"])) {
        g["kind"] = json!("knurl");
        g["text"] = g["why"].clone();
    }
}

/// How many tolerances off the STL's surface it is asked which feature undid a place.
const OFF_BY: f64 = 4.0;
/// The most triangles of a gap asked about, the largest first.
const BITS: usize = 200;

/// [`say`] for the gaps of a finished reply that nothing has described yet, whatever found them: a
/// solid of the routes has no tree of features for a gap to sit on.
pub fn say_rest(mut reply: Value, params: &Value, source: &Source) -> Value {
    let Some(gaps) = reply["gaps"].as_array_mut().filter(|g| g.iter().any(undescribed)) else { return reply };
    let mesh = match source {
        Source::File => entries::load(params).ok().map(|m| m.0),
        Source::Body(name) => entries::load_mesh(name, params).ok(),
        Source::Part(_) => None,
    };
    match mesh {
        Some(mesh) => describe(gaps, &mesh),
        None => gaps.iter_mut().for_each(unsaid),
    }
    reply
}

/// [`say`] for gaps that the check alone found, with no tree of features for them to sit on.
pub fn describe(gaps: &mut [Value], mesh: &Mesh) {
    if !gaps.is_empty() && !rebuild::over_budget() {
        let model = stlr_core::faces::faces_within(mesh, crate::blend_build::FACE_WORK);
        say(gaps, mesh, &model, &Program::new(""), 0.0);
    }
    gaps.iter_mut().for_each(unsaid);
}

/// How many gaps there are, and of how many missing features when several are pieces of one.
pub fn count(gaps: &[Value]) -> String {
    let whole = gaps.iter().filter(|g| g["part_of"].is_null() || g["part_of"] == g["region"]).count();
    if whole == gaps.len() { format!("{whole} gap(s)") } else { format!("{whole} missing feature(s), in {} gaps", gaps.len()) }
}

fn undescribed(gap: &Value) -> bool {
    gap["text"].is_null()
}

/// A gap that could not be described says what the check found there.
fn unsaid(gap: &mut Value) {
    if let Some(o) = gap.as_object_mut() {
        o.remove("triangles");
    }
    if undescribed(gap) {
        gap["kind"] = json!("unknown");
        gap["on"] = Value::Null;
        gap["text"] = gap["why"].clone();
        gap["part_of"] = gap["region"].clone();
    }
}

/// What is wrong at a place, which way it is off, and by which feature.
fn place_text(kind: &str, made_by: Option<&str>) -> String {
    match (kind, made_by) {
        ("missing", _) => "the STL has material here that the model lacks".to_string(),
        ("sheet", Some(f)) => format!("the model has a face of no thickness here, which the STL lacks: {f} may be wrong"),
        ("sheet", None) => "the model has a face of no thickness here, which the STL lacks".to_string(),
        ("extra", Some(f)) => format!("the model has material here that the STL lacks: {f} may be wrong, or a cut is missing"),
        ("extra", None) => "the model has material here that the STL lacks".to_string(),
        (_, Some(f)) => format!("the model's surface lies off the STL's here, both ways: {f} may be wrong"),
        _ => "the model's surface lies off the STL's here, both ways".to_string(),
    }
}

/// The point of the STL's surface that stands for some faces: of their triangles' middles, the one
/// nearest the middle of them all, which itself can lie in empty air.
fn on_surface(mesh: &Mesh, model: &stlr_core::faces::FaceModel, faces: &[u32]) -> Value {
    let corners = |t: u32| mesh.triangles[t as usize].map(|v| mesh.vertices[v as usize]);
    let middle = |[a, b, c]: [V3; 3]| [0, 1, 2].map(|i| (a[i] + b[i] + c[i]) / 3.0);
    let of: Vec<(V3, f64)> = faces.iter().filter_map(|&f| model.faces.get(f as usize)).flat_map(|f| &f.triangles).map(|&t| {
        let [a, b, c] = corners(t);
        (middle([a, b, c]), geom::norm(geom::cross(geom::sub(b, a), geom::sub(c, a))))
    }).collect();
    let all: f64 = of.iter().map(|x| x.1).sum::<f64>().max(1e-12);
    let centre = [0, 1, 2].map(|i| of.iter().map(|(p, w)| p[i] * w).sum::<f64>() / all);
    let far = |p: V3| geom::norm(geom::sub(p, centre));
    of.iter().min_by(|a, b| far(a.0).total_cmp(&far(b.0))).map_or(Value::Null, |x| json!(round3(x.0)))
}

/// Where a gap of the tree is, for its note: on its faces, or on the knurl, which has none. `model`
/// is the faces by `mesh`'s own triangles: a reading that cut some in two numbers them its own way.
fn place_of(reading: &assemble::Reading, mesh: &Mesh, model: &stlr_core::faces::FaceModel, gap: &Gap) -> Value {
    match reading.knurl_at().filter(|_| gap.faces.is_empty()) {
        Some(at) => json!(round3(at)),
        None => on_surface(mesh, model, &gap.faces),
    }
}

/// Marks what is missing, once for a run: a body of several is marked with the others.
fn mark(reply: &mut Value, source: &Source) -> Result<(), PluginError> {
    if matches!(source, Source::Part(_)) { Ok(()) } else { crate::marks::set(reply) }
}

/// A candidate as `analyse` lists it.
fn candidate_json(i: usize, c: &Candidate) -> Value {
    let mut faces = c.faces.clone();
    faces.extend(c.walls.iter().map(|w| w.face));
    faces.sort_unstable();
    faces.dedup();
    let shape = match &c.shape {
        Shape::Prism(p) => json!({
            "direction": round3(p.frame.normal),
            "sketch_level_mm": r2(p.sketch),
            "to_level_mm": p.to.map(r2),
            "through_all": p.to.is_none(),
            "adds": p.adds,
            "profile_curves": p.outer.segs.len(),
            "islands": p.islands.len(),
            "profile_area_mm2": r2(p.outer.area()),
            "taper_deg": (p.taper != 0.0).then(|| r2(p.taper)),
        }),
        Shape::Revolve(rv) => turned_json(rv),
        Shape::Loft(lf) => json!({
            "direction": round3(lf.frame.normal),
            "section_levels_mm": lf.levels.iter().map(|v| r2(*v)).collect::<Vec<_>>(),
            "adds": lf.adds,
            "section_curves": lf.loops.iter().map(|l| l.segs.len()).collect::<Vec<_>>(),
        }),
        Shape::Sweep(sw) => json!({"start": round3(sw.start), "direction": round3(sw.dir), "path_curves": sw.path.len(), "diameters_mm": sw.radii.iter().map(|r| r2(2.0 * r)).collect::<Vec<_>>()}),
        Shape::Shell(sh) => json!({
            "thickness_mm": r2(sh.thickness),
            "openings": sh.open.iter().map(|q| round3(*q)).collect::<Vec<_>>(),
        }),
        Shape::Hole(h) => json!({
            "at": round3(h.at),
            "into": round3(h.into),
            "diameter_mm": r2(h.diameter),
            "depth_mm": h.depth.map(r2),
            "counterbore": h.counterbore.map(|(d, t)| json!({"diameter_mm": r2(d), "depth_mm": r2(t)})),
            "countersink": h.countersink.map(|(d, a)| json!({"diameter_mm": r2(d), "angle_deg": r2(a)})),
            "tip_angle_deg": h.tip_angle.map(r2),
        }),
    };
    json!({"id": i, "kind": c.kind.name(), "feature": c.kind.feature_kind(), "faces": faces, "confidence": c.confidence, "shape": shape})
}

/// The most curves of a turned profile whose corners `analyse` lists: a thread's has hundreds.
const PROFILE: usize = 60;

/// A turned shape with the sizes to draw it by: how far its profile reaches from the axis and
/// along it, from `axis_origin`, and each corner as [distance from the axis, place along it].
fn turned_json(rv: &stlr_core::recognise::revolve::RevolveShape) -> Value {
    let from = if let stlr_core::program::Plane::Frame { origin, .. } = rv.plane { origin } else { [0.0; 3] };
    let corner = |p: [f64; 2]| {
        let v = geom::sub(geom::add(from, geom::add(geom::scale(rv.x, p[0]), geom::scale(rv.y, p[1]))), rv.origin);
        let along = geom::dot(v, rv.dir);
        [geom::norm(geom::sub(v, geom::scale(rv.dir, along))), along]
    };
    let r4 = |v: f64| (v * 1e4).round() / 1e4 + 0.0;
    let loops: Vec<Vec<[f64; 2]>> = rv.loops.iter().map(|l| l.segs.iter().map(|s| corner(s.start()).map(r4)).collect()).collect();
    let arcs: Vec<f64> = rv.loops.iter().flat_map(|l| &l.segs).filter_map(|s| if let Seg::Arc { r, .. } | Seg::Circle { r, .. } = s { Some(r4(*r)) } else { None }).collect();
    let curves = loops.iter().map(Vec::len).sum::<usize>();
    // An arc can reach past its ends, where it turns back.
    let turns = |s: &Seg| -> Vec<[f64; 2]> {
        let (c, r, on): (_, _, Box<dyn Fn(f64) -> bool>) = match *s {
            Seg::Line { .. } => return Vec::new(),
            Seg::Circle { c, r } => (c, r, Box::new(|_| true)),
            Seg::Arc { c, r, a, b, ccw } => {
                let at = |p: [f64; 2]| (p[1] - c[1]).atan2(p[0] - c[0]);
                let (from, to) = if ccw { (at(a), at(b)) } else { (at(b), at(a)) };
                let turn = move |x: f64| (x - from).rem_euclid(std::f64::consts::TAU);
                (c, r, Box::new(move |x| turn(x) <= turn(to)))
            }
        };
        (0..4).map(|k| f64::from(k) * std::f64::consts::FRAC_PI_2).filter(|x| on(*x)).map(|x| corner([c[0] + r * x.cos(), c[1] + r * x.sin()]).map(r4)).collect()
    };
    let ends: Vec<[f64; 2]> = loops.iter().flatten().copied().chain(rv.loops.iter().flat_map(|l| &l.segs).flat_map(turns)).collect();
    let reach = |i: usize| ends.iter().map(|c| c[i]).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v), b.max(v)));
    let ((inner, outer), (lo, hi)) = (reach(0), reach(1));
    json!({
        "axis_origin": round3(rv.origin),
        "axis_direction": round3(rv.dir),
        "adds": rv.adds,
        "angle_deg": rv.angle.map(r4),
        "middle_direction": rv.angle.map(|_| round3(rv.radial)),
        "diameters_mm": [r4(2.0 * inner), r4(2.0 * outer)],
        "along_axis_mm": [lo, hi],
        "profile_curves": curves,
        "profile_mm": (curves <= PROFILE).then_some(loops),
        "arc_radii_mm": arcs,
    })
}

/// Turns the triangles the right way out when they all face inwards (a negative volume): the
/// recognisers read which side of each face the material is on.
pub fn outward(mesh: &mut Mesh) {
    if mesh.stats().volume < 0.0 {
        mesh.turn();
    }
}

/// What `analyse` adds for the designer pipeline: the candidates, the proposed Program and the
/// gaps. Changes nothing in the design.
pub fn analyse(mesh: &Mesh, tolerance: f64, body_name: &str, params: &Value) -> Value {
    let mut mesh = mesh.clone();
    outward(&mut mesh);
    let read = assemble::Reading::new(&mesh, tolerance, FACE_WORK);
    let (tree, _) = read.tree(Some(SEARCH_WORK), body_name, &[]);
    let (model, cands) = (&read.model, &read.candidates);
    let mut found = json!({
        "candidates": cands.iter().enumerate().map(|(i, c)| candidate_json(i, c)).collect::<Vec<_>>(),
        "program": serde_json::from_str::<Value>(&tree.program.to_json()).unwrap_or(Value::Null),
        "gaps": tree.gaps.iter().enumerate().map(|(k, g)| gap_json(k, g, None)).collect::<Vec<_>>(),
        "explained_share": r2(100.0 * tree.explained) / 100.0,
        "face_model_complete": model.complete,
        "notes": [],
    });
    // The Program and the gaps are in the design's coordinates; the candidates are as they are read.
    if let Some(f) = &read.frame {
        let r6 = |v: V3| v.map(|v| (v * 1e6).round() / 1e6 + 0.0);
        found["candidates_frame"] = json!({"origin": r6(f.origin), "x": r6(f.axes[0]), "y": r6(f.axes[1]), "z": r6(f.axes[2])});
    }
    entries::say_units(&mut found, params, model, &mesh.stats());
    found
}

/// The `rebuild` and `rebuild-mesh` entries: the plugin's own tree.
pub fn rebuild(params: &Value, source: &Source) -> Result<Value, PluginError> {
    run(params, source, None)
}

/// The `build` entry: the Program given (from `analyse` or a reply, perhaps edited by an agent).
pub fn build(params: &Value) -> Result<Value, PluginError> {
    let text = params.get("program").ok_or_else(|| host::invalid("program", "give the Program to build, from analyse or a rebuild reply"))?;
    let program = match text {
        Value::String(s) => Program::from_json(s).map_err(|e| host::invalid("program", format!("not a Program: {e}")))?,
        v => serde_json::from_value::<Program>(v.clone()).map_err(|e| host::invalid("program", format!("not a Program: {e}")))?,
    };
    if let Err(problems) = program.check() {
        return Err(host::invalid("program", problems.join("; ")));
    }
    let source = if params.get("file").and_then(Value::as_str).is_some_and(|f| !f.trim().is_empty()) { Source::File } else { Source::Body(entries::mesh_body(params)?) };
    run(params, &source, Some(program))
}

/// What a run reads from the STL: the candidates, and the tree chosen from them.
struct Read {
    reading: assemble::Reading,
    /// The tree to build: once SolidCraft has refused features of the first, the one built instead.
    tree: std::rc::Rc<assemble::Tree>,
    /// The search's work left for choosing again.
    work: u64,
    /// Whether features refused have been answered already (once a run).
    settled: bool,
    /// Why the tree isn't the first one read, for the notes of every build of it.
    reread: Option<String>,
    /// The two designs that tie, the plugin's own first, once looked for (issue #8).
    tie: Option<Option<Tie>>,
}

/// The plugin's own tree and the one that ties with it.
type Tie = [std::rc::Rc<assemble::Tree>; 2];

/// What a [`Read`] was read from: the mesh, the tolerance and the body's name.
type ReadKey = (rebuild::MeshKey, u64, String);

thread_local! {
    /// The last mesh's reading, kept for the run: a mesh read twice in a run is read once, and
    /// [`each_body`] takes the search's work it left (decision 77-p2.2).
    static READ: std::cell::RefCell<Option<(ReadKey, Read)>> = const { std::cell::RefCell::new(None) };
}

/// The tree chosen for `mesh`, read once per run.
fn read_once(mesh: &stlr_core::mesh::Mesh, tolerance: f64, body_name: &str, work: u64) -> Read {
    let key = (rebuild::mesh_key(mesh), tolerance.to_bits(), body_name.to_string());
    if let Some((_, kept)) = READ.with(|c| c.borrow_mut().take()).filter(|(k, _)| *k == key) {
        return kept;
    }
    let reading = assemble::Reading::new(mesh, tolerance, FACE_WORK);
    let (tree, left) = crate::reading::tree(mesh, &reading).unwrap_or_else(|| {
        let (tree, searched) = reading.tree(Some(work), body_name, &[]);
        (tree, work.saturating_sub(searched.map_or(0, |s| s.1)))
    });
    Read { reading, tree: std::rc::Rc::new(tree), work: left, settled: false, reread: None, tie: None }
}

/// Keeps `read` for the run's next build of the same mesh.
fn keep(read: Read, mesh: &stlr_core::mesh::Mesh, tolerance: f64, body_name: &str) {
    let key = (rebuild::mesh_key(mesh), tolerance.to_bits(), body_name.to_string());
    READ.with(|c| *c.borrow_mut() = Some((key, read)));
}

/// The option `choices` asks for, from 0: an id an earlier reply's `choices` listed.
fn chosen_option(params: &Value) -> Result<Option<usize>, PluginError> {
    match params.get("choices").and_then(Value::as_str).map(str::trim) {
        None | Some("") => Ok(None),
        Some("1") => Ok(Some(0)),
        Some("2") => Ok(Some(1)),
        Some(other) => Err(host::invalid("choices", format!("`{other}` is not an option: give the id of one that an earlier reply's `choices` lists, 1 or 2"))),
    }
}

/// The question of a run that had two designs to choose from (DESIGN.md §4.9): a person is needed
/// until one of them was asked for.
fn choices_json(designs: &Tie, asked: Option<usize>) -> Value {
    let option = |(k, t): (usize, &std::rc::Rc<assemble::Tree>)| {
        let names: Vec<&str> = t.program.features.iter().map(|f| f.name.as_deref().unwrap_or(&f.id)).collect();
        json!({"id": format!("{}", k + 1), "features": names, "kinds": t.kinds.iter().map(|x| x.1).collect::<Vec<_>>()})
    };
    json!({
        "question": "Two designs fit this STL equally well. Which one should be built?",
        "options": designs.iter().enumerate().map(option).collect::<Vec<_>>(),
        "built": format!("{}", asked.unwrap_or(0) + 1),
        "person_needed": asked.is_none(),
    })
}

/// What building a Program's features came to.
struct Built {
    params: Params,
    body: Option<String>,
    made: Vec<Value>,
    /// The features left out: their ids, the faces they explain, and why.
    not_made: Vec<(String, Vec<u32>, String)>,
    notes: Vec<String>,
    /// How far the body is off the STL at its test points, both ways, and the feature that
    /// SolidCraft built differently, if one was.
    off: f64,
    differs: Option<String>,
}

/// The mesh's measures, where a part can be read from it.
pub fn sound(mesh: &Mesh) -> Result<stlr_core::mesh::Stats, PluginError> {
    let stats = mesh.stats();
    if !stats.closed() {
        return Err(crate::mended::not_closed(mesh));
    }
    entries::size_problem(&stats).map_or(Ok(stats), |why| Err(PluginError::Unsupported(why)))
}

fn run(params: &Value, source: &Source, given: Option<Program>) -> Result<Value, PluginError> {
    let file = match source {
        Source::File => params.get("file").and_then(Value::as_str).unwrap_or("").trim().to_string(),
        Source::Body(name) => name.clone(),
        Source::Part(_) => String::new(),
    };
    let mut settings = Settings::from(params, &file)?;
    let mut work = SEARCH_WORK;
    if let Source::Part(part) = source {
        settings.body_name = part.name.clone();
        work = part.work;
    }
    if let Source::Body(name) = source {
        if params.get("name").and_then(Value::as_str).map(str::trim).is_none_or(str::is_empty) {
            settings.body_name = rebuild::part_name(name).to_string();
        }
        settings.keep_reference = true;
    }
    host::progress(0.0, "Reading the STL");
    let mut mesh = match source {
        Source::File => entries::load(params)?.0,
        Source::Body(name) => entries::load_mesh(name, params)?,
        Source::Part(part) => part.mesh.clone(),
    };
    outward(&mut mesh);
    crate::round_sets::reading(&mesh);
    tries::clear();
    let stats = sound(&mesh)?;
    if !matches!(source, Source::Part(_)) {
        crate::reading::same_stl(&mesh)?;
    }
    let tolerance = settings.tolerance;
    let found = mesh.bodies();
    let bodies = entries::bodies_json(&found);
    if found.len() > 1 && given.is_none() {
        return each_body(params, source, &file, &settings, &mesh, &found);
    }
    // What the design holds before the run: its names, so that the tree gets names of its own, and
    // its features, so that `choose` can take the run back.
    let taken = if matches!(source, Source::Part(_)) { Taken::default() } else { taken(source)? };
    let held = if matches!(source, Source::Part(_)) { None } else { Some(choices::held()?) };
    // The STL in the design, hidden, as the reference. Before the reading: SolidCraft ends the run
    // here when the STL is not in the folder approved at install (decision 518-p1.1).
    host::progress(0.01, "Inserting the STL as the reference mesh");
    let reference = rebuild::reference_mesh(params, source, &file, &settings.body_name, &mesh)?;
    host::progress(0.02, "Finding the faces");
    let mut read = read_once(&mesh, tolerance, &settings.body_name, work);
    // Two designs that fit as well (decision 8-p2.1): the one asked for, else the plugin's own.
    let asked = chosen_option(params)?;
    if given.is_none() && read.tie.is_none() && !matches!(source, Source::Part(_)) {
        read.tie = Some(read.reading.near_tie(&read.tree, &settings.body_name).map(|other| [read.tree.clone(), std::rc::Rc::new(other)]));
    }
    let tie = read.tie.clone().flatten().filter(|_| given.is_none());
    if let (None, Some(k @ 1..)) = (&tie, asked) {
        return Err(host::invalid("choices", format!("this STL has one design at this tolerance, so there is no option {}", k + 1)));
    }
    if let (Some(designs), Some(k), false) = (&tie, asked, read.settled) {
        read.tree = designs[k].clone();
    }
    let mut tree = read.tree.clone();
    let mut notes: Vec<String> = Vec::new();
    if !read.reading.model.complete {
        notes.push("the face model stopped before its end: the curved regions it left unfitted are reported as gaps".to_string());
    }
    let is_given = given.is_some();
    let mut program = given.unwrap_or_else(|| tree.program.clone());
    program.body_name = settings.body_name.clone();
    let proposed = given_is_none(&program, &tree.program);

    let held = held.filter(|_| tie.is_some());
    // Names of its own: for each of several bodies, and where an earlier run's are in the design
    // (with that run's number, to take them back).
    let own_names = |program: &mut Program| {
        program.body_name = rebuild::free_name(settings.body_name.clone(), &taken.bodies);
        if let Source::Part(part) = source {
            program.of_body(part.place);
            return None;
        }
        let k = free_run(program, &taken)?;
        program.of_run(k);
        Some(k)
    };
    let mut nth = own_names(&mut program);

    // The features, one by one.
    host::progress(host::BUILD, "Building the features");
    let mut before = checkpoint()?;
    let points = sample::points(&mesh, tolerance, 1500, 1000, 1.5e8);
    let volume = stats.volume.abs();
    let build = |p: &Program| -> Result<Built, PluginError> {
        let mut b = features_of(p, &settings, &reference)?;
        measure(&mut b, p, &points, volume, tolerance)?;
        Ok(b)
    };
    let mut done = build(&program)?;
    // A knurl SolidCraft won't cut is left out: the part is plain at the diameter its teeth stand on,
    // so that it holds nothing the STL lacks (decisions 9-p12.1 and 9-p20.13).
    let no_knurl = program.features.iter().any(|f| matches!(f.op, Op::Knurl(_)) && done.not_made.iter().any(|n| n.0 == f.id));
    if let Some(plain) = Some(no_knurl && proposed).filter(|x| *x).and_then(|_| read.reading.without_knurl(&mesh, FACE_WORK)) {
        let (next, searched) = plain.tree(Some(read.work), &settings.body_name, &[]);
        read.work = read.work.saturating_sub(searched.map_or(0, |s| s.1));
        read.reading = plain;
        tree = std::rc::Rc::new(next);
        read.tree = tree.clone();
        read.reread = Some("SolidCraft refused to cut the knurl, so the part is plain there".to_string());
        program = tree.program.clone();
        program.body_name = settings.body_name.clone();
        features::step("edit.restore_checkpoint", json!({"checkpoint": before})).map_err(PluginError::Unsupported)?;
        before = checkpoint()?;
        nth = own_names(&mut program);
        done = build(&program)?;
    }
    // Features refused, or one built differently: the tree read again without what the first was
    // built from, where that comes out nearer the STL (decisions 7-p3c.1 and 7-p3d.2).
    let wrong: Vec<String> = if done.not_made.is_empty() { done.differs.iter().cloned().collect() } else { done.not_made.iter().map(|n| n.0.clone()).collect() };
    if proposed && !read.settled && !wrong.is_empty() && !host::is_late(Stage::Search) {
        host::progress(host::BUILD, "Reading the features SolidCraft refused another way");
        let next = read.reading.again(&tree, &wrong, read.work, &settings.body_name, &mut Vec::new());
        if let Some((next, used)) = next.filter(|(next, _)| read.reading.off(next, &[]) < done.off) {
            read.work = read.work.saturating_sub(used);
            let mut other = next.program.clone();
            other.body_name = settings.body_name.clone();
            let other_nth = own_names(&mut other);
            let first = checkpoint()?;
            go_back(&before, true)?;
            let second = build(&other)?;
            if second.body.is_some() && second.off < done.off {
                forget(&first)?;
                let what = wrong.join(", ");
                read.reread = Some(if done.not_made.is_empty() {
                    format!("SolidCraft built {what} of the first tree differently, so the STL was read another way")
                } else {
                    format!("SolidCraft refused {what} of the first tree, so the STL was read another way")
                });
                (done, program, tree, nth) = (second, other, std::rc::Rc::new(next), other_nth);
                read.tree = tree.clone();
            } else {
                // It comes out no nearer: the first tree, as it was built (decision 315-p1.1).
                go_back(&first, false)?;
            }
        }
    }
    forget(&before)?;
    read.settled = true;
    let Built { params: built, body, made, not_made, notes: more, .. } = done;
    notes.extend(more);
    notes.extend(read.reread.clone());
    notes.extend(crate::reading::read_again());
    notes.extend(host::cut_short());
    // By the STL's own triangles: the check, and where a gap is, go by those.
    let on_stl = read.reading.model_on_stl();
    let model = on_stl.as_ref().unwrap_or(&read.reading.model);

    // The gaps: the tree's, and the faces of features that were not made.
    let mut gaps: Vec<Value> = tree.gaps.iter().enumerate().map(|(k, g)| gap_json(k, g, None)).collect();
    for (gap, g) in gaps.iter_mut().zip(&tree.gaps) {
        gap["at"] = place_of(&read.reading, &mesh, model, g);
    }
    let all_area: f64 = model.faces.iter().map(|f| f.area).sum::<f64>().max(1e-12);
    let (mut missing_area, mut idle_area) = (0.0, 0.0);
    let mut log = built.1.program.clone();
    log.leftovers = program.leftovers.clone();
    // A feature that was not made, with the faces it leaves.
    let refuse = |gaps: &mut Vec<Value>, log: &mut Program, id: &str, faces: &[u32], why: &str| {
        let area = r2(faces.iter().filter_map(|&f| model.faces.get(f as usize)).map(|f| f.area).sum());
        gaps.push(json!({"region": gaps.len(), "area_mm2": area, "faces": faces, "at": on_surface(&mesh, model, faces), "feature": id, "why": format!("{id} could not be built: {why}")}));
        log.leftovers.push(stlr_core::program::Leftover { region: log.leftovers.len() as u32, kind: format!("{id} not built: {why}"), area_mm2: area, faces: faces.to_vec(), centre: None });
    };
    for (id, faces, why) in &not_made {
        let area: f64 = faces.iter().filter_map(|&f| model.faces.get(f as usize)).map(|f| f.area).sum();
        missing_area += area;
        if why == IDLE {
            idle_area += area;
        }
        refuse(&mut gaps, &mut log, id, faces, why);
    }
    let mut explained = (tree.explained - missing_area / all_area).max(0.0);

    let Some(body) = body else {
        // Nothing recognised (or the base refused): no body, only the gaps (decision 170).
        if settings.keep_reference {
            host::run("browser.visibility", &json!({"visible": true, "items": [reference]}))?;
        }
        host::progress(1.0, "Done");
        say(&mut gaps, &mesh, model, &log, tolerance);
        notes.push("no designer feature could be made, so there is no body: the reply lists the gaps".to_string());
        let mut reply = json!({
            "body": Value::Null, "reference": reference, "mode": "designer", "bodies": bodies, "features": made, "parameters": [],
            "notes": notes, "flex_test": Value::Null, "verdict": "no body", "check": Value::Null,
            "gaps": gaps, "program": serde_json::from_str::<Value>(&log.to_json()).unwrap_or(Value::Null),
            "explained_share": 0.0, "proposed": proposed,
        });
        entries::say_units(&mut reply, params, &read.reading.model, &stats);
        mark(&mut reply, source)?;
        save(&reply, source, &file, tolerance, &params["units"], Value::Null)?;
        keep(read, &mesh, tolerance, &settings.body_name);
        return Ok(reply);
    };

    host::progress(CHECK, "Checking the rebuild against the STL");
    // The mesh in the design holds all of an STL's bodies, and SolidCraft compares two whole ones.
    let compared = (found.len() == 1 && !matches!(source, Source::Part(_))).then(|| crate::compare::ask(&body, &reference, tolerance));
    let agreed = compared.as_ref().and_then(crate::compare::Agreed::of);
    let mut check = if is_given {
        // Only what this design still lacks is a gap, whoever built it (decision 160-p4b.1): the
        // reading's own gaps are looked at again, and so are the features SolidCraft refused.
        let refused = |f: &u32| not_made.iter().any(|n| n.1.contains(f));
        let own: Vec<u32> = tree.gaps.iter().flat_map(|g| g.faces.iter().copied()).filter(|f| !refused(f)).collect();
        let mut faces: Vec<u32> = own.iter().chain(not_made.iter().flat_map(|n| &n.1)).copied().filter(|f| (*f as usize) < model.faces.len()).collect();
        faces.sort_unstable();
        faces.dedup();
        let triangles: Vec<&[u32]> = faces.iter().map(|&f| &model.faces[f as usize].triangles[..]).collect();
        let check = rebuild::check_faces(&mesh, &body, tolerance, &triangles, agreed.as_ref())?;
        let lacks = |f: &u32| faces.binary_search(f).is_ok_and(|i| check["still"][i] == true);
        gaps.clear();
        log.leftovers.clear();
        let own = read.reading.gaps(&own.into_iter().filter(lacks).collect::<Vec<_>>());
        // One with no faces (a knurl) stays while something is off in its place.
        let off_at = |g: &Gap| check["places"].as_array().into_iter().flatten().any(|p| (0..3).all(|i| p["bbox"]["min"][i].as_f64() <= Some(g.max[i]) && p["bbox"]["max"][i].as_f64() >= Some(g.min[i])));
        for g in own.iter().chain(tree.gaps.iter().filter(|g| g.faces.is_empty() && off_at(g))) {
            log.leftovers.push(stlr_core::program::Leftover { region: gaps.len() as u32, kind: g.kinds.join(", "), area_mm2: r2(g.area), faces: g.faces.clone(), centre: Some(round3(g.centre)) });
            let mut gap = gap_json(gaps.len(), g, None);
            gap["at"] = place_of(&read.reading, &mesh, model, g);
            gaps.push(gap);
        }
        for (id, faces, why) in &not_made {
            let faces: Vec<u32> = faces.iter().copied().filter(lacks).collect();
            if !faces.is_empty() {
                refuse(&mut gaps, &mut log, id, &faces, why);
            }
        }
        for gap in &mut gaps {
            let of: Vec<u32> = serde_json::from_value(gap["faces"].clone()).unwrap_or_default();
            crate::amounts::put(gap, of.iter().filter_map(|f| faces.binary_search(f).ok()).map(|i| &check["listed"][i]));
        }
        check
    } else {
        // A gap where nothing is off goes, and the others stay as they were read, with all their
        // faces: what is left of a region has no name of its own (decision 160-p4h.2).
        let triangles = |g: &Value| -> Vec<u32> { g["faces"].as_array().into_iter().flatten().filter_map(Value::as_u64).filter_map(|f| model.faces.get(f as usize)).flat_map(|f| f.triangles.iter().copied()).collect() };
        let regions: Vec<Vec<u32>> = gaps.iter().map(triangles).collect();
        let check = rebuild::check_gaps(&mesh, &body, tolerance, &regions.iter().map(Vec::as_slice).collect::<Vec<_>>(), agreed.as_ref())?;
        for (k, gap) in gaps.iter_mut().enumerate() {
            crate::amounts::put(gap, [&check["listed"][k]]);
        }
        let fits = drop_filled(&mut gaps, &mut log.leftovers, &check["still"]);
        if !fits.is_empty() {
            let area: f64 = fits.iter().filter_map(|&f| model.faces.get(f as usize)).map(|f| f.area).sum();
            notes.push(format!("no feature explains {} face(s) of the STL, {} mm\u{b2} in all, but the model fits the STL there, so they are no gap", fits.len(), r2(area)));
        }
        check
    };
    if let Some(c) = check.as_object_mut() {
        c.remove("still");
        c.remove("listed");
    }
    if let Some(compared) = &compared {
        check["compare"] = crate::compare::compare(&mesh, compared, tolerance, &check);
    }
    // Within the tolerance, the faces of a cut that removed nothing are there: other features made them.
    if check["verdict"].as_str() == Some("within tolerance") {
        let idle = |g: &Value| g["why"].as_str().is_some_and(|w| w.ends_with(IDLE));
        gaps.retain(|g| !idle(g));
        log.leftovers.retain(|l| !l.kind.ends_with(IDLE));
        explained = (explained + idle_area / all_area).min(1.0);
    }
    // Nothing is off without a gap: the places no gap has yet (decision 160-p1.2).
    if let Value::Array(mut places) = check["places"].take() {
        let knurl = read.reading.knurl_on_stl();
        places.retain(|p| !of_knurl(p, &knurl));
        let small = check["small_places"].as_u64().unwrap_or(0);
        if small > 0 {
            notes.push(format!("the model and the STL also part in {small} spot(s) under {:.2} mm across", 10.0 * tolerance));
        }
        crate::compare::settle(&mut check, places.is_empty() && gaps.is_empty());
        if places.len() == rebuild::PLACES {
            notes.push(format!("the model and the STL part in {} places or more: `gaps` has the largest", rebuild::PLACES));
        }
        for (gap, kind) in place_gaps(&places, gaps.len())? {
            log.leftovers.push(stlr_core::program::Leftover { region: log.leftovers.len() as u32, kind, area_mm2: gap["area_mm2"].as_f64().unwrap_or(0.0), faces: Vec::new(), centre: serde_json::from_value(gap["at"].clone()).ok() });
            gaps.push(gap);
        }
    }
    say(&mut gaps, &mesh, model, &log, tolerance);
    crate::amounts::tell(&mut gaps);
    if is_given {
        explained = (1.0 - gaps.iter().filter_map(|g| g["area_mm2"].as_f64()).sum::<f64>() / all_area).max(0.0);
    }
    if let Some(k) = nth {
        notes.push(format!("the design has features or parameters of these names already, so the new ones end in ({k}) and _{k}"));
        // The reply's Program has the names without the number, to be built again.
        log.without_run(k);
    }
    log.body_name = settings.body_name.clone();
    if !gaps.is_empty() {
        notes.push(format!("{} left out of the solid, as the reply's gaps list them: the check counts them as off the STL", count(&gaps)));
    }
    let flex = crate::flex::flex(&crate::flex::named(&built.0), 0, std::slice::from_ref(&body))?;
    notes.extend(crate::others::note(&flex));
    if settings.keep_reference {
        host::run("browser.visibility", &json!({"visible": false, "items": [reference]}))?;
    }
    host::progress(1.0, "Done");
    let mut reply = json!({
        "body": body,
        "reference": if settings.keep_reference { json!(reference) } else { Value::Null },
        "mode": "designer",
        "bodies": bodies,
        "features": made,
        "parameters": built.0.iter().map(|(n, v)| json!({"name": n, "value": v, "unit": features::unit_of(n)})).collect::<Vec<_>>(),
        "notes": notes,
        "flex_test": flex,
        "choices": tie.as_ref().filter(|_| read.reread.is_none() && check["verdict"].as_str() == Some("within tolerance")).map(|designs| choices_json(designs, asked)),
        "verdict": check["verdict"].clone(),
        "check": check,
        "gaps": gaps,
        "explained_share": r2(100.0 * explained) / 100.0,
        "program": serde_json::from_str::<Value>(&log.to_json()).unwrap_or(Value::Null),
        "proposed": proposed,
        "work": {"fit_residuals": stlr_core::fit3d::work(), "triangle_tests": stlr_core::deviation::tests(), "blends": tries::told()},
    });
    entries::say_units(&mut reply, params, &read.reading.model, &stats);
    mark(&mut reply, source)?;
    let asked = match &held {
        Some(before) if !reply["choices"].is_null() => choices::record(before, &choices::held()?, params, source, &reference, &settings.body_name),
        _ => Value::Null,
    };
    save(&reply, source, &file, tolerance, &params["units"], asked)?;
    keep(read, &mesh, tolerance, &settings.body_name);
    Ok(reply)
}

/// The names the design has already.
#[derive(Default)]
struct Taken {
    /// Its features and sketches.
    features: Vec<String>,
    parameters: Vec<String>,
    /// Its bodies, without the STL's mesh when that is what is rebuilt: it gives up its name.
    bodies: Vec<String>,
}

impl Taken {
    /// Whether a tree or a body has the number `k` already.
    fn number(&self, k: usize) -> bool {
        self.features.iter().any(|t| t.contains(&format!(" ({k})"))) || self.parameters.iter().any(|t| t.ends_with(&format!("_{k}")))
    }
}

fn taken(source: &Source) -> Result<Taken, PluginError> {
    let doc = host::run("document.inspect", &json!({"measure": false, "timeline": "summary", "bodies": true}))?;
    let list = host::run("parameters.list", &json!({}))?;
    let names = |v: &Value| v.as_array().into_iter().flatten().filter_map(|x| x["name"].as_str().map(str::to_string)).collect::<Vec<_>>();
    let mut bodies = names(&doc["bodies"]);
    bodies.retain(|b| !matches!(source, Source::Body(mesh) if mesh == b));
    Ok(Taken { features: [names(&doc["timeline"]), names(&doc["sketches"])].concat(), parameters: names(&list["parameters"]), bodies })
}

/// The number that gives `program` names of its own in a design with the names `taken`; `None`
/// where its names are free as they are.
fn free_run(program: &Program, taken: &Taken) -> Option<usize> {
    // The builder names a feature's further sketches and patterns after it.
    let after = |rest: &str| matches!(rest, " sketch" | " points" | " path" | " pattern") || rest.strip_prefix(' ').is_some_and(|n| n.parse::<u32>().is_ok());
    let clashes = |name: &str| taken.features.iter().any(|t| t.strip_prefix(name).is_some_and(|rest| rest.is_empty() || after(rest)));
    let sketches = |f: &Feature| match &f.op {
        Op::Extrude { sketch, .. } | Op::Revolve { sketch, .. } => sketch.name.clone(),
        _ => None,
    };
    let clash = program.features.iter().any(|f| clashes(f.name.as_deref().unwrap_or(&f.id)) || sketches(f).is_some_and(|s| clashes(&s))) || program.parameters.iter().any(|p| taken.parameters.contains(&p.name));
    // Free for any Program: a tree read again must have its number too.
    clash.then(|| (2..).find(|k| !taken.number(*k)).unwrap_or(2))
}

/// The number of the first of `count` bodies called `name`: those of an earlier run keep theirs.
fn first_place(name: &str, count: usize, taken: &Taken) -> usize {
    let used = |k: usize| taken.features.iter().any(|t| t.contains(&format!(" ({k})"))) || taken.parameters.iter().any(|p| p.starts_with(&format!("body_{k}_"))) || taken.bodies.contains(&format!("{name} {k}"));
    (1..).find(|k| !(*k..*k + count).any(used)).unwrap_or(1)
}

/// A point of the design to go back to.
pub fn checkpoint() -> Result<Value, PluginError> {
    Ok(features::step("edit.checkpoint", json!({})).map_err(PluginError::Unsupported)?["checkpoint"].clone())
}

/// Back to a checkpoint. With `keep`, it and the later ones stay, so that what was built since can
/// be put back too (decision 315-p1.1).
pub fn go_back(to: &Value, keep: bool) -> Result<(), PluginError> {
    features::step("edit.restore_checkpoint", json!({"checkpoint": to, "keep": keep})).map_err(PluginError::Unsupported).map(|_| ())
}

/// Drops a checkpoint; the design stays.
pub fn forget(checkpoint: &Value) -> Result<(), PluginError> {
    features::step("edit.restore_checkpoint", json!({"checkpoint": checkpoint, "forget": true})).map_err(PluginError::Unsupported).map(|_| ())
}

/// Where the building ends and the check begins on the bar.
const CHECK: f32 = 0.8;

/// Builds `program`'s features one by one; those SolidCraft refuses are left out.
fn features_of(program: &Program, settings: &Settings, reference: &str) -> Result<Built, PluginError> {
    let mut notes: Vec<String> = Vec::new();
    let mut built = Params::new(&program.body_name, settings.tolerance);
    built.1.reference = reference.to_string();
    built.1.one_program = true;
    let mut body: Option<String> = None;
    // Every body the first feature made: a turned profile of rings apart revolves into several,
    // which joins (the spokes, the bridges) merge into one.
    let mut bodies: Vec<String> = Vec::new();
    let mut made: Vec<Value> = Vec::new();
    let mut not_made: Vec<(String, Vec<u32>, String)> = Vec::new();
    let total = program.features.len().max(1);
    for (k, feature) in program.features.iter().enumerate() {
        host::progress(host::BUILD + (CHECK - host::BUILD) * k as f32 / total as f32, &format!("Building {} ({} of {total})", feature.name.as_deref().unwrap_or(&feature.id), k + 1));
        // A copy of a feature that was not made can't be made either.
        let copies: Vec<String> = match &feature.op {
            Op::Pattern(c) => c.features.clone(),
            Op::Mirror(m) => m.features.clone(),
            _ => Vec::new(),
        };
        if let Some(missing) = copies.iter().find(|of| not_made.iter().any(|(id, _, _)| id == *of)) {
            let faces = feature.explains.as_ref().map(|e| e.faces.clone()).unwrap_or_default();
            not_made.push((feature.id.clone(), faces, format!("it copies {missing}, which was not made")));
            continue;
        }
        let Some(on) = body.clone().or_else(|| first_makes(feature).then(String::new)) else {
            let faces = feature.explains.as_ref().map(|e| e.faces.clone()).unwrap_or_default();
            not_made.push((feature.id.clone(), faces, "there is no body to make it on".to_string()));
            continue;
        };
        let joins = matches!(&feature.op, Op::Extrude { operation: Operation::Join, .. } | Op::Revolve { operation: Operation::Join, .. }) || matches!(&feature.op, Op::Loft(l) if l.operation == Operation::Join);
        built.1.still = stlr_core::meets::another_cut(&program.features, k);
        let outcome = if joins && bodies.len() > 1 {
            let declared = program.parameters.clone();
            let out = builder::run_on(&mut built, &bodies, feature.clone(), declared).map_err(PluginError::Unsupported)?;
            // The bodies still there, the first named kept as the one to build on.
            let measured = features::step("inspect.measure", json!({})).map_err(PluginError::Unsupported)?;
            let alive: Vec<String> = measured["bodies"].as_array().map(|v| v.iter().filter_map(|b| b["name"].as_str().or(b["body"].as_str()).map(str::to_string)).collect()).unwrap_or_default();
            if !alive.is_empty() {
                bodies.retain(|b| alive.contains(b));
                if let Some(first) = bodies.first() {
                    body = Some(first.clone());
                }
            }
            out
        } else {
            whole_body_kept(&mut built, &on, feature, program, &mut notes)?
        };
        match outcome {
            Outcome::Made(done) => {
                if body.is_none() {
                    body = done.bodies.first().cloned();
                    bodies = done.bodies.clone();
                }
                for f in &done.features {
                    let mut entry = json!({"feature": f, "id": feature.id, "kind": kind_of(feature, f, &done.features), "explains_faces": feature.explains.as_ref().map_or(0, |e| e.faces.len()), "confidence": feature.confidence});
                    // Only a feature with a sketch of its own has its degrees of freedom.
                    if done.curves > 0 && done.features.first() == Some(f) {
                        entry["sketch_dof"] = json!(done.dof);
                    }
                    made.push(entry);
                }
            }
            other => {
                let why = features::refusal(other);
                if matches!(&feature.op, Op::Extrude { operation: Operation::Cut, .. }) && why != IDLE {
                    notes.push(format!("{} was left out: {why}. The material it would have removed is still in the solid, and the check counts it as extra", feature.id));
                } else {
                    notes.push(format!("{} was left out: {why}", feature.id));
                }
                let faces = feature.explains.as_ref().map(|e| e.faces.clone()).unwrap_or_default();
                not_made.push((feature.id.clone(), faces, why));
            }
        }
    }
    Ok(Built { params: built, body, made, not_made, notes, off: f64::INFINITY, differs: None })
}

/// The share of the test points at which SolidCraft's body may differ from the tester's: the
/// tester agrees with SolidCraft at 99.9% of them or more (`golden/tester_check.py`).
const AGREES: f64 = 0.001;

/// Compares the body of `built` with the STL at `points`, and with what the tester says `program`
/// makes there. Where the two solids differ, the feature that made most of the differing points
/// is the one built differently (decision 7-p3d.2).
fn measure(built: &mut Built, program: &Program, points: &[sample::Point], stl_volume: f64, tolerance: f64) -> Result<(), PluginError> {
    let Some(body) = &built.body else { return Ok(()) };
    let at: Vec<_> = points.iter().map(|p| p.p).collect();
    let held: Vec<Option<Held>> = features::classify(body, &at).map_err(PluginError::Unsupported)?.iter().map(|c| features::held(c)).collect();
    let c = sample::compare(points, &held, stl_volume);
    built.off = c.surface_share.max(c.volume_share);
    let mut made = program.clone();
    made.features.retain(|f| !built.not_made.iter().any(|n| n.0 == f.id));
    // A Program the tester can't read has nothing to compare with.
    let Ok(expected) = stlr_core::evaluate::expected(&made, points, tolerance) else { return Ok(()) };
    if let Some((k, wrong, known)) = differing(&expected, &held, made.features.len()) {
        let id = made.features[k].id.clone();
        built.notes.push(format!("{id} came out differently from its sketch and sizes in SolidCraft: {wrong} of {known} test points are on the other side of the surface"));
        built.differs = Some(id);
    }
    Ok(())
}

/// The place of the feature SolidCraft built differently, of `count`, with how many points differ
/// and how many could be compared. `None` where the solids agree, or no feature reaches the points.
fn differing(expected: &[(Tri, Option<usize>)], held: &[Option<Held>], count: usize) -> Option<(usize, usize, usize)> {
    let (mut known, mut wrong, mut of) = (0, 0, vec![0usize; count]);
    for ((tri, by), h) in expected.iter().zip(held) {
        let right = match (tri, h) {
            (Tri::In, Some(Held::Inside)) | (Tri::Out, Some(Held::Outside)) => true,
            (Tri::In, Some(Held::Outside)) | (Tri::Out, Some(Held::Inside)) => false,
            _ => continue,
        };
        known += 1;
        if !right {
            wrong += 1;
            if let Some(n) = by.and_then(|k| of.get_mut(k)) {
                *n += 1;
            }
        }
    }
    let most = of.iter().copied().max().filter(|&m| m > 0)?;
    (wrong as f64 > AGREES * known as f64).then(|| (of.iter().position(|&n| n == most).unwrap_or(0), wrong, known))
}

/// Whether the Program built is the one the plugin proposed (else an agent's).
fn given_is_none(built: &Program, proposed: &Program) -> bool {
    built.features == proposed.features
}

/// The most bodies of one STL that get a tree: each can take the search its whole budget (decision 9-p16g.1).
pub const MAX_TREES: usize = 10;

/// An STL of several bodies (issue #128): a tree for each, the largest first, in one design. They
/// each get the whole of the search's work budget, and what one leaves goes to the next.
fn each_body(params: &Value, source: &Source, file: &str, settings: &Settings, mesh: &Mesh, found: &[stlr_core::mesh::Body]) -> Result<Value, PluginError> {
    if chosen_option(params)?.is_some() {
        return Err(host::invalid("choices", format!("this STL holds {} separate bodies, and each is built its own way: there is no option to choose", found.len())));
    }
    let count = found.len().min(MAX_TREES);
    let first = first_place(&settings.body_name, count, &taken(source)?);
    let reference = rebuild::reference_mesh(params, source, file, &settings.body_name, mesh)?;
    let (mut trees, mut left): (Vec<Value>, u64) = (Vec::new(), SEARCH_WORK * count as u64);
    for (k, body) in found.iter().take(count).enumerate() {
        let work = left / (count - k) as u64;
        host::next_body(count - k);
        host::of_bodies(k, count);
        let part = rebuild::Part { place: first + k, mesh: mesh.body(body), name: format!("{} {}", settings.body_name, first + k), reference: reference.clone(), work };
        let mut tree = run(params, &Source::Part(Box::new(part)), None)?;
        // What its search did not use.
        left -= work - READ.with(|c| c.borrow_mut().take()).map_or(0, |(_, read)| read.work.min(work));
        tree["off_percent"] = json!(r2(100.0 * rebuild::off_share(&tree)));
        tree["design"] = json!(rebuild::design(&tree));
        trees.push(tree);
    }
    host::of_bodies(0, 1);
    let off = trees.iter().filter(|t| t["verdict"].as_str() != Some("within tolerance")).count();
    let mut notes = vec![format!("the STL holds {} separate bodies: each has a tree of its own, in `trees`, largest first", found.len())];
    if off > 0 {
        notes.push(format!("{off} of the {count} trees are outside the tolerance: see each one's `check` and `gaps`"));
    }
    for t in &trees {
        if let Some(why) = rebuild::unusable(t) {
            notes.push(format!("no usable design was found for {}: {why}", t["body"].as_str().unwrap_or("one of the bodies")));
        }
    }
    if found.len() > count {
        notes.push(format!("the {} smallest bodies were not built: a run builds at most {MAX_TREES}. Give them as an STL of their own", found.len() - count));
    }
    notes.extend(host::cut_short());
    // What is far off comes first.
    let far = trees.iter().filter_map(|t| Some(format!("Unfinished, {}: {}", t["body"].as_str().unwrap_or("one of the bodies"), rebuild::far_off(t)?)));
    notes.splice(0..0, far);
    let mut reply = json!({
        "mode": "designer", "route": "designer",
        "bodies": entries::bodies_json(found),
        "reference": trees[0]["reference"],
        "verdict": if off == 0 && found.len() == count { "within tolerance" } else { "outside tolerance" },
        "notes": notes,
        "trees": trees,
    });
    mark(&mut reply, source)?;
    save(&reply, source, file, settings.tolerance, &params["units"], Value::Null)?;
    Ok(reply)
}

/// Kept in the design, so the run can be read back and built again.
fn save(reply: &Value, source: &Source, file: &str, tolerance: f64, units: &Value, asked: Value) -> Result<(), PluginError> {
    if matches!(source, Source::Part(_)) {
        return Ok(()); // Its run keeps every body's Program.
    }
    let mut saved = json!({
        "program": reply["program"].clone(),
        "file": if matches!(source, Source::File) { json!(file) } else { Value::Null },
        "mesh_body": if let Source::Body(n) = source { json!(n) } else { Value::Null },
        "tolerance_mm": tolerance,
        "verdict": reply["verdict"].clone(),
        "body": reply["body"].clone(),
        "reference": reply["reference"].clone(),
        "units": units,
    });
    if !asked.is_null() {
        saved["choices"] = reply["choices"].clone();
        saved["asked"] = asked;
    }
    if let Some(trees) = reply["trees"].as_array() {
        saved["bodies"] = trees.iter().map(|t| t["body"].clone()).collect();
        saved["programs"] = trees.iter().map(|t| t["program"].clone()).collect();
    }
    crate::marks::keep("last_run", saved).map_err(PluginError::Unsupported)
}

/// Whether `f` makes the body (the first feature).
fn first_makes(f: &Feature) -> bool {
    matches!(&f.op, Op::Extrude { operation: Operation::New, .. } | Op::Revolve { operation: Operation::New, .. }) || matches!(&f.op, Op::Loft(l) if l.operation == Operation::New) || matches!(&f.op, Op::Sweep(sw) if sw.operation == Operation::New) || matches!(&f.op, Op::Coil(c) if c.operation == Operation::New)
}

/// A made SolidCraft feature's kind, for the reply: a cut extrude is a cut, a patterned hole's
/// second feature its pattern.
fn kind_of(f: &Feature, made: &Value, all: &[Value]) -> &'static str {
    match &f.op {
        Op::Extrude { operation: Operation::Cut, .. } => "cut",
        Op::Extrude { .. } => "extrude",
        Op::Revolve { .. } => "revolve",
        Op::Hole(_) if all.first() != Some(made) => "pattern",
        Op::Hole(_) => "hole",
        Op::Fillet(_) => "fillet",
        Op::Chamfer(_) => "chamfer",
        Op::Pattern(_) => "pattern",
        Op::Mirror(_) => "mirror",
        Op::Shell(_) => "shell",
        Op::Draft(_) => "draft",
        Op::Thread(_) => "thread",
        Op::Knurl(_) => "knurl",
        Op::Loft(_) => "loft",
        Op::Sweep(_) => "sweep",
        Op::Coil(_) => "coil",
    }
}

/// [`make`]; a cut that leaves no body (one taking a small base away whole, the user's wall
/// mount: its slot cut, decision 241), or one that removes nothing (decision 7-p3c.2), is undone
/// and left out, as SolidCraft's refusals are. So is a join that ends as a body of its own, loose
/// beside the part (decision 7-p3e.1).
fn whole_body_kept(built: &mut Params, body: &str, feature: &Feature, program: &Program, notes: &mut Vec<String>) -> Result<Outcome, PluginError> {
    let operation = match &feature.op {
        Op::Extrude { operation, .. } | Op::Revolve { operation, .. } => Some(*operation),
        Op::Loft(l) => Some(l.operation),
        Op::Sweep(sw) => Some(sw.operation),
        Op::Coil(c) => Some(c.operation),
        _ => None,
    };
    if !matches!(operation, Some(Operation::Cut | Operation::Join)) || body.is_empty() {
        return make(built, body, feature, program, notes);
    }
    let before = features::step("edit.checkpoint", json!({})).map_err(PluginError::Unsupported)?["checkpoint"].clone();
    let full = volumes()?;
    let mark = built.mark();
    let outcome = make(built, body, feature, program, notes)?;
    if !matches!(outcome, Outcome::Made(_)) {
        features::step("edit.restore_checkpoint", json!({"checkpoint": before, "forget": true})).map_err(PluginError::Unsupported)?;
        return Ok(outcome);
    }
    let after = volumes()?;
    let why = undone(operation == Some(Operation::Join), body, &full, &after);
    if why.is_none() {
        features::step("edit.restore_checkpoint", json!({"checkpoint": before, "forget": true})).map_err(PluginError::Unsupported)?;
        return Ok(outcome);
    }
    // Back to before the cut (`forget` would only drop the checkpoint).
    features::step("edit.restore_checkpoint", json!({"checkpoint": before})).map_err(PluginError::Unsupported)?;
    built.restore(mark);
    Ok(Outcome::Refused(why.unwrap_or_default().to_string()))
}

/// Why a cut or a join into `body` is undone, by every body's volume before and after it: `None`
/// for one that did its work. A join that adds to the part stays, whatever else it makes.
fn undone(join: bool, body: &str, before: &[(String, f64)], after: &[(String, f64)]) -> Option<&'static str> {
    let of = |v: &[(String, f64)]| v.iter().find(|x| x.0 == body).map(|x| x.1);
    let all = |v: &[(String, f64)]| v.iter().map(|x| x.1).sum::<f64>();
    if join {
        let added = of(after).unwrap_or(0.0) - of(before).unwrap_or(0.0);
        return (after.len() > before.len() && added <= NOTHING).then_some(LOOSE);
    }
    if of(after).is_none() {
        return Some("it would take the whole body away");
    }
    (all(before) - all(after) <= NOTHING).then_some(IDLE)
}

/// Why a join that stays a body of its own is left out.
const LOOSE: &str = "it doesn't join the part: at most an edge or a corner of it touches, so SolidCraft keeps it as a body of its own";

/// Why a cut that removes nothing is left out.
pub const IDLE: &str = "it removes nothing";

/// The least a cut takes away or a join adds, in mm3: under it, it does nothing to the part.
const NOTHING: f64 = 1e-6;

/// Every body's name and volume.
fn volumes() -> Result<Vec<(String, f64)>, PluginError> {
    let measured = features::step("inspect.measure", json!({})).map_err(PluginError::Unsupported)?;
    Ok(measured["bodies"].as_array().into_iter().flatten().filter_map(|b| Some((b["name"].as_str().or(b["body"].as_str())?.to_string(), b["volume_mm3"].as_f64()?))).collect())
}

/// Make one Program feature; a fillet or chamfer SolidCraft refuses as a group is made in parts
/// ([`tries::blend`]), each a feature of its own.
fn make(built: &mut Params, body: &str, feature: &Feature, program: &Program, notes: &mut Vec<String>) -> Result<Outcome, PluginError> {
    if let Some(outcome) = crate::round_sets::make(built, body, feature, program, notes)? {
        return Ok(outcome);
    }
    let declared = program.parameters.clone();
    let edges = match &feature.op {
        Op::Fillet(f) => f.edges.len(),
        Op::Chamfer(c) => c.edges.len(),
        _ => return builder::run(built, body, feature.clone(), declared).map_err(PluginError::Unsupported),
    };
    tries::begin(&feature.id, edges);
    let mut whole = |built: &mut Params| tries::run(built, body, feature.clone(), declared.clone());
    if edges < 2 {
        let outcome = whole(built)?;
        tries::left_sharp(if matches!(outcome, Outcome::Made(_)) { 0 } else { edges });
        return Ok(outcome);
    }
    let meet = edge_sets::meet(feature, program);
    let how = How { meet: &|a: &usize, b: &usize| meet(*a, *b), named: &|_, _| None, apart: &|_| None, whole: true, setbacks: matches!(&feature.op, Op::Fillet(f) if !f.setbacks.is_empty()) };
    let mut parts = 0;
    let blend = tries::blend(built, edge_sets::sets(feature, program), &how, &mut whole, &mut |built, set| {
        let id = match set[..] {
            [k] => format!("{} edge {}", feature.id, k + 1),
            _ => format!("{} part {}", feature.id, parts + 1),
        };
        let outcome = tries::run(built, body, edge_sets::only(feature, set, id), declared.clone())?;
        parts += usize::from(set.len() > 1 && matches!(outcome, Outcome::Made(_)));
        Ok(outcome)
    })?;
    let (features, refused) = match blend {
        Blend::Whole(done) => return Ok(Outcome::Made(done)),
        Blend::Refused(why) => {
            tries::left_sharp(edges);
            return Ok(why);
        }
        Blend::Parts(features, left) => (features, left.len()),
    };
    tries::left_sharp(refused);
    if refused > 0 {
        notes.push(format!("{}: SolidCraft refused {refused} of its {edges} edges, which are left sharp", feature.id));
    }
    Ok(Outcome::Made(builder::Done { features, on_face: false, dof: 0, bodies: Vec::new(), removed: Vec::new(), curves: 0 }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turned_candidate_has_the_sizes_to_draw_it_by() {
        // A lug 20 degrees of the way round Y, drawn on a plane whose x is at 120 degrees.
        let x = [-0.5, 0.0, 0.75f64.sqrt()];
        let pts = [[32.4, 7.0], [35.0, 7.0], [35.0, 9.0], [32.4, 9.0]];
        let segs = (0..4).map(|k| Seg::Line { a: pts[k], b: pts[(k + 1) % 4] }).collect();
        let origin = [0.0, 100.0, 0.0];
        let mut lug = stlr_core::recognise::revolve::RevolveShape {
            plane: stlr_core::program::Plane::Frame { origin, x_dir: x, y_dir: [0.0, 1.0, 0.0] },
            x, y: [0.0, 1.0, 0.0], loops: vec![stlr_core::profile::Loop { segs }], origin: [0.0; 3], dir: [0.0, 1.0, 0.0],
            up: true, angle: Some(20.0), adds: true, radial: x, branch: false, opening: None,
        };
        let told = turned_json(&lug);
        assert_eq!((&told["diameters_mm"], &told["along_axis_mm"]), (&json!([64.8, 70.0]), &json!([107.0, 109.0])));
        assert_eq!((&told["angle_deg"], &told["adds"], &told["middle_direction"]), (&json!(20.0), &json!(true), &json!(round3(x))));
        assert_eq!(told["profile_mm"], json!([[[32.4, 107.0], [35.0, 107.0], [35.0, 109.0], [32.4, 109.0]]]));
        // A bead's round side reaches past its corners.
        lug.loops = vec![stlr_core::profile::Loop { segs: vec![Seg::Line { a: [35.0, 9.0], b: [35.0, 5.0] }, Seg::Arc { c: [35.0, 7.0], r: 2.0, a: [35.0, 5.0], b: [35.0, 9.0], ccw: true }] }];
        assert_eq!((&turned_json(&lug)["diameters_mm"], &turned_json(&lug)["arc_radii_mm"]), (&json!([70.0, 74.0]), &json!([2.0])));
        // A whole turn has no middle.
        lug.angle = None;
        assert!(turned_json(&lug)["angle_deg"].is_null() && turned_json(&lug)["middle_direction"].is_null());
    }

    #[test]
    fn a_gap_is_placed_by_the_stls_own_triangles() {
        // A 10 mm cube, each side `n` x `n` squares. The reading has more triangles than the STL,
        // as one that cut some of them in two does.
        let cube = |n: usize| {
            let mut soup = stlr_core::stl::Soup::default();
            for (k, high) in (0..3).flat_map(|k| [(k, false), (k, true)]) {
                let at = |i: usize, j: usize| {
                    let mut p = [0.0; 3];
                    p[k] = if high { 10.0 } else { 0.0 };
                    p[(k + 1) % 3] = 10.0 * i as f64 / n as f64;
                    p[(k + 2) % 3] = 10.0 * j as f64 / n as f64;
                    p
                };
                for (i, j) in (0..n).flat_map(|i| (0..n).map(move |j| (i, j))) {
                    let q = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                    soup.triangles.extend(if high { [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] } else { [[q[0], q[2], q[1]], [q[0], q[3], q[2]]] });
                }
            }
            Mesh::weld(&soup, 1e-9)
        };
        let (stl, read) = (cube(1), cube(4));
        let model = stlr_core::faces::faces(&stl);
        let reading = assemble::Reading::new(&read, 0.05, 1_000_000);
        for (f, face) in model.faces.iter().enumerate() {
            let gap = reading.gaps(&[f as u32]).remove(0);
            let at: V3 = serde_json::from_value(place_of(&reading, &stl, &model, &gap)).expect("a point");
            assert!(face.surface.as_ref().expect("a plane").distance(at) < 1e-3, "face {f}: {at:?}");
        }
    }

    #[test]
    fn a_knurls_missing_teeth_are_no_second_gap() {
        let place = |kind: &str, triangles: Value| json!({"kind": kind, "triangles": triangles});
        let knurl = [false, true, true];
        assert!(of_knurl(&place("missing", json!([1, 2])), &knurl));
        // Off elsewhere too, off the other way, or a part without a knurl: still a gap.
        assert!(!of_knurl(&place("missing", json!([0, 1])), &knurl));
        assert!(!of_knurl(&place("extra", json!([1, 2])), &knurl));
        assert!(!of_knurl(&place("missing", json!([])), &knurl) && !of_knurl(&place("missing", json!([1])), &[]));
        // And the knurl's own gap says what it is.
        let mut gaps = [json!({"region": 0, "area_mm2": 888.0, "faces": [], "surfaces": ["knurl"], "why": "a knurl of 46 teeth"})];
        say(&mut gaps, &Mesh::default(), &FaceModel::default(), &Program::new(""), 0.05);
        assert_eq!((&gaps[0]["kind"], &gaps[0]["text"]), (&json!("knurl"), &json!("a knurl of 46 teeth")));
    }

    #[test]
    fn gaps_of_one_missing_feature_are_counted_once() {
        let gap = |region: u32, part_of: u32| json!({"region": region, "part_of": part_of});
        assert_eq!(count(&[gap(0, 0), gap(1, 0), gap(2, 2), gap(3, 0)]), "2 missing feature(s), in 4 gaps");
        assert_eq!(count(&[gap(0, 0), gap(1, 1)]), "2 gap(s)");
        assert_eq!(count(&[json!({"region": 0})]), "1 gap(s)");
    }

    #[test]
    fn a_gap_nothing_described_says_what_the_check_found() {
        let mut found = json!({"region": 3, "why": "the STL has material here that the model lacks", "triangles": [1, 2]});
        unsaid(&mut found);
        assert_eq!(found, json!({"region": 3, "why": "the STL has material here that the model lacks", "kind": "unknown", "on": null, "text": "the STL has material here that the model lacks", "part_of": 3}));
        let told = json!({"region": 1, "why": "x", "text": "a round hole", "kind": "round hole", "on": "Base", "part_of": 0});
        let mut same = told.clone();
        unsaid(&mut same);
        assert_eq!(same, told);
    }

    #[test]
    fn a_gap_stays_whole_while_anything_in_it_is_off() {
        let gap = |k: u32, faces: &[u32], feature: Option<&str>| {
            let mut gap = json!({"region": k, "area_mm2": 5.0, "faces": faces});
            if let Some(id) = feature {
                gap["feature"] = json!(id);
            }
            gap
        };
        let left = |k: u32, faces: &[u32]| stlr_core::program::Leftover { region: k, kind: "plane".to_string(), area_mm2: 5.0, faces: faces.to_vec(), centre: None };
        let mut gaps = vec![gap(0, &[1, 2, 3], None), gap(1, &[4], None), gap(2, &[], None), gap(3, &[5, 6], Some("Fillet 1")), gap(4, &[7], Some("Chamfer 1"))];
        let mut leftovers = vec![left(0, &[1, 2, 3]), left(1, &[4]), left(2, &[]), left(3, &[5, 6]), left(4, &[7])];
        // Something is off in the first and the fillet; the check has nothing to say of a knurl.
        let fits = drop_filled(&mut gaps, &mut leftovers, &json!([true, false, false, true, false]));
        assert_eq!(gaps, [gap(0, &[1, 2, 3], None), gap(1, &[], None), gap(2, &[5, 6], Some("Fillet 1"))]);
        assert_eq!(leftovers.iter().map(|l| l.region).collect::<Vec<_>>(), [0, 2, 3]);
        assert_eq!(fits.into_iter().collect::<Vec<_>>(), [4, 7]);
    }

    #[test]
    fn a_run_asks_until_an_option_is_chosen() {
        let design = |kind: &'static str| {
            std::rc::Rc::new(assemble::Tree { program: Program::new("Part"), gaps: Vec::new(), explained: 1.0, kinds: vec![("Base".to_string(), kind)], chosen: vec![0] })
        };
        let designs = [design("extrude"), design("revolve")];
        let open = choices_json(&designs, None);
        assert_eq!((&open["built"], &open["person_needed"]), (&json!("1"), &json!(true)));
        assert_eq!(open["options"][1], json!({"id": "2", "features": [], "kinds": ["revolve"]}));
        let answered = choices_json(&designs, Some(1));
        assert_eq!((&answered["built"], &answered["person_needed"]), (&json!("2"), &json!(false)));
        assert_eq!(chosen_option(&json!({"choices": " 2 "})).ok(), Some(Some(1)));
        assert_eq!(chosen_option(&json!({"choices": ""})).ok(), Some(None));
        assert!(chosen_option(&json!({"choices": "3"})).is_err());
    }

    #[test]
    fn a_later_run_gets_names_the_design_does_not_have() {
        let program = Program::from_json(r#"{"schema": "stl-rebuild.program/1", "body_name": "Part", "parameters": [{"name": "base_width", "value": 5}],
            "features": [{"id": "Base", "kind": "extrude", "operation": "new", "extent": {"distance": "base_width", "direction": "positive"}, "sketch": {"plane": {"world": "XY", "offset": 0}, "loops": []}}]}"#).expect("a Program");
        let run = |features: &[&str], parameters: &[&str]| free_run(&program, &design(features, parameters, &[]));
        assert_eq!(run(&[], &[]), None);
        assert_eq!(run(&["Base plate", "Holes 1"], &["base_width_1"]), None);
        assert_eq!(run(&["Base sketch"], &[]), Some(2));
        assert_eq!(run(&[], &["base_width"]), Some(2));
        assert_eq!(run(&["Base", "Base (2)"], &["base_width", "base_width_2"]), Some(3));
        // A size of the first run ends in _2 of its own.
        assert_eq!(run(&["Base"], &["base_width", "lug_width_2"]), Some(3));
    }

    fn design(features: &[&str], parameters: &[&str], bodies: &[&str]) -> Taken {
        let names = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        Taken { features: names(features), parameters: names(parameters), bodies: names(bodies) }
    }

    #[test]
    fn a_later_run_on_two_bodies_numbers_them_after_the_first_ones() {
        assert_eq!(first_place("Pair", 2, &design(&[], &[], &["Pair (STL)"])), 1);
        assert_eq!(first_place("Pair", 2, &design(&["Base (1)", "Base (2)"], &["body_1_width", "body_2_width"], &["Pair (STL)", "Pair 1", "Pair 2"])), 3);
        // Two numbers in a row: the 1 alone is not enough.
        assert_eq!(first_place("Pair", 2, &design(&[], &[], &["Pair 2"])), 3);
    }

    #[test]
    fn a_cut_or_a_join_that_does_nothing_to_the_part_is_undone() {
        let bodies = |v: &[(&str, f64)]| v.iter().map(|(n, x)| (n.to_string(), *x)).collect::<Vec<_>>();
        let part = bodies(&[("Part", 100.0), ("Part (STL)", 120.0)]);
        let after = |v: f64| bodies(&[("Part", v), ("Part (STL)", 120.0)]);
        // A join: its material in the part, inside it already, or loose beside it.
        assert_eq!(undone(true, "Part", &part, &after(110.0)), None);
        assert_eq!(undone(true, "Part", &part, &after(100.0)), None);
        let loose = |v: f64| bodies(&[("Part", v), ("Part (STL)", 120.0), ("Body1", 10.0)]);
        assert_eq!(undone(true, "Part", &part, &loose(100.0)), Some(LOOSE));
        // A piece of it joined.
        assert_eq!(undone(true, "Part", &part, &loose(105.0)), None);
        assert_eq!(undone(false, "Part", &part, &after(90.0)), None);
        assert_eq!(undone(false, "Part", &part, &after(100.0)), Some(IDLE));
        assert_eq!(undone(false, "Part", &part, &bodies(&[("Part (STL)", 120.0)])), Some("it would take the whole body away"));
    }

    #[test]
    fn the_feature_that_made_most_of_the_differing_points_is_the_one_built_differently() {
        let (yes, no) = (Some(Held::Inside), Some(Held::Outside));
        let expected = [(Tri::In, Some(0)), (Tri::Out, Some(1)), (Tri::Out, Some(1)), (Tri::In, Some(0)), (Tri::Unknown, Some(1)), (Tri::Out, None)];
        assert_eq!(differing(&expected, &[yes, no, no, yes, yes, no], 2), None);
        assert_eq!(differing(&expected, &[no, yes, yes, yes, yes, no], 2), Some((1, 3, 5)));
        // On the surface: neither side, so not compared.
        assert_eq!(differing(&expected, &[Some(Held::On), no, no, yes, None, no], 2), None);
        // Material no feature reaches is no feature's.
        assert_eq!(differing(&expected, &[yes, no, no, yes, yes, yes], 2), None);
        // One point in 2000 is within the tester's own agreement.
        let (many, mut held) = (vec![(Tri::In, Some(0)); 2000], vec![yes; 2000]);
        held[7] = no;
        assert_eq!(differing(&many, &held, 1), None);
    }
}
