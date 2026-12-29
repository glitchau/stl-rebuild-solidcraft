//! Fitting analytic surfaces to points of a mesh face (E1, WP1.1): planes, cylinders, cones,
//! spheres and tori. A CAD STL's vertices lie on the true surface (up to float32), so every fit is
//! to the vertices, and is judged by its largest vertex residual. Facet normals only give the
//! starting guess: a facet's plane is a chord, which leans by the chord angle. The facets' edges
//! are chords too, and a fit under which one is a long chord is refused ([`CHORD_SAG`]).
//!
//! Every surface of revolution has normal lines that cross its axis. So one start serves all of
//! them: the axis direction from the normals (square to it for a cylinder, at a fixed angle for a
//! cone, the distinct direction of their scatter for a torus), a point on the axis nearest every
//! normal line, and then the vertices' (radius, height) profile: a constant, a line or a circle.
//! A Levenberg-Marquardt refinement on the true distances finishes each fit.

use crate::fit;
use crate::geom::{self, V3};
use crate::surface::Surface;

thread_local! {
    /// How many residuals the refinements have evaluated (for a caller's work budget).
    static WORK: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// The fitting work done on this thread so far, in residual evaluations.
pub fn work() -> u64 {
    WORK.with(std::cell::Cell::get)
}

/// A facet: its centroid, unit normal and area.
pub type Facet = (V3, V3, f64);

/// A symmetric 3×3 matrix's eigenvalues, ascending, and unit eigenvectors (Jacobi rotations).
#[allow(clippy::needless_range_loop)]
pub fn sym_eigen(m: [[f64; 3]; 3]) -> ([f64; 3], [V3; 3]) {
    let mut a = m;
    let mut v = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..50 {
        let off = a[0][1].abs() + a[0][2].abs() + a[1][2].abs();
        if off <= 1e-300 {
            break;
        }
        for (p, q) in [(0usize, 1usize), (0, 2), (1, 2)] {
            if a[p][q].abs() <= 1e-300 {
                continue;
            }
            let theta = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
            let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
            let t = if theta == 0.0 { 1.0 } else { t };
            let c = 1.0 / (t * t + 1.0).sqrt();
            let s = t * c;
            // A ← Jᵀ A J with J the rotation in the (p, q) plane.
            for k in 0..3 {
                let (akp, akq) = (a[k][p], a[k][q]);
                a[k][p] = c * akp - s * akq;
                a[k][q] = s * akp + c * akq;
            }
            for k in 0..3 {
                let (apk, aqk) = (a[p][k], a[q][k]);
                a[p][k] = c * apk - s * aqk;
                a[q][k] = s * apk + c * aqk;
            }
            for row in &mut v {
                let (vp, vq) = (row[p], row[q]);
                row[p] = c * vp - s * vq;
                row[q] = s * vp + c * vq;
            }
        }
    }
    let mut idx = [0usize, 1, 2];
    idx.sort_by(|&i, &j| a[i][i].total_cmp(&a[j][j]));
    let vals = idx.map(|i| a[i][i]);
    let vecs = idx.map(|i| [v[0][i], v[1][i], v[2][i]]);
    (vals, vecs)
}

fn mean(points: &[V3]) -> V3 {
    let n = points.len().max(1) as f64;
    points.iter().fold([0.0; 3], |a, p| geom::add(a, geom::scale(*p, 1.0 / n)))
}

/// The scatter Σ w (x − c)(x − c)ᵀ.
fn scatter(items: impl Iterator<Item = (V3, f64)>, c: V3) -> [[f64; 3]; 3] {
    let mut m = [[0.0; 3]; 3];
    for (x, w) in items {
        let d = geom::sub(x, c);
        for i in 0..3 {
            for j in 0..3 {
                m[i][j] += w * d[i] * d[j];
            }
        }
    }
    m
}

/// The largest distance from `points` to `s`, and no less than a number as large as its radii can
/// tell: a torus 1e16 mm across is 0 from everything (decision 9-p16b.2).
pub fn max_residual(s: &Surface, points: &[V3]) -> f64 {
    WORK.with(|w| w.set(w.get() + points.len() as u64));
    let mut worst = match s {
        Surface::Torus { major, minor, .. } => major.abs().max(minor.abs()) * f64::EPSILON,
        Surface::Cylinder { radius, .. } | Surface::Sphere { radius, .. } => radius.abs() * f64::EPSILON,
        _ => 0.0,
    };
    s.distances(points, |d| worst = worst.max(d));
    worst
}

/// The least-squares plane through `points`.
pub fn plane(points: &[V3]) -> Option<Surface> {
    if points.len() < 3 {
        return None;
    }
    let c = mean(points);
    let (vals, vecs) = sym_eigen(scatter(points.iter().map(|p| (*p, 1.0)), c));
    // Points on a line give no plane.
    (vals[1] > 1e-18 * (1.0 + vals[2])).then_some(Surface::Plane { point: c, normal: vecs[0] })
}

/// How far an edge's middle may lie from the surface its ends are on, as a share of its length: the
/// sag of a chord over 50° of a circle, tan(50°/4)/2. Two facets of a smooth patch bend less than
/// [`crate::segment::SHARP_DEG`] (25°) where they meet, so neither spans more than twice that of
/// their surface. The vertices alone can't tell: any two rows of points lie on a cylinder lying
/// down between them (the user's Dyson mount had its 84 mm high walls on cylinders of radius 42 mm),
/// and the four corners of any one facet of a wall on a torus (#121, decision 121-p1.1).
pub const CHORD_SAG: f64 = 0.1108;

/// A facet's edge as a chord of its surface: its middle, and how far the surface may be from it.
pub type Chord = (V3, f64);

/// The edge from `a` to `b` as a chord.
pub fn chord(a: V3, b: V3) -> Chord {
    (geom::scale(geom::add(a, b), 0.5), CHORD_SAG * geom::norm(geom::sub(b, a)))
}

/// A sample of a face: its vertices, its facets' centroids, unit normals and areas, and its
/// facets' edges.
pub struct Sample<'a> {
    pub points: &'a [V3],
    pub facets: &'a [Facet],
    pub chords: &'a [Chord],
}

