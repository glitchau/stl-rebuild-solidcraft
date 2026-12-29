//! Corners drawn in the outline (issue #541). A foot that leans out has its corners in its sketch: a
//! Fillet can't follow its slope. What is drawn about the same corners, the bin on that foot and the
//! room in the bin, then has them in its sketch too, and no Fillet that loses its edges when a size
//! changes.

use super::Tree;
use super::follow::{key_of, uses};
use crate::geom::{self, V3};
use crate::program::{Constraint, Curve, DimensionKind, EdgeRef, Op, Operation, Parameter, Plane, Program, Size, Sketch, WorldPlane};

/// How near two corners are to be one.
const SAME: f64 = 2e-3;

/// A rectangle with its corners, or a plain one: which way it is seen, its corners' middles (a
/// plain one's corners) and its sides' places along x and y.
struct Outline {
    world: WorldPlane,
    round: bool,
    corners: Vec<[f64; 2]>,
}

fn outline(sketch: &Sketch) -> Option<Outline> {
    let (Plane::World { world, .. }, [curves]) = (&sketch.plane, &sketch.loops[..]) else { return None };
    let lines = curves.iter().filter(|c| matches!(c, Curve::Line([a, b]) if (a[0] - b[0]).abs() <= 1e-6 || (a[1] - b[1]).abs() <= 1e-6)).count();
    let arcs: Vec<[f64; 2]> = curves.iter().filter_map(|c| if let Curve::Arc { center, .. } = c { Some(*center) } else { None }).collect();
    if lines != 4 || lines + arcs.len() != curves.len() || !matches!(arcs.len(), 0 | 4) {
        return None;
    }
    let round = !arcs.is_empty();
    Some(Outline { world: *world, round, corners: if round { arcs } else { curves.iter().map(Curve::end).collect() } })
}

/// The corners of each rectangle that share their middles with a leaning outline's are drawn in its
/// sketch, not made by a Fillet (decision 541-p4.1).
pub(super) fn drawn(t: &mut Tree) {
    let leaning: Vec<Outline> = (t.program.features.iter())
        .filter_map(|f| if let Op::Extrude { sketch, extent, .. } = &f.op { extent.taper.as_ref().and_then(|_| outline(sketch)).filter(|o| o.round) } else { None })
        .collect();
    let mut at = 0;
    while !leaning.is_empty() && at < t.program.features.len() {
        if !draw(&mut t.program, at, &leaning) {
            at += 1;
            continue;
        }
        let gone = t.program.features.remove(at).id;
        t.kinds.retain(|k| k.0 != gone);
    }
}

