//! Two-sided surface deviation between two triangle meshes, with a bounding-volume tree so each
//! query is about log(n) triangle tests.

use crate::geom::{self, V3};

/// Closest point to `p` on triangle `abc` (Ericson, Real-Time Collision Detection, 5.1.5).
pub fn closest_on_triangle(p: V3, a: V3, b: V3, c: V3) -> V3 {
    let ab = geom::sub(b, a);
    let ac = geom::sub(c, a);
    let ap = geom::sub(p, a);
    let d1 = geom::dot(ab, ap);
    let d2 = geom::dot(ac, ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = geom::sub(p, b);
    let d3 = geom::dot(ab, bp);
    let d4 = geom::dot(ac, bp);
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let v = d1 / (d1 - d3);
        return geom::add(a, geom::scale(ab, v));
    }
    let cp = geom::sub(p, c);
    let d5 = geom::dot(ab, cp);
    let d6 = geom::dot(ac, cp);
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let w = d2 / (d2 - d6);
        return geom::add(a, geom::scale(ac, w));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let w = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return geom::add(b, geom::scale(geom::sub(c, b), w));
    }
    let denom = va + vb + vc;
    if denom.abs() < 1e-300 {
        return a;
    }
    let v = vb / denom;
    let w = vc / denom;
    geom::add(a, geom::add(geom::scale(ab, v), geom::scale(ac, w)))
}

#[derive(Debug, Clone, Copy)]
struct Node {
    lo: V3,
    hi: V3,
    /// Leaf: triangles `start..start + count` of `order`; inner: children at `start` and `start + 1`.
    start: u32,
    count: u32,
}

/// A static tree over a triangle list.
pub struct Tree {
    tris: Vec<[V3; 3]>,
    order: Vec<u32>,
    nodes: Vec<Node>,
}

const LEAF: usize = 8;

fn tri_bounds(t: &[V3; 3]) -> (V3, V3) {
    geom::bounds(t.iter().copied()).unwrap_or(([0.0; 3], [0.0; 3]))
}

fn box_dist2(p: V3, lo: V3, hi: V3) -> f64 {
    (0..3)
        .map(|k| {
            let d = (lo[k] - p[k]).max(p[k] - hi[k]).max(0.0);
            d * d
        })
        .sum()
}

