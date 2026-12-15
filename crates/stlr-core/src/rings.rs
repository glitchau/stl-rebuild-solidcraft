//! Equal holes in several rings (issue #16): centres that make no one row, grid or circle, split
//! into concentric rings, each of which makes a circular pattern of its own. A designer drills one
//! hole of each ring and patterns it.
//!
//! **The centre.** The middle of all the holes is the centre when every hole is in a ring. One
//! more hole elsewhere moves it, so the circles through three holes of the outline (their convex
//! hull) are tried too: a ring that is outermost gives its own centre, whatever lies inside it.

use crate::profile::P2;

/// Holes by index: each ring's, the smallest first, and the holes in no ring.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Rings {
    pub rings: Vec<Vec<usize>>,
    pub rest: Vec<usize>,
}

/// The rings of `points`, when they take in at least two thirds of them: a ring or two found by
/// chance in an uneven field of holes (the square in the middle of a grid that lacks a hole) says
/// nothing about how it was drawn.
pub fn split(points: &[P2], tol: f64) -> Option<Rings> {
    let mut out = Rings { rings: Vec::new(), rest: (0..points.len()).collect() };
    // Round one centre, then round another among what is left.
    while let Some(found) = concentric(points, &out.rest, tol) {
        out.rest.retain(|i| !found.iter().any(|r| r.contains(i)));
        out.rings.extend(found);
    }
    (!out.rings.is_empty() && 3 * out.rest.len() <= points.len()).then_some(out)
}

/// The rings round the centre that takes in the most of `left`, in the fewest rings.
fn concentric(points: &[P2], left: &[usize], tol: f64) -> Option<Vec<Vec<usize>>> {
    let pts: Vec<P2> = left.iter().map(|&i| points[i]).collect();
    if pts.len() < 3 {
        return None;
    }
    let hull = hull(&pts);
    let h = hull.len();
    let mut centres = vec![middle(&pts)];
    for k in 0..h {
        // Neighbours, and three spread round the outline (whose circle is surer).
        for (a, b) in [(1, 2), (h / 3, 2 * h / 3)] {
            centres.extend(circumcentre(hull[k], hull[(k + a) % h], hull[(k + b) % h]));
        }
    }
    let mut best: Option<(usize, Vec<Vec<usize>>)> = None;
    for c in centres {
        let rings = round(points, left, c, tol);
        let taken = rings.iter().map(Vec::len).sum::<usize>();
        if taken > 0 && best.as_ref().is_none_or(|(n, r)| taken > *n || (taken == *n && rings.len() < r.len())) {
            best = Some((taken, rings));
        }
    }
    best.map(|(_, r)| r)
}

/// Holes at one distance from `c`, evenly spaced all round: three or more are a ring.
fn round(points: &[P2], left: &[usize], c: P2, tol: f64) -> Vec<Vec<usize>> {
    let mut by_radius: Vec<(f64, usize)> = left.iter().map(|&i| (dist(points[i], c), i)).collect();
    by_radius.sort_by(|a, b| a.0.total_cmp(&b.0));
    by_radius
        .chunk_by(|a, b| b.0 - a.0 <= 2.0 * tol)
        .map(|g| {
            let mut ring: Vec<usize> = g.iter().map(|&(_, i)| i).collect();
            ring.sort_unstable();
            ring
        })
        .filter(|g| is_ring(&g.iter().map(|&i| points[i]).collect::<Vec<P2>>(), c, tol))
        .collect()
}

fn is_ring(pts: &[P2], c: P2, tol: f64) -> bool {
    let own = middle(pts);
    let r = pts.iter().map(|p| dist(*p, own)).sum::<f64>() / pts.len() as f64;
    if pts.len() < 3 || r <= tol || dist(own, c) > 2.0 * tol || pts.iter().any(|p| (dist(*p, own) - r).abs() > tol) {
        return false;
    }
    let mut angles: Vec<f64> = pts.iter().map(|p| (p[1] - own[1]).atan2(p[0] - own[0])).collect();
    angles.sort_by(f64::total_cmp);
    let step = std::f64::consts::TAU / pts.len() as f64;
    angles.windows(2).all(|w| (w[1] - w[0] - step).abs() * r <= tol)
}

fn dist(a: P2, b: P2) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn middle(pts: &[P2]) -> P2 {
    let n = pts.len() as f64;
    pts.iter().fold([0.0, 0.0], |m, p| [m[0] + p[0] / n, m[1] + p[1] / n])
}

