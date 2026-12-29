//! Helical tracks as features (decision 440-p2.1): each group of alike ones is one Coil cut with its
//! width, depth, pitch and height, and a pattern round the axis.

use super::{Tree, add_param, follow, round6};
use crate::fit::circle_fit;
use crate::geom::{self, V3};
use crate::helix::Track;
use crate::profile::{self, P2};
use crate::program::{self, Constraint, Curve, Dimension, DimensionKind, Feature, Op, Operation, Pattern, Plane, Size, SketchAxis, Unit};
use std::f64::consts::TAU;

/// Adds `tracks` to `t`, cut last, so that each can be suppressed while the rest is edited.
pub(super) fn track_features(t: &mut Tree, tracks: &[Track], tol: f64) {
    if t.program.features.is_empty() {
        return;
    }
    let mut left: Vec<&Track> = tracks.iter().collect();
    let mut k = 0;
    while !left.is_empty() {
        let first = left.remove(0);
        let mut count = 1;
        // As many as go round evenly from the first.
        for n in (2..=left.len() + 1).rev() {
            let turned = |i: usize, o: &Track| alike(first, o, tol) && geom::norm(geom::sub(o.out, crate::evaluate::rotate(first.out, [0.0; 3], first.motion.dir, TAU * i as f64 / n as f64))) * first.mouth <= tol;
            if (1..n).all(|i| left.iter().any(|o| turned(i, o))) {
                left.retain(|o| !(1..n).any(|i| turned(i, o)));
                count = n;
                break;
            }
        }
        k += 1;
        let id = format!("Track {k}");
        let (op, axis) = cut(t, first, if k == 1 { "track".to_string() } else { format!("track_{k}") }, tol);
        let feature = |id: &str, op: Op| Feature { id: id.to_string(), name: Some(id.to_string()), after: Vec::new(), op, explains: None, confidence: 1.0 };
        t.program.features.push(feature(&id, op));
        t.kinds.push((id.clone(), "coil"));
        if count > 1 {
            let pattern = Pattern::Circular { axis, count: count as u32, angle: None, counted: None };
            let name = format!("{id} pattern");
            t.program.features.push(feature(&name, Op::Pattern(program::Copies { features: vec![id], pattern })));
            t.kinds.push((name, "pattern"));
        }
    }
}

/// Whether two tracks are one, turned about their axis.
fn alike(a: &Track, b: &Track, tol: f64) -> bool {
    let near = |p: f64, q: f64| (p - q).abs() <= tol;
    let size = |t: &Track| {
        let h = |t: &Track| t.section.iter().map(|q| q[1]).fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| (l.min(v), h.max(v)));
        let deep = t.section.iter().map(|q| (q[0] - t.mouth).abs()).fold(0.0, f64::max);
        (h(t).1 - h(t).0, deep)
    };
    let ((wa, da), (wb, db)) = (size(a), size(b));
    a.internal == b.internal
        && geom::norm(geom::sub(a.motion.origin, b.motion.origin)) <= tol
        && geom::dot(a.motion.dir, b.motion.dir) > 1.0 - 1e-6
        && near(a.motion.lead * a.turns, b.motion.lead * b.turns)
        && near(a.turns * a.mouth, b.turns * b.mouth)
        && near(a.first, b.first)
        && near(a.mouth, b.mouth)
        && near(wa, wb)
        && near(da, db)
}

