//! Turned parts: the axis, how much of the surface turns about it, and the half profile to
//! revolve, chosen from sections through the axis at several angles so that holes, lugs and
//! flats cut at some angles don't end up in it.

use crate::fit::circle_fit;
use crate::geom::{self, V3};
use crate::mesh::Mesh;
use crate::profile::{Loop, P2, Seg};
use crate::segment;

#[derive(Debug, Clone, PartialEq)]
pub struct Axis {
    pub origin: V3,
    pub d: V3,
    /// Share of the surface area whose normals lie in the plane through the axis: 1 for a part
    /// that is turned all over.
    pub fit: f64,
}

/// The axis along `d`: the centre of the biggest smooth patch that wraps round `d` (a cylinder,
/// cone or torus), fitted to its vertices; then how much of the surface turns about it.
pub fn axis(mesh: &Mesh, d: V3) -> Option<Axis> {
    let (x, y) = crate::prism::sketch_frame(d);
    let patches = segment::patches(mesh, segment::SHARP_DEG);
    let mut best: Option<(f64, Vec<u32>)> = None;
    for members in patches.members() {
        // A wall round the axis: its normals all square to it (a cylinder), not a patch that
        // runs on over a fillet onto a face, whose vertices would pull the centre off.
        let mut area = 0.0;
        let mut flat = true;
        let mut wall = true;
        let mut first: Option<V3> = None;
        for &t in &members {
            let Some((n, a)) = mesh.normal_area(t as usize) else { continue };
            area += a;
            wall &= geom::dot(n, d).abs() < 0.1;
            match first {
                None => first = Some(n),
                Some(f) => flat &= geom::dot(f, n) > 0.9999,
            }
        }
        if !flat && wall && best.as_ref().is_none_or(|b| area > b.0) {
            best = Some((area, members));
        }
    }
    let (_, members) = best?;
    let mut ids: Vec<u32> = members.iter().filter_map(|&t| mesh.triangles.get(t as usize)).flatten().copied().collect();
    ids.sort_unstable();
    ids.dedup();
    let pts: Vec<P2> = ids
        .iter()
        .filter_map(|&i| mesh.vertices.get(i as usize))
        .map(|p| [geom::dot(*p, x), geom::dot(*p, y)])
        .collect();
    let (c, _) = circle_fit(&pts)?;
    let origin = geom::add(geom::scale(x, c[0]), geom::scale(y, c[1]));
    let fit = turned_share(mesh, origin, d);
    Some(Axis { origin, d, fit })
}

/// The share of the surface area that turns about the axis. Judged per smooth patch, as for
/// extrusions: a facet's normal can be a few degrees off the plane through the axis (a triangle's
/// middle is not at its facet's middle angle), but those offsets cancel over a patch, while the
/// wall of a hole off the axis swings right round and does not.
pub fn turned_share(mesh: &Mesh, origin: V3, d: V3) -> f64 {
    let patches = segment::patches(mesh, segment::SHARP_DEG);
    // Per patch: area, Σ a (n·t), Σ a (n·t)².
    let mut sums = vec![(0.0f64, 0.0f64, 0.0f64); patches.count];
    for (t, &p) in patches.of.iter().enumerate() {
        let (Some((n, a)), Some([p0, p1, p2]), Some(sum)) = (mesh.normal_area(t), mesh.corners(t), sums.get_mut(p as usize)) else { continue };
        let centroid = geom::scale(geom::add(geom::add(p0, p1), p2), 1.0 / 3.0);
        let round = geom::unit(geom::cross(d, geom::sub(centroid, origin)));
        let c = round.map_or(0.0, |t| geom::dot(n, t));
        sum.0 += a;
        sum.1 += a * c;
        sum.2 += a * c * c;
    }
    let (mut total, mut good) = (0.0, 0.0);
    for (a, m, q) in sums {
        if a <= 0.0 {
            continue;
        }
        total += a;
        if (m / a).abs() < 5e-3 && q / a < 1e-2 {
            good += a;
        }
    }
    if total > 0.0 { good / total } else { 0.0 }
}