/// The Fillet at `at` drawn into the sketch of the extrude whose four corners it rounds.
fn draw(program: &mut Program, at: usize, leaning: &[Outline]) -> bool {
    let (before, rest) = program.features.split_at_mut(at);
    let Some((fillet, after)) = rest.split_first() else { return false };
    let Op::Fillet(round) = &fillet.op else { return false };
    let Size::Expr(name) = &round.radius else { return false };
    let plain = round.edges.len() == 4 && round.radius2.is_none() && round.setbacks.is_empty();
    let Some(r) = program.parameters.iter().find(|p| p.name == *name).map(|p| p.value) else { return false };
    if !plain || after.iter().any(|f| f.after.contains(&fillet.id)) {
        return false;
    }
    let near = |a: &[f64; 2], b: &[f64; 2]| (a[0] - b[0]).abs() <= SAME && (a[1] - b[1]).abs() <= SAME;
    for f in before.iter_mut().rev() {
        let Op::Extrude { sketch, extent, .. } = &mut f.op else { continue };
        let Some(own) = outline(sketch).filter(|o| !o.round && extent.taper.is_none()) else { continue };
        let (_, x, y) = own.world.axes();
        let edges: Vec<[f64; 2]> = round.edges.iter().filter_map(|e| if let EdgeRef::Point(p) = e { Some(flat(*p, x, y)) } else { None }).collect();
        if !own.corners.iter().all(|c| edges.iter().any(|e| near(c, e))) {
            continue;
        }
        let Some((curves, middles)) = rounded(&sketch.loops[0], r) else { return false };
        if !leaning.iter().any(|l| l.world == own.world && middles.iter().all(|m| l.corners.iter().any(|c| near(m, c)))) {
            return false;
        }
        let Some(sized) = resized(sketch) else { return false };
        let radius = key_of(f, "corner_radius");
        if program.parameters.iter().any(|p| p.name == radius) {
            return false;
        }
        let Op::Extrude { sketch, .. } = &mut f.op else { return false };
        *sketch = sized;
        sketch.loops = vec![curves];
        sketch.dimensions.push(crate::program::Dimension { name: name.clone(), kind: DimensionKind::Radius, curve: 1, to: None, along: None });
        sketch.constraints.extend([3, 5, 7].map(|a| Constraint::Equal([1, a])));
        if let (Some(own), Some(more)) = (&mut f.explains, &fillet.explains) {
            own.faces.extend(&more.faces);
            own.faces.sort_unstable();
            own.area_mm2 = ((own.area_mm2 + more.area_mm2) * 100.0).round() / 100.0;
        }
        // Beside the sketch's other sizes.
        let last = sketch.dimensions.iter().rev().skip(1).find_map(|d| program.parameters.iter().position(|p| p.name == d.name));
        let name = name.clone();
        if let (Some(from), Some(last)) = (program.parameters.iter().position(|p| p.name == name), last)
            && last < from
        {
            program.parameters[last + 1..=from].rotate_right(1);
        }
        program.rename_parameter(&name, &radius);
        return true;
    }
    false
}

fn flat(p: V3, x: V3, y: V3) -> [f64; 2] {
    [geom::dot(p, x), geom::dot(p, y)]
}

/// The rectangle `curves` with its corners rounded by `r`: each side, then the round at its end. And
/// the rounds' middles.
fn rounded(curves: &[Curve], r: f64) -> Option<(Vec<Curve>, Vec<[f64; 2]>)> {
    let sides: Vec<([f64; 2], [f64; 2], [f64; 2])> = curves.iter().map(|c| {
        let (a, b) = (c.start(), c.end());
        let len = (b[0] - a[0]).hypot(b[1] - a[1]);
        (len > 2.0 * r).then(|| (a, b, [(b[0] - a[0]) / len, (b[1] - a[1]) / len]))
    }).collect::<Option<_>>()?;
    let (mut out, mut middles) = (Vec::new(), Vec::new());
    for (i, &(a, b, d)) in sides.iter().enumerate() {
        let e = sides[(i + 1) % 4].2;
        let along = |p: [f64; 2], d: [f64; 2], by: f64| [super::round6(p[0] + by * d[0]), super::round6(p[1] + by * d[1])];
        let (start, end) = (along(b, d, -r), along(b, e, r));
        let center = along(start, e, r);
        out.push(Curve::Line([along(a, d, r), start]));
        out.push(Curve::Arc { center, radius: r, start, end, ccw: d[0] * e[1] - d[1] * e[0] > 0.0 });
        middles.push(center);
    }
    Some((out, middles))
}

/// A rectangle's sketch with its sizes and symmetry on the same sides of the rounded outline: a side
/// is now as long as the two beside it are apart. `None` where it has others.
fn resized(sketch: &Sketch) -> Option<Sketch> {
    let mut out = sketch.clone();
    for d in &mut out.dimensions {
        if d.kind != DimensionKind::Length || d.along.is_some() {
            return None;
        }
        (d.kind, d.to, d.curve) = (DimensionKind::Distance, Some(2 * ((d.curve + 3) % 4)), 2 * ((d.curve + 1) % 4));
    }
    for c in &mut out.constraints {
        let Constraint::Symmetric { curves, .. } = c else { return None };
        *curves = curves.map(|k| 2 * k);
    }
    Some(out)
}

