//! Which way a thread's groove points where it starts (decision 556-p10.1).
//!
//! SolidCraft starts a modelled thread's groove on the frame of the sketched circle that its
//! cylinder was extruded or cut from. On any other face, such as a Hole's or a revolve's, it starts
//! at a fixed angle about the world's axes. An STL's groove can start anywhere.

use std::collections::HashMap;

use crate::geom::{self, V3};
use crate::program::{Curve, Dimension, DimensionKind, Extent, ExtentDirection, Feature, Hole, Op, Operation, P3, Plane, Program, Size, Sketch, ThreadStart, Threaded};

/// The height of a groove's middle where its helix faces round to x, and half its width at the
/// mouth, from the radius and the phase (its height less the helix's climb) of each point of its
/// flanks. Each flank is a line, so that points cut off by a chamfer count as well as its edges.
pub(super) fn middle(points: &[(f64, f64)], pitch: f64, (root, mouth): (f64, f64), tol: f64) -> Option<(f64, f64)> {
    let turn = std::f64::consts::TAU / pitch;
    let floor = points.iter().filter(|p| (p.0 - root).abs() <= 0.2 * (mouth - root).abs());
    let (sin, cos) = floor.fold((0.0, 0.0), |(s, c), p| (s + (p.1 * turn).sin(), c + (p.1 * turn).cos()));
    let about = sin.atan2(cos) / turn;
    // One side's phase at the root and at the mouth: least squares, then without what is off it.
    let side = |up: bool| {
        let mut on: Vec<(f64, f64)> = points.iter().map(|p| ((p.0 - root) / (mouth - root), (p.1 - about + 0.5 * pitch).rem_euclid(pitch) - 0.5 * pitch)).filter(|p| (p.1 > 0.0) == up).collect();
        let mut line = None;
        for near in [0.2 * pitch, 0.1 * pitch, tol, tol] {
            let n = on.len() as f64;
            let (mr, mh) = on.iter().fold((0.0, 0.0), |(r, h), p| (r + p.0 / n, h + p.1 / n));
            let (rr, rh) = on.iter().fold((0.0, 0.0), |(rr, rh), p| (rr + (p.0 - mr).powi(2), rh + (p.0 - mr) * (p.1 - mh)));
            if on.len() < 6 || rr < 1e-3 * n {
                return None;
            }
            let lean = rh / rr;
            let at = move |r: f64| mh + lean * (r - mr);
            on.retain(|p| (p.1 - at(p.0)).abs() <= near);
            line = Some((at(0.0), at(1.0)));
        }
        line
    };
    let ((a, b), (c, d)) = (side(false)?, side(true)?);
    Some((about + 0.25 * (a + b + c + d), 0.5 * (d - b)))
}

/// Where the groove of a thread on any face but a sketched circle's starts, round the axis `d`: the
/// way the axis is counted, and the way out to the groove at the lower end of the thread along it.
/// Measured on SolidCraft 0.77.0, along twelve directions.
fn fixed(d: V3) -> Option<(V3, V3)> {
    let d = if d.iter().find(|c| c.abs() > 1e-6)? < &0.0 { geom::scale(d, -1.0) } else { d };
    let along = |a: V3| geom::unit(geom::cross(d, a)).filter(|_| geom::norm(geom::cross(d, a)) > 1e-6);
    Some((d, along([1.0, 0.0, 0.0]).or_else(|| along([0.0, 1.0, 0.0]))?))
}

/// `v` turned by `angle` about the unit axis `d`.
fn turned(v: V3, d: V3, angle: f64) -> V3 {
    let (sin, cos) = angle.sin_cos();
    let along = geom::scale(d, geom::dot(v, d) * (1.0 - cos));
    geom::add(geom::add(geom::scale(v, cos), geom::scale(geom::cross(d, v), sin)), along)
}

