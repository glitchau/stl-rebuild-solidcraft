//! Sizes that follow the wall a feature stands on (issue #131). A designer draws a lug by how far
//! it stands out of its tube's wall, not by a diameter of its own: a wider tube then takes the lug
//! with it.

use std::collections::HashMap;

use super::{same_axis, world_of};
use crate::geom::{self, V3};
use crate::program::{self, Axis, Curve, Dimension, DimensionKind, Feature, Op, Operation, Parameter, Program, Size, Unit};

/// How near two radii are to be one.
const SAME: f64 = 1e-4;

/// A turned wall: a point of its axis and the axis's direction, its radius, and the size that
/// gives the radius (`base_diameter / 2 - base_wall`, or a number where nothing names it).
pub(super) type Wall = (V3, V3, f64, String);

/// A length as a size's text: to a millionth of a mm.
fn text(v: f64) -> String {
    format!("{}", (v * 1e6).round() / 1e6)
}

fn named(w: &Wall) -> bool {
    !program::words(&w.3).is_empty()
}

/// How far `p` is from `axis`.
fn off_axis(p: V3, axis: (V3, V3)) -> f64 {
    let q = geom::sub(p, axis.0);
    geom::norm(geom::sub(q, geom::scale(axis.1, geom::dot(q, axis.1))))
}

/// Each radius the dimensions of a revolve give, by `value` (an expression's value).
pub(super) fn turned_walls(f: &Feature, value: &dyn Fn(&str) -> Option<f64>) -> Vec<Wall> {
    let mut own: Vec<Wall> = Vec::new();
    let Op::Revolve { sketch, axis, .. } = &f.op else { return own };
    let curves: Vec<&Curve> = sketch.loops.iter().flatten().collect();
    let radius = |q: [f64; 2]| Some(off_axis(world_of(&sketch.plane, q)?, (axis.origin, axis.dir)));
    let sizes = || sketch.dimensions.iter().filter(|d| d.kind == DimensionKind::Distance && !program::words(&d.name).is_empty());
    // From the axis, then a wall from one of those.
    for d in sizes().filter(|d| d.to.is_none()) {
        if let (Some(c), Some(v)) = (curves.get(d.curve), value(&d.name))
            && let Some(r) = radius(c.end())
            && (r - v).abs() <= 1e-6
        {
            own.push((axis.origin, axis.dir, r, d.name.clone()));
        }
    }
    for d in sizes() {
        let Some(from) = d.to.and_then(|t| curves.get(t)) else { continue };
        if let (Some(c), Some(v)) = (curves.get(d.curve), value(&d.name))
            && let (Some(r), Some(r0)) = (radius(c.end()), radius(from.end()))
            && ((r - r0).abs() - v).abs() <= 1e-6
            && let Some(base) = own.iter().find(|w| (w.2 - r0).abs() <= 1e-6).map(|w| w.3.clone())
        {
            own.push((axis.origin, axis.dir, r, format!("{base} {} {}", if r > r0 { "+" } else { "-" }, d.name)));
        }
    }
    own
}

/// The axes of a sweep's straight legs, and of its bends' ends: a point and a direction each.
pub(super) fn leg_axes(sw: &program::Swept) -> Vec<(V3, V3)> {
    let mut lines: Vec<([f64; 2], [f64; 2])> = Vec::new();
    for c in &sw.path.curves {
        match c {
            Curve::Line([a, b]) => lines.push((*a, *b)),
            Curve::Arc { center, start, end, .. } => lines.extend([start, end].map(|p| (*p, [p[0] - (p[1] - center[1]), p[1] + (p[0] - center[0])]))),
            Curve::Circle { .. } => {}
        }
    }
    lines
        .iter()
        .filter_map(|(a, b)| {
            let (a, b) = (world_of(&sw.path.plane, *a)?, world_of(&sw.path.plane, *b)?);
            let d = geom::sub(b, a);
            Some((a, geom::scale(d, 1.0 / geom::norm(d).max(1e-12))))
        })
        .collect()
}