/// A room as wide as what it is cut into, but for a thin wall, is sized by that wall (decision
/// 541-p4.2): a tenth more of a size of its own would take it out through the side. So are its
/// corners, where they are about the same middles.
pub(super) fn rooms_follow(program: &mut Program) {
    for k in 1..program.features.len() {
        let value = |e: &str| crate::evaluate::expression(e, &program.parameters.iter().map(|p| (p.name.as_str(), p.value)).collect()).ok();
        let (before, rest) = program.features.split_at(k);
        let Op::Extrude { sketch, operation: Operation::Cut, .. } = &rest[0].op else { continue };
        let Some((room, own)) = outline(sketch).zip(sizes(sketch)) else { continue };
        let found = before.iter().rev().find_map(|f| {
            let Op::Extrude { sketch: s, extent, operation: Operation::New | Operation::Join } = &f.op else { return None };
            let body = outline(s).filter(|b| extent.taper.is_none() && b.world == room.world && b.round == room.round)?;
            let of = sizes(s)?;
            // Both about the origin, their corners about the same middles.
            let one = !room.round || room.corners.iter().all(|c| body.corners.iter().any(|b| (c[0] - b[0]).abs() <= SAME && (c[1] - b[1]).abs() <= SAME));
            let walls: Vec<f64> = own.iter().zip(&of).map(|(a, b)| Some((value(&b.0)? - value(&a.0)?) / b.1)).collect::<Option<_>>()?;
            let wall = walls[0];
            let thin = wall > SAME && walls.iter().all(|w| (w - wall).abs() <= SAME) && own.iter().zip(&of).take(2).any(|(a, b)| value(&a.0).zip(value(&b.0)).is_some_and(|(a, b)| 1.1 * a >= b));
            (one && thin && own.len() == of.len()).then_some((of, wall))
        });
        let Some((of, wall)) = found else { continue };
        let own: Vec<String> = own.into_iter().map(|x| x.0).collect();
        // Only sizes of its own, each a name.
        if own.iter().any(|n| !program.parameters.iter().any(|p| p.name == *n)) {
            continue;
        }
        let name = key_of(&program.features[k], "wall");
        let Some(first) = program.parameters.iter().position(|p| own.contains(&p.name)) else { continue };
        let value = crate::profile::typed(wall, SAME);
        program.parameters.insert(first, Parameter { name: name.clone(), value, role: "profile.wall".to_string(), ..program.parameters[first].clone() });
        if let Op::Extrude { sketch, .. } = &mut program.features[k].op {
            for d in &mut sketch.dimensions {
                if let Some(i) = own.iter().position(|n| *n == d.name) {
                    let (by, times) = &of[i];
                    d.name = if *times == 1.0 { format!("{by} - {name}") } else { format!("{by} - 2 * {name}") };
                }
            }
        }
        for n in &own {
            if !uses(program, n) {
                program.parameters.retain(|p| p.name != *n);
            }
        }
    }
}