impl Sample<'_> {
    /// `c`'s largest vertex residual, when `c` fits: that is within `eps`, and every facet's edge
    /// is a short chord of `c`.
    pub fn judge(&self, c: &Surface, eps: f64) -> Option<f64> {
        let r = max_residual(c, self.points);
        if r > eps {
            return None;
        }
        WORK.with(|w| w.set(w.get() + self.chords.len() as u64));
        self.chords.iter().all(|(m, sag)| c.distance(*m) <= sag + eps).then_some(r)
    }
}

/// The point nearest every normal line (the line through each facet's centroid along its
/// normal), within the plane through `c` square to `axis`: where a surface of revolution's
/// normal lines cross its axis.
fn axis_point(s: &Sample, axis: V3, c: V3) -> Option<V3> {
    let (u, v) = geom::frame(axis);
    // Minimise Σ w |(I − n nᵀ)(c + a u + b v − x)|² over (a, b).
    let (mut m00, mut m01, mut m11, mut r0, mut r1) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for (x, n, w) in s.facets {
        let pu = geom::sub(u, geom::scale(*n, geom::dot(*n, u)));
        let pv = geom::sub(v, geom::scale(*n, geom::dot(*n, v)));
        let d = geom::sub(*x, c);
        let pd = geom::sub(d, geom::scale(*n, geom::dot(*n, d)));
        m00 += w * geom::dot(pu, pu);
        m01 += w * geom::dot(pu, pv);
        m11 += w * geom::dot(pv, pv);
        r0 += w * geom::dot(pu, pd);
        r1 += w * geom::dot(pv, pd);
    }
    let det = m00 * m11 - m01 * m01;
    if det.abs() <= 1e-24 * (m00 * m11).max(1e-300) {
        return None;
    }
    let a = (r0 * m11 - r1 * m01) / det;
    let b = (m00 * r1 - m01 * r0) / det;
    Some(geom::add(c, geom::add(geom::scale(u, a), geom::scale(v, b))))
}

/// The point nearest every normal line, anywhere: a sphere's centre.
fn centre_point(s: &Sample) -> Option<V3> {
    let mut m = [[0.0; 3]; 3];
    let mut r = [0.0; 3];
    for (x, n, w) in s.facets {
        for i in 0..3 {
            for j in 0..3 {
                let p = if i == j { 1.0 } else { 0.0 } - n[i] * n[j];
                m[i][j] += w * p;
                r[i] += w * p * x[j];
            }
        }
    }
    solve3(m, r)
}

pub(crate) fn solve3(m: [[f64; 3]; 3], r: [f64; 3]) -> Option<V3> {
    let mut a: Vec<Vec<f64>> = (0..3).map(|i| vec![m[i][0], m[i][1], m[i][2], r[i]]).collect();
    let x = solve(&mut a)?;
    Some([x[0], x[1], x[2]])
}