/// The Coil that cuts `track`, its sizes named from `key`, and its axis.
fn cut(t: &mut Tree, track: &Track, key: String, tol: f64) -> (Op, program::Axis) {
    // From its lower end: a left hand goes up as its turns go back.
    let m = &track.motion;
    let left = m.lead < 0.0;
    let (first, out) = if left { (track.first + m.lead * track.turns, crate::evaluate::rotate(track.out, [0.0; 3], m.dir, TAU * track.turns)) } else { (track.first, track.out) };
    let round = |p: V3| p.map(|v| round6(profile::snap(v, 0.002)));
    let origin = geom::add(m.origin, geom::scale(m.dir, first));
    let aligned = m.dir.iter().any(|v| v.abs() > 1.0 - 1e-9);
    let origin = if aligned { round(origin) } else { origin.map(round6) };
    let out = geom::unit(out.map(|v| if v.abs() < 2e-3 / track.mouth.max(1.0) { 0.0 } else { v })).unwrap_or(out);
    let (pitch, height) = (m.lead.abs(), m.lead.abs() * track.turns);
    let by = follow::wall_name(&t.program, (origin, m.dir), track.mouth);
    let params = &mut t.program.parameters;
    let mouth = profile::snap(track.mouth, 0.2 * tol);
    let way = if track.internal { -1.0 } else { 1.0 };
    let mut size = |name: &str, v: f64| add_param(params, format!("{key}_{name}"), v, &format!("track.{name}"), if name == "angle" { Unit::Deg } else { Unit::Mm });
    let mut sketch = drawn(&track.section, (mouth, way, by.as_deref()), pitch, tol, &mut size);
    sketch.plane = Plane::Frame { origin, x_dir: out.map(round6), y_dir: m.dir };
    // As far as the last end moves by less than the tolerance.
    let pitch = Size::Expr(size("pitch", profile::snap(pitch, 0.2 * tol / track.turns.max(1.0))));
    let height = if track.open == [false; 2] { Size::Expr(size("height", profile::snap(height, 0.2 * tol))) } else { Size::Number(round6(height)) };
    (Op::Coil(program::Coiled { sketch, pitch, height, left, operation: Operation::Cut }), program::Axis { origin, dir: m.dir })
}

/// Twists the features of `t` drawn from the walls of `twist`, on the part `faces` with those walls
/// (decision 440-p4.1). They were read from the outline turned back straight.
pub(super) fn twist_features(t: &mut Tree, twist: &crate::helix::Twist, faces: &[bool]) {
    let m = &twist.motion;
    let Tree { program, .. } = t;
    let values: std::collections::HashMap<String, f64> = program.parameters.iter().map(|p| (p.name.clone(), p.value)).collect();
    let values: std::collections::HashMap<&str, f64> = values.iter().map(|(k, v)| (k.as_str(), *v)).collect();
    let mut name: Option<String> = None;
    for f in &mut program.features {
        if !f.explains.as_ref().is_some_and(|e| e.faces.iter().any(|f| faces.get(*f as usize).copied().unwrap_or(false))) {
            continue;
        }
        let Op::Extrude { sketch, extent, .. } = &mut f.op else { continue };
        let plane = super::numbered(&program.parameters, &sketch.plane);
        let at = |q: P2| super::world_of(&plane, q);
        let (Some(o), Some(x), Some(y)) = (at([0.0, 0.0]), at([1.0, 0.0]), at([0.0, 1.0])) else { continue };
        let (x, y) = (geom::sub(x, o), geom::sub(y, o));
        let up = geom::dot(geom::cross(x, y), m.dir) * if extent.direction == program::ExtentDirection::Negative { -1.0 } else { 1.0 };
        let long = match &extent.distance {
            Some(Size::Number(v)) => *v,
            Some(Size::Expr(e)) => crate::evaluate::expression(e, &values).unwrap_or(0.0),
            None => continue,
        };
        // Drawn on the flat it isn't turned on, all the way to the other.
        let start = geom::dot(geom::sub(o, m.origin), m.dir);
        if up < 0.999 || (start - twist.from).abs() > 0.01 || (long - (twist.to - twist.from)).abs() > 0.01 {
            continue;
        }
        let to = geom::sub(m.origin, o);
        let about = [geom::dot(to, x), geom::dot(to, y)].map(round6);
        let params = &mut program.parameters;
        let name = name.get_or_insert_with(|| add_param(params, "twist_angle".to_string(), twist.angle.abs(), "extent.twist", Unit::Deg));
        extent.twist = Some(program::Twist { angle: Size::Expr(if twist.angle < 0.0 { format!("-{name}") } else { name.clone() }), about });
    }
}

