//! What a changed size moves besides itself: the part of the flex test (`flex`) that says when a
//! diameter or a radius also shifts faces that no size places (decision 596-p2.1).
//!
//! `inspect.parameter_variants` says that a design rebuilds, and gives no faces. So each such size is
//! changed in the design itself, the faces are read, and the design goes back to a checkpoint.
//!
//! - **A diameter** may move nothing along its own axis. Where a shoulder is placed by a slope alone,
//!   a larger diameter makes the slope longer and shifts the shoulder.
//! - **A radius** may move no flat face: a larger corner must not make the part wider.

use std::collections::HashMap;

use serde_json::{Value, json};
use stlr_core::geom::{V3, dot};

use crate::craft::plugin::types::PluginError;
use crate::designer::{checkpoint, go_back};
use crate::host;

/// The time the rebuilds may take in all, in ms, by what each size took before.
const LIMIT_MS: f64 = 10_000.0;

/// The most faces of the bodies in all: SolidCraft ends a run whose reply passes 1 MiB.
const FACES: u64 = 1500;

/// Less than this isn't a move, in mm.
const SAME: f64 = 0.01;

/// A size to look at: its name, the value to give it, and the ms its rebuild took.
pub struct Change {
    pub name: String,
    pub value: f64,
    pub ms: f64,
}

/// What was found.
#[derive(Default)]
pub struct Seen {
    /// The sizes that move other faces, each with the list of them for the reply.
    pub moves: Vec<(String, Value)>,
    /// Those there was no time for.
    pub left: Vec<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Diameter,
    Radius,
}

/// What kind of size `name` is, where it is one that is looked at. A hole circle's diameter and a
/// bend's radius place what is on them, so they are not.
fn kind(name: &str) -> Option<Kind> {
    if name.contains("circle") || name.contains("bend") {
        None
    } else if name.contains("diameter") {
        Some(Kind::Diameter)
    } else if name.contains("radius") {
        Some(Kind::Radius)
    } else {
        None
    }
}

/// The faces of a design by body and name: the flat ones, each with its normal and how far along
/// it the face is, and the round ones with their axis and radius.
#[derive(Default)]
struct Faces {
    flat: HashMap<String, (V3, f64)>,
    round: HashMap<String, (V3, f64)>,
}

impl Faces {
    fn add(&mut self, body: usize, reply: &Value) {
        let v3 = |v: &Value| serde_json::from_value::<V3>(v.clone()).ok();
        for f in reply["faces"].as_array().into_iter().flatten() {
            let Some(name) = f["name"].as_str().map(|n| format!("{body}/{n}")) else { continue };
            if let (Some(n), Some(p)) = (v3(&f["plane_normal"]), v3(&f["point"])) {
                self.flat.insert(name, (n, dot(n, p)));
            } else if let (Some(axis), Some(r)) = (v3(&f["cylinder"]["axis"]), f["cylinder"]["radius"].as_f64()) {
                self.round.insert(name, (axis, r));
            }
        }
    }
}

/// The feature that made a face, by the number SolidCraft starts its name with (`F7:side:l4`).
fn feature(face: &str) -> Option<u64> {
    let digits = face.split_once('/')?.1.strip_prefix('F')?;
    digits[..digits.find(|c: char| !c.is_ascii_digit())?].parse().ok()
}

/// The features whose flat faces a changed size moved though it shouldn't, each with how far the
/// one that moved most went, in mm.
fn moved(kind: Kind, before: &Faces, after: &Faces) -> Vec<(u64, f64)> {
    let along = |a: V3, b: V3| dot(a, b).abs() > 0.9999;
    let axes: Vec<V3> = before.round.iter().filter(|(n, b)| after.round.get(*n).is_some_and(|a| (a.1 - b.1).abs() > 1e-4)).map(|(_, b)| b.0).collect();
    // Where only edges have the diameter (a barb's), the axes of the feature's own round faces.
    let own_axes = |id: u64| -> Vec<V3> { before.round.iter().filter(|(n, _)| feature(n) == Some(id)).map(|(_, b)| b.0).collect() };
    let mut out: HashMap<u64, f64> = HashMap::new();
    for (name, (normal, at)) in &before.flat {
        // A blend's own flat (a chamfer) goes with its size.
        let (Some((n, now)), Some(id)) = (after.flat.get(name), feature(name).filter(|_| !name.contains("blend("))) else { continue };
        // Where round faces about several axes changed, a face counts only if it is square to all of them:
        // a diameter about one axis rightly moves a flat along another.
        let by = (now - at).abs();
        if by <= SAME || dot(*n, *normal) <= 0.9999 {
            continue;
        }
        let square = |axes: &[V3]| !axes.is_empty() && axes.iter().all(|a| along(*a, *normal));
        if kind == Kind::Radius || square(&axes) || axes.is_empty() && square(&own_axes(id)) {
            let most = out.entry(id).or_default();
            *most = most.max(by);
        }
    }
    let mut out: Vec<(u64, f64)> = out.into_iter().collect();
    out.sort_by_key(|m| m.0);
    out
}

fn faces(bodies: &[String]) -> Result<Faces, PluginError> {
    let mut all = Faces::default();
    for (k, body) in bodies.iter().enumerate() {
        all.add(k, &host::run("model.faces", &json!({"body": body}))?);
    }
    Ok(all)
}