/// Every turned wall of `f`: a full revolve's ([`turned_walls`]; a lug's own faces are no wall) and a sweep's round its legs, those no
/// size names by their number, and the inside a shell gives each wall `before` it.
fn walls_of(f: &Feature, before: &[Vec<Wall>], value: &dyn Fn(&str) -> Option<f64>) -> Vec<Wall> {
    let mut own = Vec::new();
    match &f.op {
        Op::Revolve { sketch, axis, angle: None, .. } => {
            own = turned_walls(f, value);
            for c in sketch.loops.iter().flatten() {
                let Curve::Line([a, b]) = c else { continue };
                let r = [a, b].map(|q| world_of(&sketch.plane, *q).map(|p| off_axis(p, (axis.origin, axis.dir))));
                if let [Some(r), Some(e)] = r
                    && r > SAME
                    && (r - e).abs() <= 1e-6
                    && !own.iter().any(|w| (w.2 - r).abs() <= SAME)
                {
                    own.push((axis.origin, axis.dir, r, text(r)));
                }
            }
        }
        Op::Sweep(sw) => {
            let circles: Vec<&Curve> = sw.sketch.loops.iter().flatten().collect();
            for (i, c) in circles.iter().enumerate() {
                let Curve::Circle { radius, .. } = c else { continue };
                let by = sw.sketch.dimensions.iter().find(|d| d.curve == i && d.kind == DimensionKind::Diameter && !program::words(&d.name).is_empty()).map_or_else(
                    || text(*radius),
                    // A bore drawn by its wall is `d - 2 * wall` across.
                    |d| d.name.split_once(" - 2 * ").map_or_else(|| format!("{} / 2", d.name), |(d, wall)| format!("{d} / 2 - {wall}")),
                );
                own.extend(leg_axes(sw).into_iter().map(|(o, d)| (o, d, *radius, by.clone())));
            }
        }
        Op::Shell(sh) => {
            let (t, by) = match &sh.thickness {
                Size::Number(v) => (Some(*v), text(*v)),
                Size::Expr(e) => (value(e), e.clone()),
            };
            let Some(t) = t else { return own };
            own.extend(before.iter().flatten().filter(|w| w.2 > t + SAME).map(|w| (w.0, w.1, w.2 - t, format!("{} - {by}", w.3))));
        }
        _ => {}
    }
    own
}

/// The sizes measured from a wall in one feature's sketch: each depth named once, by its value.
struct Depths<'a> {
    key: String,
    params: &'a mut Vec<Parameter>,
    made: Vec<(f64, String)>,
}

impl Depths<'_> {
    /// The size `r` from the axis, from the wall `w`.
    fn from(&mut self, w: &Wall, r: f64) -> String {
        let depth = (r - w.2).abs();
        if depth <= SAME {
            return w.3.clone();
        }
        let name = match self.made.iter().find(|m| (m.0 - depth).abs() <= 1e-6) {
            Some(m) => m.1.clone(),
            None => {
                let n = super::add_param(self.params, format!("{}_depth", self.key), depth, "profile.size", Unit::Mm);
                self.made.push((depth, n.clone()));
                n
            }
        };
        format!("{} {} {name}", w.3, if r > w.2 { "+" } else { "-" })
    }
}