fn turn(a: P2, b: P2, c: P2) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// The centre of the circle through three points not on a line.
fn circumcentre(a: P2, b: P2, c: P2) -> Option<P2> {
    let d = 2.0 * turn(a, b, c);
    if d.abs() < 1e-9 {
        return None;
    }
    let (u, v) = ([b[0] - a[0], b[1] - a[1]], [c[0] - a[0], c[1] - a[1]]);
    let (uu, vv) = (u[0] * u[0] + u[1] * u[1], v[0] * v[0] + v[1] * v[1]);
    Some([a[0] + (v[1] * uu - u[1] * vv) / d, a[1] + (u[0] * vv - v[0] * uu) / d])
}

/// The corners of the points' convex hull, in order round it.
fn hull(pts: &[P2]) -> Vec<P2> {
    let mut p = pts.to_vec();
    p.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    let half = |it: &mut dyn Iterator<Item = P2>| {
        let mut side: Vec<P2> = Vec::new();
        for q in it {
            while side.len() >= 2 && turn(side[side.len() - 2], side[side.len() - 1], q) <= 0.0 {
                side.pop();
            }
            side.push(q);
        }
        side.pop();
        side
    };
    let mut out = half(&mut p.iter().copied());
    out.extend(half(&mut p.iter().rev().copied()));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ring(c: P2, r: f64, n: usize, from: f64) -> Vec<P2> {
        (0..n).map(|k| from + std::f64::consts::TAU * k as f64 / n as f64).map(|t| [c[0] + r * t.cos(), c[1] + r * t.sin()]).collect()
    }
    fn counts(r: &Rings) -> Vec<usize> {
        r.rings.iter().map(Vec::len).collect()
    }

    #[test]
    fn three_concentric_rings() {
        // The rings of issue #16, read to the third decimal as an STL gives them.
        let pts: Vec<P2> = [ring([3.0, -2.0], 23.8, 22, 0.1), ring([3.0, -2.0], 15.4, 14, 0.0), ring([3.0, -2.0], 19.6, 18, 0.3)].concat();
        let pts: Vec<P2> = pts.iter().map(|p| p.map(|v| (v * 1000.0).round() / 1000.0)).collect();
        let r = split(&pts, 0.01).expect("rings");
        assert_eq!(counts(&r), [14, 18, 22], "the smallest first");
        assert!(r.rest.is_empty());
        assert!(r.rings[0].iter().all(|i| (22..36).contains(i)));
    }

    #[test]
    fn holes_in_no_ring_are_left_over() {
        // One between the rings, one at the centre, and one outside them all.
        for stray in [[25.0, 9.0], [0.0, 0.0], [50.0, 3.0]] {
            let mut pts = [ring([0.0; 2], 12.0, 6, 0.0), ring([0.0; 2], 22.0, 10, 0.0), ring([0.0; 2], 32.0, 16, 0.0)].concat();
            pts.insert(4, stray);
            let r = split(&pts, 1e-3).expect("rings");
            assert_eq!((counts(&r), r.rest), (vec![6, 10, 16], vec![4]), "{stray:?}");
        }
    }

    #[test]
    fn rings_round_two_centres() {
        let pts = [ring([0.0; 2], 10.0, 8, 0.2), ring([60.0, 5.0], 12.0, 6, 0.0)].concat();
        let r = split(&pts, 1e-3).expect("rings");
        assert_eq!((r.rings.len(), r.rest.len()), (2, 0));
    }

    #[test]
    fn an_uneven_field_of_holes_has_no_rings() {
        // A 4 x 4 grid that lacks a corner: its middle four are evenly round its centre.
        let mut grid: Vec<P2> = (0..16).map(|k| [10.0 * f64::from(k % 4), 10.0 * f64::from(k / 4)]).collect();
        grid.pop();
        assert_eq!(split(&grid, 1e-3), None);
        // A ring with a hole missing, and holes at the corners of a rectangle beside another.
        assert_eq!(split(&ring([0.0; 2], 20.0, 12, 0.0)[1..], 1e-3), None);
        assert_eq!(split(&[[0.0, 0.0], [50.0, 0.0], [50.0, 30.0], [0.0, 30.0], [20.0, 10.0]], 1e-3), None);
        assert_eq!(split(&[[0.0, 0.0], [5.0, 0.0]], 1e-3), None);
    }
}