/// The tree of a part that is one spring (decision 440-p3.1).
pub(super) fn spring_tree(s: &crate::helix::Spring, body_name: &str, tol: f64) -> Tree {
    let m = &s.motion;
    let left = m.lead < 0.0;
    let (first, out) = if left { (s.first + m.lead * s.turns, crate::evaluate::rotate(s.out, [0.0; 3], m.dir, TAU * s.turns)) } else { (s.first, s.out) };
    let origin = geom::add(m.origin, geom::scale(m.dir, first)).map(|v| round6(profile::snap(v, 0.002)));
    let mut program = program::Program::new(body_name);
    let mut size = |name: &str, v: f64| add_param(&mut program.parameters, name.to_string(), v, &format!("spring.{name}"), Unit::Mm);
    let typed = |v: f64| profile::snap(v, 0.2 * tol);
    let out = out.map(|v| if v.abs() < 2e-3 / s.section[0][0].abs().max(1.0) { 0.0 } else { v });
    let plane = Plane::Frame { origin, x_dir: geom::unit(out).unwrap_or(s.out).map(round6), y_dir: m.dir };
    let round = circle_fit(&s.section).filter(|(c, r)| s.section.len() >= 6 && s.section.iter().all(|q| ((q[0] - c[0]).hypot(q[1] - c[1]) - r).abs() <= 0.5 * tol));
    let sketch = if let Some((c, r)) = round {
        let (wire, middle) = (typed(2.0 * r), typed(2.0 * c[0]));
        let mut sketch = program::Sketch::new(plane, vec![vec![Curve::Circle { center: [round6(0.5 * middle), 0.0], radius: round6(0.5 * wire) }]]);
        let (wire, middle) = (size("wire_diameter", wire), size("coil_diameter", middle));
        let dimension = |name: String, kind: DimensionKind| Dimension { name, kind, curve: 0, to: None, along: None };
        sketch.dimensions = vec![dimension(wire, DimensionKind::Diameter), dimension(format!("{middle} / 2"), DimensionKind::Distance)];
        sketch
    } else {
        // Its corners, from the farthest one on.
        let far = |a: &P2| a[0].hypot(a[1]);
        let k = (0..s.section.len()).max_by(|a, b| far(&s.section[*a]).total_cmp(&far(&s.section[*b]))).unwrap_or(0);
        let mut ring: Vec<P2> = s.section[k..].iter().chain(&s.section[..=k]).copied().collect();
        let across = (0..ring.len()).max_by(|a, b| (ring[*a][0] - ring[0][0]).hypot(ring[*a][1] - ring[0][1]).total_cmp(&(ring[*b][0] - ring[0][0]).hypot(ring[*b][1] - ring[0][1]))).unwrap_or(0);
        let mut corners = crate::helix::corners_of(&ring[..=across], 0.2 * tol);
        corners.pop();
        corners.extend(crate::helix::corners_of(&ring.split_off(across), 0.2 * tol));
        corners.pop();
        let corners: Vec<P2> = corners.into_iter().map(|q| q.map(|v| round6(typed(v)))).collect();
        let n = corners.len();
        let mut sketch = program::Sketch::new(plane, vec![(0..n).map(|i| Curve::Line([corners[i], corners[(i + 1) % n]])).collect()]);
        let line = |upright: bool| (0..n).find(|i| (corners[*i][usize::from(!upright)] - corners[(*i + 1) % n][usize::from(!upright)]).abs() < 1e-6);
        // A bar's section, square to the axis.
        if n == 4
            && let (Some(side), Some(end)) = (line(true), line(false))
        {
            let inner = (0..4).filter(|i| i % 2 == side % 2).min_by(|a, b| corners[*a][0].total_cmp(&corners[*b][0])).unwrap_or(side);
            let long = |i: usize| (corners[i][0] - corners[(i + 1) % 4][0]).hypot(corners[i][1] - corners[(i + 1) % 4][1]);
            let (wide, high, bore) = (size("wire_width", long(end)), size("wire_height", long(side)), size("coil_inside_diameter", 2.0 * corners[inner][0]));
            let dimension = |name: String, kind: DimensionKind, curve: usize| Dimension { name, kind, curve, to: None, along: None };
            sketch.dimensions = vec![dimension(wide, DimensionKind::Length, end), dimension(high, DimensionKind::Length, side), dimension(format!("{bore} / 2"), DimensionKind::Distance, inner)];
            sketch.constraints = vec![Constraint::Symmetric { curves: [end, (end + 2) % 4], about: SketchAxis::XAxis }];
        }
        sketch
    };
    let (pitch, height) = (m.lead.abs(), m.lead.abs() * s.turns);
    let pitch = Size::Expr(size("coil_pitch", profile::snap(pitch, 0.2 * tol / s.turns.max(1.0))));
    let height = Size::Expr(size("coil_height", typed(height)));
    let op = Op::Coil(program::Coiled { sketch, pitch, height, left, operation: Operation::New });
    let id = "Base".to_string();
    program.features.push(Feature { id: id.clone(), name: Some(id.clone()), after: Vec::new(), op, explains: None, confidence: 1.0 });
    Tree { program, gaps: Vec::new(), explained: 1.0, kinds: vec![(id, "coil")], chosen: Vec::new() }
}

