//! A slope that ends where its wall's outline turns a corner (decision 9-p22.18). A post is drawn
//! from its side, with the slope as an arc in its outline; the wall it stands on is drawn from
//! above. Each outline's places are rounded by themselves, so the slope's top end and the corner
//! beside it come out a few microns apart. The rim that runs up to that corner then ends beside it,
//! and SolidCraft refuses to round it. Here the arc moves by that much, with the cuts turned about it.

use super::world_of;
use crate::geom::{self, V3};
use crate::program::{Curve, Op, Operation, P2, Program, Sketch};

/// How far apart the two ends of one corner can come out: two places, each rounded to a hundredth.
const NEAR: f64 = 0.02;
/// What is one place already.
const SAME: f64 = 1e-7;

/// The sketch's normal in the world.
fn normal(s: &Sketch) -> Option<V3> {
    let o = world_of(&s.plane, [0.0, 0.0])?;
    let (x, y) = (geom::sub(world_of(&s.plane, [1.0, 0.0])?, o), geom::sub(world_of(&s.plane, [0.0, 1.0])?, o));
    geom::unit(geom::cross(x, y))
}

/// The corners of a sketch where an arc and a line meet, in the world.
fn corners(s: &Sketch) -> Vec<V3> {
    let arc = |c: &Curve| matches!(c, Curve::Arc { .. });
    let ends = s.loops.iter().flat_map(|l| l.iter().zip(l.iter().cycle().skip(1)));
    ends.filter(|(a, b)| arc(a) != arc(b)).filter_map(|(a, _)| world_of(&s.plane, a.end())).collect()
}

