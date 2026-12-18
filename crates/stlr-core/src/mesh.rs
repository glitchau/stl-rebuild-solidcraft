//! An indexed triangle mesh welded from a soup, with the edge adjacency the segmentation walks.

use std::collections::HashMap;

use crate::geom::{self, V3};
use crate::stl::Soup;

#[derive(Debug, Clone, Default)]
pub struct Mesh {
    pub vertices: Vec<V3>,
    pub triangles: Vec<[u32; 3]>,
    /// Triangles dropped while welding: two corners on one point.
    pub dropped_degenerate: usize,
    /// The weld distance used, in the file's units.
    pub weld: f64,
    /// [`crate::segment::patches`] at [`crate::segment::SHARP_DEG`], made once: every stage of
    /// the analysis asks for it, and on a big mesh it is most of the cost.
    sharp_patches: std::sync::OnceLock<crate::segment::Patches>,
    /// The direction analysis's per-patch sums and candidate directions, made once.
    pub(crate) directions_cache: std::sync::OnceLock<crate::prism::Shared>,
}

/// What a quick look at a mesh says about it.
#[derive(Debug, Clone, PartialEq)]
pub struct Stats {
    pub triangles: usize,
    pub vertices: usize,
    pub bbox_min: V3,
    pub bbox_max: V3,
    pub area: f64,
    /// Signed volume by the divergence theorem: meaningful only for a closed, oriented mesh.
    pub volume: f64,
    /// Edges used by one triangle only (holes in the surface).
    pub open_edges: usize,
    /// Edges used by more than two triangles.
    pub nonmanifold_edges: usize,
    /// Edges whose two triangles run along it the same way (flipped neighbours).
    pub misoriented_edges: usize,
}

impl Stats {
    pub fn closed(&self) -> bool {
        self.open_edges == 0 && self.nonmanifold_edges == 0 && self.misoriented_edges == 0
    }
}

impl Mesh {
    /// Weld corners closer than `rel_tol` times the box diagonal (CAD exports share exact
    /// coordinates, so a tiny tolerance only merges float noise).
    /// The same triangles on moved vertices, with nothing cached from this mesh.
    pub fn moved(&self, vertices: Vec<V3>) -> Mesh {
        Mesh { vertices, triangles: self.triangles.clone(), dropped_degenerate: self.dropped_degenerate, weld: self.weld, ..Mesh::default() }
    }

    pub fn weld(soup: &Soup, rel_tol: f64) -> Mesh {
        let Some((lo, hi)) = geom::bounds(soup.triangles.iter().flatten().copied()) else {
            return Mesh::default();
        };
        let diag = geom::norm(geom::sub(hi, lo)).max(1e-12);
        let tol = (rel_tol * diag).max(1e-12);
        let cell = |p: V3| -> [i64; 3] {
            // Coordinates are finite and bounded by the box, so the cast is in range.
            [0, 1, 2].map(|k| ((p[k] - lo[k]) / tol).floor() as i64)
        };
        // Each grid cell holds its newest vertex; `next` chains to the cell's earlier ones. Lean
        // on purpose: a plugin run has 128 MiB at most, and a Vec per cell cost more than the
        // triangles themselves.
        // A closed mesh has about half as many vertices as triangles.
        let expect = soup.triangles.len() / 2 + 16;
        let mut grid: HashMap<[i64; 3], u32> = HashMap::with_capacity(expect);
        let mut next: Vec<u32> = Vec::with_capacity(expect);
        let mut vertices: Vec<V3> = Vec::with_capacity(expect);
        let mut find_or_add = |p: V3, vertices: &mut Vec<V3>| -> u32 {
            let c = cell(p);
            for dx in -1..=1 {
                for dy in -1..=1 {
                    for dz in -1..=1 {
                        let mut at = grid.get(&[c[0] + dx, c[1] + dy, c[2] + dz]).copied();
                        while let Some(id) = at.filter(|id| *id != u32::MAX) {
                            let q = vertices.get(id as usize).copied().unwrap_or([f64::NAN; 3]);
                            if geom::norm(geom::sub(p, q)) <= tol {
                                return id;
                            }
                            at = next.get(id as usize).copied();
                        }
                    }
                }
            }
            let id = u32::try_from(vertices.len()).unwrap_or(u32::MAX);
            vertices.push(p);
            next.push(grid.insert(c, id).unwrap_or(u32::MAX));
            id
        };
        let mut triangles = Vec::with_capacity(soup.triangles.len());
        let mut dropped = 0;
        for t in &soup.triangles {
            let ids = t.map(|p| find_or_add(p, &mut vertices));
            // Only a triangle with a repeated corner goes. A sliver with three distinct corners
            // stays even with no area: exporters use them to close T-junctions, and dropping them
            // would open the surface. Analyses skip triangles without a normal.
            if ids[0] == ids[1] || ids[1] == ids[2] || ids[0] == ids[2] {
                dropped += 1;
                continue;
            }
            triangles.push(ids);
        }
        Mesh { vertices, triangles, dropped_degenerate: dropped, weld: tol, sharp_patches: std::sync::OnceLock::new(), directions_cache: std::sync::OnceLock::new() }
    }