/// The loops of a section through the axis that lie on its positive side (`x` is the distance
/// from the axis, `y` along it). A loop that crosses the axis is cut there along the axis, when
/// it does so with straight lines; `None` when it crosses with a curve.
pub fn half(loops: &[Loop], tol: f64) -> Option<Vec<Loop>> {
    let mut out = Vec::new();
    for lp in loops {
        let pts: Vec<P2> = lp.segs.iter().map(Seg::start).collect();
        let (lo, hi) = pts.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(p[0]), hi.max(p[0])));
        let reach = match lp.circle() {
            Some((c, r)) => (c[0] - r, c[0] + r),
            None => (lo, hi),
        };
        if reach.0 >= -tol {
            out.push(lp.clone());
        } else if reach.1 > tol {
            out.push(clip(lp, tol)?);
        }
    }
    Some(out)
}

/// The part of a loop with x ≥ 0, closed along x = 0. Where a line or an arc crosses the axis
/// it is cut there: a dome or a rounded end meets the axis on an arc (golden domed-knob and
/// round-end-pin, refused before).
fn clip(lp: &Loop, tol: f64) -> Option<Loop> {
    let mut segs: Vec<Seg> = Vec::new();
    let mut on_axis: Option<P2> = None;
    let n = lp.segs.len();
    // Start at a segment that begins on the kept side, so the walk opens and closes cleanly.
    let start = lp.segs.iter().position(|s| s.start()[0] > tol)?;
    for k in 0..n {
        let s = lp.segs.get((start + k) % n)?;
        let (a, b) = (s.start(), s.end());
        let (ina, inb) = (a[0] >= -tol, b[0] >= -tol);
        match (ina, inb) {
            (true, true) => segs.push(s.clone()),
            (false, false) => {}
            _ => {
                let m = match s {
                    Seg::Line { .. } => {
                        let t = a[0] / (a[0] - b[0]);
                        [0.0, a[1] + t * (b[1] - a[1])]
                    }
                    Seg::Arc { c, r, ccw, .. } => arc_on_axis(*c, *r, a, b, *ccw)?,
                    Seg::Circle { .. } => return None,
                };
                // The piece of `s` on the kept side: from its start to the axis, or from the axis on.
                let piece = |from: P2, to: P2| match s {
                    Seg::Arc { c, r, ccw, .. } => Seg::Arc { c: *c, r: *r, a: from, b: to, ccw: *ccw },
                    _ => Seg::Line { a: from, b: to },
                };
                if ina {
                    segs.push(piece(a, m));
                    on_axis = Some(m);
                } else {
                    let from = on_axis.take()?;
                    if (from[1] - m[1]).abs() > tol {
                        segs.push(Seg::Line { a: from, b: m });
                    }
                    segs.push(piece(m, b));
                }
            }
        }
    }
    (segs.len() >= 3).then_some(Loop { segs })
}

/// Where an arc from `a` to `b` about `c` (counter-clockwise when `ccw`) crosses x = 0.
fn arc_on_axis(c: P2, r: f64, a: P2, b: P2, ccw: bool) -> Option<P2> {
    if r <= 0.0 || c[0].abs() > r {
        return None;
    }
    let tau = std::f64::consts::TAU;
    let angle = |p: P2| (p[1] - c[1]).atan2(p[0] - c[0]);
    let (ta, tb) = (angle(a), angle(b));
    // How far along the arc (in its own turning sense) an angle is, from its start.
    let along = |t: f64| -> f64 { if ccw { (t - ta).rem_euclid(tau) } else { (ta - t).rem_euclid(tau) } };
    let sweep = along(tb);
    let base = (-c[0] / r).clamp(-1.0, 1.0).acos();
    [base, -base]
        .into_iter()
        .filter(|t| along(*t) > 1e-12 && along(*t) < sweep - 1e-12)
        .min_by(|x, y| along(*x).total_cmp(&along(*y)))
        .map(|t| [0.0, c[1] + r * t.sin()])
}

/// The half profile most of the angles agree on: for each candidate, how many others have the
/// same loops (within `tol`); the first with the most wins. Its index and the count.
pub fn majority(halves: &[Vec<Loop>], tol: f64) -> Option<(usize, usize)> {
    let same = |a: &[Loop], b: &[Loop]| a.len() == b.len() && a.iter().all(|x| b.iter().any(|y| x.same(y, tol)));
    (0..halves.len())
        .map(|i| {
            let votes = halves.iter().filter(|h| halves.get(i).is_some_and(|me| same(me, h))).count();
            (i, votes)
        })
        .max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0)))
}