/// Lugs, slots and ribs are measured from the wall they stand on or are cut into (decision
/// 131-p2.1), in place of diameters of their own:
/// - a later revolve's diameters, where one is the wall's or the wall lies between them: a lug's
///   inside is `base_diameter / 2 - base_wall - lug_1_depth`. A groove all the way round only where
///   it is shallow (a fifth of the wall's radius): a deep one keeps the diameter of its floor;
/// - the far side of a rib whose arc lies on the wall ([`super::ends_follow`]).
pub(super) fn from_walls(program: &mut Program) {
    let (mut walls, mut gone) = (Vec::<Vec<Wall>>::new(), Vec::<String>::new());
    for k in 0..program.features.len() {
        let values: HashMap<String, f64> = program.parameters.iter().map(|p| (p.name.clone(), p.value)).collect();
        let value = |e: &str| crate::evaluate::expression(e, &values.iter().map(|(n, v)| (n.as_str(), *v)).collect()).ok();
        let key = program.features[k].id.to_lowercase().replace(' ', "_");
        let mut depths = Depths { key, params: &mut program.parameters, made: Vec::new() };
        match &mut program.features[k].op {
            Op::Revolve { sketch, axis, angle, operation, .. } if k > 0 => {
                // Its diameters: the dimension, the radius and the parameter.
                let own: Vec<(usize, f64, String)> = sketch
                    .dimensions
                    .iter()
                    .enumerate()
                    .filter(|(_, d)| d.kind == DimensionKind::Distance && d.to.is_none() && d.along.is_none())
                    .filter_map(|(i, d)| Some((i, value(&d.name)?, d.name.strip_suffix(" / 2")?.to_string())))
                    .collect();
                let (lo, hi) = own.iter().fold((f64::INFINITY, 0.0_f64), |(l, h), o| (l.min(o.1), h.max(o.1)));
                if let Some(w) = wall_of(&walls, axis, lo, hi).filter(|w| match operation {
                    Operation::Join | Operation::Cut => angle.is_some() || (*operation == Operation::Cut && w.2 - lo <= 0.2 * w.2),
                    _ => false,
                }) {
                    for (i, r, parameter) in own {
                        // On a wall of its own, else from the wall it stands on.
                        let on = wall_of(&walls, axis, r, r);
                        sketch.dimensions[i].name = depths.from(on.as_ref().unwrap_or(&w), r);
                        gone.push(parameter);
                    }
                }
            }
            Op::Extrude { sketch, operation: Operation::Join, .. } => {
                let curves: Vec<&Curve> = sketch.loops.iter().flatten().collect();
                // The wall an arc of it lies on, about the sketch's own origin.
                let wall = sketch.dimensions.iter().filter(|d| d.kind == DimensionKind::Radius && !program::words(&d.name).is_empty()).find_map(|d| {
                    let Curve::Arc { center, radius, .. } = curves.get(d.curve)? else { return None };
                    (center[0].hypot(center[1]) <= 1e-6).then(|| ([0.0; 3], [0.0; 3], *radius, d.name.clone()))
                });
                let Some(w) = wall else { walls.push(Vec::new()); continue };
                let mut sides = Vec::new();
                for (i, c) in curves.iter().enumerate() {
                    if let Some(r) = facing(c)
                        && (r - w.2).abs() > SAME
                        && !sketch.dimensions.iter().any(|d| d.curve == i || d.to == Some(i))
                    {
                        sides.push(Dimension { name: depths.from(&w, r), kind: DimensionKind::Distance, curve: i, to: None, along: None });
                    }
                }
                sketch.dimensions.extend(sides);
            }
            _ => {}
        }
        let values: HashMap<&str, f64> = program.parameters.iter().map(|p| (p.name.as_str(), p.value)).collect();
        let own = walls_of(&program.features[k], &walls, &|e| crate::evaluate::expression(e, &values).ok());
        walls.push(own);
    }
    // The diameters nothing is drawn by any more.
    gone.retain(|n| !uses(program, n));
    program.parameters.retain(|p| !gone.contains(&p.name));
}

/// The wall about `axis` that a feature from radius `lo` to `hi` stands on: one at either end, else
/// one between, a named one first.
fn wall_of(walls: &[Vec<Wall>], axis: &Axis, lo: f64, hi: f64) -> Option<Wall> {
    let about: Vec<&Wall> = walls.iter().flatten().filter(|w| same_axis(w.0, w.1, axis.origin, axis.dir)).collect();
    let at = |r: f64| move |w: &&&Wall| (w.2 - r).abs() <= SAME;
    let end = |w: &&&Wall| at(lo)(w) || at(hi)(w);
    let between = |w: &&&Wall| w.2 > lo && w.2 < hi;
    let first = |f: &dyn Fn(&&&Wall) -> bool| about.iter().filter(|w| f(w)).min_by_key(|w| !named(w)).map(|w| (*w).clone());
    first(&end).or_else(|| first(&between))
}

/// How far a line that faces the sketch's origin is from it: the nearest point lies within the
/// line, clear of its ends.
fn facing(c: &Curve) -> Option<f64> {
    let Curve::Line([a, b]) = c else { return None };
    let u = [b[0] - a[0], b[1] - a[1]];
    let len = u[0].hypot(u[1]);
    let t = -(a[0] * u[0] + a[1] * u[1]) / (len * len);
    let r = (a[0] * u[1] - a[1] * u[0]).abs() / len;
    (len > 1e-6 && t > 0.01 && t < 0.99 && r > SAME).then_some(r)
}

