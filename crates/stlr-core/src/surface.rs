//! Exact surfaces of a rebuilt body's faces (as SolidCraft's `model.faces` reports them), and
//! distances from points to them. The check uses these so its numbers are the rebuild's real
//! error, not the faceting of a mesh of it.

use crate::deviation::{OneWay, Tree};
use crate::geom::{self, V3};

#[derive(Debug, Clone, PartialEq)]
pub enum Surface {
    Plane { point: V3, normal: V3 },
    Cylinder { origin: V3, axis: V3, radius: f64 },
}

impl Surface {
    /// The point of the untrimmed surface nearest `p`.
    pub fn project(&self, p: V3) -> V3 {
        match self {
            Surface::Plane { point, normal } => geom::sub(p, geom::scale(*normal, geom::dot(geom::sub(p, *point), *normal))),
            Surface::Cylinder { origin, axis, radius } => {
                let v = geom::sub(p, *origin);
                let foot = geom::add(*origin, geom::scale(*axis, geom::dot(v, *axis)));
                match geom::unit(geom::sub(p, foot)) {
                    Some(u) => geom::add(foot, geom::scale(u, *radius)),
                    None => p,
                }
            }
        }
    }

    /// How far the body's mesh may be from a point that is truly on this face: planar facets lie
    /// on a plane, while a cylinder's facets cut inside it by up to the chord.
    fn mesh_slack(&self, chord: f64) -> f64 {
        match self {
            Surface::Plane { .. } => 1e-5,
            Surface::Cylinder { .. } => chord + 1e-5,
        }
    }

    /// Distance from `p` to the untrimmed surface.
    pub fn distance(&self, p: V3) -> f64 {
        match self {
            Surface::Plane { point, normal } => geom::dot(geom::sub(p, *point), *normal).abs(),
            Surface::Cylinder { origin, axis, radius } => {
                let v = geom::sub(p, *origin);
                let along = geom::dot(v, *axis);
                let radial = geom::norm(geom::sub(v, geom::scale(*axis, along)));
                (radial - radius).abs()
            }
        }
    }
}

/// The surfaces with repeats taken out: many faces of a stacked part lie on one plane, and each
/// is otherwise tried for every point measured (with a nearest-point query each for its trim).
/// Faces on one surface give the same answer, so one of them is enough.
pub fn distinct(surfaces: &[Surface]) -> Vec<Surface> {
    let key = |s: &Surface| -> Vec<i64> {
        let q = |v: f64| (v * 1e8).round() as i64;
        // A direction with its first clear component positive, so n and -n are one.
        let canon = |d: V3| -> V3 {
            let first = d.iter().copied().find(|c| c.abs() > 1e-9).unwrap_or(1.0);
            if first < 0.0 { geom::scale(d, -1.0) } else { d }
        };
        match s {
            Surface::Plane { point, normal } => {
                let n = canon(*normal);
                vec![0, q(n[0]), q(n[1]), q(n[2]), q(geom::dot(n, *point))]
            }
            Surface::Cylinder { origin, axis, radius } => {
                let a = canon(*axis);
                // The axis line's point nearest the origin.
                let o = geom::sub(*origin, geom::scale(a, geom::dot(*origin, a)));
                vec![1, q(a[0]), q(a[1]), q(a[2]), q(o[0]), q(o[1]), q(o[2]), q(*radius)]
            }
        }
    };
    let mut seen = std::collections::HashSet::new();
    surfaces.iter().filter(|s| seen.insert(key(s))).cloned().collect()
}