/// Material inside a bore that a revolve lacks (lugs, keys, ribs): where the outline of an
/// opening about `c` leaves its circle (the largest arc about `c`), each piece closed back along
/// that circle the short way. `None` when the outline never leaves its circle, or isn't one.
pub fn lugs(lp: &Loop, c: P2, tol: f64) -> Option<Vec<Loop>> {
    // Judged by where the curves are, not by their fitted centres: a cut through a coarse mesh
    // can fit a short arc about a centre well off the axis.
    let radius = |p: P2| (p[0] - c[0]).hypot(p[1] - c[1]);
    let middle = |s: &Seg| -> P2 {
        match s {
            Seg::Arc { c: ac, r, a, .. } => {
                let t = (a[1] - ac[1]).atan2(a[0] - ac[0]) + 0.5 * sweep_of(s);
                [ac[0] + r * t.cos(), ac[1] + r * t.sin()]
            }
            _ => [0.5 * (s.start()[0] + s.end()[0]), 0.5 * (s.start()[1] + s.end()[1])],
        }
    };
    if lp.circle().is_some() {
        return None;
    }
    let bore = lp.segs.iter().map(|s| radius(s.start())).fold(f64::NEG_INFINITY, f64::max);
    let on = |s: &Seg| matches!(s, Seg::Arc { .. }) && [s.start(), s.end(), middle(s)].iter().all(|p| (radius(*p) - bore).abs() <= tol);
    let n = lp.segs.len();
    let start = lp.segs.iter().position(on)?;
    let mut out = Vec::new();
    let mut run: Vec<Seg> = Vec::new();
    for k in 1..=n {
        let Some(s) = lp.segs.get((start + k) % n) else { continue };
        if !on(s) {
            run.push(s.clone());
            continue;
        }
        if let (Some(first), Some(last)) = (run.first(), run.last()) {
            let (a, b) = (first.start(), last.end());
            if (radius(a) - bore).abs() > tol || (radius(b) - bore).abs() > tol {
                return None;
            }
            let (ta, tb) = ((a[1] - c[1]).atan2(a[0] - c[0]), (b[1] - c[1]).atan2(b[0] - c[0]));
            let ccw = (ta - tb).rem_euclid(std::f64::consts::TAU) <= std::f64::consts::PI;
            let mut segs = std::mem::take(&mut run);
            segs.push(Seg::Arc { c, r: bore, a: b, b: a, ccw });
            out.push(Loop { segs });
        }
    }
    (!out.is_empty()).then_some(out)
}

/// What one loop has beyond another: each run of `lp`'s segments that leaves `reference` (a lug
/// seen in a section through the axis), closed back along `reference` from where it rejoined to
/// where it left: straight when that stretch is straight, else through the reference's corners
/// the shorter way (lines only).
pub fn bumps(lp: &Loop, reference: &Loop, tol: f64) -> Vec<Loop> {
    let on_ref = |p: P2| reference.boundary_distance(p) <= tol;
    // A line that runs on along the reference (a lug's ramp continuing a chamfer) is split where
    // the reference's own corners lie on it, so the part on the reference is told apart.
    let corners: Vec<P2> = reference.segs.iter().map(Seg::end).collect();
    let mut split: Vec<Seg> = Vec::new();
    for s in &lp.segs {
        let Seg::Line { a, b } = s else {
            split.push(s.clone());
            continue;
        };
        let d = [b[0] - a[0], b[1] - a[1]];
        let len2 = d[0] * d[0] + d[1] * d[1];
        let mut ts: Vec<f64> = corners
            .iter()
            .filter_map(|c| {
                if len2 <= 0.0 {
                    return None;
                }
                let t = ((c[0] - a[0]) * d[0] + (c[1] - a[1]) * d[1]) / len2;
                let q = [a[0] + d[0] * t, a[1] + d[1] * t];
                let off = (c[0] - q[0]).hypot(c[1] - q[1]);
                let margin = tol / len2.sqrt();
                (off <= tol && t > margin && t < 1.0 - margin).then_some(t)
            })
            .collect();
        ts.sort_by(f64::total_cmp);
        let mut from = *a;
        for t in ts {
            let q = [a[0] + d[0] * t, a[1] + d[1] * t];
            split.push(Seg::Line { a: from, b: q });
            from = q;
        }
        split.push(Seg::Line { a: from, b: *b });
    }
    let lp = &Loop { segs: split };
    let mid = |s: &Seg| -> P2 {
        match s {
            Seg::Arc { c, r, a, .. } => {
                let t0 = (a[1] - c[1]).atan2(a[0] - c[0]);
                let t = t0 + 0.5 * sweep_of(s);
                [c[0] + r * t.cos(), c[1] + r * t.sin()]
            }
            _ => [0.5 * (s.start()[0] + s.end()[0]), 0.5 * (s.start()[1] + s.end()[1])],
        }
    };
    let on = |s: &Seg| on_ref(s.start()) && on_ref(s.end()) && on_ref(mid(s));
    let n = lp.segs.len();
    let Some(start) = lp.segs.iter().position(on) else { return Vec::new() };
    let mut out = Vec::new();
    let mut run: Vec<Seg> = Vec::new();
    for k in 1..=n {
        let Some(s) = lp.segs.get((start + k) % n) else { continue };
        if !on(s) {
            run.push(s.clone());
            continue;
        }
        if let (Some(first), Some(last)) = (run.first(), run.last()) {
            let (a, b) = (first.start(), last.end());
            let m = [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])];
            if on_ref(a) && on_ref(b) {
                // Closed back along the reference: straight when it runs straight between the
                // ends, else through its corners the shorter way (a lug standing in a corner of
                // the profile: the user's HYDRO_4, a rib from the floor round to the wall).
                let back = if on_ref(m) { Some(vec![Seg::Line { a: b, b: a }]) } else { along(reference, b, a, tol) };
                if let Some(back) = back {
                    let mut segs = std::mem::take(&mut run);
                    segs.extend(back);
                    out.push(Loop { segs });
                }
            }
        }
        run.clear();
    }
    out
}