    /// The mesh of only the given triangles (in that order), on the same vertices: an open piece
    /// of this one, for analysing a region (the plugin's blend builder fits faces only near the
    /// edges that need them).
    pub fn subset(&self, triangles: &[usize]) -> Mesh {
        Mesh {
            vertices: self.vertices.clone(),
            triangles: triangles.iter().filter_map(|&t| self.triangles.get(t).copied()).collect(),
            dropped_degenerate: 0,
            weld: self.weld,
            sharp_patches: std::sync::OnceLock::new(),
            directions_cache: std::sync::OnceLock::new(),
        }
    }

    pub fn corners(&self, t: usize) -> Option<[V3; 3]> {
        let ids = self.triangles.get(t)?;
        Some([
            *self.vertices.get(ids[0] as usize)?,
            *self.vertices.get(ids[1] as usize)?,
            *self.vertices.get(ids[2] as usize)?,
        ])
    }

    /// Unit normal (by corner order) and area of triangle `t`.
    pub fn normal_area(&self, t: usize) -> Option<(V3, f64)> {
        let [a, b, c] = self.corners(t)?;
        let n = geom::cross(geom::sub(b, a), geom::sub(c, a));
        let len = geom::norm(n);
        Some((geom::unit(n)?, 0.5 * len))
    }

    /// For each triangle, its neighbour across each edge (edge k runs from corner k to k+1), when
    /// exactly one other triangle shares that edge. Non-manifold and open edges have none.
    pub fn neighbours(&self) -> Vec<[Option<u32>; 3]> {
        // Every half-edge as (edge key, triangle and side), sorted so an edge's users sit
        // together. Flat arrays, not a map of lists: a plugin run has 128 MiB at most.
        let mut half: Vec<(u64, u32, u8)> = Vec::with_capacity(3 * self.triangles.len());
        for (t, ids) in self.triangles.iter().enumerate() {
            for k in 0..3u8 {
                let a = ids[usize::from(k)];
                let b = ids[usize::from((k + 1) % 3)];
                let key = (u64::from(a.min(b)) << 32) | u64::from(a.max(b));
                half.push((key, u32::try_from(t).unwrap_or(u32::MAX), k));
            }
        }
        half.sort_unstable();
        let mut out = vec![[None; 3]; self.triangles.len()];
        // An edge with exactly two users links them; one used once or three times links nothing.
        for run in half.chunk_by(|x, y| x.0 == y.0) {
            if let [(_, t0, k0), (_, t1, k1)] = run {
                if let Some(slot) = out.get_mut(*t0 as usize) {
                    slot[usize::from(*k0)] = Some(*t1);
                }
                if let Some(slot) = out.get_mut(*t1 as usize) {
                    slot[usize::from(*k1)] = Some(*t0);
                }
            }
        }
        out
    }

    /// The patches at the usual angle, computed on first use.
    pub fn sharp_patches(&self) -> &crate::segment::Patches {
        self.sharp_patches.get_or_init(|| crate::segment::compute(self, crate::segment::SHARP_DEG))
    }

    /// Whether `p` is inside the closed mesh: its winding number, the triangles' solid angles
    /// seen from `p` summed (Van Oosterom and Strackee), is about one inside and zero outside.
    pub fn contains(&self, p: V3) -> bool {
        let mut total = 0.0;
        for t in 0..self.triangles.len() {
            let Some([a, b, c]) = self.corners(t) else { continue };
            let (a, b, c) = (crate::geom::sub(a, p), crate::geom::sub(b, p), crate::geom::sub(c, p));
            let (la, lb, lc) = (crate::geom::norm(a), crate::geom::norm(b), crate::geom::norm(c));
            let det = crate::geom::dot(a, crate::geom::cross(b, c));
            let div = la * lb * lc + crate::geom::dot(a, b) * lc + crate::geom::dot(b, c) * la + crate::geom::dot(c, a) * lb;
            total += 2.0 * det.atan2(div);
        }
        total / (4.0 * std::f64::consts::PI) > 0.5
    }