/// Solves the augmented system `a` (n rows of n + 1) by Gaussian elimination with partial
/// pivoting.
#[allow(clippy::needless_range_loop)]
pub(crate) fn solve(a: &mut [Vec<f64>]) -> Option<Vec<f64>> {
    let n = a.len();
    let scale = a.iter().flat_map(|row| row.iter().take(n)).fold(0.0f64, |m, v| m.max(v.abs()));
    for col in 0..n {
        let piv = (col..n).max_by(|&i, &j| a[i][col].abs().total_cmp(&a[j][col].abs()))?;
        if a[piv][col].abs() <= 1e-14 * scale.max(1e-300) {
            return None;
        }
        a.swap(col, piv);
        for row in col + 1..n {
            let f = a[row][col] / a[col][col];
            for k in col..=n {
                a[row][k] -= f * a[col][k];
            }
        }
    }
    let mut x = vec![0.0; n];
    for row in (0..n).rev() {
        let s: f64 = (row + 1..n).map(|k| a[row][k] * x[k]).sum();
        x[row] = (a[row][n] - s) / a[row][row];
    }
    x.iter().all(|v| v.is_finite()).then_some(x)
}

/// Whether a fit's starting guess is close enough to refine: every point within `slack` (a share
/// of the feature's own size). Most guesses on a neighbourhood that straddles two faces, or of the
/// wrong kind, are far off, and each refinement costs hundreds of distance evaluations per point
/// (decision 132).
fn close_start(start: &Surface, points: &[V3], slack: f64) -> bool {
    let r = max_residual(start, points);
    r.is_finite() && r <= slack.max(1e-3)
}

/// Levenberg–Marquardt on `residual(params, point)` over `points`, with forward-difference
/// derivatives. Returns the parameters with the smallest sum of squares found.
fn refine(params: Vec<f64>, points: &[V3], make: &dyn Fn(&[f64]) -> Surface) -> Vec<f64> {
    refine_n(params, points, make, 40)
}

/// The columns of a refinement's rows: a torus's seven parameters and the residual.
const ROW: usize = 8;

/// [`refine`] with at most `iterations` steps (a warm start needs few). `make` builds the surface
/// from a parameter vector, once per vector: building it per point (a frame for the axis' tilt
/// and another for its shift) cost more than the distances (decision 132).
fn refine_n(params: Vec<f64>, points: &[V3], make: &dyn Fn(&[f64]) -> Surface, iterations: usize) -> Vec<f64> {
    // The buffers are kept from step to step.
    let residuals = |p: &[f64], out: &mut Vec<f64>| {
        out.clear();
        each_signed(&make(p), points, |r| out.push(r));
    };
    let cost = |r: &[f64]| r.iter().fold(0.0, |sum, r| sum + r.powi(2));
    let n = params.len();
    let mut p = params;
    // The residuals at `p`, and at the step being tried: they are its own once it is taken, so none
    // is worked out twice (decision 129-p20.1).
    let mut r0: Vec<f64> = Vec::with_capacity(points.len());
    let mut tried: Vec<f64> = Vec::with_capacity(points.len());
    residuals(&p, &mut r0);
    let mut c = cost(&r0);
    let mut lambda = 1e-3;
    // A row per point: its residual's change with each parameter, and last the residual itself.
    debug_assert!(n < ROW);
    let mut rows: Vec<[f64; ROW]> = vec![[0.0; ROW]; points.len()];
    for _ in 0..iterations {
        // The work done: a Jacobian is (parameters + 1) residuals per point.
        WORK.with(|w| w.set(w.get() + (points.len() * (n + 1)) as u64));
        // Jᵀ J and Jᵀ r, by forward differences, one surface per column.
        for k in 0..n {
            let step = 1e-7 * (1.0 + p[k].abs());
            let mut q = p.clone();
            q[k] += step;
            let mut at = rows.iter_mut().zip(&r0);
            each_signed(&make(&q), points, |r| {
                if let Some((row, r0)) = at.next() {
                    row[k] = (r - r0) / step;
                }
            });
        }
        // All the sums in one pass, side by side: each adds up in the points' order, so it comes to
        // the same number as in a pass of its own.
        let mut sums = [[0.0; ROW]; ROW];
        for (row, r0) in rows.iter_mut().zip(&r0) {
            row[ROW - 1] = *r0;
            for (sum, a) in sums[..n].iter_mut().zip(*row) {
                for (s, b) in sum.iter_mut().zip(*row) {
                    *s += a * b;
                }
            }
        }
        let (jtj, jtr) = (&sums, sums.map(|s| s[ROW - 1]));
        let mut improved = false;
        for _ in 0..8 {
            let mut a: Vec<Vec<f64>> = (0..n)
                .map(|i| {
                    let mut row: Vec<f64> = (0..n).map(|j| jtj[i][j] + if i == j { lambda * (jtj[i][i] + 1e-12) } else { 0.0 }).collect();
                    row.push(-jtr[i]);
                    row
                })
                .collect();
            let Some(delta) = solve(&mut a) else {
                lambda *= 10.0;
                continue;
            };
            let q: Vec<f64> = p.iter().zip(&delta).map(|(a, d)| a + d).collect();
            residuals(&q, &mut tried);
            let cq = cost(&tried);
            if cq < c {
                let small = delta.iter().zip(&p).all(|(d, v)| d.abs() <= 1e-12 * (1.0 + v.abs()));
                p = q;
                c = cq;
                std::mem::swap(&mut r0, &mut tried);
                lambda = (lambda * 0.3).max(1e-12);
                improved = !small;
                break;
            }
            lambda *= 10.0;
        }
        if !improved {
            break;
        }
    }
    p
}