thread_local! {
    /// Triangles tested by nearest-point searches, for a caller's work budget (the plugin runs
    /// on a fixed fuel budget it can't read; decision 161).
    static TESTS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// How many triangles the nearest-point searches have tested so far on this thread.
pub fn tests() -> u64 {
    TESTS.with(std::cell::Cell::get)
}

impl Tree {
    pub fn new(tris: Vec<[V3; 3]>) -> Tree {
        let mut order: Vec<u32> = (0..tris.len()).filter_map(|i| u32::try_from(i).ok()).collect();
        let centre: Vec<V3> = tris.iter().map(|t| geom::scale(geom::add(geom::add(t[0], t[1]), t[2]), 1.0 / 3.0)).collect();
        let mut nodes = Vec::with_capacity(2 * tris.len() / LEAF + 1);
        nodes.push(Node { lo: [0.0; 3], hi: [0.0; 3], start: 0, count: 0 });
        // Build breadth first with an explicit stack: (node index, range in `order`).
        let mut stack = vec![(0usize, 0usize, order.len())];
        while let Some((node, from, to)) = stack.pop() {
            let slice = order.get_mut(from..to).unwrap_or(&mut []);
            let (lo, hi) = geom::bounds(
                slice.iter().filter_map(|&i| tris.get(i as usize)).flat_map(|t| {
                    let (a, b) = tri_bounds(t);
                    [a, b]
                }),
            )
            .unwrap_or(([0.0; 3], [0.0; 3]));
            let count = to - from;
            if count <= LEAF {
                if let Some(n) = nodes.get_mut(node) {
                    *n = Node { lo, hi, start: from as u32, count: count as u32 };
                }
                continue;
            }
            // Split at the median along the box's longest side.
            let ext = geom::sub(hi, lo);
            let axis = if ext[0] >= ext[1] && ext[0] >= ext[2] { 0 } else if ext[1] >= ext[2] { 1 } else { 2 };
            let mid = count / 2;
            slice.select_nth_unstable_by(mid, |&a, &b| {
                let ca = centre.get(a as usize).map_or(0.0, |c| c[axis]);
                let cb = centre.get(b as usize).map_or(0.0, |c| c[axis]);
                ca.total_cmp(&cb)
            });
            let left = nodes.len();
            nodes.push(Node { lo: [0.0; 3], hi: [0.0; 3], start: 0, count: 0 });
            nodes.push(Node { lo: [0.0; 3], hi: [0.0; 3], start: 0, count: 0 });
            if let Some(n) = nodes.get_mut(node) {
                *n = Node { lo, hi, start: left as u32, count: 0 };
            }
            stack.push((left, from, from + mid));
            stack.push((left + 1, from + mid, to));
        }
        Tree { tris, order, nodes }
    }

    /// The distance from `p` to the nearest triangle, and the point there. `None` when empty.
    pub fn nearest(&self, p: V3) -> Option<(f64, V3)> {
        self.nearest_triangle(p).map(|(d, q, _)| (d, q))
    }

    /// The triangle with index `i`, as given to [`Tree::new`].
    pub fn triangle(&self, i: usize) -> Option<&[V3; 3]> {
        self.tris.get(i)
    }

    /// All its triangles, as given to [`Tree::new`]: whoever needs both keeps no copy of their own.
    pub fn triangles(&self) -> &[[V3; 3]] {
        &self.tris
    }

    /// As [`Tree::nearest`], with the index of the nearest triangle.
    pub fn nearest_triangle(&self, p: V3) -> Option<(f64, V3, usize)> {
        if self.tris.is_empty() {
            return None;
        }
        let mut best = (f64::INFINITY, p, 0usize);
        let mut stack = vec![0usize];
        while let Some(i) = stack.pop() {
            let Some(n) = self.nodes.get(i) else { continue };
            if box_dist2(p, n.lo, n.hi) >= best.0 {
                continue;
            }
            if n.count > 0 {
                TESTS.with(|w| w.set(w.get() + u64::from(n.count)));
                let range = n.start as usize..(n.start + n.count) as usize;
                for &t in self.order.get(range).unwrap_or(&[]) {
                    if let Some([a, b, c]) = self.tris.get(t as usize) {
                        let q = closest_on_triangle(p, *a, *b, *c);
                        let d2 = geom::dot(geom::sub(p, q), geom::sub(p, q));
                        if d2 < best.0 {
                            best = (d2, q, t as usize);
                        }
                    }
                }
            } else {
                // Visit the nearer child first so the far one is usually pruned.
                let (l, r) = (n.start as usize, n.start as usize + 1);
                let dl = self.nodes.get(l).map_or(f64::INFINITY, |c| box_dist2(p, c.lo, c.hi));
                let dr = self.nodes.get(r).map_or(f64::INFINITY, |c| box_dist2(p, c.lo, c.hi));
                if dl < dr {
                    stack.push(r);
                    stack.push(l);
                } else {
                    stack.push(l);
                    stack.push(r);
                }
            }
        }
        Some((best.0.sqrt(), best.1, best.2))
    }
}

/// One direction of a deviation: how far the points of one surface are from the other.
#[derive(Debug, Clone, PartialEq)]
pub struct OneWay {
    pub max: f64,
    pub mean: f64,
    /// The sample point that is farthest away.
    pub at: V3,
    /// How many samples are farther than the tolerance.
    pub beyond: usize,
    pub samples: usize,
    /// The 50th, 95th and 99th percentiles of the distances.
    pub percentiles: [f64; 3],
}

impl OneWay {
    /// Sum up `(point, distance)` pairs.
    pub fn of(distances: impl IntoIterator<Item = (V3, f64)>, tolerance: f64) -> OneWay {
        let mut out = OneWay { max: 0.0, mean: 0.0, at: [0.0; 3], beyond: 0, samples: 0, percentiles: [0.0; 3] };
        let mut sum = 0.0;
        let mut all: Vec<f64> = Vec::new();
        for (p, d) in distances {
            sum += d;
            all.push(d);
            out.samples += 1;
            if d > tolerance {
                out.beyond += 1;
            }
            if d > out.max {
                out.max = d;
                out.at = p;
            }
        }
        if out.samples > 0 {
            out.mean = sum / out.samples as f64;
            all.sort_by(f64::total_cmp);
            let last = all.len() - 1;
            let at = |q: f64| all.get(((q * last as f64).round() as usize).min(last)).copied().unwrap_or(0.0);
            out.percentiles = [at(0.5), at(0.95), at(0.99)];
        }
        out
    }
}

/// Distances from `points` to the surface `tree`.
pub fn one_way(points: &[V3], tree: &Tree, tolerance: f64) -> OneWay {
    OneWay::of(points.iter().filter_map(|&p| Some((p, tree.nearest(p)?.0))), tolerance)
}

/// The triangles split until no edge is longer than `max_len` (each split halves the longest
/// edge). A long thin facet (a cylinder's strip along a bar) has a box that overlaps everything,
/// and a [`Tree`] of them answers each nearest-point question by looking at nearly all of them:
/// golden arch-rack's rails ran a plugin out of fuel that way. At most `limit` triangles.
pub fn split_long(tris: &[[V3; 3]], max_len: f64, limit: usize) -> Vec<[V3; 3]> {
    split_long_all(tris.to_vec(), max_len, limit)
}

/// [`split_long`] of triangles nobody needs any more: it makes no copy of them.
pub fn split_long_all(mut todo: Vec<[V3; 3]>, max_len: f64, limit: usize) -> Vec<[V3; 3]> {
    let mut out: Vec<[V3; 3]> = Vec::with_capacity(todo.len());
    while let Some(t) = todo.pop() {
        let len = |a: V3, b: V3| geom::norm(geom::sub(a, b));
        let edges = [len(t[0], t[1]), len(t[1], t[2]), len(t[2], t[0])];
        let (k, longest) = edges.iter().copied().enumerate().fold((0, 0.0), |m, (i, e)| if e > m.1 { (i, e) } else { m });
        if longest <= max_len || out.len() + todo.len() + 2 > limit {
            out.push(t);
            continue;
        }
        let (a, b, c) = (t[k], t[(k + 1) % 3], t[(k + 2) % 3]);
        let m = geom::scale(geom::add(a, b), 0.5);
        todo.push([a, m, c]);
        todo.push([m, b, c]);
    }
    out
}

/// The distinct corners of a triangle list.
pub fn vertices(tris: &[[V3; 3]]) -> Vec<V3> {
    let mut out: Vec<V3> = tris.iter().flatten().copied().collect();
    out.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])).then(a[2].total_cmp(&b[2])));
    out.dedup();
    out
}

