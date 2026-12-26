//! Whether a point is inside a closed mesh, without looking at every triangle (decision 315-p4.1).
//!
//! Space is cut into cells. The cells that no triangle meets hang together in rooms, and one winding
//! number holds for a whole room. From any other point a short straight line leads to the nearest
//! such cell, and each triangle it crosses adds or takes one. A point on the surface, or a line that
//! passes close to an edge in all six directions, isn't answered here: the caller then sums up all
//! triangles, as it always did.

use std::sync::OnceLock;

use crate::geom::{self, V3};
use crate::mesh::Mesh;

/// Below this many triangles, summing them up is as fast.
const FEW: usize = 64;
/// The most cells: a plugin has 128 MiB for everything.
const CELLS: f64 = 200_000.0;
/// How near a triangle's plane or edge counts as on it, over the box's diagonal.
const NEAR: f64 = 1e-7;
/// The mark of a cell that a triangle meets.
const MET: u32 = u32::MAX;

#[derive(Debug, Clone)]
pub(crate) struct Inside {
    lo: V3,
    step: f64,
    n: [usize; 3],
    near: f64,
    /// Each cell's room, or [`MET`].
    room: Vec<u32>,
    /// A point in each room, and the winding number there once it was asked for.
    rooms: Vec<(V3, OnceLock<i32>)>,
    /// Where each cell's triangles start in `met`.
    start: Vec<u32>,
    met: Vec<u32>,
}

impl Inside {
    /// `None` where it doesn't pay or doesn't hold: a small mesh, or one that isn't closed.
    pub(crate) fn new(mesh: &Mesh) -> Option<Inside> {
        let s = mesh.stats();
        if mesh.triangles.len() < FEW || !s.closed() {
            return None;
        }
        let size = geom::sub(s.bbox_max, s.bbox_min);
        let diag = geom::norm(size);
        let want = (4.0 * mesh.triangles.len() as f64).clamp(4096.0, CELLS);
        // Cubes, with one empty layer all round; a flat box counts as a little thick.
        let step = (size.iter().map(|d| d.max(0.02 * diag)).product::<f64>() / want).cbrt();
        if !(step.is_finite() && step > 0.0) {
            return None;
        }
        // At most 50 cells across the thin way and `want` in all, so the casts are in range.
        let n = size.map(|d| (d / step).ceil() as usize + 3);
        let lo = s.bbox_min.map(|v| v - 1.5 * step);
        let mut me = Inside { lo, step, n, near: NEAR * diag, room: vec![0; n[0] * n[1] * n[2]], rooms: Vec::new(), start: Vec::new(), met: Vec::new() };
        // Counted first, then written: flat lists, as elsewhere in the mesh.
        let mut start = vec![0u32; me.room.len() + 1];
        for t in 0..mesh.triangles.len() {
            me.cells_met(mesh.corners(t)?, &mut |c| start[c + 1] += 1);
        }
        for c in 0..me.room.len() {
            start[c + 1] += start[c];
        }
        let mut next = start.clone();
        let mut met = vec![0u32; start[me.room.len()] as usize];
        for t in 0..mesh.triangles.len() {
            me.cells_met(mesh.corners(t)?, &mut |c| {
                met[next[c] as usize] = t as u32;
                next[c] += 1;
            });
        }
        (me.start, me.met) = (start, met);
        me.find_rooms();
        Some(me)
    }

    fn at(&self, c: [usize; 3]) -> usize {
        (c[0] * self.n[1] + c[1]) * self.n[2] + c[2]
    }

    fn middle(&self, c: [usize; 3]) -> V3 {
        [0, 1, 2].map(|k| self.lo[k] + (c[k] as f64 + 0.5) * self.step)
    }