/// The way along `reference` from `from` to `to` (both on it, within `tol`) the shorter way
/// round, as lines through its corners; `None` when that way has an arc in it.
fn along(reference: &Loop, from: P2, to: P2, tol: f64) -> Option<Vec<Seg>> {
    let n = reference.segs.len();
    // The line segment a point lies on.
    let on_seg = |p: P2| -> Option<usize> {
        reference.segs.iter().position(|s| {
            let Seg::Line { a, b } = s else { return false };
            let d = [b[0] - a[0], b[1] - a[1]];
            let len2 = d[0] * d[0] + d[1] * d[1];
            if len2 <= 0.0 {
                return false;
            }
            let t = ((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / len2;
            let q = [a[0] + d[0] * t, a[1] + d[1] * t];
            let tl = tol / len2.sqrt();
            (p[0] - q[0]).hypot(p[1] - q[1]) <= tol && t >= -tl && t <= 1.0 + tl
        })
    };
    let i = on_seg(from)?;
    let j = on_seg(to)?;
    let path = |forward: bool| -> Option<(Vec<P2>, f64)> {
        let mut pts = vec![from];
        let mut k = i;
        for _ in 0..n {
            if k == j {
                break;
            }
            let s = reference.segs.get(k)?;
            if !matches!(s, Seg::Line { .. }) {
                return None;
            }
            if forward {
                pts.push(s.end());
                k = (k + 1) % n;
            } else {
                pts.push(s.start());
                k = (k + n - 1) % n;
            }
        }
        if k != j {
            return None;
        }
        pts.push(to);
        let len = pts.windows(2).map(|w| if let [p, q] = w { (p[0] - q[0]).hypot(p[1] - q[1]) } else { 0.0 }).sum();
        Some((pts, len))
    };
    let best = match (path(true), path(false)) {
        (Some(f), Some(b)) => {
            if f.1 <= b.1 {
                f
            } else {
                b
            }
        }
        (Some(f), None) => f,
        (None, Some(b)) => b,
        (None, None) => return None,
    };
    let segs: Vec<Seg> = best.0.windows(2).filter_map(|w| if let [p, q] = w { ((p[0] - q[0]).hypot(p[1] - q[1]) > 1e-9).then_some(Seg::Line { a: *p, b: *q }) } else { None }).collect();
    (!segs.is_empty()).then_some(segs)
}

fn sweep_of(s: &Seg) -> f64 {
    match s {
        Seg::Arc { c, a, b, ccw, .. } => {
            let ta = (a[1] - c[1]).atan2(a[0] - c[0]);
            let tb = (b[1] - c[1]).atan2(b[0] - c[0]);
            let tau = std::f64::consts::TAU;
            if *ccw { (tb - ta).rem_euclid(tau) } else { -((ta - tb).rem_euclid(tau)) }
        }
        _ => 0.0,
    }
}

/// The angles (radians, about `c`, from the frame's x axis) a sector-shaped loop spans: its
/// middle and its width.
pub fn sector(lp: &Loop, c: P2) -> (f64, f64) {
    let angles: Vec<f64> = lp.segs.iter().map(|s| (s.start()[1] - c[1]).atan2(s.start()[0] - c[0])).collect();
    // Measured from the loop's middle so a sector across ±180° comes out whole.
    let m = lp.interior_point();
    let mid = (m[1] - c[1]).atan2(m[0] - c[0]);
    let rel: Vec<f64> = angles.iter().map(|a| (a - mid + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI).collect();
    let (lo, hi) = rel.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), a| (lo.min(*a), hi.max(*a)));
    (mid + 0.5 * (lo + hi), hi - lo)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Loop {
        Loop {
            segs: vec![
                Seg::Line { a: [x0, y0], b: [x1, y0] },
                Seg::Line { a: [x1, y0], b: [x1, y1] },
                Seg::Line { a: [x1, y1], b: [x0, y1] },
                Seg::Line { a: [x0, y1], b: [x0, y0] },
            ],
        }
    }

    #[test]
    fn a_tube_section_keeps_its_right_side() {
        let h = half(&[rect(-20.0, 0.0, -15.0, 40.0), rect(15.0, 0.0, 20.0, 40.0)], 1e-6).unwrap();
        assert_eq!(h.len(), 1);
        assert!(h[0].same(&rect(15.0, 0.0, 20.0, 40.0), 1e-9));
    }

    #[test]
    fn a_rod_section_is_cut_at_the_axis() {
        let h = half(&[rect(-10.0, 0.0, 10.0, 30.0)], 1e-6).unwrap();
        assert_eq!(h.len(), 1);
        assert!((h[0].area() - 300.0).abs() < 1e-9, "{:?}", h[0]);
        assert!(h[0].same(&rect(0.0, 0.0, 10.0, 30.0), 1e-9));
    }

    #[test]
    fn three_lugs_in_a_bore() {
        // A bore of r 35 with three lugs reaching in to r 32.6, 20 degrees wide, every 120 degrees.
        let c = [0.0, 0.0];
        let at = |r: f64, deg: f64| [r * deg.to_radians().cos(), r * deg.to_radians().sin()];
        let mut segs = Vec::new();
        for k in 0..3 {
            let base = 120.0 * f64::from(k);
            segs.push(Seg::Line { a: at(35.0, base + 80.0), b: at(32.6, base + 80.0) });
            segs.push(Seg::Arc { c, r: 32.6, a: at(32.6, base + 80.0), b: at(32.6, base + 100.0), ccw: true });
            segs.push(Seg::Line { a: at(32.6, base + 100.0), b: at(35.0, base + 100.0) });
            segs.push(Seg::Arc { c, r: 35.0, a: at(35.0, base + 100.0), b: at(35.0, base + 200.0), ccw: true });
        }
        let lugs = lugs(&Loop { segs }, c, 1e-6).expect("lugs");
        assert_eq!(lugs.len(), 3);
        let sector = 20f64.to_radians() / 2.0 * (35.0f64.powi(2) - 32.6f64.powi(2));
        for l in &lugs {
            assert!((l.area() - sector).abs() < 1e-9, "{} vs {sector}", l.area());
        }
        let plain = Loop { segs: vec![Seg::Circle { c, r: 35.0 }] };
        assert!(lugs_of(&plain).is_none());
    }

    #[test]
    fn a_lug_bulges_from_the_bore_line() {
        // Majority: a tube wall r 35..37.5, h 0..40. At the lug: the inner side has a trapezoid
        // reaching in to r 32.6 between h 32.7 and 35.1, with 45 degree ends.
        let tube = rect(35.0, 0.0, 37.5, 40.0);
        let with_lug = Loop {
            segs: vec![
                Seg::Line { a: [35.0, 0.0], b: [37.5, 0.0] },
                Seg::Line { a: [37.5, 0.0], b: [37.5, 40.0] },
                Seg::Line { a: [37.5, 40.0], b: [35.0, 40.0] },
                Seg::Line { a: [35.0, 40.0], b: [35.0, 37.5] },
                Seg::Line { a: [35.0, 37.5], b: [32.6, 35.1] },
                Seg::Line { a: [32.6, 35.1], b: [32.6, 32.7] },
                Seg::Line { a: [32.6, 32.7], b: [35.0, 30.3] },
                Seg::Line { a: [35.0, 30.3], b: [35.0, 0.0] },
            ],
        };
        let b = bumps(&with_lug, &tube, 1e-6);
        assert_eq!(b.len(), 1);
        // With the bore's inner chamfer, the lug's top ramp runs on into it as one line.
        let chamfered = Loop {
            segs: vec![
                Seg::Line { a: [35.0, 0.0], b: [37.5, 0.0] },
                Seg::Line { a: [37.5, 0.0], b: [37.5, 40.0] },
                Seg::Line { a: [37.5, 40.0], b: [35.0, 37.5] },
                Seg::Line { a: [35.0, 37.5], b: [35.0, 0.0] },
            ],
        };
        let merged = Loop {
            segs: vec![
                Seg::Line { a: [35.0, 0.0], b: [37.5, 0.0] },
                Seg::Line { a: [37.5, 0.0], b: [37.5, 40.0] },
                Seg::Line { a: [37.5, 40.0], b: [32.6, 35.1] },
                Seg::Line { a: [32.6, 35.1], b: [32.6, 32.7] },
                Seg::Line { a: [32.6, 32.7], b: [35.0, 30.3] },
                Seg::Line { a: [35.0, 30.3], b: [35.0, 0.0] },
            ],
        };
        let b2 = bumps(&merged, &chamfered, 1e-6);
        assert_eq!(b2.len(), 1, "{b2:?}");
        assert!((b2[0].area() - 0.5 * (7.2 + 2.4) * 2.4).abs() < 1e-9, "{}", b2[0].area());
        let want = 0.5 * (7.2 + 2.4) * 2.4;
        assert!((b[0].area() - want).abs() < 1e-9, "{} vs {want}", b[0].area());
        assert!(bumps(&tube, &tube, 1e-6).is_empty());
    }

    #[test]
    fn sector_angles() {
        let at = |r: f64, deg: f64| [r * deg.to_radians().cos(), r * deg.to_radians().sin()];
        let lp = Loop {
            segs: vec![
                Seg::Line { a: at(35.0, 170.0), b: at(32.6, 170.0) },
                Seg::Arc { c: [0.0, 0.0], r: 32.6, a: at(32.6, 170.0), b: at(32.6, 190.0), ccw: true },
                Seg::Line { a: at(32.6, 190.0), b: at(35.0, 190.0) },
                Seg::Arc { c: [0.0, 0.0], r: 35.0, a: at(35.0, 190.0), b: at(35.0, 170.0), ccw: false },
            ],
        };
        let (mid, width) = sector(&lp, [0.0, 0.0]);
        assert!((width.to_degrees() - 20.0).abs() < 1e-9, "{}", width.to_degrees());
        assert!((mid.to_degrees().abs() - 180.0).abs() < 1e-9, "{}", mid.to_degrees());
    }

    fn lugs_of(lp: &Loop) -> Option<Vec<Loop>> {
        lugs(lp, [0.0, 0.0], 1e-6)
    }

    #[test]
    fn the_majority_ignores_a_hole_seen_at_one_angle() {
        let plain = vec![rect(15.0, 0.0, 20.0, 40.0)];
        let holed = vec![rect(15.0, 0.0, 20.0, 40.0), rect(16.0, 10.0, 19.0, 12.0)];
        let halves = vec![holed.clone(), plain.clone(), plain.clone(), holed, plain];
        assert_eq!(majority(&halves, 1e-6), Some((1, 3)));
    }

    #[test]
    fn a_bump_in_a_corner_closes_round_the_corner() {
        let poly = |pts: &[[f64; 2]]| Loop { segs: (0..pts.len()).map(|i| Seg::Line { a: pts[i], b: pts[(i + 1) % pts.len()] }).collect() };
        let reference = poly(&[[0.0, 0.0], [10.0, 0.0], [10.0, 4.0], [4.0, 4.0], [4.0, 10.0], [0.0, 10.0]]);
        let lp = poly(&[[0.0, 0.0], [10.0, 0.0], [10.0, 4.0], [6.0, 4.0], [6.0, 6.0], [4.0, 6.0], [4.0, 10.0], [0.0, 10.0]]);
        let found = bumps(&lp, &reference, 1e-6);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!((found[0].area() - 4.0).abs() < 1e-9, "{}", found[0].area());
    }
}