    pub fn stats(&self) -> Stats {
        let (bbox_min, bbox_max) = geom::bounds(self.vertices.iter().copied()).unwrap_or(([0.0; 3], [0.0; 3]));
        let mut area = 0.0;
        let mut volume = 0.0;
        for t in 0..self.triangles.len() {
            if let Some([a, b, c]) = self.corners(t) {
                // Relative to the box corner, so a part far from the origin keeps its precision.
                let (a, b, c) = (geom::sub(a, bbox_min), geom::sub(b, bbox_min), geom::sub(c, bbox_min));
                area += 0.5 * geom::norm(geom::cross(geom::sub(b, a), geom::sub(c, a)));
                volume += geom::dot(a, geom::cross(b, c)) / 6.0;
            }
        }
        // Each edge's uses, as (edge key, true when it runs from the lower to the higher vertex),
        // sorted so an edge's uses sit together: flat arrays fit a plugin's 128 MiB, maps don't.
        let mut uses: Vec<(u64, bool)> = Vec::with_capacity(3 * self.triangles.len());
        for ids in &self.triangles {
            for k in 0..3 {
                let (a, b) = (ids[k], ids[(k + 1) % 3]);
                uses.push(((u64::from(a.min(b)) << 32) | u64::from(a.max(b)), a < b));
            }
        }
        uses.sort_unstable();
        let (mut open, mut nonmanifold, mut misoriented) = (0, 0, 0);
        for run in uses.chunk_by(|x, y| x.0 == y.0) {
            let fwd = run.iter().filter(|u| u.1).count();
            let back = run.len() - fwd;
            match (fwd, back) {
                (1, 1) => {}
                (1, 0) | (0, 1) => open += 1,
                (2, 0) | (0, 2) => misoriented += 1,
                _ => nonmanifold += 1,
            }
        }
        Stats {
            triangles: self.triangles.len(),
            vertices: self.vertices.len(),
            bbox_min,
            bbox_max,
            area,
            volume,
            open_edges: open,
            nonmanifold_edges: nonmanifold,
            misoriented_edges: misoriented,
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A closed, outward-facing axis-aligned box as a soup, for tests across the crate.
    pub fn box_soup(lo: V3, hi: V3) -> Soup {
        let p = |i: usize| -> V3 {
            [
                if i & 1 == 0 { lo[0] } else { hi[0] },
                if i & 2 == 0 { lo[1] } else { hi[1] },
                if i & 4 == 0 { lo[2] } else { hi[2] },
            ]
        };
        // Quads by corner index, counter-clockwise seen from outside.
        let quads = [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]];
        let mut triangles = Vec::new();
        for q in quads {
            triangles.push([p(q[0]), p(q[1]), p(q[2])]);
            triangles.push([p(q[0]), p(q[2]), p(q[3])]);
        }
        Soup { triangles, ascii: false }
    }

    #[test]
    fn box_stats() {
        let mesh = Mesh::weld(&box_soup([1.0, 2.0, 3.0], [11.0, 7.0, 5.0]), 1e-9);
        let s = mesh.stats();
        assert_eq!((s.triangles, s.vertices), (12, 8));
        assert!(s.closed(), "{s:?}");
        assert!((s.volume - 100.0).abs() < 1e-9, "{}", s.volume);
        assert!((s.area - 2.0 * (50.0 + 20.0 + 10.0)).abs() < 1e-9);
        assert!(mesh.neighbours().iter().flatten().all(Option::is_some));
    }

    #[test]
    fn holes_and_flips_are_counted() {
        let mut soup = box_soup([0.0; 3], [1.0; 3]);
        soup.triangles.pop();
        let s = Mesh::weld(&soup, 1e-9).stats();
        assert_eq!(s.open_edges, 3);
        let mut soup = box_soup([0.0; 3], [1.0; 3]);
        soup.triangles[0].swap(1, 2);
        assert!(Mesh::weld(&soup, 1e-9).stats().misoriented_edges > 0);
    }

    #[test]
    fn collapsed_triangles_are_dropped_and_slivers_kept() {
        let mut soup = box_soup([0.0; 3], [1.0; 3]);
        soup.triangles.push([[0.0; 3], [0.0; 3], [1.0, 1.0, 0.0]]);
        let mesh = Mesh::weld(&soup, 1e-9);
        assert_eq!(mesh.dropped_degenerate, 1);
        assert_eq!(mesh.triangles.len(), 12);
        // A T-junction closed by a sliver: the bottom face split at a point on its edge, with a
        // zero-area triangle along that edge. Dropping it would leave open edges.
        let mut soup = box_soup([0.0; 3], [2.0, 1.0, 1.0]);
        let mid = [1.0, 0.0, 0.0];
        // Replace the front face (y = 0) with two triangles meeting at `mid`, plus the sliver.
        let front = |t: &[V3; 3]| t.iter().all(|p| p[1] == 0.0);
        soup.triangles.retain(|t| !front(t));
        soup.triangles.push([[0.0, 0.0, 0.0], mid, [0.0, 0.0, 1.0]]);
        soup.triangles.push([mid, [2.0, 0.0, 1.0], [0.0, 0.0, 1.0]]);
        soup.triangles.push([mid, [2.0, 0.0, 0.0], [2.0, 0.0, 1.0]]);
        soup.triangles.push([[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], mid]);
        let mesh = Mesh::weld(&soup, 1e-9);
        assert_eq!(mesh.dropped_degenerate, 0);
        assert!(mesh.normal_area(mesh.triangles.len() - 1).is_none());
        let s = mesh.stats();
        assert!(s.closed(), "{s:?}");
        assert!((s.volume - 2.0).abs() < 1e-12);
    }
}