/// The way out to the groove where SolidCraft counts it from: the thread's lower end along `n`, its
/// axis either way, clear of what it stops at there.
fn out_at_lower(t: &Threaded, s: &ThreadStart, n: V3) -> V3 {
    let climbed = if geom::dot(t.dir, n) > 0.0 { s.clear[0] } else { t.length - s.clear[1] };
    let turn = std::f64::consts::TAU * climbed / s.lead;
    let out = turned(s.out, t.dir, if t.left { -turn } else { turn });
    // Square to `n` itself: the axis as read is a hair off it, and a sketch tilted by that hair
    // leaves slivers that the next cut fails on.
    geom::unit(geom::sub(out, geom::scale(n, geom::dot(out, n)))).unwrap_or(out)
}

/// Whether a groove of `t` that starts along `is` instead of `should` is off by more than the
/// tolerance along the axis allows. Of several grooves, any may start there.
fn slips(is: V3, should: V3, (t, s): (&Threaded, &ThreadStart), tol: f64) -> bool {
    let off = s.lead * geom::norm(geom::cross(is, should)).atan2(geom::dot(is, should)) / std::f64::consts::TAU;
    (off - (off / t.pitch).round() * t.pitch).abs() > 0.5 * tol
}

fn plane_of(plane: &Plane, value: &dyn Fn(&Size) -> Option<f64>) -> Option<(V3, V3, V3)> {
    let (origin, x, y, by) = match plane {
        Plane::World { world, offset } => {
            let (_, x, y) = world.axes();
            ([0.0; 3], x, y, value(offset)?)
        }
        Plane::Moved { origin, x_dir, y_dir, offset } => (*origin, *x_dir, *y_dir, value(offset)?),
        Plane::Frame { origin, x_dir, y_dir } => (*origin, *x_dir, *y_dir, 0.0),
    };
    let (x, y) = (geom::unit(x)?, geom::unit(y)?);
    Some((geom::add(origin, geom::scale(geom::cross(x, y), by)), y, geom::cross(x, y)))
}

/// `plane` with its origin at `at` on it and its y along `y`, at the same level.
fn faced(plane: &Plane, at: V3, y: V3, n: V3, value: &dyn Fn(&Size) -> Option<f64>) -> Option<Plane> {
    let x_dir = geom::cross(y, n);
    Some(match plane.offset() {
        Some(offset @ Size::Expr(_)) => Plane::Moved { origin: geom::sub(at, geom::scale(n, value(offset)?)), x_dir, y_dir: y, offset: offset.clone() },
        _ => Plane::Frame { origin: at, x_dir, y_dir: y },
    })
}

/// Whether `p` is on the axis of `t`, within what its place was rounded by.
fn on_axis(t: &Threaded, p: P3) -> bool {
    let q = geom::sub(p, t.from);
    geom::norm(geom::sub(q, geom::scale(t.dir, geom::dot(q, t.dir)))) < 0.02
}

/// The sketch of a circle that `t` is cut into, turned where it must be so that the groove starts
/// where the STL's does; `None` where the feature is no such circle.
fn circle_turned(sketch: &Sketch, t: &Threaded, s: &ThreadStart, radius: f64, tol: f64, value: &dyn Fn(&Size) -> Option<f64>) -> Option<Sketch> {
    let [outline] = sketch.loops.as_slice() else { return None };
    let [Curve::Circle { center, radius: r }] = outline.as_slice() else { return None };
    let (origin, y, n) = plane_of(&sketch.plane, value)?;
    let middle = geom::add(origin, geom::add(geom::scale(geom::cross(y, n), center[0]), geom::scale(y, center[1])));
    let round = |d: &Dimension| matches!(d.kind, DimensionKind::Diameter | DimensionKind::Radius);
    // A middle that a size places stays where that size is measured from.
    let placed = geom::norm([center[0], center[1], 0.0]) > 1e-6 && !(sketch.dimensions.iter().all(round) && sketch.constraints.is_empty());
    if (r - radius).abs() > 0.01 || geom::norm(geom::cross(n, t.dir)) > 1e-6 || !on_axis(t, middle) || placed || !sketch.curves.is_empty() {
        return None;
    }
    let out = out_at_lower(t, s, n);
    if !slips(y, out, (t, s), tol) && sketch.face.is_none() {
        return Some(sketch.clone());
    }
    // Off its face: a sketch on a face takes the face's frame.
    Some(Sketch { plane: faced(&sketch.plane, middle, out, n, value)?, loops: vec![vec![Curve::Circle { center: [0.0, 0.0], radius: *r }]], face: None, ..sketch.clone() })
}