/// An axis direction moved by (α, β) in the frame square to `a`.
fn tilt(a: V3, alpha: f64, beta: f64) -> V3 {
    let (u, v) = geom::frame(a);
    geom::unit(geom::add(a, geom::add(geom::scale(u, alpha), geom::scale(v, beta)))).unwrap_or(a)
}

/// A point moved by (s, t) square to `a`.
fn shift(p: V3, a: V3, s: f64, t: f64) -> V3 {
    let (u, v) = geom::frame(a);
    geom::add(p, geom::add(geom::scale(u, s), geom::scale(v, t)))
}

/// The candidate axis directions: the normals' least direction (square to all of a cylinder's,
/// at one angle to all of a cone's) and, for a torus, the most distinct direction of their
/// scatter.
fn axes(s: &Sample) -> Vec<V3> {
    let total: f64 = s.facets.iter().map(|f| f.2).sum();
    if total <= 0.0 {
        return Vec::new();
    }
    let nbar = s.facets.iter().fold([0.0; 3], |a, f| geom::add(a, geom::scale(f.1, f.2 / total)));
    let (_, centred) = sym_eigen(scatter(s.facets.iter().map(|f| (f.1, f.2)), nbar));
    let (vals, raw) = sym_eigen(scatter(s.facets.iter().map(|f| (f.1, f.2)), [0.0; 3]));
    // The eigenvector whose value stands apart from the other two.
    let distinct = if (vals[1] - vals[0]) > (vals[2] - vals[1]) { raw[0] } else { raw[2] };
    let mut out = vec![centred[0], raw[0]];
    if geom::dot(distinct, raw[0]).abs() < 0.999 {
        out.push(distinct);
    }
    out
}

/// Each point's height along the axis through `p` and its distance from that axis.
fn profile(points: &[V3], p: V3, a: V3) -> Vec<[f64; 2]> {
    points
        .iter()
        .map(|x| {
            let w = geom::sub(*x, p);
            let h = geom::dot(w, a);
            [geom::norm(geom::sub(w, geom::scale(a, h))), h]
        })
        .collect()
}

pub fn cylinder(s: &Sample) -> Vec<Surface> {
    let c = mean(s.points);
    let mut out = Vec::new();
    for a0 in axes(s) {
        // The points seen along the axis lie on a circle: its fit gives the axis' place exactly.
        let (u, v) = geom::frame(a0);
        let flat: Vec<[f64; 2]> = s.points.iter().map(|x| [geom::dot(geom::sub(*x, c), u), geom::dot(geom::sub(*x, c), v)]).collect();
        let Some((m, r0)) = fit::circle_fit(&flat) else { continue };
        let p0 = geom::add(c, geom::add(geom::scale(u, m[0]), geom::scale(v, m[1])));
        let make = |q: &[f64]| Surface::Cylinder { origin: shift(p0, a0, q[2], q[3]), axis: tilt(a0, q[0], q[1]), radius: q[4] };
        let start = vec![0.0, 0.0, 0.0, 0.0, r0];
        if !close_start(&make(&start), s.points, 0.05 * r0) {
            continue;
        }
        let q = refine(start, s.points, &make);
        out.push(make(&q));
    }
    out
}

pub fn cone(s: &Sample) -> Vec<Surface> {
    let c = mean(s.points);
    let mut out = Vec::new();
    for a0 in axes(s) {
        let Some(p0) = axis_point(s, a0, c) else { continue };
        // The profile is a line ρ = k (h − h0): the apex at h0, the half angle atan k.
        let prof = profile(s.points, p0, a0);
        let Some((k, h0)) = line_rho(&prof) else { continue };
        // The distance to a cone counts both nappes, so the slope's sign doesn't matter.
        let k = k.abs();
        if k < 1e-6 {
            continue;
        }
        let make = |q: &[f64]| {
            let a = tilt(a0, q[0], q[1]);
            Surface::Cone { apex: geom::add(shift(p0, a0, q[2], q[3]), geom::scale(a, q[4])), axis: a, half_angle: q[5].atan() }
        };
        let start = vec![0.0, 0.0, 0.0, 0.0, h0, k];
        let mean_rho = prof.iter().map(|q| q[0]).sum::<f64>() / prof.len().max(1) as f64;
        if !close_start(&make(&start), s.points, 0.25 * mean_rho) {
            continue;
        }
        let q = refine(start, s.points, &make);
        out.push(make(&[q[0], q[1], q[2], q[3], q[4], q[5].abs()]));
    }
    out
}