/// Whether any size or dimension of `program` names the parameter.
fn uses(program: &Program, name: &str) -> bool {
    let says = |e: &str| program::words(e).contains(&name);
    program.features.iter().any(|f| {
        let sketches: Vec<&program::Sketch> = match &f.op {
            Op::Extrude { sketch, .. } | Op::Revolve { sketch, .. } => vec![sketch],
            Op::Sweep(sw) => vec![&sw.sketch],
            Op::Loft(l) => l.sections.iter().collect(),
            _ => Vec::new(),
        };
        sketches.iter().any(|s| s.dimensions.iter().any(|d| says(&d.name))) || f.clone().sizes_mut().iter().any(|s| matches!(s, Size::Expr(e) if says(e)))
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;

    /// A program of the features `rest` on a tube 60 across with a 2.5 wall, 50 long about Y.
    fn on_tube(params: &str, rest: &str) -> Program {
        let json = format!(
            r#"{{"schema": "stl-rebuild.program/1", "body_name": "tube", "parameters": [{{"name": "d", "value": 60}}, {{"name": "wall", "value": 2.5}}{params}], "features": [
            {{"id": "Base", "kind": "revolve", "operation": "new", "axis": {{"origin": [0, 0, 0], "dir": [0, 1, 0]}},
              "sketch": {{"plane": {{"world": "XY", "offset": 0}},
                "loops": [[{{"line": [[30, 0], [30, 50]]}}, {{"line": [[30, 50], [27.5, 50]]}}, {{"line": [[27.5, 50], [27.5, 0]]}}, {{"line": [[27.5, 0], [30, 0]]}}]],
                "dimensions": [{{"name": "d / 2", "type": "distance", "curve": 0}}, {{"name": "wall", "type": "distance", "curve": 2, "to": 0}}]}}}}{rest}]}}"#
        );
        Program::from_json(&json).unwrap()
    }

    /// A feature revolved from radius `lo` to `hi`, its diameters named `a` and `b`.
    fn ring(id: &str, operation: &str, turn: &str, (lo, hi): (f64, f64), (a, b): (&str, &str)) -> String {
        format!(
            r#", {{"id": "{id}", "kind": "revolve", "operation": "{operation}", "axis": {{"origin": [0, 0, 0], "dir": [0, 1, 0]}}{turn},
              "sketch": {{"plane": {{"world": "XY", "offset": 0}},
                "loops": [[{{"line": [[{lo}, 40], [{hi}, 40]]}}, {{"line": [[{hi}, 40], [{hi}, 44]]}}, {{"line": [[{hi}, 44], [{lo}, 44]]}}, {{"line": [[{lo}, 44], [{lo}, 40]]}}]],
                "dimensions": [{{"name": "{b} / 2", "type": "distance", "curve": 1}}, {{"name": "{a} / 2", "type": "distance", "curve": 3}}]}}}}"#
        )
    }

    /// The dimensions of feature `k` after [`from_walls`], and the parameters with their values.
    fn followed(mut p: Program, k: usize) -> (Vec<String>, Vec<(String, f64)>) {
        from_walls(&mut p);
        assert_eq!(p.check(), Ok(()));
        let (Op::Revolve { sketch, .. } | Op::Extrude { sketch, .. }) = &p.features[k].op else { panic!() };
        (sketch.dimensions.iter().map(|d| d.name.clone()).collect(), p.parameters.iter().map(|q| (q.name.clone(), q.value)).collect())
    }

    const PART: &str = r#", "angle": 30"#;

    #[test]
    fn a_lug_is_measured_from_its_tubes_wall() {
        let lug = ring("Lug 1", "join", PART, (26.0, 27.5), ("a", "b"));
        let named = r#", {"name": "a", "value": 52}, {"name": "b", "value": 55}"#;
        let (dims, params) = followed(on_tube(named, &lug), 1);
        assert_eq!(dims, ["d / 2 - wall", "d / 2 - wall - lug_1_depth"]);
        assert_eq!(params, [("d".to_string(), 60.0), ("wall".to_string(), 2.5), ("lug_1_depth".to_string(), 1.5)]);
        // A slot through the wall, by the lug's own diameter before: from one face to the other.
        let slot = ring("Slot 1", "cut", PART, (27.5, 30.0), ("b", "d"));
        let (dims, params) = followed(on_tube(named, &format!("{lug}{slot}")), 2);
        assert_eq!(dims, ["d / 2", "d / 2 - wall"]);
        assert_eq!(params.len(), 3);
        // On the tube's outside.
        let outside = ring("Lug 1", "join", PART, (30.0, 32.0), ("d", "b"));
        assert_eq!(followed(on_tube(r#", {"name": "b", "value": 64}"#, &outside), 1).0, ["d / 2 + lug_1_depth", "d / 2"]);
        // A lug about another axis, or clear of every wall, keeps its diameters.
        let aside = lug.replace(r#""origin": [0, 0, 0]"#, r#""origin": [0, 0, 1]"#);
        assert_eq!(followed(on_tube(named, &aside), 1).0, ["b / 2", "a / 2"]);
        let clear = ring("Lug 1", "join", PART, (20.0, 22.0), ("a", "b"));
        assert_eq!(followed(on_tube(r#", {"name": "a", "value": 40}, {"name": "b", "value": 44}"#, &clear), 1).0, ["b / 2", "a / 2"]);
    }

    #[test]
    fn a_shallow_groove_is_measured_from_the_wall_it_crosses() {
        // Drawn as far out of the wall as it goes in: one depth.
        let groove = ring("Revolve 1", "cut", "", (28.8, 31.2), ("a", "b"));
        let (dims, params) = followed(on_tube(r#", {"name": "a", "value": 57.6}, {"name": "b", "value": 62.4}"#, &groove), 1);
        assert_eq!(dims, ["d / 2 + revolve_1_depth", "d / 2 - revolve_1_depth"]);
        assert_eq!(params.last(), Some(&("revolve_1_depth".to_string(), 1.2)));
        // A collar all the way round keeps the diameter a designer gives it.
        let collar = ring("Revolve 1", "join", "", (30.0, 36.0), ("d", "b"));
        assert_eq!(followed(on_tube(r#", {"name": "b", "value": 72}"#, &collar), 1).0, ["b / 2", "d / 2"]);
    }

    #[test]
    fn a_lug_in_a_shelled_tube_is_measured_from_the_shells_inside() {
        let shell = r#", {"id": "Shell", "kind": "shell", "faces": [[0, 50, 0]], "thickness": "t"}"#;
        let lug = ring("Lug 1", "join", PART, (25.5, 27.0), ("a", "b"));
        let mut p = on_tube(r#", {"name": "t", "value": 3}, {"name": "a", "value": 51}, {"name": "b", "value": 54}"#, &format!("{shell}{lug}"));
        assert_eq!(followed(p.clone(), 2).0, ["d / 2 - t", "d / 2 - t - lug_1_depth"]);
        // Nothing names the tube's outside: its number.
        let Op::Revolve { sketch, .. } = &mut p.features[0].op else { panic!() };
        sketch.dimensions.clear();
        assert_eq!(followed(p, 2).0, ["30 - t", "30 - t - lug_1_depth"]);
    }

    #[test]
    fn a_lug_in_a_swept_tubes_end_is_measured_from_its_bore() {
        let json = format!(
            r#"{{"schema": "stl-rebuild.program/1", "body_name": "bend", "parameters": [{{"name": "d", "value": 60}}, {{"name": "wall", "value": 2.5}}, {{"name": "a", "value": 52}}, {{"name": "b", "value": 55}}], "features": [
            {{"id": "Base", "kind": "sweep", "operation": "new", "path": {{"plane": {{"world": "XY", "offset": 0}}, "curves": [{{"line": [[0, 50], [0, 0]]}}]}},
              "sketch": {{"plane": {{"world": "XZ", "offset": 50}}, "loops": [[{{"circle": {{"center": [0, 0], "radius": 30}}}}], [{{"circle": {{"center": [0, 0], "radius": 27.5}}}}]],
                "dimensions": [{{"name": "d", "type": "diameter", "curve": 0}}, {{"name": "d - 2 * wall", "type": "diameter", "curve": 1}}]}}}}{}]}}"#,
            ring("Lug 1", "join", PART, (26.0, 27.5), ("a", "b"))
        );
        assert_eq!(followed(Program::from_json(&json).unwrap(), 1).0, ["d / 2 - wall", "d / 2 - wall - lug_1_depth"]);
    }

    #[test]
    fn a_ribs_far_side_is_measured_from_the_wall_it_stands_on() {
        let x = 899f64.sqrt();
        let rib = format!(
            r#", {{"id": "Boss 1", "kind": "extrude", "operation": "join", "extent": {{"distance": 6, "direction": "positive"}},
              "sketch": {{"plane": {{"world": "XZ", "offset": 0}}, "dimensions": [{{"name": "d / 2", "type": "radius", "curve": 3}}],
                "loops": [[{{"line": [[{x}, -1], [31.5, -1]]}}, {{"line": [[31.5, -1], [31.5, 1]]}}, {{"line": [[31.5, 1], [{x}, 1]]}},
                {{"arc": {{"center": [0, 0], "radius": 30, "start": [{x}, 1], "end": [{x}, -1], "ccw": false}}}}]]}}}}"#
        );
        let (dims, params) = followed(on_tube("", &rib), 1);
        assert_eq!(dims, ["d / 2", "d / 2 + boss_1_depth"]);
        assert_eq!(params.last(), Some(&("boss_1_depth".to_string(), 1.5)));
    }
}
