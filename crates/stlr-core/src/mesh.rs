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
    /// How far its points may be off their surfaces, where that is more than an STL's numbers are
    /// off ([`crate::settle`]).
    pub(crate) off: f64,
    /// How far its points were off before they were put back on their surfaces.
    pub(crate) was_off: f64,
    /// [`crate::segment::patches`] at [`crate::segment::SHARP_DEG`], made once: every stage of
    /// the analysis asks for it, and on a big mesh it is most of the cost.
    sharp_patches: std::sync::OnceLock<crate::segment::Patches>,
    /// The direction analysis's per-patch sums and candidate directions, made once.
    pub(crate) directions_cache: std::sync::OnceLock<crate::prism::Shared>,
    /// [`Mesh::stats`], made once: the recognisers ask for the box and the size at every step.
    stats: std::sync::OnceLock<Stats>,
    /// What answers [`Mesh::contains`] without a look at every triangle, made once.
    inside: std::sync::OnceLock<Option<crate::inside::Inside>>,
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

/// One of the separate bodies of a mesh ([`Mesh::bodies`]).
#[derive(Debug, Clone, PartialEq)]
pub struct Body {
    /// Its triangles, its hollows' among them, in the mesh's order.
    pub triangles: Vec<u32>,
    /// How many closed hollows it has inside.
    pub hollows: usize,
    pub bbox_min: V3,
    pub bbox_max: V3,
    /// Its volume, less its hollows'.
    pub volume: f64,
}

impl Mesh {
    /// Weld corners closer than `rel_tol` times the box diagonal (CAD exports share exact
    /// coordinates, so a tiny tolerance only merges float noise).
    /// The same triangles on moved vertices, with nothing cached from this mesh.
    pub fn moved(&self, vertices: Vec<V3>) -> Mesh {
        Mesh { vertices, triangles: self.triangles.clone(), dropped_degenerate: self.dropped_degenerate, weld: self.weld, was_off: self.was_off, ..Mesh::default() }
    }

    /// How far apart, in mm, the same length may be found on two copies of a feature. Its ends are
    /// where fitted walls meet, which lie further off than the STL's points do (decision 556-p4.1).
    pub(crate) fn alike(&self) -> f64 {
        (6.0 * self.was_off).clamp(1e-3, 0.015)
    }

    /// Other triangles on the same vertices, with nothing cached from this mesh.
    pub fn with(&self, triangles: Vec<[u32; 3]>) -> Mesh {
        Mesh { triangles, ..self.moved(self.vertices.clone()) }
    }

    pub fn weld(soup: &Soup, rel_tol: f64) -> Mesh {
        Mesh::weld_with(soup, rel_tol, &mut |_| ())
    }

    /// [`Mesh::weld`], telling `kept` the place in the soup of each triangle that stays, in order.
    pub fn weld_with(soup: &Soup, rel_tol: f64, kept: &mut dyn FnMut(usize)) -> Mesh {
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
        for (k, t) in soup.triangles.iter().enumerate() {
            let ids = t.map(|p| find_or_add(p, &mut vertices));
            // Only a triangle with a repeated corner goes. A sliver with three distinct corners
            // stays even with no area: exporters use them to close T-junctions, and dropping them
            // would open the surface. Analyses skip triangles without a normal.
            if ids[0] == ids[1] || ids[1] == ids[2] || ids[0] == ids[2] {
                dropped += 1;
                continue;
            }
            kept(k);
            triangles.push(ids);
        }
        Mesh { vertices, triangles, dropped_degenerate: dropped, weld: tol, ..Mesh::default() }
    }

    /// One of [`Mesh::bodies`] as a mesh of its own, with only its vertices.
    pub fn body(&self, body: &Body) -> Mesh {
        let mut place = vec![u32::MAX; self.vertices.len()];
        let mut vertices = Vec::new();
        let mut triangles = Vec::with_capacity(body.triangles.len());
        for t in body.triangles.iter().filter_map(|&t| self.triangles.get(t as usize)) {
            triangles.push(t.map(|v| {
                if place[v as usize] == u32::MAX {
                    place[v as usize] = vertices.len() as u32;
                    vertices.push(self.vertices[v as usize]);
                }
                place[v as usize]
            }));
        }
        Mesh { vertices, triangles, weld: self.weld, ..Mesh::default() }
    }