/// A line ρ = k (h − h0) through the profile points (least squares of ρ on h).
fn line_rho(prof: &[[f64; 2]]) -> Option<(f64, f64)> {
    let n = prof.len() as f64;
    if prof.len() < 2 {
        return None;
    }
    let (mr, mh) = prof.iter().fold((0.0, 0.0), |a, p| (a.0 + p[0] / n, a.1 + p[1] / n));
    let (mut shh, mut shr) = (0.0, 0.0);
    for p in prof {
        shh += (p[1] - mh).powi(2);
        shr += (p[1] - mh) * (p[0] - mr);
    }
    if shh <= 1e-24 {
        return None;
    }
    let k = shr / shh;
    // ρ = mr + k (h − mh) = k (h − (mh − mr / k)).
    (k.abs() > 1e-12).then(|| (k, mh - mr / k))
}

pub fn sphere(s: &Sample) -> Vec<Surface> {
    let Some(c0) = centre_point(s) else { return Vec::new() };
    let r0 = s.points.iter().map(|x| geom::norm(geom::sub(*x, c0))).sum::<f64>() / s.points.len().max(1) as f64;
    let make = |q: &[f64]| Surface::Sphere { centre: [q[0], q[1], q[2]], radius: q[3] };
    let start = vec![c0[0], c0[1], c0[2], r0];
    if !close_start(&make(&start), s.points, 0.05 * r0) {
        return Vec::new();
    }
    let q = refine(start, s.points, &make);
    vec![make(&q)]
}

pub fn torus(s: &Sample) -> Vec<Surface> {
    let c = mean(s.points);
    let mut out = Vec::new();
    for a0 in axes(s) {
        let Some(p0) = axis_point(s, a0, c) else { continue };
        // The profile is a circle off the axis: (major, h0) its centre, minor its radius.
        let prof = profile(s.points, p0, a0);
        let Some((m, r)) = fit::circle_fit(&prof) else { continue };
        if m[0] <= 1e-9 {
            continue;
        }
        let make = |q: &[f64]| {
            let a = tilt(a0, q[0], q[1]);
            Surface::Torus { centre: geom::add(shift(p0, a0, q[2], q[3]), geom::scale(a, q[4])), axis: a, major: q[5], minor: q[6] }
        };
        let start = vec![0.0, 0.0, 0.0, 0.0, m[1], m[0], r];
        // A torus' start is rough (its axis point from normal lines, some nearly parallel to the
        // axis): within its tube's radius.
        if !close_start(&make(&start), s.points, r) {
            continue;
        }
        let q = refine(start, s.points, &make);
        if q[5] > 0.0 && q[6] > 0.0 {
            out.push(make(&q));
        }
    }
    out
}

/// Each point's [`signed`] residual, in order.
fn each_signed(s: &Surface, points: &[V3], mut each: impl FnMut(f64)) {
    match s {
        Surface::Cone { .. } => s.distances(points, each),
        _ => points.iter().for_each(|x| each(signed(s, *x))),
    }
}

/// A residual with a sign where the surface has a side (so the refinement can cross it).
fn signed(s: &Surface, x: V3) -> f64 {
    match s {
        Surface::Plane { point, normal } => geom::dot(geom::sub(x, *point), *normal),
        Surface::Cylinder { origin, axis, radius } => {
            let v = geom::sub(x, *origin);
            geom::norm(geom::sub(v, geom::scale(*axis, geom::dot(v, *axis)))) - radius
        }
        Surface::Sphere { centre, radius } => geom::norm(geom::sub(x, *centre)) - radius,
        Surface::Torus { centre, axis, major, minor } => {
            let v = geom::sub(x, *centre);
            let h = geom::dot(v, *axis);
            let rho = geom::norm(geom::sub(v, geom::scale(*axis, h)));
            ((rho - major).powi(2) + h * h).sqrt() - minor
        }
        Surface::Cone { .. } => s.distance(x),
    }
}

