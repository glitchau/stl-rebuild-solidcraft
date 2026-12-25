//! Profiles from walls (DESIGN.md §4.4): each run of a cap's loop is replaced by its wall's exact
//! trace on the sketch plane (a line from a plane, a circle from a cylinder), and corners are
//! where neighbouring traces meet. Nothing is sampled: the mesh's points only choose between the
//! two crossings of a line and a circle, the way round an arc goes, and check the result.

use crate::geom::V3;
use crate::profile::{Loop, P2, Seg};
use crate::surface::Surface;

use super::Frame;

/// A wall's trace on a plane square to its direction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Trace {
    /// A point on the line and its unit direction.
    Line { p: P2, t: P2 },
    Circle { c: P2, r: f64 },
}

fn sub(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}
fn add(a: P2, b: P2) -> P2 {
    [a[0] + b[0], a[1] + b[1]]
}
fn mul(a: P2, s: f64) -> P2 {
    [a[0] * s, a[1] * s]
}
fn dot(a: P2, b: P2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
fn len(a: P2) -> f64 {
    dot(a, a).sqrt()
}
pub fn dist(a: P2, b: P2) -> f64 {
    len(sub(a, b))
}

impl Trace {
    /// The wall `s`'s trace in `frame`, when it is a wall along the frame's normal.
    pub fn of(s: &Surface, frame: &Frame) -> Option<Trace> {
        match s {
            Surface::Plane { point, normal } => {
                let m = [crate::geom::dot(*normal, frame.x), crate::geom::dot(*normal, frame.y)];
                let l = len(m);
                if l < 0.99 {
                    return None;
                }
                Some(Trace::Line { p: frame.to2(*point), t: [-m[1] / l, m[0] / l] })
            }
            Surface::Cylinder { origin, radius, .. } => Some(Trace::Circle { c: frame.to2(*origin), r: *radius }),
            _ => None,
        }
    }

    /// The trace of wall `s` on the plane at `level` along the frame's normal: also for a plane
    /// or a cone leaning from the normal (a drafted wall), whose trace moves with the level.
    pub fn at(s: &Surface, frame: &Frame, level: f64) -> Option<Trace> {
        let e = frame.normal;
        match s {
            Surface::Plane { point, normal } => {
                let m = [crate::geom::dot(*normal, frame.x), crate::geom::dot(*normal, frame.y)];
                let l = len(m);
                // Up to a drafted side's steepest lean, 60° (decision 6-p8b.1).
                if l < 0.45 {
                    return None;
                }
                // Points q of the plane at the level: m·q = n·p − (n·e)·level.
                let c = crate::geom::dot(*normal, *point) - crate::geom::dot(*normal, e) * level;
                Some(Trace::Line { p: mul(m, c / (l * l)), t: [-m[1] / l, m[0] / l] })
            }
            Surface::Cylinder { origin, radius, .. } => Some(Trace::Circle { c: frame.to2(*origin), r: *radius }),
            Surface::Cone { apex, axis, half_angle } => {
                let ue = crate::geom::dot(*axis, e);
                if ue.abs() < 0.9 {
                    return None;
                }
                let t = (level - crate::geom::dot(*apex, e)) / ue;
                let r = t.abs() * half_angle.tan();
                (r > 1e-9).then(|| Trace::Circle { c: frame.to2(crate::geom::add(*apex, crate::geom::scale(*axis, t))), r })
            }
            _ => None,
        }
    }

    /// How far `q` is from the trace.
    pub fn distance(&self, q: P2) -> f64 {
        match self {
            Trace::Line { p, t } => {
                let w = sub(q, *p);
                (w[0] * t[1] - w[1] * t[0]).abs()
            }
            Trace::Circle { c, r } => (dist(q, *c) - r).abs(),
        }
    }

    /// The point of the trace nearest `q`.
    pub fn foot(&self, q: P2) -> P2 {
        match self {
            Trace::Line { p, t } => add(*p, mul(*t, dot(sub(q, *p), *t))),
            Trace::Circle { c, r } => {
                let v = sub(q, *c);
                let l = len(v);
                if l < 1e-12 { add(*c, [*r, 0.0]) } else { add(*c, mul(v, r / l)) }
            }
        }
    }

    fn same(&self, other: &Trace, eps: f64) -> bool {
        match (self, other) {
            (Trace::Line { p, t }, Trace::Line { p: q, t: u }) => (t[0] * u[1] - t[1] * u[0]).abs() < 1e-7 && self.distance(*q) <= eps && other.distance(*p) <= eps,
            (Trace::Circle { c, r }, Trace::Circle { c: d, r: s }) => dist(*c, *d) <= eps && (r - s).abs() <= eps,
            _ => false,
        }
    }

    /// Moved `by` to its left as it runs (a line) or out (a circle, `outward`).
    fn offset(&self, by: f64, outward_sign: f64) -> Trace {
        match self {
            Trace::Line { p, t } => Trace::Line { p: add(*p, mul([-t[1], t[0]], by)), t: *t },
            Trace::Circle { c, r } => Trace::Circle { c: *c, r: (r + outward_sign * by).max(1e-6) },
        }
    }
}

/// How near tangent (relative to the radius) a crossing is taken as a touch.
const TANGENT: f64 = 1e-4;

/// Where traces `a` and `b` meet, the crossing nearest `near`; a tangent touch counts.
pub fn meet(a: &Trace, b: &Trace, near: P2, eps: f64) -> Option<P2> {
    match (a, b) {
        (Trace::Line { p, t }, Trace::Line { p: q, t: u }) => {
            let det = t[0] * u[1] - t[1] * u[0];
            if det.abs() < 1e-9 {
                // Parallel: one line (the same wall in two runs), or no corner.
                return (a.distance(*q) <= eps).then(|| a.foot(near));
            }
            let w = sub(*q, *p);
            let s = (w[0] * u[1] - w[1] * u[0]) / det;
            Some(add(*p, mul(*t, s)))
        }
        (Trace::Line { p, t }, Trace::Circle { c, r }) | (Trace::Circle { c, r }, Trace::Line { p, t }) => {
            let foot = add(*p, mul(*t, dot(sub(*c, *p), *t)));
            let h = dist(foot, *c);
            if h > r + eps {
                return None;
            }
            // A line meeting a circle within a hair of tangent touches it at the foot: the
            // square root would turn a micron of fitting noise into a millimetre's slide.
            let half = if (r - h).abs() <= TANGENT * r.max(1.0) { 0.0 } else { (r * r - h * h).max(0.0).sqrt() };
            let (x, y) = (add(foot, mul(*t, half)), sub(foot, mul(*t, half)));
            Some(if dist(x, near) <= dist(y, near) { x } else { y })
        }
        (Trace::Circle { c, r }, Trace::Circle { c: d, r: s }) => {
            let l = dist(*c, *d);
            if l < 1e-12 || l > r + s + eps || l < (r - s).abs() - eps {
                return None;
            }
            let a0 = ((r * r - s * s + l * l) / (2.0 * l)).clamp(-r, *r);
            let h = if (l - (r + s)).abs() <= TANGENT * r.max(1.0) || (l - (r - s).abs()).abs() <= TANGENT * r.max(1.0) { 0.0 } else { (r * r - a0 * a0).max(0.0).sqrt() };
            let e = mul(sub(*d, *c), 1.0 / l);
            let m = add(*c, mul(e, a0));
            let (x, y) = (add(m, mul([-e[1], e[0]], h)), sub(m, mul([-e[1], e[0]], h)));
            Some(if dist(x, near) <= dist(y, near) { x } else { y })
        }
    }
}

/// One run of a loop to trace: its wall's trace, its points on the plane (in order), whether the
/// points are the wall's own (else a blend's, which the trace may be well off), and how far to
/// push it out of the region (0: as it is).
#[derive(Debug, Clone)]
pub struct Run {
    pub trace: Trace,
    pub points: Vec<P2>,
    pub own: bool,
    pub push: f64,
}

/// The loop the runs' traces make, or `None` when they don't make one (traces that don't meet,
/// corners far from the mesh's, a run's own points off its trace by more than `tol`). `reach`:
/// how far a corner may be from where the mesh has it (a removed round moves it).
pub fn trace_loop(runs: &[Run], tol: f64, reach: f64) -> Option<Loop> {
    // Neighbouring runs on one trace are one.
    let mut merged: Vec<Run> = Vec::new();
    for r in runs {
        if let Some(last) = merged.last_mut()
            && last.trace.same(&r.trace, tol)
            && last.push == r.push
        {
            last.points.extend(r.points.iter().skip(1).copied());
            last.own &= r.own;
            continue;
        }
        merged.push(r.clone());
    }
    if merged.len() > 1
        && let (Some(f), Some(l)) = (merged.first(), merged.last())
        && f.trace.same(&l.trace, tol)
        && f.push == l.push
        && let Some(last) = merged.pop()
    {
        let mut pts = last.points;
        pts.extend(merged[0].points.iter().skip(1).copied());
        merged[0].points = pts;
    }
    absorb_pieces(&mut merged, tol);
    for r in &merged {
        if r.own && r.points.iter().any(|q| r.trace.distance(*q) > tol) {
            return None;
        }
    }
    let lp = corners_loop(&merged, tol, reach)?;
    if !valid(&lp, tol) {
        return None;
    }
    if merged.iter().all(|r| r.push == 0.0) {
        return Some(lp);
    }
    // Pushed out: each run's trace moved away from the region, the corners met again. A pushed
    // arc that turns into the region (a concave corner round) would shrink: it lies past the
    // part's edge, so it goes, and its neighbours meet at a sharp corner out there.
    let ccw = lp.signed_area() > 0.0;
    if lp.segs.len() != merged.len() {
        return Some(lp);
    }
    let keep: Vec<bool> = merged.iter().zip(&lp.segs).map(|(r, seg)| !(r.push > 0.0 && matches!(seg, Seg::Arc { ccw: c, .. } if *c != ccw))).collect();
    let merged: Vec<Run> = merged.iter().zip(&keep).filter(|(_, k)| **k).map(|(r, _)| r.clone()).collect();
    let segs_kept: Vec<Seg> = lp.segs.iter().zip(&keep).filter(|(_, k)| **k).map(|(s, _)| s.clone()).collect();
    let exact = lp.clone();
    let lp = Loop { segs: segs_kept };
    let moved: Vec<Run> = merged
        .iter()
        .zip(&lp.segs)
        .map(|(r, seg)| {
            if r.push == 0.0 {
                return r.clone();
            }
            // Out of a counter-clockwise loop is to the right of a line as it runs.
            let trace = match (r.trace, seg) {
                (Trace::Line { p, t }, Seg::Line { a, b }) => {
                    let along = if dot(sub(*b, *a), t) >= 0.0 { t } else { mul(t, -1.0) };
                    let side = if ccw { -1.0 } else { 1.0 };
                    Trace::Line { p, t: along }.offset(side * r.push, 0.0)
                }
                (Trace::Circle { .. }, Seg::Arc { ccw: arc_ccw, .. }) => r.trace.offset(r.push, if *arc_ccw == ccw { 1.0 } else { -1.0 }),
                (Trace::Circle { .. }, Seg::Circle { .. }) => r.trace.offset(r.push, 1.0),
                _ => r.trace,
            };
            Run { trace, points: Vec::new(), own: false, push: 0.0 }
        })
        .collect();
    // The new corners near the old ones.
    let near: Vec<P2> = lp.segs.iter().map(Seg::end).collect();
    let n = moved.len();
    if n == 1 {
        return match moved[0].trace {
            Trace::Circle { c, r } => Some(Loop { segs: vec![Seg::Circle { c, r }] }),
            Trace::Line { .. } => None,
        };
    }
    // Where a push can't be made, the exact outline (decision 196).
    let mut cs = Vec::with_capacity(n);
    for i in 0..n {
        let Some(c) = meet(&moved[i].trace, &moved[(i + 1) % n].trace, near[i], tol) else { return Some(exact) };
        if dist(c, near[i]) > reach {
            return Some(exact);
        }
        cs.push(c);
    }
    let mut segs = Vec::new();
    for i in 0..n {
        let (a, b) = (cs[(i + n - 1) % n], cs[i]);
        match (moved[i].trace, &lp.segs[i]) {
            (Trace::Line { .. }, _) => {
                if dist(a, b) > 1e-9 {
                    segs.push(Seg::Line { a, b });
                }
            }
            (Trace::Circle { c, r }, Seg::Arc { ccw, .. }) => segs.push(Seg::Arc { c, r, a, b, ccw: *ccw }),
            _ => return Some(exact),
        }
    }
    let lp = Loop { segs };
    Some(if valid(&lp, tol) { lp } else { exact })
}

/// Neighbouring runs on one round wall that the face model read as two, the smaller piece on a
/// circle of its own: a few facets fit a radius loosely (decision 9-p22.1). Its points lie on the
/// larger piece's circle, so they join it; the two circles, almost tangent, would meet anywhere.
fn absorb_pieces(runs: &mut Vec<Run>, tol: f64) {
    let length = |r: &Run| r.points.windows(2).map(|w| dist(w[0], w[1])).sum::<f64>();
    let mut i = 0;
    while runs.len() > 2 && i < runs.len() {
        let j = (i + 1) % runs.len();
        let (small, large) = if length(&runs[i]) < length(&runs[j]) { (i, j) } else { (j, i) };
        let circles = matches!((runs[i].trace, runs[j].trace), (Trace::Circle { .. }, Trace::Circle { .. }));
        let one = circles && runs[i].own && runs[j].own && runs[i].push == runs[j].push && runs[small].points.iter().all(|q| runs[large].trace.distance(*q) <= tol);
        if !one {
            i += 1;
            continue;
        }
        let mut points = runs[i].points.clone();
        points.extend(runs[j].points.iter().skip(1).copied());
        runs[i] = Run { points, ..runs[large].clone() };
        runs.remove(j);
        // Again from the start: the joined run has other neighbours.
        i = 0;
    }
}

/// Whether a traced loop is one a sketch can take: every arc's ends on its circle, each segment
/// ending where the next starts, and no two segments crossing (a corner round pushed out of
/// existence, or traces that meet on the wrong side, make neither).
pub fn valid(lp: &Loop, tol: f64) -> bool {
    let eps = tol.max(1e-6);
    let n = lp.segs.len();
    for (i, s) in lp.segs.iter().enumerate() {
        if let Seg::Arc { c, r, a, b, .. } = s
            && ((dist(*a, *c) - r).abs() > eps || (dist(*b, *c) - r).abs() > eps || *r <= eps)
        {
            return false;
        }
        if n > 1 && dist(s.end(), lp.segs[(i + 1) % n].start()) > eps {
            return false;
        }
    }
    // No crossings between segments that don't meet end to end, sampled as short chords.
    let pts = |s: &Seg| -> Vec<P2> {
        match s {
            Seg::Line { a, b } => vec![*a, *b],
            Seg::Arc { c, r, a, b, ccw } => {
                let a0 = (a[1] - c[1]).atan2(a[0] - c[0]);
                let mut sweep = (b[1] - c[1]).atan2(b[0] - c[0]) - a0;
                let tau = std::f64::consts::TAU;
                if *ccw {
                    sweep = sweep.rem_euclid(tau);
                } else {
                    sweep = -(-sweep).rem_euclid(tau);
                }
                (0..=8).map(|k| {
                    let t = a0 + sweep * k as f64 / 8.0;
                    [c[0] + r * t.cos(), c[1] + r * t.sin()]
                }).collect()
            }
            Seg::Circle { .. } => Vec::new(),
        }
    };
    let chords: Vec<Vec<P2>> = lp.segs.iter().map(pts).collect();
    let cross = |p: P2, q: P2, u: P2, v: P2| {
        let d = |a: P2, b: P2, c: P2| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        let (d1, d2, d3, d4) = (d(u, v, p), d(u, v, q), d(p, q, u), d(p, q, v));
        d1 * d2 < -1e-12 && d3 * d4 < -1e-12
    };
    for i in 0..n {
        for j in i + 1..n {
            if j == i + 1 || (i == 0 && j == n - 1) {
                continue;
            }
            for w in chords[i].windows(2) {
                for x in chords[j].windows(2) {
                    if cross(w[0], w[1], x[0], x[1]) {
                        return false;
                    }
                }
            }
        }
    }
    true
}

/// The loop of `runs`' traces, corners where neighbours meet.
fn corners_loop(runs: &[Run], tol: f64, reach: f64) -> Option<Loop> {
    let n = runs.len();
    if n == 0 {
        return None;
    }
    if n == 1 {
        return match runs[0].trace {
            Trace::Circle { c, r } => Some(Loop { segs: vec![Seg::Circle { c, r }] }),
            Trace::Line { .. } => None,
        };
    }
    let mut cs = Vec::with_capacity(n);
    for i in 0..n {
        let near = *runs[i].points.last()?;
        let c = meet(&runs[i].trace, &runs[(i + 1) % n].trace, near, tol)?;
        if dist(c, near) > reach {
            return None;
        }
        cs.push(c);
    }
    let mut segs = Vec::with_capacity(n);
    for i in 0..n {
        let (a, b) = (cs[(i + n - 1) % n], cs[i]);
        match runs[i].trace {
            Trace::Line { .. } => {
                if dist(a, b) > 1e-9 {
                    segs.push(Seg::Line { a, b });
                }
            }
            Trace::Circle { c, r } => {
                // The way round that passes most of the run's points (one middle point can sit
                // past a corner the traces moved).
                let pts = &runs[i].points;
                let ang = |q: P2| (q[1] - c[1]).atan2(q[0] - c[0]);
                let tau = std::f64::consts::TAU;
                let sweep = (ang(b) - ang(a)).rem_euclid(tau);
                if dist(a, b) < 1e-9 {
                    return None;
                }
                // The run's points at the arc's own ends say nothing about the way round: a micron
                // either side of an end puts them on the long way (the golden end cap's rib at 0°:
                // both ends "inside" against its one middle point; decision 240).
                let between: Vec<&P2> = pts.iter().filter(|q| dist(**q, a) > tol && dist(**q, b) > tol).collect();
                let inside = between.iter().filter(|q| (ang(***q) - ang(a)).rem_euclid(tau) < sweep).count();
                let ccw = if 2 * inside == between.len() { sweep < std::f64::consts::PI } else { 2 * inside > between.len() };
                segs.push(Seg::Arc { c, r, a, b, ccw });
            }
        }
    }
    (segs.len() >= 2 || matches!(segs.first(), Some(Seg::Circle { .. }))).then_some(Loop { segs })
}

/// A world point on the plane of `frame`.
pub fn flat(frame: &Frame, p: V3) -> P2 {
    frame.to2(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(p: P2, t: P2) -> Trace {
        let l = len(t);
        Trace::Line { p, t: [t[0] / l, t[1] / l] }
    }

    #[test]
    fn a_rectangle_traced_from_four_walls() {
        let runs = vec![
            Run { trace: line([0.0, 0.0], [1.0, 0.0]), points: vec![[1.0, 0.0], [9.0, 0.0]], own: true, push: 0.0 },
            Run { trace: line([10.0, 0.0], [0.0, 1.0]), points: vec![[10.0, 1.0], [10.0, 4.0]], own: true, push: 0.0 },
            Run { trace: line([0.0, 5.0], [-1.0, 0.0]), points: vec![[9.0, 5.0], [1.0, 5.0]], own: true, push: 0.0 },
            Run { trace: line([0.0, 0.0], [0.0, -1.0]), points: vec![[0.0, 4.0], [0.0, 1.0]], own: true, push: 0.0 },
        ];
        let lp = trace_loop(&runs, 1e-6, 2.0).expect("a loop");
        assert_eq!(lp.segs.len(), 4);
        assert!((lp.area() - 50.0).abs() < 1e-9);
        // Pushed out by 1 on the first side.
        let mut pushed = runs.clone();
        pushed[0].push = 1.0;
        let lp = trace_loop(&pushed, 1e-6, 2.0).expect("a loop");
        assert!((lp.area() - 60.0).abs() < 1e-9, "{}", lp.area());
    }

    #[test]
    fn a_slot_traced_from_two_lines_and_two_half_circles() {
        let runs = vec![
            Run { trace: line([0.0, -2.0], [1.0, 0.0]), points: vec![[0.0, -2.0], [10.0, -2.0]], own: true, push: 0.0 },
            Run { trace: Trace::Circle { c: [10.0, 0.0], r: 2.0 }, points: vec![[10.0, -2.0], [12.0, 0.0], [10.0, 2.0]], own: true, push: 0.0 },
            Run { trace: line([0.0, 2.0], [-1.0, 0.0]), points: vec![[10.0, 2.0], [0.0, 2.0]], own: true, push: 0.0 },
            Run { trace: Trace::Circle { c: [0.0, 0.0], r: 2.0 }, points: vec![[0.0, 2.0], [-2.0, 0.0], [0.0, -2.0]], own: true, push: 0.0 },
        ];
        let lp = trace_loop(&runs, 1e-6, 1.0).expect("a loop");
        let want = 40.0 + std::f64::consts::PI * 4.0;
        assert!((lp.area() - want).abs() < 1e-6, "{} vs {want}", lp.area());
    }

    #[test]
    fn a_short_arc_whose_end_points_sit_a_hair_past_its_ends_goes_the_short_way() {
        // A rib 2 wide standing on a ring of radius 33 at 0 degrees, as the golden end cap's: its
        // inner end is the ring's arc from z = -1 to z = 1. The arc's run has its two ends,
        // fitted a micron in from the corners, and its middle.
        let x = (33.0f64 * 33.0 - 1.0).sqrt();
        let off = x - 1e-6;
        let runs = vec![
            Run { trace: line([0.0, -1.0], [1.0, 0.0]), points: vec![[x, -1.0], [34.5, -1.0]], own: true, push: 0.0 },
            Run { trace: line([34.5, 0.0], [0.0, 1.0]), points: vec![[34.5, -1.0], [34.5, 1.0]], own: true, push: 0.0 },
            Run { trace: line([0.0, 1.0], [-1.0, 0.0]), points: vec![[34.5, 1.0], [x, 1.0]], own: true, push: 0.0 },
            Run { trace: Trace::Circle { c: [0.0, 0.0], r: 33.0 }, points: vec![[off, 1.0], [33.0, 0.0], [off, -1.0]], own: true, push: 0.0 },
        ];
        let lp = trace_loop(&runs, 1e-3, 1.0).expect("a loop");
        // The rib's own small area, not a ring of nearly the whole circle.
        assert!(lp.area() < 3.1, "{}", lp.area());
    }

    #[test]
    fn a_round_wall_read_as_two_pieces_is_one_arc() {
        // A 20 x 10 block with a corner scooped out to a radius of 6. The scoop's last few facets
        // were fitted a radius of their own, 7.2, tangent to the rest within a hundredth.
        let on = |c: P2, r: f64, a: f64| [c[0] + r * a.cos(), c[1] + r * a.sin()];
        let c = [20.0, 10.0];
        let arc = |from: f64, to: f64| -> Vec<P2> { (0..=6).map(|k| on(c, 6.0, (from + (to - from) * f64::from(k) / 6.0).to_radians())).collect() };
        let line = |p: P2, q: P2| Run { trace: line(p, [q[0] - p[0], q[1] - p[1]]), points: vec![p, q], own: true, push: 0.0 };
        let split = 195.0;
        let small = on(c, 6.0, 187.5f64.to_radians());
        let far = { let d = 7.2 - 6.0; let u = [(c[0] - small[0]) / 6.0, (c[1] - small[1]) / 6.0]; [c[0] + d * u[0], c[1] + d * u[1]] };
        let runs = [
            line([0.0, 0.0], [20.0, 0.0]),
            line([20.0, 0.0], [20.0, 4.0]),
            Run { trace: Trace::Circle { c, r: 6.0 }, points: arc(270.0, split), own: true, push: 0.0 },
            Run { trace: Trace::Circle { c: far, r: 7.2 }, points: arc(split, 180.0), own: true, push: 0.0 },
            line([14.0, 10.0], [0.0, 10.0]),
            line([0.0, 10.0], [0.0, 0.0]),
        ];
        let lp = trace_loop(&runs, 0.05, 5.0).expect("a loop");
        assert_eq!(lp.segs.len(), 6 - 1);
        assert!(lp.segs.iter().any(|s| matches!(s, Seg::Arc { r, .. } if (r - 6.0).abs() < 1e-9)));
        assert!((lp.area() - (200.0 - 9.0 * std::f64::consts::PI)).abs() < 1e-6, "{}", lp.area());
    }
}
