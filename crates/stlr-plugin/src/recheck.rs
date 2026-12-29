//! The `check` entry: a design that somebody went on with by hand is compared with its STL again
//! (issue #444). It changes no feature and no size, only the notes at the gaps: the body, the STL's mesh in the design and the plugin's own
//! check are all there already.

use serde_json::{Value, json};
use stlr_core::geom::{self, V3};
use stlr_core::mesh::{Body, Mesh};

use crate::craft::plugin::types::PluginError;
use crate::rebuild::{self, round3};
use crate::{designer, entries, features, form, host, marks, same_mesh};

/// A body of the design, as `document.inspect` measures it.
struct Found<'a> {
    name: &'a str,
    /// The triangles of a mesh body.
    mesh: Option<u64>,
    measured: &'a Value,
}

/// What is compared: the bodies' names, and the STL's mesh body.
#[derive(Debug, PartialEq)]
struct Pair {
    bodies: Vec<String>,
    reference: String,
}

pub fn check(params: &Value) -> Result<Value, PluginError> {
    host::progress(0.0, "Finding the part and its STL");
    let doc = host::run("document.inspect", &json!({"measure": true, "timeline": "summary", "bodies": true}))?;
    // A document over 1 MiB can't be read: the names and the fields are left.
    let last = features::step("storage.get", json!({})).map_or(Value::Null, |s| s["document"]["last_run"].clone());
    let all = found(&doc);
    let pair = pair(&all, &last, picked(params, "body"), picked(params, "mesh"))?;
    let tolerance = tolerance(params, &last)?;
    let mut mesh = reference(params, &last, &all, &pair.reference, tolerance)?;
    designer::outward(&mut mesh);
    designer::sound(&mesh)?;
    let parts = mesh.bodies();
    let several = last["bodies"].as_array().filter(|b| b.len() > 1);
    let mut trees = Vec::new();
    for (k, name) in pair.bodies.iter().enumerate() {
        host::of_bodies(k, pair.bodies.len());
        let measured = all.iter().find(|b| b.name == name).map_or(&Value::Null, |b| b.measured);
        // Its own body of the STL, unless one design was made for all of them.
        let own = (parts.len() > 1 && last["body"] != json!(name)).then(|| several.and_then(|s| s.iter().position(|b| b == name)).filter(|i| *i < parts.len()).unwrap_or_else(|| nearest(&parts, measured)));
        let part = own.and_then(|i| parts.get(i)).map(|b| mesh.body(b));
        trees.push(one(part.as_ref().unwrap_or(&mesh), name, &pair.reference, measured, tolerance)?);
    }
    host::of_bodies(0, 1);
    host::progress(1.0, "Done");
    let mut notes = Vec::new();
    let others: Vec<&str> = all.iter().filter(|b| b.mesh.is_none() && !pair.bodies.iter().any(|n| n == b.name)).map(|b| b.name).collect();
    if !others.is_empty() {
        notes.push(json!(format!("the design has other bodies, which were not checked: {}. If the part was split, join its pieces first, or pick another one in `body`", others.join(", "))));
    }
    if trees.len() == 1 {
        let mut reply = trees.remove(0);
        if let Some(own) = reply["notes"].as_array_mut() {
            own.append(&mut notes);
        }
        marks::follow(&mut reply);
        return Ok(reply);
    }
    let off = trees.iter().filter(|t| t["design"] != "complete").count();
    notes.insert(0, json!(format!("{} of the {} bodies fit the STL: see each one's `design` and `gaps` in `trees`", trees.len() - off, trees.len())));
    let whole = trees.len() >= parts.len();
    if !whole {
        notes.push(json!(format!("the STL holds {} separate bodies, and the design {} of them", parts.len(), trees.len())));
    }
    let within = whole && trees.iter().all(|t| t["verdict"] == "within tolerance");
    let mut reply = json!({"mode": "check", "reference": pair.reference, "verdict": if within { "within tolerance" } else { "outside tolerance" }, "notes": notes, "trees": trees});
    marks::follow(&mut reply);
    Ok(reply)
}