/// Surfaces of revolution about a known axis (through `p` along `a`, from a face already found:
/// a chamfer's narrow cone band has too few normals to find its own), fitted on the profile and
/// refined; those within `eps`.
pub fn about_axis(s: &Sample, p: V3, a: V3, eps: f64) -> Vec<(Surface, f64)> {
    about_axis_kinds(s, p, a, eps, 5)
}

/// [`about_axis`] for the kinds below `below` in rank (cylinder 1, cone 2, torus 4). Only a
/// starting guess already within 50 ε (a torus: or a tenth of its tube's radius) is refined: most known axes are not the face's, and each
/// refinement costs hundreds of distance evaluations per point (decision 130).
pub fn about_axis_kinds(s: &Sample, p: V3, a: V3, eps: f64, below: u8) -> Vec<(Surface, f64)> {
    let prof = profile(s.points, p, a);
    let n = prof.len().max(1) as f64;
    let near = |c: &Surface| max_residual(c, s.points) <= 50.0 * eps;
    let mut out: Vec<Surface> = Vec::new();
    // Cylinder: the mean radius.
    if below > 1 {
        let r = prof.iter().map(|q| q[0]).sum::<f64>() / n;
        let make_cyl = |q: &[f64]| Surface::Cylinder { origin: shift(p, a, q[2], q[3]), axis: tilt(a, q[0], q[1]), radius: q[4] };
        if near(&make_cyl(&[0.0, 0.0, 0.0, 0.0, r])) {
            out.push(make_cyl(&refine(vec![0.0, 0.0, 0.0, 0.0, r], s.points, &make_cyl)));
        }
    }
    // Cone: a line in the profile.
    if below > 2
        && let Some((k, h0)) = line_rho(&prof)
        && k.abs() > 1e-6
    {
        let make = |q: &[f64]| {
            let ax = tilt(a, q[0], q[1]);
            Surface::Cone { apex: geom::add(shift(p, a, q[2], q[3]), geom::scale(ax, q[4])), axis: ax, half_angle: q[5].abs().atan() }
        };
        let start = vec![0.0, 0.0, 0.0, 0.0, h0, k.abs()];
        if near(&make(&start)) {
            out.push(make(&refine(start, s.points, &make)));
        }
    }
    // Torus: a circle off the axis in the profile.
    if below > 4
        && let Some((m, rr)) = fit::circle_fit(&prof)
        && m[0] > 1e-9
    {
        let make = |q: &[f64]| {
            let ax = tilt(a, q[0], q[1]);
            Surface::Torus { centre: geom::add(shift(p, a, q[2], q[3]), geom::scale(ax, q[4])), axis: ax, major: q[5], minor: q[6] }
        };
        // A looser gate: on a small patch of a blend the profile's circle fit starts well off,
        // and only the refinement brings it in (golden filleted-boss); a tenth of the tube's
        // radius still rules out the axes that are not the blend's.
        let start = vec![0.0, 0.0, 0.0, 0.0, m[1], m[0], rr];
        if max_residual(&make(&start), s.points) <= (50.0 * eps).max(0.1 * rr) {
            out.push(make(&refine(start, s.points, &make)));
        }
    }
    out.into_iter().filter_map(|c| s.judge(&c, eps).map(|r| (c, r))).collect()
}

/// The simplest surface of a kind ranked below `below` (plane 0, cylinder 1, cone 2, sphere 3,
/// torus 4) that fits every point within `eps`: each kind is tried in turn, simplest first, and
/// the first that fits is the answer.
pub fn simplest_below(s: &Sample, eps: f64, below: u8) -> Option<Surface> {
    let fits = |cands: Vec<Surface>| cands.into_iter().filter_map(|c| s.judge(&c, eps).map(|r| (r, c))).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, c)| c);
    if below > 0 && let Some(p) = fits(plane(s.points).into_iter().collect()) {
        return Some(p);
    }
    if below > 1 && let Some(c) = fits(cylinder(s)) {
        return Some(c);
    }
    if below > 2 && let Some(c) = fits(cone(s)) {
        return Some(c);
    }
    if below > 3 && let Some(c) = fits(sphere(s)) {
        return Some(c);
    }
    None
}

/// The best surface of each kind that fits every point within `eps`, simplest kind first: a
/// plane, a cylinder, a sphere, a cone, a torus. Each with its largest residual.
pub fn candidates(s: &Sample, eps: f64) -> Vec<(Surface, f64)> {
    let pick = |cands: Vec<Surface>| -> Option<(Surface, f64)> {
        cands.into_iter().filter_map(|c| s.judge(&c, eps).map(|r| (c, r))).min_by(|a, b| a.1.total_cmp(&b.1))
    };
    let mut out = Vec::new();
    if let Some(p) = plane(s.points) {
        let r = max_residual(&p, s.points);
        if r <= eps {
            out.push((p, r));
            // A plane fits: anything curved through flat points is a worse description.
            return out;
        }
    }
    out.extend(pick(cylinder(s)));
    out.extend(pick(sphere(s)));
    out.extend(pick(cone(s)));
    out.extend(pick(torus(s)));
    out
}