/// A rectangle's sizes centred on the sketch's origin: along x, along y and its corners' radius, each
/// with how many walls it is wider than a room in it.
fn sizes(sketch: &Sketch) -> Option<Vec<(String, f64)>> {
    let centred = sketch.constraints.iter().filter(|c| matches!(c, Constraint::Symmetric { .. })).count() == 2;
    let curves = sketch.loops.first()?;
    let (mut x, mut y, mut r) = (None, None, None);
    for d in &sketch.dimensions {
        let Some(Curve::Line([a, b])) = curves.get(d.curve) else {
            r = (d.kind == DimensionKind::Radius).then(|| (d.name.clone(), 1.0));
            continue;
        };
        // A side's length is its own way, and the distance between two the other.
        let along_x = (a[1] - b[1]).abs() <= 1e-6;
        let at = if along_x == (d.kind == DimensionKind::Length) { &mut x } else { &mut y };
        *at = Some((d.name.clone(), 2.0));
    }
    centred.then(|| Some([x?, y?].into_iter().chain(r).collect())).flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn program(cut: f64) -> Program {
        let half = cut / 2.0;
        let text = format!(
            r#"{{"schema": "{}", "units": "mm", "body_name": "Bin", "parameters": [
                {{"name": "base_length", "value": 40}}, {{"name": "base_width", "value": 40}}, {{"name": "base_height", "value": 20}},
                {{"name": "fillet_1_radius", "value": 4}}, {{"name": "boss_1_corner_radius", "value": 4}}, {{"name": "boss_1_height", "value": 2}},
                {{"name": "pocket_1_length", "value": {cut}}}, {{"name": "pocket_1_width", "value": {cut}}}, {{"name": "pocket_1_depth", "value": 15}}],
              "features": [
                {{"id": "Base", "kind": "extrude", "operation": "new", "extent": {{"distance": "base_height", "direction": "positive"}}, "sketch": {}}},
                {{"id": "Fillet 1", "kind": "fillet", "radius": "fillet_1_radius", "edges": [{{"point": [20, 20, 9]}}, {{"point": [-20, 20, 9]}}, {{"point": [-20, -20, 9]}}, {{"point": [20, -20, 9]}}]}},
                {{"id": "Pocket 1", "kind": "extrude", "operation": "cut", "extent": {{"distance": "pocket_1_depth", "direction": "negative"}}, "sketch": {}}}]}}"#,
            crate::program::SCHEMA,
            square(20.0, 0, "base"),
            square(half, 20, "pocket_1"),
        );
        serde_json::from_str(&text).expect("a program")
    }

    fn square(h: f64, up: i32, key: &str) -> String {
        format!(
            r#"{{"plane": {{"world": "XY", "offset": {up}}}, "loops": [[{{"line": [[{h}, -{h}], [{h}, {h}]]}}, {{"line": [[{h}, {h}], [-{h}, {h}]]}}, {{"line": [[-{h}, {h}], [-{h}, -{h}]]}}, {{"line": [[-{h}, -{h}], [{h}, -{h}]]}}]],
               "dimensions": [{{"name": "{key}_length", "type": "length", "curve": 1}}, {{"name": "{key}_width", "type": "length", "curve": 0}}],
               "constraints": [{{"symmetric": {{"curves": [0, 2], "about": "y_axis"}}}}, {{"symmetric": {{"curves": [1, 3], "about": "x_axis"}}}}]}}"#
        )
    }

    fn sketch<'a>(p: &'a Program, id: &str) -> &'a Sketch {
        p.features.iter().find_map(|f| if let (true, Op::Extrude { sketch, .. }) = (f.id == id, &f.op) { Some(sketch) } else { None }).expect("its sketch")
    }

    #[test]
    fn corners_about_a_leaning_outlines_are_drawn_with_it() {
        let mut p = program(30.0);
        let leaning = |at: f64| vec![Outline { world: WorldPlane::XY, round: true, corners: vec![[at, at], [-at, at], [-at, -at], [at, -at]] }];
        // About other middles they stay a Fillet.
        assert!(!draw(&mut p, 1, &leaning(17.0)));
        assert!(draw(&mut p, 1, &leaning(16.0)));
        let s = sketch(&p, "Base");
        assert_eq!(outline(s).map(|o| o.round), Some(true));
        assert_eq!(s.dimensions.iter().map(|d| (d.name.as_str(), d.curve, d.to)).collect::<Vec<_>>(), [("base_length", 4, Some(0)), ("base_width", 2, Some(6)), ("base_corner_radius", 1, None)]);
        assert!(p.parameters.iter().any(|q| q.name == "base_corner_radius") && p.parameters.iter().all(|q| q.name != "fillet_1_radius"));
    }

    #[test]
    fn a_room_in_a_thin_wall_is_sized_by_the_wall() {
        let names = |cut: f64| {
            let mut p = program(cut);
            rooms_follow(&mut p);
            let dims: Vec<String> = sketch(&p, "Pocket 1").dimensions.iter().map(|d| d.name.clone()).collect();
            (dims, p.parameters.iter().find(|q| q.name == "pocket_1_wall").map(|q| q.value), p.parameters.len())
        };
        assert_eq!(names(37.6), (vec!["base_length - 2 * pocket_1_wall".to_string(), "base_width - 2 * pocket_1_wall".to_string()], Some(1.2), 8));
        // One that has room to grow keeps its own sizes.
        assert_eq!(names(30.0), (vec!["pocket_1_length".to_string(), "pocket_1_width".to_string()], None, 9));
    }
}