    /// The mesh of only the given triangles (in that order), on the same vertices: an open piece
    /// of this one, for analysing a region (the plugin's blend builder fits faces only near the
    /// edges that need them).
    pub fn subset(&self, triangles: &[usize]) -> Mesh {
        Mesh {
            vertices: self.vertices.clone(),
            triangles: triangles.iter().filter_map(|&t| self.triangles.get(t).copied()).collect(),
            weld: self.weld,
            ..Mesh::default()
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
        let all = |q: V3| self.winding_of_all(q);
        let inside = self.inside.get_or_init(|| crate::inside::Inside::new(self));
        match inside.as_ref().and_then(|i| i.winding(self, p, &all)) {
            Some(times) => times > 0,
            None => all(p) > 0.5,
        }
    }

    /// The winding number at `p`, every triangle summed.
    pub(crate) fn winding_of_all(&self, p: V3) -> f64 {
        self.winding(0..self.triangles.len(), p)
    }

    /// Every triangle faces the other way, and nothing cached stays.
    pub fn turn(&mut self) {
        let triangles = self.triangles.iter().map(|t| [t[0], t[2], t[1]]).collect();
        *self = Mesh { vertices: std::mem::take(&mut self.vertices), triangles, dropped_degenerate: self.dropped_degenerate, weld: self.weld, ..Mesh::default() };
    }

    /// How many times the given triangles go round `p`.
    fn winding(&self, triangles: impl Iterator<Item = usize>, p: V3) -> f64 {
        let mut total = 0.0;
        for t in triangles {
            let Some([a, b, c]) = self.corners(t) else { continue };
            let (a, b, c) = (crate::geom::sub(a, p), crate::geom::sub(b, p), crate::geom::sub(c, p));
            let (la, lb, lc) = (crate::geom::norm(a), crate::geom::norm(b), crate::geom::norm(c));
            let det = crate::geom::dot(a, crate::geom::cross(b, c));
            let div = la * lb * lc + crate::geom::dot(a, b) * lc + crate::geom::dot(b, c) * la + crate::geom::dot(c, a) * lb;
            total += 2.0 * det.atan2(div);
        }
        total / (4.0 * std::f64::consts::PI)
    }

    /// The separate bodies of a closed mesh that faces outwards, largest first (decision
    /// 128-p1.1): its closed surfaces, each joined edge to edge. One that faces inwards and lies
    /// inside another is that body's hollow; any other is a body, one inside a hollow too.
    pub fn bodies(&self) -> Vec<Body> {
        let neighbours = self.neighbours();
        let mut shell = vec![u32::MAX; self.triangles.len()];
        let mut shells: Vec<Body> = Vec::new();
        for first in 0..self.triangles.len() {
            if shell[first] != u32::MAX {
                continue;
            }
            let id = shells.len() as u32;
            shell[first] = id;
            let mut triangles = vec![first as u32];
            let mut next = 0;
            while let Some(&t) = triangles.get(next) {
                next += 1;
                for &n in neighbours[t as usize].iter().flatten() {
                    if shell[n as usize] == u32::MAX {
                        shell[n as usize] = id;
                        triangles.push(n);
                    }
                }
            }
            triangles.sort_unstable();
            let corners = || triangles.iter().filter_map(|&t| self.corners(t as usize));
            let (bbox_min, bbox_max) = geom::bounds(corners().flatten()).unwrap_or(([0.0; 3], [0.0; 3]));
            // Relative to the box corner, as `stats` does.
            let volume = corners().map(|c| c.map(|p| geom::sub(p, bbox_min))).map(|[a, b, c]| geom::dot(a, geom::cross(b, c)) / 6.0).sum();
            shells.push(Body { triangles, hollows: 0, bbox_min, bbox_max, volume });
        }
        let (mut out, inward): (Vec<Body>, Vec<Body>) = shells.into_iter().partition(|s| s.volume >= 0.0);
        out.sort_by(|a, b| b.volume.total_cmp(&a.volume));
        let outer: Vec<Body> = out.clone();
        for h in inward {
            // The smallest body round it.
            let inside = |b: &Body| {
                (0..3).all(|k| b.bbox_min[k] <= h.bbox_min[k] && h.bbox_max[k] <= b.bbox_max[k])
                    && h.triangles.first().and_then(|&t| self.corners(t as usize)).is_some_and(|c| self.winding(b.triangles.iter().map(|&t| t as usize), c[0]) > 0.5)
            };
            match outer.iter().rposition(inside) {
                Some(k) => {
                    out[k].triangles.extend(&h.triangles);
                    out[k].hollows += 1;
                    out[k].volume += h.volume;
                }
                None => out.push(Body { volume: -h.volume, ..h }),
            }
        }
        for b in &mut out {
            b.triangles.sort_unstable();
        }
        out.sort_by(|a, b| b.volume.total_cmp(&a.volume));
        out
    }

    pub fn stats(&self) -> Stats {
        self.stats.get_or_init(|| self.count()).clone()
    }

    fn count(&self) -> Stats {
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

    /// The solid of the grid cells between `at`'s values that `solid` keeps (by place along x, y
    /// and z), each corner moved by `to`: a closed mesh of a made-up stepped or warped part.
    pub fn cells(at: [&[f64]; 3], solid: &dyn Fn([usize; 3]) -> bool, to: &dyn Fn(V3) -> V3) -> Mesh {
        let size = at.map(|a| a.len() - 1);
        let full = |c: [Option<usize>; 3]| matches!(c, [Some(x), Some(y), Some(z)] if x < size[0] && y < size[1] && z < size[2] && solid([x, y, z]));
        let mut triangles = Vec::new();
        for c in (0..size[0] * size[1] * size[2]).map(|i| [i % size[0], i / size[0] % size[1], i / size[0] / size[1]]) {
            for (k, up) in (0..3).flat_map(|k| [(k, false), (k, true)]) {
                let mut beside = c.map(Some);
                beside[k] = if up { Some(c[k] + 1) } else { c[k].checked_sub(1) };
                if !full(c.map(Some)) || full(beside) {
                    continue;
                }
                let corner = |i: usize, j: usize| {
                    let mut g = c;
                    g[k] += usize::from(up);
                    g[(k + 1) % 3] += i;
                    g[(k + 2) % 3] += j;
                    to([at[0][g[0]], at[1][g[1]], at[2][g[2]]])
                };
                let q = [corner(0, 0), corner(1, 0), corner(1, 1), corner(0, 1)];
                triangles.extend(if up { [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] } else { [[q[0], q[2], q[1]], [q[0], q[3], q[2]]] });
            }
        }
        triangles.retain(|t| t[0] != t[1] && t[1] != t[2] && t[2] != t[0]);
        Mesh::weld(&Soup { triangles, ascii: false }, 1e-9)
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
    fn separate_bodies_are_told_apart_and_a_hollow_is_its_bodys() {
        let boxes = |list: &[(f64, f64, bool)]| {
            let mut soup = Soup::default();
            for &(at, size, inwards) in list {
                let mut b = box_soup([at; 3], [at + size; 3]);
                if inwards {
                    b.triangles.iter_mut().for_each(|t| t.swap(1, 2));
                }
                soup.triangles.extend(b.triangles);
            }
            Mesh::weld(&soup, 1e-9)
        };
        let what = |m: &Mesh| m.bodies().iter().map(|b| (b.volume.round() as i64, b.hollows, b.triangles.len())).collect::<Vec<_>>();
        assert_eq!(what(&boxes(&[(0.0, 10.0, false)])), [(1000, 0, 12)]);
        // A small box, and a larger one with a hollow, listed hollow first.
        let two = boxes(&[(22.0, 4.0, true), (0.0, 5.0, false), (20.0, 10.0, false)]);
        assert_eq!(what(&two), [(936, 1, 24), (125, 0, 12)]);
        assert_eq!(two.bodies()[0].bbox_min, [20.0; 3]);
        assert_eq!(two.bodies()[1].triangles, (12..24).collect::<Vec<u32>>());
        // Each on its own: closed, with only its own vertices.
        let own: Vec<_> = two.bodies().iter().map(|b| two.body(b).stats()).map(|s| (s.closed(), s.vertices, s.volume.round() as i64, s.bbox_min)).collect();
        assert_eq!(own, [(true, 16, 936, [20.0; 3]), (true, 8, 125, [0.0; 3])]);
        // A ball in a cage: a body inside the hollow, with a hollow of its own.
        assert_eq!(what(&boxes(&[(0.0, 10.0, false), (1.0, 8.0, true), (3.0, 4.0, false), (4.0, 2.0, true)])), [(488, 1, 24), (56, 1, 24)]);
        // Two that touch at one corner stay two; one facing inwards on its own is a body.
        assert_eq!(what(&boxes(&[(0.0, 5.0, false), (5.0, 10.0, false)])), [(1000, 0, 12), (125, 0, 12)]);
        assert_eq!(what(&boxes(&[(0.0, 5.0, true), (20.0, 10.0, false)])), [(1000, 0, 12), (125, 0, 12)]);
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