/// `like` refined on `points`, starting from its own parameters: a few Levenberg-Marquardt steps,
/// not a fit from scratch. For a face that has grown a little since `like` was fitted.
pub fn polish(like: &Surface, points: &[V3]) -> Surface {
    match like {
        Surface::Plane { .. } => plane(points).unwrap_or_else(|| like.clone()),
        Surface::Cylinder { origin, axis, radius } => {
            let (p0, a0) = (*origin, *axis);
            let make = |q: &[f64]| Surface::Cylinder { origin: shift(p0, a0, q[2], q[3]), axis: tilt(a0, q[0], q[1]), radius: q[4] };
            make(&refine_n(vec![0.0, 0.0, 0.0, 0.0, *radius], points, &make, 8))
        }
        Surface::Cone { apex, axis, half_angle } => {
            let (p0, a0) = (*apex, *axis);
            let make = |q: &[f64]| {
                let a = tilt(a0, q[0], q[1]);
                Surface::Cone { apex: geom::add(shift(p0, a0, q[2], q[3]), geom::scale(a, q[4])), axis: a, half_angle: q[5].abs().atan() }
            };
            make(&refine_n(vec![0.0, 0.0, 0.0, 0.0, 0.0, half_angle.tan()], points, &make, 8))
        }
        Surface::Sphere { centre, radius } => {
            let make = |q: &[f64]| Surface::Sphere { centre: [q[0], q[1], q[2]], radius: q[3] };
            make(&refine_n(vec![centre[0], centre[1], centre[2], *radius], points, &make, 8))
        }
        Surface::Torus { centre, axis, major, minor } => {
            let (p0, a0) = (*centre, *axis);
            let make = |q: &[f64]| {
                let a = tilt(a0, q[0], q[1]);
                Surface::Torus { centre: geom::add(shift(p0, a0, q[2], q[3]), geom::scale(a, q[4])), axis: a, major: q[5], minor: q[6] }
            };
            make(&refine_n(vec![0.0, 0.0, 0.0, 0.0, 0.0, *major, *minor], points, &make, 8))
        }
    }
}

/// The same kind of surface as `like`, fitted to `s` within `eps`.
pub fn refit(like: &Surface, s: &Sample, eps: f64) -> Option<(Surface, f64)> {
    let cands = match like {
        Surface::Plane { .. } => plane(s.points).into_iter().collect(),
        Surface::Cylinder { .. } => cylinder(s),
        Surface::Sphere { .. } => sphere(s),
        Surface::Cone { .. } => cone(s),
        Surface::Torus { .. } => torus(s),
    };
    cands.into_iter().filter_map(|c| s.judge(&c, eps).map(|r| (c, r))).min_by(|a, b| a.1.total_cmp(&b.1))
}

