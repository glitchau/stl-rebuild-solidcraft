//! Refitting a section's arcs and circles to the STL's own vertices. A CAD export puts its
//! vertices exactly on the true surface, while a fit to the cut polygon is pulled in by the facets
//! between them (most for small arcs on coarse meshes); a circle through the vertices is exact.

use crate::geom::{self, V3};
use crate::mesh::Mesh;
use crate::profile::{Loop, P2, Seg};

/// The mesh's vertices in a prism frame: `[u, v, h]` with `h` along the direction.
pub struct Projected(Vec<V3>);

impl Projected {
    pub fn new(mesh: &Mesh, d: V3, x: V3, y: V3) -> Projected {
        Projected(mesh.vertices.iter().map(|p| [geom::dot(*p, x), geom::dot(*p, y), geom::dot(*p, d)]).collect())
    }

    /// Points already in a frame: `[u, v, h]`.
    pub fn from_points(points: Vec<V3>) -> Projected {
        Projected(points)
    }
}

/// Least-squares circle through points (Kåsa's algebraic fit, centred for conditioning). Exact
/// for points exactly on a circle. `None` for fewer than 3 points or collinear ones.
pub fn circle_fit(points: &[P2]) -> Option<(P2, f64)> {
    if points.len() < 3 {
        return None;
    }
    let n = points.len() as f64;
    let m = points.iter().fold([0.0, 0.0], |a, p| [a[0] + p[0] / n, a[1] + p[1] / n]);
    // Solve [Suu Suv; Suv Svv] [a; b] = 0.5 [Suuu + Suvv; Svvv + Svuu] for the centre (a, b).
    let (mut suu, mut suv, mut svv, mut r1, mut r2) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for p in points {
        let (u, v) = (p[0] - m[0], p[1] - m[1]);
        suu += u * u;
        suv += u * v;
        svv += v * v;
        r1 += 0.5 * u * (u * u + v * v);
        r2 += 0.5 * v * (u * u + v * v);
    }
    let det = suu * svv - suv * suv;
    if det.abs() <= 1e-12 * (suu * svv).max(1e-300) {
        return None;
    }
    let a = (r1 * svv - r2 * suv) / det;
    let b = (suu * r2 - suv * r1) / det;
    let c = [m[0] + a, m[1] + b];
    let r = (points.iter().map(|p| (p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2)).sum::<f64>() / n).sqrt();
    (r.is_finite() && r > 0.0).then_some((c, r))
}

fn angle_in(t: f64, start: f64, sweep: f64) -> bool {
    let tau = std::f64::consts::TAU;
    let rel = (t - start).rem_euclid(tau);
    if sweep >= 0.0 { rel <= sweep } else { rel >= tau + sweep || rel == 0.0 }
}

/// Each arc's and circle's centre and radius refitted to the vertices between heights `from` and
/// `to` that lie near it (within `band` of the fitted circle, and for an arc within the middle 80%
/// of its sweep, so the vertices of tangent neighbours stay out). Joints are not moved: the
/// caller re-derives them from the circles (`profile::snap_loop`). A curve with too few vertices
/// near it, or whose refit moves it more than `band`, keeps its fit.
pub fn refine(lp: &Loop, pts: &Projected, from: f64, to: f64, band: f64) -> Loop {
    consistent(&refine_circles(lp, pts, from, to, band), band).unwrap_or_else(|| lp.clone())
}

/// The loop with every joint re-derived from its curves (each arc's ends on its circle), when
/// that moves no joint more than `moves`; `None` otherwise.
fn consistent(lp: &Loop, moves: f64) -> Option<Loop> {
    if lp.circle().is_some() {
        return Some(lp.clone());
    }
    crate::profile::snap_loop(lp, 0.0, moves, false)
}

