//! Alike features laid out in rows (#437): on a grid with places left out, and in staggered rows.
//!
//! The two directions come from the layout itself: the shortest steps from one point to another.
//! Every point must then lie a whole number of steps from the first. What is left are the places
//! that no point takes; a rectangular pattern of SolidCraft's can skip them.

use crate::profile::P2;

/// Fewer points than this, with places left out, are no rows: any few points fit some grid.
const FEWEST: usize = 8;
/// The fewest points in full rows that aren't square to the sketch.
const FEWEST_FULL: usize = 6;
/// The most points looked at, as each is compared with every other.
const MOST: usize = 4000;
#[derive(Debug, Clone, PartialEq)]
pub struct Lattice {
    /// The point that is copied.
    pub seed: usize,
    /// The step along each of the two directions.
    pub steps: [P2; 2],
    pub counts: [u32; 2],
    /// The copies go out from the seed both ways, and not from a corner.
    pub centred: bool,
    /// The places left out, as SolidCraft numbers them ([`places`]).
    pub skip: Vec<u32>,
}

/// The places of a pattern in SolidCraft's order, each as steps from the seed along the two
/// directions: along the second one first. A centred one goes 0, 1, -1, 2, -2. The first is the seed.
pub fn places(counts: [u32; 2], centred: bool) -> impl Iterator<Item = [i32; 2]> {
    let step = move |k: u32| {
        let k = k as i32;
        if !centred {
            k
        } else if k % 2 == 1 {
            (k + 1) / 2
        } else {
            -(k / 2)
        }
    };
    (0..counts[0]).flat_map(move |i| (0..counts[1]).map(move |j| [step(i), step(j)]))
}

fn sub(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}