fn found(doc: &Value) -> Vec<Found<'_>> {
    let mesh = |b: &Value| b["face_types"].as_object().filter(|t| t.len() == 1).and_then(|t| t.get("mesh")?.as_u64());
    doc["bodies"].as_array().into_iter().flatten().filter_map(|b| Some(Found { name: b["name"].as_str()?, mesh: mesh(b), measured: b })).collect()
}

/// The body picked in a field of the form.
fn picked<'a>(params: &'a Value, field: &str) -> Option<&'a str> {
    let one = params[field].as_array()?.first()?;
    one["name"].as_str().or_else(|| one["body"].as_str())
}

/// The part and its STL: those picked, else those the last run left (`last`), else those with the
/// names it gives, else the only ones there are.
fn pair(all: &[Found], last: &Value, body: Option<&str>, mesh: Option<&str>) -> Result<Pair, PluginError> {
    let is = |name: &str, mesh: bool| all.iter().any(|b| b.name == name && b.mesh.is_some() == mesh);
    let names = |mesh: bool| all.iter().filter(|b| b.mesh.is_some() == mesh).map(|b| b.name).collect::<Vec<_>>();
    let only = |mesh: bool| if let [one] = names(mesh)[..] { Some(one) } else { None };
    let listed = |mesh: bool| { let n = names(mesh); if n.is_empty() { "none".to_string() } else { n.join(", ") } };
    if let Some(name) = mesh.filter(|n| !is(n, true)) {
        return Err(host::invalid("mesh", format!("`{name}` is not a mesh body: pick the STL's mesh")));
    }
    if let Some(name) = body.filter(|n| !is(n, false)) {
        return Err(host::invalid("body", format!("`{name}` is not a solid body of this design: pick the rebuilt part")));
    }
    // The last run's bodies, where they all still have their names.
    let left: Vec<&str> = last["bodies"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let left = if left.is_empty() { last["body"].as_str().into_iter().collect() } else { left };
    let left = if left.iter().all(|n| is(n, false)) { left } else { Vec::new() };
    let of = |name: &str| all.iter().map(|b| b.name).find(|m| is(m, true) && *m != name && rebuild::part_name(m) == name);
    let reference = mesh
        .or_else(|| last["reference"].as_str().filter(|n| is(n, true)))
        .or_else(|| body.or_else(|| left.first().copied()).and_then(of))
        .or_else(|| only(true))
        .ok_or_else(|| host::invalid("mesh", format!("the STL to compare with was not found in this design: pick its mesh (mesh bodies: {}). A rebuild leaves it in the design, hidden, unless its `keep_reference` is off", listed(true))))?;
    let bodies = match body {
        Some(name) => vec![name],
        None if !left.is_empty() => left,
        None => {
            let named = Some(rebuild::part_name(reference)).filter(|n| is(n, false));
            vec![named.or_else(|| only(false)).ok_or_else(|| host::invalid("body", format!("the rebuilt part was not found: it may have been renamed or split. Pick it (solid bodies: {})", listed(false))))?]
        }
    };
    Ok(Pair { bodies: bodies.into_iter().map(str::to_string).collect(), reference: reference.to_string() })
}

/// The tolerance asked for, else that of the last run.
fn tolerance(params: &Value, last: &Value) -> Result<f64, PluginError> {
    let t = params["tolerance"].as_f64().or_else(|| last["tolerance_mm"].as_f64()).unwrap_or(0.05);
    if t.is_finite() && t > 0.0 { Ok(t) } else { Err(host::invalid("tolerance", "must be more than 0")) }
}

/// The STL's mesh from the design, else from its file: SolidCraft hands a plugin no mesh of over
/// 16,384 triangles.
fn reference(params: &Value, last: &Value, all: &[Found], name: &str, tolerance: f64) -> Result<Mesh, PluginError> {
    let body = all.iter().find(|b| b.name == name);
    let triangles = body.and_then(|b| b.mesh).unwrap_or(0);
    if triangles <= entries::MAX_BODY_TRIANGLES {
        return entries::load_mesh(name, &json!({"tolerance": tolerance}));
    }
    let Some(file) = last["file"].as_str().filter(|f| !f.is_empty()) else {
        return Err(PluginError::Unsupported(format!(
            "`{name}` has {triangles} triangles, and SolidCraft hands a plugin at most {} of a mesh in the design. It can be checked only in a design that Rebuild STL file made, as the STL's file is then known",
            entries::MAX_BODY_TRIANGLES
        )));
    };
    if entries::folder(params).is_none() && form::too_large(triangles) {
        return Err(host::invalid(host::FOLDER_FIELD, format!("this STL is over 1 MB: pick the folder that {file} is in")));
    }
    let units = last["units"].as_str().unwrap_or("mm");
    let (mesh, _) = entries::load(&json!({"file": file, "units": units, "tolerance": tolerance, (host::FOLDER_FIELD): params[host::FOLDER_FIELD]}))?;
    if body.is_some_and(|b| same_mesh::is_same(b.measured, &mesh)) {
        Ok(mesh)
    } else {
        Err(host::invalid(host::FOLDER_FIELD, format!("{file} in this folder is not the STL that is in the design, or that mesh was moved")))
    }
}

fn corners(b: &Value) -> Option<(V3, V3)> {
    let corner = |v: &Value| serde_json::from_value::<V3>(v.clone()).ok();
    corner(&b["bbox"]["min"]).zip(corner(&b["bbox"]["max"]))
}

/// The body of the STL whose box is nearest to that of a body of the design.
fn nearest(parts: &[Body], measured: &Value) -> usize {
    let Some((lo, hi)) = corners(measured) else { return 0 };
    let far = |b: &Body| geom::norm(geom::sub(b.bbox_min, lo)) + geom::norm(geom::sub(b.bbox_max, hi));
    (0..parts.len()).min_by(|a, b| far(&parts[*a]).total_cmp(&far(&parts[*b]))).unwrap_or(0)
}

/// How far a body was moved off the STL: its box is as large as the STL's, and elsewhere.
fn moved(mesh: &Mesh, measured: &Value, tolerance: f64) -> Option<V3> {
    let (lo, hi) = corners(measured)?;
    let stats = mesh.stats();
    let (a, b) = (geom::sub(lo, stats.bbox_min), geom::sub(hi, stats.bbox_max));
    (geom::norm(geom::sub(a, b)) <= 2.0 * tolerance && geom::norm(a) > 2.0 * tolerance).then_some(a)
}

/// One body against its STL, as a rebuild's reply says it.
fn one(mesh: &Mesh, body: &str, reference: &str, measured: &Value, tolerance: f64) -> Result<Value, PluginError> {
    host::progress(0.1, "Comparing the part with the STL");
    let mut check = rebuild::check_faces(mesh, body, tolerance, &[])?;
    let places = check["places"].take();
    let places = places.as_array().map_or(&[][..], Vec::as_slice);
    if let Some(c) = check.as_object_mut() {
        c.remove("still");
        c.remove("listed");
    }
    // As a rebuild says it: nothing that the check's own mesh made look off was real.
    if check["verdict"] != "within tolerance" {
        check["confirmed"] = json!(places.is_empty());
    }
    host::progress(0.7, "Naming what is left");
    let mut gaps: Vec<Value> = designer::place_gaps(places, 0)?.into_iter().map(|g| g.0).collect();
    designer::describe(&mut gaps, mesh);
    let small = check["small_places"].as_u64().unwrap_or(0);
    let mut reply = json!({"body": body, "reference": reference, "mode": "check", "verdict": check["verdict"], "check": check, "gaps": gaps});
    let state = rebuild::design(&reply);
    let mut notes = Vec::new();
    if state == "complete" {
        notes.push(rebuild::complete(&reply));
    } else {
        if let Some(by) = moved(mesh, measured, tolerance) {
            reply["moved_mm"] = json!(round3(by));
            notes.push(format!("`{body}` is as large as the STL but lies {:?} mm from it: it looks moved. Move it back, then check again", round3(by)));
        }
        notes.extend(rebuild::far_off(&reply).map(|far| format!("Unfinished: {far}")));
        notes.push(format!("the design does not fit the STL yet: {} left, as `gaps` lists them", designer::count(&gaps)));
    }
    if small > 0 {
        notes.push(format!("the model and the STL also part in {small} spot(s) under {:.2} mm across", 10.0 * tolerance));
    }
    if gaps.len() == rebuild::PLACES {
        notes.push(format!("the model and the STL part in {} places or more: `gaps` has the largest", rebuild::PLACES));
    }
    reply["design"] = json!(state);
    reply["off_percent"] = json!((1e4 * rebuild::off_share(&reply)).round() / 100.0);
    reply["notes"] = json!(notes);
    Ok(reply)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(solids: &[&str], meshes: &[&str]) -> Value {
        let body = |n: &&str, kind: &str| json!({"name": n, "face_types": {kind: 12}});
        json!({"bodies": solids.iter().map(|n| body(n, "plane")).chain(meshes.iter().map(|n| body(n, "mesh"))).collect::<Vec<_>>()})
    }

    fn of(doc: &Value, last: Value, body: Option<&str>, mesh: Option<&str>) -> Result<(Vec<String>, String), String> {
        match pair(&found(doc), &last, body, mesh) {
            Ok(p) => Ok((p.bodies, p.reference)),
            Err(PluginError::InvalidInput(f)) => Err(f.field),
            Err(e) => panic!("{e:?}"),
        }
    }

    #[test]
    fn the_part_and_its_stl_are_found_by_what_the_last_run_left() {
        let left = json!({"body": "arm", "reference": "arm (STL)"});
        let two = doc(&["arm", "bolt"], &["arm (STL)", "other"]);
        assert_eq!(of(&two, left.clone(), None, None), Ok((vec!["arm".into()], "arm (STL)".into())));
        // A design of a plugin that did not keep the mesh's name, or kept nothing.
        assert_eq!(of(&two, json!({"body": "arm"}), None, None), Ok((vec!["arm".into()], "arm (STL)".into())));
        assert_eq!(of(&doc(&["arm", "bolt"], &["arm (STL)"]), Value::Null, None, None), Ok((vec!["arm".into()], "arm (STL)".into())));
        // Renamed: the only one is it, and of two the person says which.
        assert_eq!(of(&doc(&["lever"], &["arm (STL)"]), left.clone(), None, None), Ok((vec!["lever".into()], "arm (STL)".into())));
        let split = doc(&["lever", "lever 2"], &["arm (STL)"]);
        assert_eq!(of(&split, left.clone(), None, None), Err("body".into()));
        assert_eq!(of(&split, left.clone(), Some("lever 2"), None), Ok((vec!["lever 2".into()], "arm (STL)".into())));
        let trees = json!({"body": null, "bodies": ["arm 1", "arm 2"], "reference": "arm (STL)"});
        assert_eq!(of(&doc(&["arm 1", "arm 2"], &["arm (STL)"]), trees, None, None).map(|p| p.0.len()), Ok(2));
    }

    #[test]
    fn a_wrong_pick_or_a_missing_stl_is_told_at_its_field() {
        let one = doc(&["arm"], &["arm (STL)"]);
        assert_eq!(of(&one, Value::Null, Some("arm (STL)"), None), Err("body".into()));
        assert_eq!(of(&one, Value::Null, None, Some("arm")), Err("mesh".into()));
        assert_eq!(of(&doc(&["arm"], &[]), Value::Null, None, None), Err("mesh".into()));
        assert_eq!(of(&doc(&["arm"], &["a", "b"]), Value::Null, None, None), Err("mesh".into()));
    }

    #[test]
    fn the_last_runs_tolerance_is_kept_unless_another_is_asked_for() {
        assert_eq!(tolerance(&json!({}), &json!({"tolerance_mm": 0.02})).ok(), Some(0.02));
        assert_eq!(tolerance(&json!({"tolerance": 0.1}), &json!({"tolerance_mm": 0.02})).ok(), Some(0.1));
        assert_eq!(tolerance(&json!({}), &Value::Null).ok(), Some(0.05));
        assert!(tolerance(&json!({"tolerance": 0.0}), &Value::Null).is_err());
    }
}