fn refine_circles(lp: &Loop, pts: &Projected, from: f64, to: f64, band: f64) -> Loop {
    let eps = 1e-6 * (1.0 + from.abs().max(to.abs()));
    let near = |c: P2, r: f64, keep: &dyn Fn(f64) -> bool| -> Vec<P2> {
        pts.0
            .iter()
            .filter(|p| p[2] >= from - eps && p[2] <= to + eps)
            .filter(|p| ((p[0] - c[0]).hypot(p[1] - c[1]) - r).abs() <= band)
            .filter(|p| keep((p[1] - c[1]).atan2(p[0] - c[0])))
            .map(|p| [p[0], p[1]])
            .collect()
    };
    // Robustly: fit, keep the half of the points nearest that circle, fit again (vertices of a
    // round or blend next to a wall can sit near its circle in plan and pull the fit off).
    let robust = |pts: &[P2], c: P2, r: f64| -> Option<(P2, f64)> {
        // The half nearest the circle as read (blend vertices in a corner can pull a first fit
        // of all the points well away from it).
        let mut by: Vec<(f64, P2)> = pts.iter().map(|p| (((p[0] - c[0]).hypot(p[1] - c[1]) - r).abs(), *p)).collect();
        by.sort_by(|a, b| a.0.total_cmp(&b.0));
        let keep: Vec<P2> = by.iter().take((by.len() / 2).max(3)).map(|x| x.1).collect();
        circle_fit(&keep)
    };
    let accept = |c: P2, r: f64, fit: Option<(P2, f64)>| -> (P2, f64) {
        match fit {
            Some((c2, r2)) if (c2[0] - c[0]).hypot(c2[1] - c[1]) <= band && (r2 - r).abs() <= band => (c2, r2),
            _ => (c, r),
        }
    };
    let segs = lp
        .segs
        .iter()
        .flat_map(|s| match s {
            Seg::Circle { c, r } => {
                let (c, r) = accept(*c, *r, robust(&near(*c, *r, &|_| true), *c, *r));
                vec![Seg::Circle { c, r }]
            }
            Seg::Arc { c, r, a, b, ccw } => {
                let ta = (a[1] - c[1]).atan2(a[0] - c[0]);
                let tb = (b[1] - c[1]).atan2(b[0] - c[0]);
                let tau = std::f64::consts::TAU;
                let sweep = if *ccw { (tb - ta).rem_euclid(tau) } else { -((ta - tb).rem_euclid(tau)) };
                let sweep = if sweep == 0.0 { if *ccw { tau } else { -tau } } else { sweep };
                let (start, inner) = (ta + 0.1 * sweep, 0.8 * sweep);
                let inside = near(*c, *r, &|t| angle_in(t, start, inner));
                // Distinct places, not distinct numbers: one vertex seen from every angle of a
                // turned part differs only by float noise.
                let mut distinct: Vec<P2> = Vec::new();
                for p in &inside {
                    if !distinct.iter().any(|q| (p[0] - q[0]).hypot(p[1] - q[1]) <= 0.01) {
                        distinct.push(*p);
                    }
                }
                // An arc held up by one point only is a corner the fit rounded over (a lug's
                // ramp meeting its face): two straight lines through that corner, as the STL has.
                if let [corner] = distinct.as_slice() {
                    return vec![Seg::Line { a: *a, b: *corner }, Seg::Line { a: *corner, b: *b }];
                }
                let (c2, r2) = accept(*c, *r, robust(&inside, *c, *r));
                vec![Seg::Arc { c: c2, r: r2, a: *a, b: *b, ccw: *ccw }]
            }
            Seg::Line { .. } => vec![s.clone()],
        })
        .collect();
    Loop { segs }
}

/// A line through points (principal axis): a point on it and its unit direction.
pub fn line_fit(points: &[P2]) -> Option<(P2, P2)> {
    if points.len() < 2 {
        return None;
    }
    let n = points.len() as f64;
    let m = points.iter().fold([0.0, 0.0], |a, p| [a[0] + p[0] / n, a[1] + p[1] / n]);
    let (mut sxx, mut sxy, mut syy) = (0.0, 0.0, 0.0);
    for p in points {
        let (x, y) = (p[0] - m[0], p[1] - m[1]);
        sxx += x * x;
        sxy += x * y;
        syy += y * y;
    }
    if sxx + syy <= 1e-24 {
        return None;
    }
    let t = 0.5 * (2.0 * sxy).atan2(sxx - syy);
    Some((m, [t.cos(), t.sin()]))
}