    /// Every cell the triangle may meet, and perhaps a few beside it: the columns of cells its box
    /// covers along the way it faces most, each as far as its plane reaches there.
    fn cells_met(&self, t: [V3; 3], tell: &mut dyn FnMut(usize)) {
        let place = |v: f64, k: usize| (((v - self.lo[k]) / self.step).floor().max(0.0) as usize).min(self.n[k] - 1);
        let box_of = |k: usize| t.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), p| (l.min(p[k] - self.near), h.max(p[k] + self.near)));
        let n = geom::cross(geom::sub(t[1], t[0]), geom::sub(t[2], t[0]));
        let w = if n[0].abs() >= n[1].abs() && n[0].abs() >= n[2].abs() { 0 } else if n[1].abs() >= n[2].abs() { 1 } else { 2 };
        let (u, v) = ((w + 1) % 3, (w + 2) % 3);
        let (bu, bv, bw) = (box_of(u), box_of(v), box_of(w));
        let slope = [-n[u] / n[w], -n[v] / n[w]];
        for i in place(bu.0, u)..=place(bu.1, u) {
            for j in place(bv.0, v)..=place(bv.1, v) {
                // A sliver without a normal takes its whole box.
                let (mut l, mut h) = bw;
                if slope.iter().all(|s| s.is_finite()) {
                    let mid = [self.lo[u] + (i as f64 + 0.5) * self.step - t[0][u], self.lo[v] + (j as f64 + 0.5) * self.step - t[0][v]];
                    let up = t[0][w] + slope[0] * mid[0] + slope[1] * mid[1];
                    let reach = 0.5001 * self.step * (slope[0].abs() + slope[1].abs()) + self.near;
                    (l, h) = (l.max(up - reach), h.min(up + reach));
                }
                if l > h {
                    continue;
                }
                for m in place(l, w)..=place(h, w) {
                    let mut c = [0; 3];
                    (c[u], c[v], c[w]) = (i, j, m);
                    tell(self.at(c));
                }
            }
        }
    }

    fn find_rooms(&mut self) {
        for c in 0..self.room.len() {
            self.room[c] = if self.start[c] == self.start[c + 1] { MET - 1 } else { MET };
        }
        let mut open = Vec::new();
        for first in 0..self.room.len() {
            if self.room[first] != MET - 1 {
                continue;
            }
            let id = self.rooms.len() as u32;
            let split = |c: usize| [c / self.n[2] / self.n[1], c / self.n[2] % self.n[1], c % self.n[2]];
            self.rooms.push((self.middle(split(first)), OnceLock::new()));
            self.room[first] = id;
            open.push(first);
            while let Some(c) = open.pop() {
                let c = split(c);
                for k in 0..3 {
                    for up in [false, true] {
                        let mut b = c;
                        if (up && c[k] + 1 == self.n[k]) || (!up && c[k] == 0) {
                            continue;
                        }
                        b[k] = if up { c[k] + 1 } else { c[k] - 1 };
                        let b = self.at(b);
                        if self.room[b] == MET - 1 {
                            self.room[b] = id;
                            open.push(b);
                        }
                    }
                }
            }
        }
    }

    /// How many times `mesh` (the one this was made of) goes round `p`; `None` where the caller has
    /// to sum up the triangles. `all` does that, for a point in each room.
    pub(crate) fn winding(&self, mesh: &Mesh, p: V3, all: &dyn Fn(V3) -> f64) -> Option<i32> {
        let mut c = [0; 3];
        for k in 0..3 {
            let v = (p[k] - self.lo[k]) / self.step;
            if v.is_nan() {
                return None;
            }
            if v < 0.0 || v >= self.n[k] as f64 {
                return Some(0);
            }
            c[k] = v as usize;
        }
        let here = |room: u32| self.rooms.get(room as usize).map(|(q, w)| *w.get_or_init(|| all(*q).round() as i32));
        let room = self.room[self.at(c)];
        if room != MET {
            return here(room);
        }
        // The nearest room first.
        let mut ways: Vec<(usize, usize, bool)> = Vec::with_capacity(6);
        for k in 0..3 {
            for up in [false, true] {
                let most = if up { self.n[k] - 1 - c[k] } else { c[k] };
                if let Some(far) = (1..=most).find(|&i| self.room[self.along(c, k, up, i)] != MET) {
                    ways.push((far, k, up));
                }
            }
        }
        ways.sort_unstable();
        let mut near: Vec<u32> = Vec::new();
        ways.into_iter().find_map(|(far, k, up)| {
            near.clear();
            for i in 0..far {
                let at = self.along(c, k, up, i);
                near.extend(&self.met[self.start[at] as usize..self.start[at + 1] as usize]);
            }
            near.sort_unstable();
            near.dedup();
            let mut crossed = 0;
            let mut to = c;
            to[k] = if up { c[k] + far } else { c[k] - far };
            let end = (self.middle(to)[k] - p[k]).abs();
            for &t in &near {
                crossed += self.crossing(mesh.corners(t as usize)?, p, (k, up), end)?;
            }
            Some(here(self.room[self.along(c, k, up, far)])? + crossed)
        })
    }

    fn along(&self, c: [usize; 3], k: usize, up: bool, i: usize) -> usize {
        let mut b = c;
        b[k] = if up { c[k] + i } else { c[k] - i };
        self.at(b)
    }

    /// What the triangle adds to the winding number at `p`, seen along axis `k`: 1 where the line
    /// leaves the solid through it, -1 where it goes in, 0 where it misses. The line ends at `end`:
    /// a triangle met on the way may cross it beyond that. `None`: too close to say.
    fn crossing(&self, t: [V3; 3], p: V3, (k, up): (usize, bool), end: f64) -> Option<i32> {
        let (u, v) = ((k + 1) % 3, (k + 2) % 3);
        let q = t.map(|c| [c[u] - p[u], c[v] - p[v]]);
        if [0, 1].iter().any(|&i| q.iter().all(|c| c[i] > self.near) || q.iter().all(|c| c[i] < -self.near)) {
            return Some(0);
        }
        let way = if up { 1.0 } else { -1.0 };
        let heights = t.map(|c| way * (c[k] - p[k]));
        if heights.iter().all(|h| *h < -self.near) {
            return Some(0);
        }
        // How far the line passes from each edge, to its left. An edge seen end on has no side: the
        // triangle is then seen edge on, and the other two edges tell.
        let mut side = [0.0; 3];
        for i in 0..3 {
            let (a, b) = (q[i], q[(i + 1) % 3]);
            let e = [b[0] - a[0], b[1] - a[1]];
            let long = e[0].hypot(e[1]);
            if long > self.near {
                side[i] = (a[0] * e[1] - a[1] * e[0]) / long;
            }
        }
        if !side.iter().all(|s| *s > self.near) && !side.iter().all(|s| *s < -self.near) {
            let area = (q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[1][1] - q[0][1]) * (q[2][0] - q[0][0]);
            return side.iter().any(|s| s * area.signum() < -self.near).then_some(0);
        }
        let n = geom::cross(geom::sub(t[1], t[0]), geom::sub(t[2], t[0]));
        let height = way * geom::dot(n, geom::sub(t[0], p)) / n[k];
        if !height.is_finite() || height.abs() <= self.near {
            return None;
        }
        if height < 0.0 || height > end {
            return Some(0);
        }
        Some(if n[k] * way > 0.0 { 1 } else { -1 })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::box_soup;

    /// Balls with `m` sides round and `m / 2` up, each facing out or in, at any place.
    fn balls(all: &[(V3, f64, bool)], m: usize) -> Mesh {
        let mut soup = crate::stl::Soup::default();
        for (c, r, out) in all {
            let at = |i: usize, j: usize| {
                let (a, b) = ((i % m) as f64 / m as f64 * std::f64::consts::TAU, (2 * j) as f64 / m as f64 * std::f64::consts::PI);
                let flat = if j == 0 || 2 * j == m { 0.0 } else { b.sin() };
                geom::add(*c, geom::scale([flat * a.cos(), flat * a.sin(), -b.cos()], *r))
            };
            for i in 0..m {
                for j in 0..m / 2 {
                    for t in [[at(i, j), at(i + 1, j), at(i + 1, j + 1)], [at(i, j), at(i + 1, j + 1), at(i, j + 1)]] {
                        soup.triangles.push(if *out { t } else { [t[0], t[2], t[1]] });
                    }
                }
            }
        }
        Mesh::weld(&soup, 1e-9)
    }

    /// Points all over the box and close to the triangles, each asked for both ways. Returns how
    /// many of them the cells answered.
    fn same(mesh: &Mesh) -> (usize, usize) {
        let me = Inside::new(mesh).unwrap();
        let s = mesh.stats();
        let mut seed = 7u64;
        let mut chance = || {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (seed >> 33) as f64 / (1u64 << 31) as f64
        };
        let mut points: Vec<V3> = (0..1500).map(|_| [0, 1, 2].map(|k| s.bbox_min[k] + (1.2 * chance() - 0.1) * (s.bbox_max[k] - s.bbox_min[k]))).collect();
        for t in (0..mesh.triangles.len()).step_by(5) {
            let ([a, b, c], Some((n, _))) = (mesh.corners(t).unwrap(), mesh.normal_area(t)) else { continue };
            let mid = geom::scale(geom::add(a, geom::add(b, c)), 1.0 / 3.0);
            points.extend([0.0, 1e-4, -1e-4, 0.05, -0.05].map(|d| geom::add(mid, geom::scale(n, d))));
            // Straight above a corner, and on it.
            points.extend([a, geom::add(a, [0.0, 0.0, 0.03]), geom::add(b, [0.0, 0.02, 0.0])]);
        }
        let mut told = 0;
        for p in &points {
            let all = mesh.winding_of_all(*p);
            if let Some(w) = me.winding(mesh, *p, &|q| mesh.winding_of_all(q)) {
                told += 1;
                assert!((all - f64::from(w)).abs() < 1e-3, "{p:?}: {all} by all triangles, {w} by the cells");
            }
            assert_eq!(mesh.contains(*p), all > 0.5, "{p:?}");
        }
        (told, points.len())
    }

    #[test]
    fn the_cells_answer_as_all_triangles_do() {
        // A ball with a hollow, a second ball that overlaps it, and one of its own; then boxes,
        // where every line along an axis runs edge on past walls.
        let (told, of) = same(&balls(&[([0.0; 3], 10.0, true), ([1.0, 0.0, 0.0], 6.0, false), ([9.0, 3.0, 1.0], 5.0, true), ([0.3, 30.0, 2.0], 4.0, true)], 24));
        assert!(told * 10 > of * 7, "{told} of {of}");
        let mut soup = crate::stl::Soup::default();
        for k in 0..8 {
            let at = f64::from(k) * 7.0;
            soup.triangles.extend(box_soup([at, 0.0, 0.0], [at + 5.0, 40.0, 1.0 + f64::from(k)]).triangles);
        }
        let (told, of) = same(&Mesh::weld(&soup, 1e-9));
        assert!(told * 10 > of * 7, "{told} of {of}");
    }

    #[test]
    fn an_open_mesh_has_no_cells() {
        let mut mesh = balls(&[([0.0; 3], 10.0, true)], 24);
        assert!(Inside::new(&mesh).is_some());
        mesh = mesh.subset(&(1..mesh.triangles.len()).collect::<Vec<_>>());
        assert!(Inside::new(&mesh).is_none());
    }
}