/// A plain hole as the cut of a circle that starts the thread `t` where the STL's does; `None`
/// where the hole is anything more.
fn hole_cut(h: &Hole, t: &Threaded, s: &ThreadStart, radius: f64, value: &dyn Fn(&Size) -> Option<f64>) -> Option<Op> {
    let [at] = h.at.as_slice() else { return None };
    let down = geom::unit(h.direction.unwrap_or([0.0, 0.0, -1.0]))?;
    let plain = h.counterbore.is_none() && h.countersink.is_none() && h.tip_angle.is_none() && h.pattern.is_none() && h.circle.is_none() && h.spacing.is_none();
    if !plain || (0.5 * value(&h.diameter)? - radius).abs() > 1e-3 || geom::norm(geom::cross(down, t.dir)) > 1e-6 || !on_axis(t, *at) {
        return None;
    }
    let n = geom::scale(down, -1.0);
    let out = out_at_lower(t, s, n);
    let plane = match &h.plane {
        Some(p) if plane_of(p, value).is_some_and(|(o, _, up)| geom::dot(up, n) > 1.0 - 1e-9 && geom::dot(geom::sub(*at, o), n).abs() < 1e-3) => faced(p, *at, out, n, value)?,
        _ => Plane::Frame { origin: *at, x_dir: geom::cross(out, n), y_dir: out },
    };
    let mut sketch = Sketch::new(plane, vec![vec![Curve::Circle { center: [0.0, 0.0], radius }]]);
    if let Size::Expr(name) = &h.diameter {
        sketch.dimensions = vec![Dimension { name: name.clone(), kind: DimensionKind::Diameter, curve: 0, to: None, along: None }];
    }
    Some(Op::Extrude { sketch, extent: Extent { distance: h.depth.clone(), direction: ExtentDirection::Negative, ..Extent::default() }, operation: Operation::Cut })
}