/// Distance from `p` to the exact surfaces of a body, using `tree` (a mesh of that body, made
/// with chord tolerance `chord`) to find which faces are near: a face counts when its surface
/// passes within `2 * chord` of the mesh point nearest to `p`. A point near no known surface (a
/// face of a kind not listed) falls back to its distance to the mesh.
///
/// Near a face of a kind not listed (a torus, a cone, a spline), the distance to the mesh can be
/// up to `chord` more than the true one, since the mesh's facets cut inside curved faces; that
/// share is taken off, so such a point is judged generously, never harshly. The flag says which
/// way it was measured.
pub fn distance(p: V3, tree: &Tree, surfaces: &[Surface], chord: f64) -> Option<(f64, bool)> {
    let (mesh_d, q) = tree.nearest(p)?;
    let near = 2.0 * chord + 1e-6;
    // A face counts when its surface passes near the mesh point nearest `p`, and `p` projected
    // onto it lands on the body (within the face's trim, not on its plane beyond its edge).
    let exact = surfaces
        .iter()
        .filter(|s| s.distance(q) <= near)
        .filter(|s| tree.nearest(s.project(p)).is_some_and(|(d, _)| d <= s.mesh_slack(chord)))
        // The true surface is within a chord of the mesh, so a face farther from `p` than the
        // mesh plus a chord is not the surface `p` is on (a cylinder beside a fillet's torus).
        .map(|s| s.distance(p))
        .filter(|d| *d <= mesh_d + chord + 1e-6)
        .fold(f64::INFINITY, f64::min);
    Some(if exact.is_finite() { (exact, true) } else { ((mesh_d - chord).max(0.0), false) })
}

/// [`distance`] for many points, summed up.
pub fn one_way_exact(points: &[V3], tree: &Tree, surfaces: &[Surface], chord: f64, tolerance: f64) -> OneWay {
    OneWay::of(points.iter().filter_map(|&p| Some((p, distance(p, tree, surfaces, chord)?.0))), tolerance)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::box_soup;

    #[test]
    fn repeated_surfaces_count_once() {
        let a = Surface::Plane { point: [0.0, 0.0, 2.0], normal: [0.0, 0.0, 1.0] };
        let b = Surface::Plane { point: [5.0, -3.0, 2.0], normal: [0.0, 0.0, -1.0] };
        let c = Surface::Plane { point: [0.0, 0.0, 2.5], normal: [0.0, 0.0, 1.0] };
        let d = Surface::Cylinder { origin: [1.0, 1.0, 0.0], axis: [0.0, 0.0, 1.0], radius: 3.0 };
        let e = Surface::Cylinder { origin: [1.0, 1.0, 7.0], axis: [0.0, 0.0, -1.0], radius: 3.0 };
        assert_eq!(distinct(&[a.clone(), b, c.clone(), d.clone(), e]), vec![a, c, d]);
    }

    #[test]
    fn distances() {
        let c = Surface::Cylinder { origin: [0.0; 3], axis: [0.0, 0.0, 1.0], radius: 2.0 };
        assert!((c.distance([3.0, 0.0, 7.0]) - 1.0).abs() < 1e-12);
        assert!((c.distance([0.0, 0.0, 0.0]) - 2.0).abs() < 1e-12);
        let p = Surface::Plane { point: [0.0, 0.0, 1.0], normal: [0.0, 0.0, 1.0] };
        assert!((p.distance([5.0, 5.0, -1.0]) - 2.0).abs() < 1e-12);
    }

    #[test]
    fn exact_distance_ignores_the_mesh_chord() {
        // A box's mesh is exact, so check a point a little above its top: 0.003 from the top plane.
        let tree = Tree::new(box_soup([0.0; 3], [10.0, 10.0, 1.0]).triangles);
        let top = Surface::Plane { point: [0.0, 0.0, 1.0], normal: [0.0, 0.0, 1.0] };
        let side = Surface::Plane { point: [0.0; 3], normal: [1.0, 0.0, 0.0] };
        let w = one_way_exact(&[[5.0, 5.0, 1.003]], &tree, &[top, side], 0.01, 0.002);
        assert!((w.max - 0.003).abs() < 1e-12);
        assert_eq!(w.beyond, 1);
    }
}