fn cross(a: P2, b: P2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

fn length(a: P2) -> f64 {
    a[0].hypot(a[1])
}

/// The rows that `points` lie in; `None` when they don't, or when too many places are empty.
pub fn lattice(points: &[P2], off: f64) -> Option<Lattice> {
    let n = points.len();
    if !(FEWEST_FULL..=MOST).contains(&n) {
        return None;
    }
    let (origin, steps) = basis(points, off)?;
    let [a, b] = steps;
    let (sum, less) = ([a[0] + b[0], a[1] + b[1]], sub(a, b));
    // Every pair of short steps that reaches the same points, either way along each.
    let mut best: Option<((bool, usize, i64, i64), Lattice)> = None;
    for [u, v] in [[a, b], [a, sum], [b, sum], [a, less], [b, less]] {
        for [u, v] in [[u, v], [v, u]] {
            for turn in 0..4 {
                let way = |s: P2, back: bool| if back { [-s[0], -s[1]] } else { s };
                let steps = [way(u, turn % 2 == 1), way(v, turn > 1)];
                let Some(l) = laid_out(points, origin, steps, off) else { continue };
                // From a corner before from the middle, the fewest places, then along x and up y.
                let along = |s: P2, k: usize| (-1e6 * s[k] / length(s)).round() as i64;
                let key = (l.centred, l.counts[0] as usize * l.counts[1] as usize, along(steps[0], 0), along(steps[1], 1));
                if best.as_ref().is_none_or(|x| key < x.0) {
                    best = Some((key, l));
                }
            }
        }
    }
    best.map(|x| x.1)
}

/// A point of the grid and its two shortest steps, by least squares over every point.
fn basis(points: &[P2], off: f64) -> Option<(P2, [P2; 2])> {
    let shortest = |ok: &dyn Fn(P2) -> bool| {
        let mut best: Option<(f64, P2)> = None;
        for (i, &p) in points.iter().enumerate() {
            for &q in &points[i + 1..] {
                let d = sub(q, p);
                let l = length(d);
                if l > off && best.is_none_or(|x| l < x.0 - off) && ok(d) {
                    best = Some((l, d));
                }
            }
        }
        best.map(|x| x.1)
    };
    let a = shortest(&|_| true)?;
    let b = shortest(&|d| cross(a, d).abs() > 0.1 * length(a) * length(d))?;
    let (mut o, mut a, mut b) = (points[0], a, b);
    // Twice: the first steps are measured between two neighbours only.
    for _ in 0..2 {
        let at: Vec<[f64; 2]> = points.iter().map(|&p| place(p, o, [a, b])).collect();
        if at.iter().any(|q| q.iter().any(|v| (v - v.round()).abs() > 0.2)) {
            return None;
        }
        let mean = |f: &dyn Fn(usize) -> f64| (0..points.len()).map(f).sum::<f64>() / points.len() as f64;
        let (i, j) = (mean(&|k| at[k][0].round()), mean(&|k| at[k][1].round()));
        let (x, y) = (mean(&|k| points[k][0]), mean(&|k| points[k][1]));
        let (mut ii, mut ij, mut jj, mut to) = (0.0, 0.0, 0.0, [[0.0; 2]; 2]);
        for (p, q) in points.iter().zip(&at) {
            let (di, dj, d) = (q[0].round() - i, q[1].round() - j, [p[0] - x, p[1] - y]);
            ii += di * di;
            ij += di * dj;
            jj += dj * dj;
            for k in 0..2 {
                to[0][k] += di * d[k];
                to[1][k] += dj * d[k];
            }
        }
        let det = ii * jj - ij * ij;
        if det.abs() < 1e-9 {
            return None;
        }
        a = [0, 1].map(|k| (jj * to[0][k] - ij * to[1][k]) / det);
        b = [0, 1].map(|k| (ii * to[1][k] - ij * to[0][k]) / det);
        o = [x - i * a[0] - j * b[0], y - i * a[1] - j * b[1]];
    }
    Some((o, [a, b]))
}

/// How many steps `p` is from `o` along each direction.
fn place(p: P2, o: P2, [a, b]: [P2; 2]) -> [f64; 2] {
    let (d, det) = (sub(p, o), cross(a, b));
    [cross(d, b) / det, cross(a, d) / det]
}

/// The pattern along `steps` that makes `points`: from the corner where one stands, else from the
/// middle.
fn laid_out(points: &[P2], origin: P2, steps: [P2; 2], off: f64) -> Option<Lattice> {
    let mut at: Vec<[i32; 2]> = Vec::with_capacity(points.len());
    for &p in points {
        let q = place(p, origin, steps).map(f64::round);
        let there = [0, 1].map(|k| origin[k] + q[0] * steps[0][k] + q[1] * steps[1][k]);
        if length(sub(p, there)) > off {
            return None;
        }
        at.push(q.map(|v| v as i32));
    }
    let taken: std::collections::HashSet<[i32; 2]> = at.iter().copied().collect();
    if taken.len() != at.len() {
        return None;
    }
    let ends = [0, 1].map(|k| (at.iter().map(|q| q[k]).min().unwrap_or(0), at.iter().map(|q| q[k]).max().unwrap_or(0)));
    // Rows with most of their places taken, from their first to their last.
    let mut rows: std::collections::HashMap<i32, (i32, i32)> = std::collections::HashMap::new();
    for q in &at {
        let r = rows.entry(q[1]).or_insert((q[0], q[0]));
        *r = (r.0.min(q[0]), r.1.max(q[0]));
    }
    let long: i32 = rows.values().map(|r| r.1 - r.0 + 1).sum();
    if 3 * at.len() < 2 * long as usize {
        return None;
    }
    let corner = [ends[0].0, ends[1].0];
    let (seed, centred) = match at.iter().position(|q| *q == corner) {
        Some(k) => (k, false),
        None => {
            // The one nearest the middle, measured in steps.
            let off = |q: &[i32; 2]| (0..2).map(|k| (2 * q[k] - ends[k].0 - ends[k].1).pow(2)).sum::<i32>();
            ((0..at.len()).min_by_key(|&k| off(&at[k]))?, true)
        }
    };
    let s = at[seed];
    let counts = [0, 1].map(|k| {
        let (before, after) = (s[k] - ends[k].0, ends[k].1 - s[k]);
        (if centred { (2 * after).max(2 * before + 1) } else { after + 1 }) as u32
    });
    let whole = counts[0] as usize * counts[1] as usize;
    if counts.contains(&1) || 2 * at.len() < whole || at.len() < whole && at.len() < FEWEST {
        return None;
    }
    let skip = places(counts, centred).enumerate().filter(|(_, d)| !taken.contains(&[s[0] + d[0], s[1] + d[1]])).map(|(k, _)| k as u32 + 1).collect();
    Some(Lattice { seed, steps, counts, centred, skip })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a pattern makes, sorted.
    fn made(points: &[P2], l: &Lattice) -> Vec<[i64; 2]> {
        let s = points[l.seed];
        let mut out: Vec<[i64; 2]> = places(l.counts, l.centred)
            .zip(1u32..)
            .filter(|(_, k)| !l.skip.contains(k))
            .map(|(d, _)| [0, 1].map(|k| ((s[k] + f64::from(d[0]) * l.steps[0][k] + f64::from(d[1]) * l.steps[1][k]) * 100.0).round() as i64))
            .collect();
        out.sort_unstable();
        out
    }

    fn same(points: &[P2], l: &Lattice) -> bool {
        let mut want: Vec<[i64; 2]> = points.iter().map(|p| p.map(|v| (v * 100.0).round() as i64)).collect();
        want.sort_unstable();
        made(points, l) == want
    }

    fn grid(nx: i32, ny: i32, keep: impl Fn(i32, i32) -> bool) -> Vec<P2> {
        (0..nx).flat_map(|i| (0..ny).map(move |j| (i, j))).filter(|&(i, j)| keep(i, j)).map(|(i, j)| [f64::from(i) * 7.0, f64::from(j) * 5.0]).collect()
    }

    /// Rows of 6, 5, 6, ... at 8 mm, each half a step on from the one below.
    fn staggered(rows: i32) -> Vec<P2> {
        (0..rows).flat_map(|r| (0..6 - r % 2).map(move |i| [f64::from(i) * 8.0 + 4.0 * f64::from(r % 2), f64::from(r) * 48f64.sqrt()])).collect()
    }

    #[test]
    fn a_grid_with_gaps_skips_them() {
        let points = grid(6, 4, |i, j| (i, j) != (2, 1) && (i, j) != (5, 3));
        let l = lattice(&points, 2e-3).expect("a grid");
        assert!(same(&points, &l), "{l:?}");
        assert_eq!((l.counts[0] * l.counts[1], l.skip.len(), l.centred), (24, 2, false));
    }

    #[test]
    fn a_grid_of_a_rough_stl_is_found_within_its_error() {
        let points: Vec<P2> = grid(5, 4, |i, j| i != 2 || j != 1).iter().enumerate().map(|(k, p)| [p[0] + 0.004 * (k % 3) as f64, p[1] - 0.004 * (k % 2) as f64]).collect();
        assert_eq!(lattice(&points, 2e-3), None);
        assert_eq!(lattice(&points, 0.02).expect("a grid").skip.len(), 1);
    }

    #[test]
    fn staggered_rows_have_one_step_both_ways() {
        for rows in [3, 5, 8] {
            let points = staggered(rows);
            let l = lattice(&points, 2e-3).unwrap_or_else(|| panic!("{rows} rows"));
            assert!(same(&points, &l), "{l:?}");
            assert!(l.steps.iter().all(|s| (length(*s) - 8.0).abs() < 1e-6), "{l:?}");
        }
    }

    #[test]
    fn a_round_sieve_goes_out_from_its_middle() {
        let points = grid(9, 9, |i, j| (i - 4).pow(2) + (j - 4).pow(2) <= 18);
        let l = lattice(&points, 2e-3).expect("a sieve");
        assert!(l.centred && same(&points, &l), "{l:?}");
    }

    #[test]
    fn a_few_odd_points_are_no_rows() {
        // Four corners and the middle; a ring of six round one; places too far apart; one off its place.
        assert_eq!(lattice(&[[0.0, 0.0], [20.0, 0.0], [0.0, 20.0], [20.0, 20.0], [10.0, 10.0]], 2e-3), None);
        let ring: Vec<P2> = (0..6).map(|k| (f64::from(k) * std::f64::consts::FRAC_PI_3).sin_cos()).map(|(s, c)| [10.0 * c, 10.0 * s]).chain([[0.0, 0.0]]).collect();
        assert_eq!(lattice(&ring, 2e-3), None);
        assert_eq!(lattice(&grid(6, 6, |i, j| (i * j + 2 * i + j) % 4 == 0), 2e-3), None);
        let mut off = grid(5, 3, |_, _| true);
        off[7][0] += 0.05;
        assert_eq!(lattice(&off, 2e-3), None);
    }
}
