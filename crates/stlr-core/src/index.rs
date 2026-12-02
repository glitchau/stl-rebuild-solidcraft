//! A uniform grid over points, for finding the ones inside a box without looking at every one
//! (WP0.5; decision 128). Plugins run on a fixed fuel budget: a scan of every STL vertex for each
//! of a hundred edges used most of it on golden arch-rack.

use std::collections::HashMap;

use crate::geom::{self, V3};

pub struct Grid {
    cell: f64,
    lo: V3,
    cells: HashMap<[i64; 3], Vec<usize>>,
}

impl Grid {
    /// The grid over `points`, with about `per_cell` points to a cell on a surface mesh (whose
    /// points lie on a 2D surface, so cells scale with the square root of the count).
    pub fn new(points: &[V3], per_cell: usize) -> Grid {
        let (lo, hi) = geom::bounds(points.iter().copied()).unwrap_or(([0.0; 3], [0.0; 3]));
        let size = geom::sub(hi, lo);
        // Points on a surface: their count over a cell's share of the surface area.
        let area = 2.0 * (size[0] * size[1] + size[1] * size[2] + size[2] * size[0]);
        let cells_wanted = (points.len() / per_cell.max(1)).max(1) as f64;
        let cell = (area / cells_wanted).sqrt().max(1e-6);
        let mut cells: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
        let grid = Grid { cell, lo, cells: HashMap::new() };
        for (i, p) in points.iter().enumerate() {
            cells.entry(grid.key(*p)).or_default().push(i);
        }
        Grid { cells, ..grid }
    }

    fn key(&self, p: V3) -> [i64; 3] {
        [0, 1, 2].map(|k| ((p[k] - self.lo[k]) / self.cell).floor() as i64)
    }

    /// The indices of the points that may lie in the box `lo..hi` (every one that does, and
    /// some near it), ascending.
    pub fn in_box(&self, lo: V3, hi: V3) -> Vec<usize> {
        let (a, b) = (self.key(lo), self.key(hi));
        let count = (0..3).map(|k| (b[k] - a[k] + 1).max(0) as f64).product::<f64>();
        let mut out = Vec::new();
        if count > self.cells.len() as f64 {
            // A box bigger than the occupied cells: walk the cells instead.
            for (key, ids) in &self.cells {
                if (0..3).all(|k| key[k] >= a[k] && key[k] <= b[k]) {
                    out.extend_from_slice(ids);
                }
            }
        } else {
            for x in a[0]..=b[0] {
                for y in a[1]..=b[1] {
                    for z in a[2]..=b[2] {
                        if let Some(ids) = self.cells.get(&[x, y, z]) {
                            out.extend_from_slice(ids);
                        }
                    }
                }
            }
        }
        out.sort_unstable();
        out
    }

    /// [`Grid::in_box`] for the cube of half-width `r` round `c`.
    pub fn near(&self, c: V3, r: f64) -> Vec<usize> {
        self.in_box(geom::sub(c, [r; 3]), geom::add(c, [r; 3]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_exactly_what_a_scan_finds() {
        // A sheet of points, and boxes of every size, including one larger than everything.
        let pts: Vec<V3> = (0..2500).map(|i| [(i % 50) as f64 * 0.7, (i / 50) as f64 * 1.3, ((i * 7) % 11) as f64 * 0.01]).collect();
        let grid = Grid::new(&pts, 8);
        for (c, r) in [([10.0, 20.0, 0.05], 0.5), ([0.0, 0.0, 0.0], 3.0), ([17.0, 31.0, 0.0], 12.0), ([0.0; 3], 1e4)] {
            let want: Vec<usize> = (0..pts.len()).filter(|&i| (0..3).all(|k| (pts[i][k] - c[k]).abs() <= r)).collect();
            let got: Vec<usize> = grid.near(c, r).into_iter().filter(|&i| (0..3).all(|k| (pts[i][k] - c[k]).abs() <= r)).collect();
            assert_eq!(got, want);
        }
    }
}