/// Moves each slope's arc to end at the corner beside it, and the cuts turned about it.
pub(super) fn meet_corners(program: &mut Program) {
    let Some(Op::Extrude { sketch: base, operation: Operation::New, .. }) = program.features.first().map(|f| &f.op) else { return };
    let (Some(up), corners) = (normal(base), corners(base)) else { return };
    for k in 1..program.features.len() {
        let Some(Op::Extrude { sketch, operation: Operation::Join, .. }) = program.features.get(k).map(|f| &f.op) else { continue };
        let Some(n) = normal(sketch).filter(|n| geom::dot(*n, up).abs() < 1e-9) else { continue };
        // The way along the wall, square to both directions.
        let along = geom::cross(up, n);
        let moves = sketch.loops.iter().flatten().find_map(|c| {
            let Curve::Arc { center, start, end, .. } = c else { return None };
            let (at, a, b) = (world_of(&sketch.plane, *center)?, world_of(&sketch.plane, *start)?, world_of(&sketch.plane, *end)?);
            // The slope's top end is the one further from the arc's middle along the wall.
            let off = |p: V3| geom::dot(geom::sub(p, at), along).abs();
            let top = if off(a) > off(b) { a } else { b };
            let gap = |q: &V3| geom::dot(geom::sub(*q, top), along);
            let by = corners.iter().map(gap).min_by(|x, y| x.abs().total_cmp(&y.abs()))?;
            (by.abs() > SAME && by.abs() <= NEAR).then_some((*center, if off(a) > off(b) { *start } else { *end }, at, by))
        });
        let Some((center, top, at, by)) = moves else { continue };
        // `along` in the sketch's own two directions.
        let Some(o) = world_of(&sketch.plane, [0.0, 0.0]) else { continue };
        let own = |d: P2| world_of(&sketch.plane, d).map_or(0.0, |p| geom::dot(geom::sub(p, o), along));
        let way = [own([1.0, 0.0]), own([0.0, 1.0])];
        let Some(axis) = way.iter().position(|w| (w.abs() - 1.0).abs() < 1e-9) else { continue };
        let step = by * way[axis];
        let Some(Op::Extrude { sketch, .. }) = program.features.get_mut(k).map(|f| &mut f.op) else { continue };
        let shift = |p: &mut P2| {
            if [center, top].iter().any(|q| (p[axis] - q[axis]).abs() < 1e-9) {
                p[axis] += step;
            }
        };
        for c in sketch.loops.iter_mut().flatten() {
            match c {
                Curve::Line([a, b]) => [a, b].into_iter().for_each(shift),
                Curve::Arc { center, start, end, .. } => [center, start, end].into_iter().for_each(shift),
                Curve::Circle { center, .. } => shift(center),
            }
        }
        for f in &mut program.features {
            let Op::Revolve { sketch, axis, angle: Some(_), operation: Operation::Cut, .. } = &mut f.op else { continue };
            let away = geom::sub(axis.origin, at);
            if geom::norm(geom::cross(axis.dir, n)) > 1e-9 || geom::norm(geom::sub(away, geom::scale(n, geom::dot(away, n)))) > SAME {
                continue;
            }
            if let crate::program::Plane::Frame { origin, .. } | crate::program::Plane::Moved { origin, .. } = &mut sketch.plane {
                *origin = geom::add(*origin, geom::scale(along, by));
                axis.origin = geom::add(axis.origin, geom::scale(along, by));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slopes_arc_ends_at_the_corner_beside_it_with_its_cuts() {
        // A wall along x whose outline turns at x = 14.146, and a post whose slope ends at 14.142.
        let json = r#"{"schema": "stl-rebuild.program/1", "body_name": "wall", "features": [
            {"id": "Base", "kind": "extrude", "operation": "new", "extent": {"distance": 23, "direction": "positive"},
              "sketch": {"plane": {"world": "XY", "offset": 0}, "loops": [[
                {"line": [[-30, 4], [4, 4]]}, {"arc": {"center": [4, -11], "radius": 15, "start": [4, 4], "end": [14.146, 0.048], "ccw": false}},
                {"line": [[14.146, 0.048], [14.146, -5]]}, {"line": [[14.146, -5], [-30, -5]]}, {"line": [[-30, -5], [-30, 4]]}]]}},
            {"id": "Boss 1", "kind": "extrude", "operation": "join", "extent": {"distance": 8, "direction": "positive"},
              "sketch": {"plane": {"world": "XZ", "offset": 0}, "loops": [[
                {"arc": {"center": [0, -38], "radius": 15, "start": [0, -23], "end": [14.142, -33], "ccw": false}},
                {"line": [[14.142, -33], [20, -33]]}, {"line": [[20, -33], [20, -21]]}, {"line": [[20, -21], [0, -21]]}, {"line": [[0, -21], [0, -23]]}]]}},
            {"id": "Slot 1", "kind": "revolve", "operation": "cut", "angle": 40, "axis": {"origin": [0, 2, 38], "dir": [0, 1, 0]},
              "sketch": {"plane": {"origin": [0, 2, 38], "x_dir": [0, 0, -1], "y_dir": [0, 1, 0]}, "loops": [[
                {"line": [[14, 0], [17, 0]]}, {"line": [[17, 0], [17, 3]]}, {"line": [[17, 3], [14, 3]]}, {"line": [[14, 3], [14, 0]]}]]}}]}"#;
        let mut p = Program::from_json(json).unwrap();
        meet_corners(&mut p);
        let Op::Extrude { sketch, .. } = &p.features[1].op else { panic!("a post") };
        let Curve::Arc { center, start, end, .. } = &sketch.loops[0][0] else { panic!("the slope") };
        let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
        assert!(near(end[0], 14.146) && near(center[0], 0.004) && near(start[0], 0.004), "{sketch:?}");
        // The rest of the outline goes with it, but for the far end.
        assert!(near(sketch.loops[0][1].end()[0], 20.0) && near(sketch.loops[0][3].end()[0], 0.004));
        let Op::Revolve { axis, .. } = &p.features[2].op else { panic!("a cut") };
        assert!(near(axis.origin[0], 0.004) && near(axis.origin[1], 2.0));
        // A slope that ends well short of the corner stays.
        let mut far = Program::from_json(&json.replace("14.142", "14.1")).unwrap();
        let before = far.clone();
        meet_corners(&mut far);
        assert_eq!(far, before);
    }
}
