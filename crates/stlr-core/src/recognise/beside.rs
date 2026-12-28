//! The triangles a line along one direction can meet, by a grid across that direction (decision
//! 424-p7.2). A part with hundreds of holes asks for the wall ahead of each drill a few times, and
//! went through every triangle for each; a drill meets only those in the grid's cells under it.

use crate::geom::{self, V3};
use crate::mesh::Mesh;

/// The grid's cells each way.
const CELLS: usize = 32;
/// How far, mm, a line may be beside where the grid sees it: a cell's edge is this much wider.
const SLACK: f64 = 1e-3;
/// A triangle over more cells than this is looked at for every line.
const WIDE: usize = 64;

/// The triangles of one mesh by the cells they lie over, seen along one direction.
pub struct Beside {
    dir: V3,
    /// The farthest any vertex is from the origin.
    reach: f64,
    across: (V3, V3),
    from: [f64; 2],
    step: [f64; 2],
    cells: Vec<Vec<u32>>,
    wide: Vec<u32>,
}

impl Beside {
    pub fn new(mesh: &Mesh, dir: V3) -> Beside {
        let across = geom::frame(dir);
        let to2 = |p: V3| [geom::dot(p, across.0), geom::dot(p, across.1)];
        let (lo, hi) = mesh.vertices.iter().fold(([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]), |(l, h), p| {
            let q = to2(*p);
            ([l[0].min(q[0]), l[1].min(q[1])], [h[0].max(q[0]), h[1].max(q[1])])
        });
        let step = std::array::from_fn(|k| ((hi[k] - lo[k]) / CELLS as f64).max(1e-9));
        let mut out = Beside { dir, reach: mesh.vertices.iter().map(|p| geom::norm(*p)).fold(0.0, f64::max), across, from: lo, step, cells: vec![Vec::new(); CELLS * CELLS], wide: Vec::new() };
        for t in 0..mesh.triangles.len() {
            let Some(c) = mesh.corners(t) else { continue };
            let q = c.map(to2);
            let range = out.over(std::array::from_fn(|k| q.iter().map(|p| p[k]).fold(f64::INFINITY, f64::min)), std::array::from_fn(|k| q.iter().map(|p| p[k]).fold(f64::NEG_INFINITY, f64::max)));
            let count: usize = range.iter().map(|r| r.1 + 1 - r.0).product();
            if count > WIDE {
                out.wide.push(t as u32);
                continue;
            }
            for i in range[0].0..=range[0].1 {
                for j in range[1].0..=range[1].1 {
                    out.cells[i * CELLS + j].push(t as u32);
                }
            }
        }
        out
    }

    /// Whether it serves lines along `dir`, either way: the axes of equal holes are fitted one by one
    /// and differ in their last digits, so a line may lean by a quarter of [`SLACK`] over the part.
    pub fn serves(&self, dir: V3) -> bool {
        geom::norm(geom::cross(self.dir, dir)) * self.reach.max(1.0) <= 0.25 * SLACK
    }

    /// The cells, first and last each way, that a box from `lo` to `hi` lies over, a hair wider.
    fn over(&self, lo: [f64; 2], hi: [f64; 2]) -> [(usize, usize); 2] {
        std::array::from_fn(|k| {
            let cell = |v: f64| ((v - self.from[k]) / self.step[k]).floor().clamp(0.0, CELLS as f64 - 1.0) as usize;
            (cell(lo[k] - SLACK), cell(hi[k] + SLACK))
        })
    }

    /// The triangles that lines within `r` of the one through `p` can meet, and some beside them.
    /// One may come more than once.
    pub fn near(&self, p: V3, r: f64) -> impl Iterator<Item = usize> + '_ {
        let q = [geom::dot(p, self.across.0), geom::dot(p, self.across.1)];
        let [u, v] = self.over(q.map(|c| c - r), q.map(|c| c + r));
        let cells = (u.0..=u.1).flat_map(move |i| (v.0..=v.1).flat_map(move |j| self.cells[i * CELLS + j].iter()));
        self.wide.iter().chain(cells).map(|&t| t as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_finds_every_triangle_it_meets() {
        // A plate of 60 x 60 small squares under one large triangle.
        let mut soup = crate::stl::Soup::default();
        for i in 0..60 {
            for j in 0..60 {
                let at = |a: usize, b: usize| [(i + a) as f64, (j + b) as f64, 0.1 * ((i + a) as f64)];
                soup.triangles.push([at(0, 0), at(1, 0), at(1, 1)]);
                soup.triangles.push([at(0, 0), at(1, 1), at(0, 1)]);
            }
        }
        soup.triangles.push([[-50.0, -50.0, 9.0], [150.0, -50.0, 9.0], [0.0, 150.0, 9.0]]);
        let mesh = Mesh::weld(&soup, 1e-9);
        for dir in [[0.0, 0.0, 1.0], geom::unit([0.3, 0.2, 0.9]).unwrap_or([0.0, 0.0, 1.0])] {
            let grid = Beside::new(&mesh, dir);
            assert!(grid.serves(geom::scale(dir, -1.0)) && grid.serves(geom::add(dir, [1e-9, 0.0, 0.0])) && !grid.serves([1.0, 0.0, 0.0]));
            for (x, y) in [(0.0, 0.0), (12.5, 30.0), (59.99, 0.01), (30.0, 60.0)] {
                let (p, r) = ([x, y, 0.1 * x], 1.5);
                let near: Vec<usize> = grid.near(p, r).collect();
                let beside = |t: usize, a: V3| {
                    let at = mesh.corners(t).unwrap_or_default().map(|k| geom::dot(geom::sub(k, p), a));
                    at.iter().all(|w| *w > r) || at.iter().all(|w| *w < -r)
                };
                let all = (0..mesh.triangles.len()).filter(|&t| !beside(t, grid.across.0) && !beside(t, grid.across.1));
                assert!(all.into_iter().all(|t| near.contains(&t)), "{x}, {y}");
                assert!(near.len() < mesh.triangles.len() / 10);
            }
        }
    }
}