/// Turns what each thread of `p` is cut into, so that its groove starts where the STL's does; what
/// SolidCraft starts right stays as it is. For
/// a design placed in the world: the fixed start is on its axes.
///
/// The ids of the shanks that bolts drawn as one revolve were given.
pub(crate) fn as_read(p: &mut Program, tol: f64) -> Vec<String> {
    let sizes: HashMap<String, f64> = p.parameters.iter().map(|q| (q.name.clone(), q.value)).collect();
    let value = |s: &Size| match s {
        Size::Number(v) => Some(*v),
        Size::Expr(e) => crate::evaluate::expression(e, &sizes.iter().map(|(n, v)| (n.as_str(), *v)).collect()).ok(),
    };
    let mut shanks: Vec<(usize, usize, [Op; 2])> = Vec::new();
    let mut redrawn: Vec<(usize, usize, Op)> = Vec::new();
    for (k, f) in p.features.iter().enumerate() {
        let Op::Thread(t @ Threaded { groove: None, start: Some(s), .. }) = &f.op else { continue };
        if fixed(t.dir).is_none_or(|(way, start)| !slips(start, out_at_lower(t, s, way), (t, s), tol)) {
            continue;
        }
        let q = geom::sub(t.face, t.from);
        let radius = geom::norm(geom::sub(q, geom::scale(t.dir, geom::dot(q, t.dir))));
        let made = |f: &Feature| match &f.op {
            Op::Extrude { sketch, extent, operation } if extent.taper.is_none() && extent.twist.is_none() => {
                Some(Op::Extrude { sketch: circle_turned(sketch, t, s, radius, tol, &value)?, extent: extent.clone(), operation: *operation })
            }
            Op::Hole(h) => hole_cut(h, t, s, radius, &value),
            _ => None,
        };
        if let Some((i, op)) = p.features[..k].iter().enumerate().find_map(|(i, f)| Some((i, made(f)?))) {
            redrawn.push((i, k, op));
            continue;
        }
        let bolt = |f: &Feature| {
            let Op::Revolve { sketch, axis, angle: None, symmetric: false, operation: operation @ (Operation::New | Operation::Join) } = &f.op else { return None };
            (geom::norm(geom::cross(geom::unit(axis.dir)?, t.dir)) < 1e-6 && on_axis(t, axis.origin)).then_some(())?;
            let (origin, y, n) = plane_of(&sketch.plane, &value)?;
            super::shank::split(sketch, axis, *operation, (origin, geom::cross(y, n), y), radius, |n| out_at_lower(t, s, n))
        };
        // One bolt has one shank: a second thread on it stays as it is.
        let found = p.features[..k].iter().enumerate().find_map(|(i, f)| Some((i, k, bolt(f)?)));
        shanks.extend(found.filter(|(i, ..)| !shanks.iter().any(|s| s.0 == *i)));
    }
    for k in redrawn.iter().map(|r| r.1).chain(shanks.iter().map(|s| s.1)) {
        if let Op::Thread(Threaded { start: Some(s), .. }) = &mut p.features[k].op {
            s.on_face = true;
        }
    }
    for (i, _, op) in redrawn {
        p.features[i].op = op;
    }
    shanks.sort_by_key(|s| std::cmp::Reverse(s.0));
    let mut ids = Vec::new();
    for (i, _, [head, shank]) in shanks {
        p.features[i].op = head;
        let id = (1..).map(|n| if n == 1 { "Shank".to_string() } else { format!("Shank {n}") }).find(|id| !p.features.iter().any(|f| f.id == *id));
        if let Some(id) = id {
            let made = Feature { id: id.clone(), name: Some(id.clone()), after: Vec::new(), op: shank, explains: None, confidence: p.features[i].confidence };
            p.features.insert(i + 1, made);
            ids.push(id);
        }
    }
    ids
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 20 mm plate with a hole of 5 mm through it at (7, 3), and an M6 thread down it from the
    /// top whose groove starts `turn` degrees round from +Y, counted at the thread's lower end.
    fn plate(turn: f64, spec: &str) -> Program {
        let (sin, cos) = turn.to_radians().sin_cos();
        // 20 mm are 20 whole turns of 1 mm: the groove points the same way at both ends.
        let out = [-sin, cos, 0.0];
        serde_json::from_value(serde_json::json!({
            "schema": "stl-rebuild.program/1", "units": "mm", "body_name": "plate",
            "parameters": [{"name": "hole_diameter", "role": "hole.diameter", "value": 5.0}],
            "features": [
                {"id": "Base", "kind": "extrude", "operation": "new", "extent": {"distance": 20.0, "direction": "positive"},
                 "sketch": {"plane": {"world": "XY", "offset": 0.0}, "loops": [[{"circle": {"center": [0.0, 0.0], "radius": 30.0}}]]}},
                serde_json::from_str::<serde_json::Value>(spec).expect("a feature"),
                {"id": "Thread 1", "kind": "thread", "face": [9.5, 3.0, 10.0], "from": [7.0, 3.0, 20.0], "dir": [0.0, 0.0, -1.0], "length": 20.0,
                 "size": "M6x1", "diameter": 6.0, "pitch": 1.0, "start": {"out": out, "lead": 1.0, "clear": [0.0, 0.0]}},
            ],
        }))
        .expect("a program")
    }

    fn on_face(p: &Program) -> bool {
        matches!(&p.features[2].op, Op::Thread(Threaded { start: Some(s), .. }) if s.on_face)
    }

    const HOLE: &str = r#"{"id": "Hole 1", "kind": "hole", "at": [[7.0, 3.0, 20.0]], "direction": [0.0, 0.0, -1.0], "diameter": "hole_diameter"}"#;

    #[test]
    fn a_hole_whose_thread_starts_elsewhere_is_the_cut_of_a_turned_circle() {
        let mut p = plate(30.0, HOLE);
        as_read(&mut p, 0.05);
        assert!(on_face(&p));
        let Op::Extrude { sketch, extent, operation: Operation::Cut } = &p.features[1].op else { panic!("{:?}", p.features[1].op) };
        let Plane::Frame { origin, y_dir, x_dir } = &sketch.plane else { panic!("{:?}", sketch.plane) };
        assert_eq!((*origin, extent.direction), ([7.0, 3.0, 20.0], ExtentDirection::Negative));
        assert!((y_dir[0] + 0.5).abs() < 1e-9 && (geom::cross(*x_dir, *y_dir)[2] - 1.0).abs() < 1e-9, "{y_dir:?}");
        assert_eq!(sketch.dimensions[0].name, "hole_diameter");
    }

    #[test]
    fn a_hole_that_solidcraft_starts_right_stays_a_hole() {
        // Within half the tolerance along the axis: 5 degrees of a pitch of 1 mm are 0.014 mm.
        for turn in [0.0, 5.0] {
            let mut p = plate(turn, HOLE);
            as_read(&mut p, 0.05);
            assert!(matches!(p.features[1].op, Op::Hole(_)) && !on_face(&p), "{turn}");
        }
    }

    #[test]
    fn an_extruded_circle_turns_with_its_thread() {
        let drawn = r#"{"id": "Cut 1", "kind": "extrude", "operation": "cut", "extent": {"direction": "positive"},
            "sketch": {"plane": {"world": "XY", "offset": 0.0}, "loops": [[{"circle": {"center": [7.0, 3.0], "radius": 2.5}}]]}}"#;
        let mut p = plate(30.0, drawn);
        as_read(&mut p, 0.05);
        assert!(on_face(&p));
        let Op::Extrude { sketch, .. } = &p.features[1].op else { panic!("{:?}", p.features[1].op) };
        let Plane::Frame { origin, y_dir, .. } = &sketch.plane else { panic!("{:?}", sketch.plane) };
        let mut right = plate(0.0, drawn);
        as_read(&mut right, 0.05);
        assert_eq!(right.features, plate(0.0, drawn).features);
        assert!(*origin == [7.0, 3.0, 0.0] && (y_dir[0] + 0.5).abs() < 1e-9, "{:?}", sketch.plane);
        assert_eq!(sketch.loops, vec![vec![Curve::Circle { center: [0.0, 0.0], radius: 2.5 }]]);
    }

    /// A bolt as one revolve: a head of 14 by 5 mm and an M8 shank, 30 mm in all, down from the
    /// origin or up, its thread starting `turn` degrees round from +Y at its lower end.
    fn screw(turn: f64, up: bool) -> Program {
        let k = if up { 1.0 } else { -1.0 };
        let (sin, cos) = turn.to_radians().sin_cos();
        // The y of a sketch on XZ is down.
        let outline = [[0.0, 0.0], [7.0, 0.0], [7.0, -5.0 * k], [4.0, -5.0 * k], [4.0, -30.0 * k], [0.0, -30.0 * k]];
        let lines: Vec<serde_json::Value> = (0..6).map(|i| serde_json::json!({"line": [outline[i], outline[(i + 1) % 6]]})).collect();
        serde_json::from_value(serde_json::json!({
            "schema": "stl-rebuild.program/1", "units": "mm", "body_name": "screw",
            "parameters": [{"name": "base_diameter", "role": "profile.diameter", "value": 14.0}, {"name": "base_length", "role": "profile.length", "value": 30.0},
                {"name": "base_length_2", "role": "profile.length", "value": 5.0}],
            "features": [
                {"id": "Base", "kind": "revolve", "operation": "new", "axis": {"origin": [0.0, 0.0, 0.0], "dir": [0.0, 0.0, 1.0]},
                 "sketch": {"plane": {"world": "XZ", "offset": 0.0}, "loops": [lines], "dimensions": [
                    {"curve": 1, "name": "base_diameter / 2", "type": "distance"}, {"curve": 5, "name": "base_length", "type": "length"},
                    {"curve": 1, "name": "base_length_2", "type": "length"}, {"curve": 3, "name": "4", "type": "distance"}]}},
                {"id": "Thread 1", "kind": "thread", "face": [4.0, 0.0, 17.5 * k], "from": [0.0, 0.0, 30.0 * k], "dir": [0.0, 0.0, -k], "length": 25.0,
                 "size": "M8x1.25", "diameter": 8.0, "pitch": 1.25, "start": {"out": [-sin, cos, 0.0], "lead": 1.25, "clear": [0.0, 0.0]}},
            ],
        }))
        .expect("a program")
    }

    #[test]
    fn a_bolt_whose_thread_starts_elsewhere_is_a_head_and_a_shank() {
        for up in [true, false] {
            let mut p = screw(30.0, up);
            assert_eq!(as_read(&mut p, 0.05), ["Shank"]);
            assert_eq!(p.features.iter().map(|f| f.id.as_str()).collect::<Vec<_>>(), ["Base", "Shank", "Thread 1"]);
            let sized = |i: usize| {
                let Op::Extrude { sketch, extent, operation } = &p.features[i].op else { panic!("{:?}", p.features[i].op) };
                (sketch, extent.distance.clone(), *operation)
            };
            let (head, tall, new) = sized(0);
            assert_eq!((head.dimensions[0].name.as_str(), tall, new), ("base_diameter", Some(Size::Expr("base_length_2".into())), Operation::New));
            let (shank, long, join) = sized(1);
            assert_eq!((shank.dimensions[0].name.as_str(), long, join), ("8", Some(Size::Expr("base_length - base_length_2".into())), Operation::Join));
            // It stands on the head, and its y is where the groove starts.
            let Plane::Moved { origin, x_dir, y_dir, offset } = &shank.plane else { panic!("{:?}", shank.plane) };
            assert_eq!((geom::norm(*origin), offset), (0.0, &Size::Expr("base_length_2".into())));
            assert!((geom::cross(*x_dir, *y_dir)[2] - if up { 1.0 } else { -1.0 }).abs() < 1e-9);
            assert!(geom::norm(geom::sub(*y_dir, [-0.5, 0.75f64.sqrt(), 0.0])) < 1e-6, "{y_dir:?}");
            assert!(matches!(&p.features[2].op, Op::Thread(Threaded { start: Some(s), .. }) if s.on_face));
        }
    }

    #[test]
    fn a_bolt_that_solidcraft_starts_right_stays_one_revolve() {
        let mut p = screw(0.0, true);
        assert!(as_read(&mut p, 0.05).is_empty());
        assert_eq!(p.features, screw(0.0, true).features);
    }

    #[test]
    fn a_grooves_middle_is_read_from_its_flanks() {
        // Flanks from 0.1 at the root to 0.4 at the mouth either side of 0.3, one with fewer points
        // near its mouth, as a chamfer leaves them, and a few of the crest between two turns.
        let side = |way: f64, upto: usize| (0..=upto).map(move |k| (4.0 + 0.1 * k as f64, 0.3 + way * (0.1 + 0.03 * k as f64)));
        let points: Vec<(f64, f64)> = side(-1.0, 10).chain(side(1.0, 7)).chain([(5.0, 0.79), (5.0, 0.80)]).collect();
        let (at, half) = middle(&points, 1.0, (4.0, 5.0), 0.02).expect("a groove");
        assert!((at - 0.3).abs() < 0.01 && (half - 0.4).abs() < 0.01, "{at} {half}");
    }

    #[test]
    fn the_fixed_start_is_on_the_axis_crossed_with_x() {
        // Each as measured on SolidCraft 0.77.0.
        let h = 0.5f64.sqrt();
        for (d, out) in [([0.0, 0.0, -1.0], [0.0, 1.0, 0.0]), ([-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]), ([0.0, 1.0, 0.0], [0.0, 0.0, -1.0]), ([h, 0.0, -h], [0.0, -1.0, 0.0]), ([0.0, -h, h], [0.0, -h, -h])] {
            let (_, o) = fixed(d).expect("an axis");
            assert!(geom::norm(geom::sub(o, out)) < 1e-9, "{d:?}: {o:?}");
        }
    }
}
