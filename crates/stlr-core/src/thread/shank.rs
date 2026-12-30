//! A bolt drawn as one revolve, as a head and a shank: two extruded circles (decision 556-p12.1).
//!
//! SolidCraft starts the thread on a revolve at a fixed angle, and on an extruded circle on the
//! frame of its sketch. So where the fixed start is wrong, the shank gets a circle of its own.

use crate::geom::{self, V3};
use crate::profile::P2;
use crate::program::{Axis, Curve, Dimension, DimensionKind, Extent, ExtentDirection, Op, Operation, Plane, Size, Sketch, WorldPlane};

/// The head and the shank of a stepped bolt: each its radius and what sizes its diameter, and the
/// lengths of both.
struct Bolt {
    /// The outer end of the head, on the axis, and the way from there to the shank's tip.
    end: V3,
    dir: V3,
    radii: [f64; 2],
    across: [String; 2],
    long: [Size; 2],
}

/// The revolved outline of a head and a shank of radius `radius`: a step, drawn from the axis.
fn bolt(sketch: &Sketch, axis: &Axis, (origin, x, y): (V3, V3, V3), radius: f64) -> Option<Bolt> {
    let [outline] = sketch.loops.as_slice() else { return None };
    let dir = geom::unit(axis.dir)?;
    let at = |q: P2| {
        let p = geom::sub(geom::add(origin, geom::add(geom::scale(x, q[0]), geom::scale(y, q[1]))), axis.origin);
        let h = geom::dot(p, dir);
        (geom::norm(geom::sub(p, geom::scale(dir, h))), h)
    };
    let lines: Vec<[(f64, f64); 2]> = outline.iter().map(|c| if let Curve::Line(ends) = c { Some(ends.map(at)) } else { None }).collect::<Option<_>>()?;
    if lines.len() != 6 || !sketch.curves.is_empty() || !sketch.constraints.is_empty() {
        return None;
    }
    let same = |a: f64, b: f64| (a - b).abs() < 1e-6;
    // Along the axis, and its two walls: three lines square to the three that join them.
    let level: Vec<(usize, f64, [f64; 2])> = lines.iter().enumerate().filter(|(_, l)| same(l[0].0, l[1].0)).map(|(i, l)| (i, l[0].0, [l[0].1.min(l[1].1), l[0].1.max(l[1].1)])).collect();
    if level.len() != 3 || lines.iter().filter(|l| same(l[0].1, l[1].1)).count() != 3 {
        return None;
    }
    let on = level.iter().find(|l| same(l.1, 0.0))?;
    // A size drawn to 0.01 mm, against the radius as read.
    let shank = level.iter().find(|l| (l.1 - radius).abs() < 0.01)?;
    let head = level.iter().find(|l| l.0 != on.0 && l.0 != shank.0)?;
    // The head at one end and the shank at the other.
    let up = same(head.2[1], shank.2[0]);
    if !up && !same(head.2[0], shank.2[1]) {
        return None;
    }
    // What sizes a line's length, or its distance from the axis.
    let named = |i: usize, kind: DimensionKind| sketch.dimensions.iter().find(|d| d.curve == i && d.kind == kind && d.to.is_none()).map(|d| d.name.clone());
    let across = |i: usize, r: f64| {
        let half = named(i, DimensionKind::Distance);
        half.and_then(|n| n.strip_suffix(" / 2").filter(|n| n.chars().all(|c| c.is_alphanumeric() || c == '_')).map(String::from)).unwrap_or_else(|| typed(2.0 * r))
    };
    let run = |l: &(usize, f64, [f64; 2])| (named(l.0, DimensionKind::Length), l.2[1] - l.2[0]);
    let (all, h, s) = (run(on).0, run(head), run(shank));
    let size = |(own, long): &(Option<String>, f64), other: &(Option<String>, f64)| match (own, &all) {
        (Some(n), _) => sized(n),
        (None, Some(all)) => Size::Expr(format!("{all} - {}", other.0.clone().map_or_else(|| typed(other.1), |n| if n.contains(' ') { format!("({n})") } else { n }))),
        (None, None) => Size::Number(*long),
    };
    Some(Bolt {
        end: geom::add(axis.origin, geom::scale(dir, if up { head.2[0] } else { head.2[1] })),
        dir: if up { dir } else { geom::scale(dir, -1.0) },
        radii: [head.1, shank.1],
        across: [across(head.0, head.1), across(shank.0, shank.1)],
        long: [size(&h, &s), size(&s, &h)],
    })
}

/// `v` as a person types it.
fn typed(v: f64) -> String {
    format!("{}", (v * 1e6).round() / 1e6)
}

fn sized(name: &str) -> Size {
    name.parse().map_or_else(|_| Size::Expr(name.to_string()), Size::Number)
}

/// The revolve of a bolt as its head and its shank, the shank's circle with its y along `out` of
/// the way it is extruded.
pub(super) fn split(sketch: &Sketch, axis: &Axis, operation: Operation, frame: (V3, V3, V3), radius: f64, out: impl Fn(V3) -> V3) -> Option<[Op; 2]> {
    let b = bolt(sketch, axis, frame, radius)?;
    let out = out(b.dir);
    let circle = |plane: Plane, k: usize, operation: Operation| {
        let mut s = Sketch::new(plane, vec![vec![Curve::Circle { center: [0.0, 0.0], radius: b.radii[k] }]]);
        s.dimensions = vec![Dimension { name: b.across[k].clone(), kind: DimensionKind::Diameter, curve: 0, to: None, along: None }];
        Op::Extrude { sketch: s, extent: Extent { distance: Some(b.long[k].clone()), direction: ExtentDirection::Positive, ..Extent::default() }, operation }
    };
    let (x, y) = [WorldPlane::XY, WorldPlane::XZ, WorldPlane::YZ].iter().map(|w| w.axes()).find(|w| geom::dot(w.0, b.dir) > 1.0 - 1e-9).map_or_else(|| geom::frame(b.dir), |w| (w.1, w.2));
    let head = circle(Plane::Frame { origin: b.end, x_dir: x, y_dir: y }, 0, operation);
    // The shank stands on the head, however thick that gets.
    let shank = circle(Plane::Moved { origin: b.end, x_dir: geom::cross(out, b.dir), y_dir: out, offset: b.long[0].clone() }, 1, Operation::Join);
    Some([head, shank])
}