/// Sample points of a mesh: its vertices and its triangle centroids (a centroid catches a
/// triangle that spans a missing feature while its corners sit on the other surface).
pub fn samples(tris: &[[V3; 3]]) -> Vec<V3> {
    let mut out: Vec<V3> = Vec::with_capacity(tris.len() * 4);
    for t in tris {
        out.extend_from_slice(t);
        out.push(geom::scale(geom::add(geom::add(t[0], t[1]), t[2]), 1.0 / 3.0));
    }
    out.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])).then(a[2].total_cmp(&b[2])));
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::box_soup;

    #[test]
    fn closest_point_regions() {
        let (a, b, c) = ([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        let q = closest_on_triangle([0.2, 0.2, 5.0], a, b, c);
        assert!(geom::norm(geom::sub(q, [0.2, 0.2, 0.0])) < 1e-12, "{q:?}");
        assert_eq!(closest_on_triangle([-1.0, -1.0, 0.0], a, b, c), a);
        assert_eq!(closest_on_triangle([2.0, -1.0, 0.0], a, b, c), b);
        assert_eq!(closest_on_triangle([0.5, -1.0, 0.0], a, b, c), [0.5, 0.0, 0.0]);
        let q = closest_on_triangle([1.0, 1.0, 0.0], a, b, c);
        assert!((q[0] - 0.5).abs() < 1e-12 && (q[1] - 0.5).abs() < 1e-12);
        // A degenerate triangle still answers.
        let _ = closest_on_triangle([1.0, 1.0, 1.0], a, a, a);
    }

    #[test]
    fn tree_matches_brute_force() {
        let tris = box_soup([0.0; 3], [10.0, 4.0, 2.0]).triangles;
        let tree = Tree::new(tris.clone());
        let mut s: u64 = 12345;
        let mut rnd = || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s % 10_000) as f64 / 500.0 - 5.0
        };
        for _ in 0..500 {
            let p = [rnd(), rnd(), rnd()];
            let brute = tris
                .iter()
                .map(|t| geom::norm(geom::sub(p, closest_on_triangle(p, t[0], t[1], t[2]))))
                .fold(f64::INFINITY, f64::min);
            let (d, _) = tree.nearest(p).unwrap();
            assert!((d - brute).abs() < 1e-12, "{p:?}: {d} vs {brute}");
        }
        assert!(Tree::new(Vec::new()).nearest([0.0; 3]).is_none());
    }

    #[test]
    fn a_shorter_box_deviates_by_the_difference() {
        let a = box_soup([0.0; 3], [10.0, 10.0, 2.0]).triangles;
        let b = box_soup([0.0; 3], [10.0, 10.0, 1.5]).triangles;
        let ab = one_way(&samples(&a), &Tree::new(b.clone()), 0.01);
        let ba = one_way(&samples(&b), &Tree::new(a), 0.01);
        assert!((ab.max - 0.5).abs() < 1e-12 && (ba.max - 0.5).abs() < 1e-12);
        assert!(ab.beyond > 0);
        let w = OneWay::of((0..101).map(|i| ([0.0; 3], f64::from(i))), 50.0);
        assert_eq!(w.percentiles, [50.0, 95.0, 99.0]);
        assert_eq!((w.beyond, w.samples), (50, 101));
    }
}