/// The sketch of a track's section, closed in the air past the wall `mouth` from the axis (`way`: out
/// or in from it), which `wall` names where a size gives it.
fn drawn(section: &[P2], (mouth, way, wall): (f64, f64, Option<&str>), pitch: f64, tol: f64, size: &mut dyn FnMut(&str, f64) -> String) -> program::Sketch {
    let plane = Plane::Frame { origin: [0.0; 3], x_dir: [1.0, 0.0, 0.0], y_dir: [0.0, 1.0, 0.0] };
    let typed = |v: f64| profile::snap(v, 0.2 * tol);
    let dimension = |name: String, kind: DimensionKind, curve: usize| Dimension { name, kind, curve, to: None, along: None };
    let depth = section.iter().map(|q| way * (mouth - q[0])).fold(0.0, f64::max);
    let (into, back) = if way > 0.0 { ('-', '+') } else { ('+', '-') };
    let number = format!("{}", round6(mouth));
    let from = wall.unwrap_or(&number);
    let beyond = |past: f64| wall.map_or_else(|| format!("{}", round6(mouth + way * past)), |w| format!("{w} {back} {past}"));
    // Round, and wide open: a ball's track.
    if section.len() >= 5
        && let Some((c, r)) = circle_fit(section)
        && way * (c[0] - mouth) > -tol
        && section.iter().all(|q| ((q[0] - c[0]).hypot(q[1] - c[1]) - r).abs() <= 0.5 * tol)
        && c[1].abs() <= tol
    {
        let (r, depth) = (0.5 * typed(2.0 * r), typed(depth));
        let c = [mouth + way * (r - depth), 0.0].map(round6);
        let mut sketch = program::Sketch::new(plane, vec![vec![Curve::Circle { center: c, radius: r }]]);
        let (across, deep) = (size("diameter", 2.0 * r), size("depth", depth));
        sketch.dimensions = vec![dimension(across.clone(), DimensionKind::Diameter, 0), dimension(format!("{from} {into} {deep} {back} {across} / 2"), DimensionKind::Distance, 0)];
        return sketch;
    }
    let (first, last) = (section[0], section[section.len() - 1]);
    let wide = last[1] - first[1];
    let even = section.len() == 4 && (section[0][1] + section[3][1]).abs() <= tol && (section[1][1] + section[2][1]).abs() <= tol && (section[1][0] - section[2][0]).abs() <= tol;
    let vee = section.len() == 3 && (section[0][1] + section[2][1]).abs() <= tol && section[1][1].abs() <= tol;
    let depth = typed(depth);
    let mut points: Vec<P2> = section.to_vec();
    if even {
        let (floor, lip) = (typed(section[2][1] - section[1][1]), typed(wide));
        // Sides that lean by a round angle, as a trapezoidal thread's do.
        let lean = profile::snap_steps((0.5 * (lip - floor)).atan2(depth).to_degrees(), 0.1, &[5.0, 1.0, 0.5, 0.1]);
        let by = depth * lean.to_radians().tan();
        let lean = if (0.5 * (lip - floor) - by).abs() <= 0.2 * tol { by } else { 0.5 * (lip - floor) };
        let (floor, lip) = (0.5 * floor, 0.5 * floor + if (floor - lip).abs() <= tol { 0.0 } else { lean });
        let root = round6(mouth - way * depth);
        points = vec![[mouth, -lip], [root, -floor], [root, floor], [mouth, lip]];
    }
    if vee {
        let half = profile::snap_steps((wide / depth).atan2(2.0).to_degrees(), 0.05, &[2.5, 0.5, 0.25, 0.05]);
        let lip = depth * half.to_radians().tan();
        let lip = if (lip - 0.5 * wide).abs() <= 0.2 * tol { lip } else { 0.5 * wide };
        points = vec![[mouth, -lip], [mouth - way * depth, 0.0], [mouth, lip]];
    }
    // Past the wall along each side, by less than would meet the turn beside it.
    let n = points.len();
    let lean = |a: P2, b: P2| (a[1] - b[1]) / (a[0] - b[0]).abs().max(1e-9);
    let (low, high) = (lean(points[0], points[1]), lean(points[n - 1], points[n - 2]));
    let past = (0.5 * depth).min(1.0).min(0.3 * mouth).min(0.2 * (pitch - wide) / low.abs().max(high.abs()).max(1e-9)).max(0.01);
    points[0] = [mouth + way * past, points[0][1] + past * low];
    points[n - 1] = [mouth + way * past, points[n - 1][1] + past * high];
    let points: Vec<P2> = points.into_iter().map(|q| q.map(round6)).collect();
    let mut sketch = program::Sketch::new(plane, vec![(0..n).map(|i| Curve::Line([points[i], points[(i + 1) % n]])).collect()]);
    if even {
        let (across, deep) = (size("width", round6(points[2][1] - points[1][1])), size("depth", round6(way * (mouth - points[1][0]))));
        sketch.constraints = vec![Constraint::Symmetric { curves: [0, 2], about: SketchAxis::XAxis }];
        sketch.dimensions = vec![dimension(across, DimensionKind::Length, 1), dimension(format!("{from} {into} {deep}"), DimensionKind::Distance, 1)];
        sketch.dimensions.extend(follow::direction(0, &sketch.loops[0][0]));
        sketch.dimensions.push(dimension(beyond(round6(past)), DimensionKind::Distance, 3));
    } else if vee {
        let opens = profile::snap_steps(2.0 * low.abs().atan().to_degrees(), 0.1, &[5.0, 1.0, 0.5, 0.1]);
        let (deep, opens) = (size("depth", depth), size("angle", opens));
        sketch.constraints = vec![Constraint::Symmetric { curves: [0, 1], about: SketchAxis::XAxis }];
        sketch.dimensions = vec![
            Dimension { along: Some(SketchAxis::XAxis), ..dimension(format!("{from} {into} {deep}"), DimensionKind::Distance, 0) },
            Dimension { to: Some(1), ..dimension(opens, DimensionKind::Angle, 0) },
            dimension(beyond(round6(past)), DimensionKind::Distance, 2),
        ];
    }
    sketch
}
