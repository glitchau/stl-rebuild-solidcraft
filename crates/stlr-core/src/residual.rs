//! Residual regions: where the STL is still off the rebuild after a build, grouped into connected
//! patches, each with its size, where it is, how far off, and which way (material the rebuild is
//! missing, or material it has that the STL doesn't).

use crate::geom::{self, V3};
use crate::mesh::Mesh;

#[derive(Debug, Clone, PartialEq)]
pub struct Region {
    /// STL vertices in it, all beyond the tolerance.
    pub vertices: usize,
    /// Its share of the STL's surface: a third of each triangle's area per vertex of it in the
    /// region, counting only triangles with at least two vertices off (a lone vertex at the hub
    /// of a fan of long triangles would otherwise claim a third of each).
    pub area: f64,
    pub centroid: V3,
    pub lo: V3,
    pub hi: V3,
    /// The largest distance in it, and where.
    pub max: f64,
    pub at: V3,
    /// Vertices outside the rebuild (the rebuild lacks material there) and inside it (the
    /// rebuild has material the STL doesn't).
    pub missing: usize,
    pub extra: usize,
}

impl Region {
    /// `"missing"`, `"extra"` or `"mixed"` (neither has three quarters of the vertices).
    pub fn kind(&self) -> &'static str {
        if 4 * self.missing >= 3 * self.vertices {
            "missing"
        } else if 4 * self.extra >= 3 * self.vertices {
            "extra"
        } else {
            "mixed"
        }
    }
}

fn find(parent: &mut [u32], mut i: u32) -> u32 {
    while let Some(&p) = parent.get(i as usize) {
        if p == i {
            break;
        }
        // Path halving.
        let gp = parent.get(p as usize).copied().unwrap_or(p);
        if let Some(slot) = parent.get_mut(i as usize) {
            *slot = gp;
        }
        i = gp;
    }
    i
}

/// The connected regions of STL vertices farther than `tolerance` from the rebuild, largest area
/// first. `distance[v]` is vertex `v`'s distance (`None`: not measured), and `outside[v]` whether
/// it lies outside the rebuild. Two vertices are connected when a triangle has both.
pub fn regions(mesh: &Mesh, distance: &[Option<f64>], outside: &[bool], tolerance: f64) -> Vec<Region> {
    let n = mesh.vertices.len();
    let off = |v: u32| distance.get(v as usize).copied().flatten().is_some_and(|d| d > tolerance);
    let mut parent: Vec<u32> = (0..n as u32).collect();
    let mut share = vec![0.0f64; n];
    for (t, ids) in mesh.triangles.iter().enumerate() {
        let offs = ids.iter().filter(|&&v| off(v)).count();
        let third = if offs >= 2 { mesh.normal_area(t).map_or(0.0, |(_, a)| a / 3.0) } else { 0.0 };
        for k in 0..3 {
            let (a, b) = (ids[k], ids[(k + 1) % 3]);
            if !off(a) {
                continue;
            }
            if let Some(s) = share.get_mut(a as usize) {
                *s += third;
            }
            if off(b) {
                let (ra, rb) = (find(&mut parent, a), find(&mut parent, b));
                if ra != rb
                    && let Some(slot) = parent.get_mut(ra as usize)
                {
                    *slot = rb;
                }
            }
        }
    }
    let mut index: std::collections::HashMap<u32, usize> = std::collections::HashMap::new();
    let mut out: Vec<Region> = Vec::new();
    let mut sums: Vec<V3> = Vec::new();
    for v in 0..n as u32 {
        if !off(v) {
            continue;
        }
        let Some(&p) = mesh.vertices.get(v as usize) else { continue };
        let d = distance.get(v as usize).copied().flatten().unwrap_or(0.0);
        let root = find(&mut parent, v);
        let k = *index.entry(root).or_insert_with(|| {
            out.push(Region { vertices: 0, area: 0.0, centroid: [0.0; 3], lo: p, hi: p, max: 0.0, at: p, missing: 0, extra: 0 });
            sums.push([0.0; 3]);
            out.len() - 1
        });
        let (Some(r), Some(sum)) = (out.get_mut(k), sums.get_mut(k)) else { continue };
        r.vertices += 1;
        r.area += share.get(v as usize).copied().unwrap_or(0.0);
        *sum = geom::add(*sum, p);
        r.lo = [r.lo[0].min(p[0]), r.lo[1].min(p[1]), r.lo[2].min(p[2])];
        r.hi = [r.hi[0].max(p[0]), r.hi[1].max(p[1]), r.hi[2].max(p[2])];
        if d > r.max {
            r.max = d;
            r.at = p;
        }
        if outside.get(v as usize).copied().unwrap_or(false) {
            r.missing += 1;
        } else {
            r.extra += 1;
        }
    }
    for (r, sum) in out.iter_mut().zip(&sums) {
        r.centroid = geom::scale(*sum, 1.0 / r.vertices.max(1) as f64);
    }
    out.sort_by(|a, b| b.area.total_cmp(&a.area));
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::box_soup;

    #[test]
    fn two_separate_patches_are_two_regions() {
        // Two boxes in one mesh: all of the first box's corners off and outside, two corners of
        // the second off and inside, sharing a triangle edge; the rest on.
        let mut soup = box_soup([0.0; 3], [1.0; 3]);
        soup.triangles.extend(box_soup([5.0, 0.0, 0.0], [6.0, 1.0, 1.0]).triangles);
        let mesh = Mesh::weld(&soup, 1e-9);
        let mut distance = vec![Some(0.0); mesh.vertices.len()];
        let mut outside = vec![false; mesh.vertices.len()];
        for (v, p) in mesh.vertices.iter().enumerate() {
            if p[0] < 2.0 {
                distance[v] = Some(0.5);
                outside[v] = true;
            } else if p[0] == 5.0 && p[2] == 0.0 {
                distance[v] = Some(if p[1] == 0.0 { 0.2 } else { 0.3 });
            }
        }
        let r = regions(&mesh, &distance, &outside, 0.1);
        assert_eq!(r.len(), 2);
        assert_eq!((r[0].vertices, r[0].kind()), (8, "missing"));
        assert!((r[0].area - 6.0).abs() < 1e-9, "{}", r[0].area);
        assert_eq!((r[1].vertices, r[1].kind(), r[1].max), (2, "extra", 0.3));
        assert_eq!(r[1].at, [5.0, 1.0, 0.0]);
        assert!(regions(&mesh, &distance, &outside, 1.0).is_empty());
    }

    #[test]
    fn a_lone_vertex_has_no_area() {
        // One corner of a box off: it is a region of its own, with no area, so it sorts last.
        let mesh = Mesh::weld(&box_soup([0.0; 3], [10.0; 3]), 1e-9);
        let mut distance = vec![Some(0.0); mesh.vertices.len()];
        let outside = vec![true; mesh.vertices.len()];
        let lone = mesh.vertices.iter().position(|p| *p == [0.0, 0.0, 0.0]).unwrap_or(0);
        distance[lone] = Some(0.5);
        let r = regions(&mesh, &distance, &outside, 0.1);
        assert_eq!(r.len(), 1);
        assert_eq!((r[0].vertices, r[0].area, r[0].max), (1, 0.0, 0.5));
    }
}
