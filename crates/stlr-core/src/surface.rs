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

/// Distance from `p` to the exact surfaces of a body, using `tree` (a mesh of that body, made
/// with chord tolerance `chord`) to find which faces are near: a face counts when its surface
/// passes within `2 * chord` of the mesh point nearest to `p`. A point near no known surface (a
/// face of a kind not listed) falls back to its distance to the mesh.
pub fn distance(p: V3, tree: &Tree, surfaces: &[Surface], chord: f64) -> Option<f64> {
    let (mesh_d, q) = tree.nearest(p)?;
    let near = 2.0 * chord + 1e-6;
    let exact = surfaces
        .iter()
        .filter(|s| s.distance(q) <= near)
        .map(|s| s.distance(p))
        .fold(f64::INFINITY, f64::min);
    Some(if exact.is_finite() { exact } else { mesh_d })
}

/// [`distance`] for many points, summed up.
pub fn one_way_exact(points: &[V3], tree: &Tree, surfaces: &[Surface], chord: f64, tolerance: f64) -> OneWay {
    OneWay::of(points.iter().filter_map(|&p| Some((p, distance(p, tree, surfaces, chord)?))), tolerance)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::box_soup;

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
