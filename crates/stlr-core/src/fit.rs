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
    let accept = |c: P2, r: f64, fit: Option<(P2, f64)>| -> (P2, f64) {
        match fit {
            Some((c2, r2)) if (c2[0] - c[0]).hypot(c2[1] - c[1]) <= band && (r2 - r).abs() <= band => (c2, r2),
            _ => (c, r),
        }
    };
    let segs = lp
        .segs
        .iter()
        .map(|s| match s {
            Seg::Circle { c, r } => {
                let (c, r) = accept(*c, *r, circle_fit(&near(*c, *r, &|_| true)));
                Seg::Circle { c, r }
            }
            Seg::Arc { c, r, a, b, ccw } => {
                let ta = (a[1] - c[1]).atan2(a[0] - c[0]);
                let tb = (b[1] - c[1]).atan2(b[0] - c[0]);
                let tau = std::f64::consts::TAU;
                let sweep = if *ccw { (tb - ta).rem_euclid(tau) } else { -((ta - tb).rem_euclid(tau)) };
                let sweep = if sweep == 0.0 { if *ccw { tau } else { -tau } } else { sweep };
                let (start, inner) = (ta + 0.1 * sweep, 0.8 * sweep);
                let (c2, r2) = accept(*c, *r, circle_fit(&near(*c, *r, &|t| angle_in(t, start, inner))));
                Seg::Arc { c: c2, r: r2, a: *a, b: *b, ccw: *ccw }
            }
            Seg::Line { .. } => s.clone(),
        })
        .collect();
    Loop { segs }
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
    fn angles() {
        let q = std::f64::consts::FRAC_PI_2;
        assert!(angle_in(0.5, 0.0, q) && !angle_in(2.0, 0.0, q));
        assert!(angle_in(-0.5, 0.0, -q) && !angle_in(0.5, 0.0, -q));
        assert!(angle_in(3.1, 3.0, 1.0) && angle_in(-3.1, 3.0, 1.0));
    }
}