fn sub2(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}
fn dot2(a: P2, b: P2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
fn cross2(a: P2, b: P2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

/// Two lines that run on within 2° of each other.
fn collinear(a: P2, b: P2, c: P2, d: P2) -> bool {
    let (d1, d2) = (sub2(b, a), sub2(d, c));
    let (l1, l2) = (dot2(d1, d1).sqrt(), dot2(d2, d2).sqrt());
    l1 > 0.0 && l2 > 0.0 && cross2(d1, d2).abs() / (l1 * l2) < 0.035 && dot2(d1, d2) > 0.0
}

/// For a section whose straight cuts are inexact (a cut through a coarse mesh between its
/// vertices): runs of nearly collinear lines merged into one, each line refitted to the points
/// near it, and corners between two lines moved to where the refitted lines cross. Arcs keep
/// their circles; `profile::snap_loop` re-derives their joints afterwards.
pub fn refine_lines(lp: &Loop, pts: &Projected, from: f64, to: f64, band: f64) -> Loop {
    if lp.circle().is_some() {
        return lp.clone();
    }
    consistent(&refine_lines_raw(lp, pts, from, to, band), 2.0 * band).unwrap_or_else(|| lp.clone())
}

fn refine_lines_raw(lp: &Loop, pts: &Projected, from: f64, to: f64, band: f64) -> Loop {
    // 1. Merge nearly collinear neighbours whose shared end stays within the band.
    let mut segs: Vec<Seg> = Vec::new();
    for s in &lp.segs {
        if let (Some(Seg::Line { a, b }), Seg::Line { b: c, .. }) = (segs.last().cloned(), s) {
            let dd = sub2(*c, a);
            let span = dot2(dd, dd).sqrt();
            let off = if span > 0.0 { cross2(dd, sub2(b, a)).abs() / span } else { f64::INFINITY };
            if collinear(a, b, b, *c) && off <= band {
                if let Some(last) = segs.last_mut() {
                    *last = Seg::Line { a, b: *c };
                }
                continue;
            }
        }
        segs.push(s.clone());
    }
    // The loop closes: the last line may run on into the first.
    if segs.len() > 3
        && let (Some(Seg::Line { a: la, b: lb }), Some(Seg::Line { a: fa, b: fb })) = (segs.last().cloned(), segs.first().cloned())
        && collinear(la, lb, fa, fb)
    {
        segs.pop();
        if let Some(first) = segs.first_mut() {
            *first = Seg::Line { a: la, b: fb };
        }
    }
    // 2. Refit each line's support to the points near its middle 80%.
    let eps = 1e-6 * (1.0 + from.abs().max(to.abs()));
    let supports: Vec<Option<(P2, P2)>> = segs
        .iter()
        .map(|s| {
            let Seg::Line { a, b } = s else { return None };
            let d = sub2(*b, *a);
            let len = dot2(d, d).sqrt();
            if len <= 0.0 {
                return None;
            }
            let u = [d[0] / len, d[1] / len];
            let near: Vec<P2> = pts
                .0
                .iter()
                .filter(|p| p[2] >= from - eps && p[2] <= to + eps)
                .map(|p| [p[0], p[1]])
                .filter(|p| {
                    let w = sub2(*p, *a);
                    let t = dot2(w, u);
                    cross2(u, w).abs() <= band && t >= 0.1 * len && t <= 0.9 * len
                })
                .collect();
            let fit = line_fit(&near)?;
            // Keep the original's sense, and only a fit close to it.
            let dir = if dot2(fit.1, u) < 0.0 { [-fit.1[0], -fit.1[1]] } else { fit.1 };
            (cross2(u, dir).abs() < 0.035).then_some((fit.0, dir))
        })
        .collect();
    // 3. Corners between two lines where their refitted supports cross; ends at arcs projected.
    let n = segs.len();
    let mut joints: Vec<P2> = segs.iter().map(Seg::end).collect();
    for (j, joint) in joints.iter_mut().enumerate() {
        let (s, t) = (supports.get(j).copied().flatten(), supports.get((j + 1) % n).copied().flatten());
        *joint = match (s, t) {
            (Some((p, d)), Some((q, e))) if cross2(d, e).abs() > 1e-9 => {
                let k = cross2(sub2(q, p), e) / cross2(d, e);
                [p[0] + d[0] * k, p[1] + d[1] * k]
            }
            (Some((p, d)), _) | (_, Some((p, d))) => {
                let k = dot2(sub2(*joint, p), d);
                [p[0] + d[0] * k, p[1] + d[1] * k]
            }
            _ => *joint,
        };
    }
    let segs = (0..n)
        .filter_map(|i| {
            let a = joints.get((i + n - 1) % n).copied()?;
            let b = joints.get(i).copied()?;
            Some(match segs.get(i)? {
                Seg::Line { .. } => Seg::Line { a, b },
                Seg::Arc { c, r, ccw, .. } => Seg::Arc { c: *c, r: *r, a, b, ccw: *ccw },
                Seg::Circle { c, r } => Seg::Circle { c: *c, r: *r },
            })
        })
        .collect();
    Loop { segs }
}

/// Whether `p` lies on the (extended) line of segment `s`, within `band`.
fn on_line(p: P2, s: Option<&Seg>, band: f64) -> bool {
    let Some(Seg::Line { a, b }) = s else { return false };
    let d = sub2(*b, *a);
    let l = dot2(d, d).sqrt();
    l > 0.0 && cross2(d, sub2(p, *a)).abs() / l <= band
}

fn seg_dist(p: P2, a: P2, b: P2) -> f64 {
    let d = sub2(b, a);
    let l2 = dot2(d, d);
    let t = if l2 > 0.0 { (dot2(sub2(p, a), d) / l2).clamp(0.0, 1.0) } else { 0.0 };
    let q = [a[0] + d[0] * t, a[1] + d[1] * t];
    dot2(sub2(p, q), sub2(p, q)).sqrt()
}

/// Runs of short lines between two long ones, where a cut through a coarse mesh fitted a rounded
/// corner as a few straight pieces, become one arc when the points near the run fit a circle
/// within `band`. A single short line whose points are straight (a chamfer) stays a line.
pub fn arcs_from_runs(lp: &Loop, pts: &Projected, from: f64, to: f64, band: f64) -> Loop {
    let n = lp.segs.len();
    if n < 4 {
        return lp.clone();
    }
    let length = |s: &Seg| match s {
        Seg::Line { a, b } => dot2(sub2(*b, *a), sub2(*b, *a)).sqrt(),
        _ => f64::INFINITY,
    };
    let is_line = |i: usize| matches!(lp.segs.get(i % n), Some(Seg::Line { .. }));
    let eps = 1e-6 * (1.0 + from.abs().max(to.abs()));
    let mut out: Vec<Seg> = Vec::new();
    let mut replaced = vec![false; n];
    // Start after a long line so no run wraps past the start.
    let Some(start) = (0..n).find(|&i| is_line(i) && lp.segs.get(i).map_or(0.0, length) > 0.0) else { return lp.clone() };
    let mut i = start + 1;
    let end = start + n;
    while i < end {
        let prev_len = lp.segs.get((i + n - 1) % n).map_or(0.0, length);
        let mut j = i;
        // Grow a run of lines each shorter than a quarter of the line before the run.
        while j < end && is_line(j) && lp.segs.get(j % n).map_or(f64::INFINITY, length) < 0.25 * prev_len {
            j += 1;
        }
        let next_len = lp.segs.get(j % n).map_or(0.0, length);
        let run: Vec<Seg> = (i..j).filter_map(|k| lp.segs.get(k % n).cloned()).collect();
        let long_enough = run.iter().all(|s| length(s) < 0.25 * next_len);
        if !run.is_empty() && long_enough {
            let (Some(first), Some(last)) = (run.first(), run.last()) else { break };
            let (a, b) = (first.start(), last.end());
            let near: Vec<P2> = pts
                .0
                .iter()
                .filter(|p| p[2] >= from - eps && p[2] <= to + eps)
                .map(|p| [p[0], p[1]])
                // Gathered generously (an arc sags away from its chords), judged by the band;
                // points on the long lines either side are theirs, not the arc's.
                .filter(|p| run.iter().any(|s| seg_dist(*p, s.start(), s.end()) <= band.max(0.3 * length(s))))
                .filter(|p| !on_line(*p, lp.segs.get((i + n - 1) % n), band) && !on_line(*p, lp.segs.get(j % n), band))
                .collect();
            // Robustly: most of the points on one circle, then that circle refitted to them.
            let on = |c: P2, r: f64| -> Vec<P2> { near.iter().copied().filter(|p| (dot2(sub2(*p, c), sub2(*p, c)).sqrt() - r).abs() <= band).collect() };
            let inliers = circle_fit(&near).map(|(c, r)| on(c, r)).unwrap_or_default();
            if inliers.len() >= 4 && 10 * inliers.len() >= 7 * near.len()
                && let Some((c, r)) = circle_fit(&inliers)
            {
                let chord = dot2(sub2(b, a), sub2(b, a)).sqrt();
                // A rounded corner touches the straight lines either side of it.
                let touches = |s: Option<&Seg>| match s {
                    Some(Seg::Line { a, b }) => {
                        let d = sub2(*b, *a);
                        let l = dot2(d, d).sqrt();
                        l > 0.0 && (cross2(d, sub2(c, *a)).abs() / l - r).abs() <= band
                    }
                    _ => false,
                };
                let fits = on(c, r).len() >= inliers.len() && touches(lp.segs.get((i + n - 1) % n)) && touches(lp.segs.get(j % n));
                if fits && r < 10.0 * chord.max(1e-9) {
                    // Left turns make a counter-clockwise arc.
                    let d1 = sub2(first.end(), first.start());
                    let d2 = sub2(last.end(), last.start());
                    let ccw = cross2(d1, d2) > 0.0 || (run.len() == 1 && cross2(sub2(a, c), sub2(b, c)) > 0.0);
                    out.push(Seg::Arc { c, r, a, b, ccw });
                    for k in i..j {
                        if let Some(f) = replaced.get_mut(k % n) {
                            *f = true;
                        }
                    }
                    i = j;
                    continue;
                }
            }
        }
        if let Some(s) = lp.segs.get(i % n) {
            out.push(s.clone());
        }
        i += 1;
    }
    // The long line we started after closes the loop.
    if let Some(s) = lp.segs.get(start) {
        out.push(s.clone());
    }
    if !replaced.iter().any(|r| *r) {
        return lp.clone();
    }
    // Each new arc ends where its circle touches the lines either side (where it meets them
    // tangentially, as a rounded corner does).
    let m = out.len();
    for k in 0..m {
        let Some(Seg::Arc { c, .. }) = out.get(k).cloned() else { continue };
        let foot = |s: Option<&Seg>| -> Option<P2> {
            let Some(Seg::Line { a, b }) = s else { return None };
            let d = sub2(*b, *a);
            let l2 = dot2(d, d);
            (l2 > 0.0).then(|| {
                let t = dot2(sub2(c, *a), d) / l2;
                [a[0] + d[0] * t, a[1] + d[1] * t]
            })
        };
        let (fa, fb) = (foot(out.get((k + m - 1) % m)), foot(out.get((k + 1) % m)));
        if let (Some(fa), Some(fb)) = (fa, fb) {
            if let Some(Seg::Line { b, .. }) = out.get_mut((k + m - 1) % m) {
                *b = fa;
            }
            if let Some(Seg::Line { a, .. }) = out.get_mut((k + 1) % m) {
                *a = fb;
            }
            if let Some(Seg::Arc { a, b, .. }) = out.get_mut(k) {
                *a = fa;
                *b = fb;
            }
        }
    }
    // The arc's ends are where the runs met the long lines; re-derive them on its circle.
    consistent(&Loop { segs: out }, 2.0 * band).unwrap_or_else(|| lp.clone())
}

/// A loop of a section through a turned part refitted to the STL's points in the profile plane
/// (radius, height): lines refitted, rounded corners cut as straight pieces turned back into
/// arcs, then arcs and lines refitted again; first against a wide band (a cut through a coarse
/// mesh lies up to its facets' sag inside the surface), then a narrow one.
pub fn refit_profile(lp: &Loop, pts: &Projected, band: f64) -> Loop {
    let wide = (8.0 * band).max(0.2);
    let lp = refine_lines(lp, pts, 0.0, 0.0, wide);
    let lp = arcs_from_runs(&lp, pts, 0.0, 0.0, wide);
    let lp = refine_lines(&refine(&lp, pts, 0.0, 0.0, wide), pts, 0.0, 0.0, wide);
    refine_lines(&refine(&lp, pts, 0.0, 0.0, band), pts, 0.0, 0.0, band)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_points_give_the_exact_circle() {
        let pts: Vec<P2> = (0..7).map(|i| {
            let t = 0.2 + 0.1 * f64::from(i);
            [3.0 + 4.0 * t.cos(), -2.0 + 4.0 * t.sin()]
        }).collect();
        let (c, r) = circle_fit(&pts).unwrap();
        assert!((c[0] - 3.0).abs() < 1e-9 && (c[1] + 2.0).abs() < 1e-9 && (r - 4.0).abs() < 1e-9, "{c:?} {r}");
        assert!(circle_fit(&[[0.0, 0.0], [1.0, 1.0], [2.0, 2.0]]).is_none());
        assert!(circle_fit(&[[0.0, 0.0], [1.0, 1.0]]).is_none());
    }

    #[test]
    fn coarse_cut_lines_are_refitted_and_merged() {
        // A 10 x 30 rectangle cut inexactly: its right side in two tilted pieces.
        let lp = Loop {
            segs: vec![
                Seg::Line { a: [0.0, 0.0], b: [9.96, 0.0] },
                Seg::Line { a: [9.96, 0.0], b: [9.99, 14.0] },
                Seg::Line { a: [9.99, 14.0], b: [9.97, 30.0] },
                Seg::Line { a: [9.97, 30.0], b: [0.0, 30.0] },
                Seg::Line { a: [0.0, 30.0], b: [0.0, 0.0] },
            ],
        };
        let mut pts = Vec::new();
        for i in 0..=30 {
            pts.push([10.0, f64::from(i), 0.0]);
            pts.push([0.0, f64::from(i), 0.0]);
        }
        for i in 0..=10 {
            pts.push([f64::from(i), 0.0, 0.0]);
            pts.push([f64::from(i), 30.0, 0.0]);
        }
        let out = refine_lines(&lp, &Projected::from_points(pts), 0.0, 0.0, 0.1);
        assert_eq!(out.segs.len(), 4, "{out:?}");
        let corners: Vec<P2> = out.segs.iter().map(|s| s.end().map(|v| (v * 1e9).round() / 1e9 + 0.0)).collect();
        assert!(corners.contains(&[10.0, 0.0]) && corners.contains(&[10.0, 30.0]), "{corners:?}");
    }

    #[test]
    fn a_corner_cut_as_two_lines_becomes_an_arc() {
        // A 40 x 30 L with an R3 round at (16, 6), the round cut as two short lines.
        let r = 3.0;
        let (c, a, b) = ([19.0, 9.0], [16.0, 9.0], [19.0, 6.0]);
        let m = [c[0] - r * std::f64::consts::FRAC_1_SQRT_2, c[1] - r * std::f64::consts::FRAC_1_SQRT_2];
        let lp = Loop {
            segs: vec![
                Seg::Line { a: [10.0, 0.0], b: [40.0, 0.0] },
                Seg::Line { a: [40.0, 0.0], b: [40.0, 6.0] },
                Seg::Line { a: [40.0, 6.0], b },
                Seg::Line { a: b, b: m },
                Seg::Line { a: m, b: a },
                Seg::Line { a, b: [16.0, 30.0] },
                Seg::Line { a: [16.0, 30.0], b: [10.0, 30.0] },
                Seg::Line { a: [10.0, 30.0], b: [10.0, 0.0] },
            ],
        };
        let pts: Vec<V3> = (0..=8)
            .map(|k| {
                let t = std::f64::consts::PI + std::f64::consts::FRAC_PI_2 * f64::from(k) / 8.0;
                [c[0] + r * t.cos(), c[1] + r * t.sin(), 0.0]
            })
            .collect();
        let out = arcs_from_runs(&lp, &Projected::from_points(pts), 0.0, 0.0, 0.05);
        assert_eq!(out.segs.len(), 7, "{out:?}");
        let arc = out.segs.iter().find(|s| matches!(s, Seg::Arc { .. })).expect("an arc");
        if let Seg::Arc { c: ac, r: ar, .. } = arc {
            assert!((ac[0] - 19.0).abs() < 1e-9 && (ac[1] - 9.0).abs() < 1e-9 && (ar - 3.0).abs() < 1e-9);
        }
        let (sharp, fillets) = crate::profile::remove_fillets(&out);
        assert_eq!(fillets.len(), 1, "{sharp:?}");
    }

    #[test]
    fn angles() {
        let q = std::f64::consts::FRAC_PI_2;
        assert!(angle_in(0.5, 0.0, q) && !angle_in(2.0, 0.0, q));
        assert!(angle_in(-0.5, 0.0, -q) && !angle_in(0.5, 0.0, -q));
        assert!(angle_in(3.1, 3.0, 1.0) && angle_in(-3.1, 3.0, 1.0));
    }
}