/// The simplest surface that fits every point within `eps` (the first of [`candidates`]).
pub fn best(s: &Sample, eps: f64) -> Option<(Surface, f64)> {
    candidates(s, eps).into_iter().next()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A grid of points on a surface of revolution about the axis through `o` along `a`, with
    /// profile `f(t) = (ρ, h)` for t in 0..1, over `sweep` radians; and its facets.
    /// A test mesh: its points and facets.
    type Mesh = (Vec<V3>, Vec<Facet>);

    fn revolved(o: V3, a: V3, sweep: f64, f: impl Fn(f64) -> (f64, f64)) -> Mesh {
        let (u, v) = geom::frame(a);
        let (nu, nv) = (24usize, 8usize);
        let at = |i: usize, j: usize| -> V3 {
            let th = sweep * i as f64 / nu as f64;
            let (rho, h) = f(j as f64 / nv as f64);
            let radial = geom::add(geom::scale(u, rho * th.cos()), geom::scale(v, rho * th.sin()));
            geom::add(o, geom::add(radial, geom::scale(a, h)))
        };
        let mut pts = Vec::new();
        let mut facets = Vec::new();
        for i in 0..=nu {
            for j in 0..=nv {
                // Staggered by up to 1e-6 mm of noise each way (more than float32 coordinates
                // of a part this size carry).
                let mut p = at(i, j);
                for (k, c) in p.iter_mut().enumerate() {
                    *c += 1e-6 * ((((i * 7 + j * 3 + k * 5) % 11) as f64) / 5.0 - 1.0);
                }
                pts.push(p);
                if i < nu && j < nv {
                    for t in [[at(i, j), at(i + 1, j), at(i + 1, j + 1)], [at(i, j), at(i + 1, j + 1), at(i, j + 1)]] {
                        let n = geom::cross(geom::sub(t[1], t[0]), geom::sub(t[2], t[0]));
                        let area = 0.5 * geom::norm(n);
                        if let Some(n) = geom::unit(n) {
                            let c = geom::scale(geom::add(geom::add(t[0], t[1]), t[2]), 1.0 / 3.0);
                            facets.push((c, n, area));
                        }
                    }
                }
            }
        }
        (pts, facets)
    }

    const A: V3 = [0.36, 0.48, 0.8];
    const O: V3 = [3.0, -2.0, 5.0];

    #[test]
    fn eigen_of_a_diagonal_and_a_rotated_matrix() {
        let (vals, vecs) = sym_eigen([[3.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 2.0]]);
        assert_eq!(vals, [1.0, 2.0, 3.0]);
        assert!((vecs[0][1].abs() - 1.0).abs() < 1e-12);
        let m = [[2.0, 1.0, 0.0], [1.0, 2.0, 0.0], [0.0, 0.0, 5.0]];
        let (vals, _) = sym_eigen(m);
        assert!((vals[0] - 1.0).abs() < 1e-12 && (vals[1] - 3.0).abs() < 1e-12 && (vals[2] - 5.0).abs() < 1e-12);
    }

    #[test]
    fn each_surface_is_found_and_the_simplest_wins() {
        let eps = 1e-4;
        let cases: Vec<(&str, Mesh)> = vec![
            ("cylinder", revolved(O, A, 2.0, |t| (6.0, 10.0 * t))),
            ("cone", revolved(O, A, 3.0, |t| (2.0 + 3.0 * t, 8.0 * t))),
            ("sphere", revolved(O, A, 2.5, |t| ((0.3 + 1.2 * t).sin() * 7.0, (0.3 + 1.2 * t).cos() * 7.0))),
            ("torus", revolved(O, A, 1.5, |t| (20.0 + 4.0 * (0.5 + 2.0 * t).cos(), 4.0 * (0.5 + 2.0 * t).sin()))),
        ];
        for (name, (pts, facets)) in &cases {
            let s = Sample { points: pts, facets, chords: &[] };
            let (found, r) = best(&s, eps).unwrap_or_else(|| panic!("{name}: no fit"));
            let kind = match found {
                Surface::Plane { .. } => "plane",
                Surface::Cylinder { .. } => "cylinder",
                Surface::Cone { .. } => "cone",
                Surface::Sphere { .. } => "sphere",
                Surface::Torus { .. } => "torus",
            };
            assert_eq!(kind, *name, "residual {r}");
            assert!(r <= eps, "{name}: {r}");
        }
    }

    #[test]
    fn the_fitted_parameters_are_the_true_ones() {
        let (pts, facets) = revolved(O, A, 2.0, |t| (6.0, 10.0 * t));
        match best(&Sample { points: &pts, facets: &facets, chords: &[] }, 1e-4) {
            Some((Surface::Cylinder { radius, axis, .. }, _)) => {
                assert!((radius - 6.0).abs() < 1e-5, "{radius}");
                assert!(geom::dot(axis, A).abs() > 1.0 - 1e-9);
            }
            other => panic!("{other:?}"),
        }
        let (pts, facets) = revolved(O, A, 1.5, |t| (20.0 + 4.0 * (0.5 + 2.0 * t).cos(), 4.0 * (0.5 + 2.0 * t).sin()));
        match best(&Sample { points: &pts, facets: &facets, chords: &[] }, 1e-4) {
            Some((Surface::Torus { major, minor, .. }, _)) => assert!((major - 20.0).abs() < 1e-4 && (minor - 4.0).abs() < 1e-4, "{major} {minor}"),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_torus_too_large_for_its_numbers_fits_nothing() {
        let far = Surface::Torus { centre: O, axis: A, major: 7.5e16, minor: 7.5e16 };
        assert!(max_residual(&far, &[[1.0, 2.0, 3.0], [40.0, -7.0, 9.0]]) > 1.0);
    }

    #[test]
    fn a_flat_grid_is_a_plane() {
        let pts: Vec<V3> = (0..30).map(|i| [f64::from(i % 6), f64::from(i / 6), 2.0]).collect();
        let (s, r) = best(&Sample { points: &pts, facets: &[], chords: &[] }, 1e-6).unwrap_or_else(|| panic!("no fit"));
        assert!(matches!(s, Surface::Plane { .. }) && r < 1e-12);
    }
}