/// Changes each of `sizes` that is a diameter or a radius, and says which moved other faces of
/// `bodies`. The design is left as it was.
pub fn look(sizes: &[Change], bodies: &[String]) -> Result<Seen, PluginError> {
    let sizes: Vec<(&Change, Kind)> = sizes.iter().filter_map(|s| Some((s, kind(&s.name)?))).collect();
    let mut seen = Seen::default();
    if sizes.is_empty() || bodies.is_empty() {
        return Ok(seen);
    }
    let measured = host::run("inspect.measure", &json!({"bodies": bodies}))?;
    let count: u64 = measured["bodies"].as_array().into_iter().flatten().filter_map(|b| b["faces"].as_u64()).sum();
    if count > FACES {
        seen.left = sizes.iter().map(|s| s.0.name.clone()).collect();
        return Ok(seen);
    }
    let before = faces(bodies)?;
    let mut spent = 0.0;
    for (size, kind) in sizes {
        // There and back.
        spent += 2.0 * size.ms;
        if spent > LIMIT_MS {
            seen.left.push(size.name.clone());
            continue;
        }
        let start = checkpoint()?;
        host::run("parameters.change", &json!({"name": size.name, "expression": format!("{} mm", size.value)}))?;
        let after = faces(bodies);
        go_back(&start, false)?;
        let moves = moved(kind, &before, &after?);
        if moves.is_empty() {
            continue;
        }
        let told = host::run("timeline.inspect", &json!({"features": moves.iter().map(|m| m.0).collect::<Vec<_>>()}))?;
        let name = |id: u64| told["features"].as_array().into_iter().flatten().find(|f| f["id"].as_u64() == Some(id)).and_then(|f| f["name"].as_str());
        let list: Vec<Value> = moves.iter().map(|&(id, by)| json!({"feature": name(id).unwrap_or("?"), "mm": (by * 100.0).round() / 100.0})).collect();
        seen.moves.push((size.name.clone(), json!(list)));
    }
    Ok(seen)
}

/// The note that a flex test's reply gives rise to, when a size moves something else.
pub fn note(flex: &Value) -> Option<String> {
    let each: Vec<String> = flex["results"].as_array()?.iter().filter_map(|r| {
        let moves: Vec<String> = r["moves"].as_array()?.iter().map(|m| format!("{} by {} mm", m["feature"].as_str().unwrap_or("?"), m["mm"])).collect();
        Some(format!("{} moves faces of {}", r["name"].as_str()?, moves.join(" and of ")))
    }).collect();
    (!each.is_empty()).then(|| format!("a changed size also moves faces that no size places, so look at them after such a change: {}", each.join("; ")))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A bushing about Z: its bore, its wall and its shoulder at `z`, and a side wall at `x`.
    fn part(bore: f64, wall: f64, z: f64, x: f64) -> Faces {
        let mut f = Faces::default();
        f.add(0, &json!({"faces": [
            {"name": "F5:side:l0", "plane_normal": null, "cylinder": {"axis": [0.0, 0.0, 1.0], "radius": bore}},
            {"name": "F5:side:l2", "plane_normal": null, "cylinder": {"axis": [0.0, 0.0, 1.0], "radius": wall}},
            {"name": "F5:side:l3", "plane_normal": [0.0, 0.0, 1.0], "point": [5.0, 0.0, z]},
            {"name": "F7:side:l1", "plane_normal": [1.0, 0.0, 0.0], "point": [x, 3.0, 1.0]},
            {"name": "F8:blend(F5:side:l3|F5:side:l2)", "plane_normal": [0.0, 0.6, 0.8], "point": [0.0, wall, z]},
        ]}));
        f
    }

    #[test]
    fn a_diameter_moves_nothing_along_its_axis() {
        let as_built = part(2.0, 6.0, 10.0, 6.0);
        // Its own wall, and a flat that stands on it, go with it.
        assert!(moved(Kind::Diameter, &as_built, &part(2.0, 6.6, 10.0, 6.6)).is_empty());
        // The shoulder goes 2.5 mm up: only a slope placed it.
        assert_eq!(moved(Kind::Diameter, &as_built, &part(2.0, 6.6, 12.5, 6.6)), [(5, 2.5)]);
        // No round face has the diameter: those of the shoulder's feature say which way its axis goes,
        // and the flat's feature has none.
        assert_eq!(moved(Kind::Diameter, &as_built, &part(2.0, 6.0, 12.5, 8.0)), [(5, 2.5)]);
    }

    #[test]
    fn a_radius_moves_no_flat_face() {
        let as_built = part(2.0, 6.0, 10.0, 40.0);
        assert!(moved(Kind::Radius, &as_built, &part(2.0, 6.6, 10.0, 40.0)).is_empty());
        // The corner drawn on to a wall of a fixed length makes the part wider.
        assert_eq!(moved(Kind::Radius, &as_built, &part(2.0, 6.6, 10.0, 42.0)), [(7, 2.0)]);
    }

    #[test]
    fn only_diameters_and_radii_are_looked_at() {
        assert!(kind("base_diameter_2") == Some(Kind::Diameter) && kind("fillet_1_radius") == Some(Kind::Radius));
        for other in ["base_length", "hole_1_circle_diameter", "base_bend_radius", "wall_thickness"] {
            assert!(kind(other).is_none(), "{other}");
        }
    }

    #[test]
    fn the_note_names_the_size_and_what_it_moves() {
        let flex = json!({"results": [{"name": "a_diameter +10%", "ok": true, "moves": [{"feature": "Base", "mm": 2.5}]}, {"name": "b +10%", "ok": true}]});
        assert!(note(&flex).is_some_and(|n| n.ends_with(": a_diameter +10% moves faces of Base by 2.5 mm")));
        assert!(note(&json!({"results": [{"name": "b +10%", "ok": true}]})).is_none() && note(&Value::Null).is_none());
    }
}
