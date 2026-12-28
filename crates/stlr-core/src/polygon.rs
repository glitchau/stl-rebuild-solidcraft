//! A flat area cut into triangles by its ears: used where a mesh's points move and its flats have to
//! be cut anew (decision 440-p4.1).

use crate::profile::P2;

/// The triangles of the area inside `outer` and outside `holes`, on their own points: each loop its
/// points in order, `outer` anticlockwise and the holes clockwise. `None` where the loops cross.
pub fn triangles(outer: &[(u32, P2)], holes: &[Vec<(u32, P2)>]) -> Option<Vec<[u32; 3]>> {
    let mut ring = outer.to_vec();
    let mut left: Vec<&Vec<(u32, P2)>> = holes.iter().collect();
    // Each hole is joined to the ring by a bridge from its rightmost point, the farthest first.
    let right = |h: &[(u32, P2)]| (0..h.len()).max_by(|a, b| h[*a].1[0].total_cmp(&h[*b].1[0]));
    left.sort_by(|a, b| right(b).map(|k| b[k].1[0]).partial_cmp(&right(a).map(|k| a[k].1[0])).unwrap_or(std::cmp::Ordering::Equal));
    for (n, hole) in left.iter().enumerate() {
        let k = right(hole)?;
        let from = hole[k].1;
        let mut ends: Vec<usize> = (0..ring.len()).collect();
        let far = |q: P2| (q[0] - from[0]).hypot(q[1] - from[1]);
        ends.sort_by(|a, b| far(ring[*a].1).total_cmp(&far(ring[*b].1)));
        // The nearest point of the ring that it sees, through no edge of any loop.
        let clear = |to: P2, l: &[(u32, P2)]| (0..l.len()).all(|i| !cross(from, to, l[i].1, l[(i + 1) % l.len()].1));
        let at = ends.into_iter().find(|&i| {
            let to = ring[i].1;
            inside_corner(&ring, i, from) && clear(to, &ring) && left[n..].iter().all(|h| clear(to, h))
        })?;
        let mut next = ring[..=at].to_vec();
        next.extend(hole[k..].iter().chain(&hole[..=k]).copied());
        next.extend_from_slice(&ring[at..]);
        ring = next;
    }
    let mut out = Vec::with_capacity(ring.len());
    let mut at = 0;
    let mut idle = 0;
    while ring.len() > 3 {
        let n = ring.len();
        let (a, b, c) = (ring[(at + n - 1) % n], ring[at % n], ring[(at + 1) % n]);
        let ear = turn(a.1, b.1, c.1) > 0.0
            && ring.iter().all(|q| q.0 == a.0 || q.0 == b.0 || q.0 == c.0 || !(turn(a.1, b.1, q.1) >= 0.0 && turn(b.1, c.1, q.1) >= 0.0 && turn(c.1, a.1, q.1) >= 0.0));
        if ear {
            out.push([a.0, b.0, c.0]);
            ring.remove(at % n);
            idle = 0;
        } else {
            idle += 1;
            if idle > n {
                return None;
            }
        }
        // On from the ear, not round its point again: fans of thin triangles come of that.
        at = (at + 1) % ring.len();
    }
    out.push([ring[0].0, ring[1].0, ring[2].0]);
    Some(out)
}

/// Twice the area of a, b, c: positive when they turn anticlockwise.
fn turn(a: P2, b: P2, c: P2) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// Whether the two segments cross at a point inside both.
fn cross(a: P2, b: P2, c: P2, d: P2) -> bool {
    turn(a, b, c) * turn(a, b, d) < 0.0 && turn(c, d, a) * turn(c, d, b) < 0.0
}

/// Whether `q` is seen from the ring's point `i` on the inside of its corner.
fn inside_corner(ring: &[(u32, P2)], i: usize, q: P2) -> bool {
    let n = ring.len();
    let (a, b, c) = (ring[(i + n - 1) % n].1, ring[i].1, ring[(i + 1) % n].1);
    if turn(a, b, c) >= 0.0 { turn(a, b, q) >= 0.0 && turn(b, c, q) >= 0.0 } else { turn(a, b, q) >= 0.0 || turn(b, c, q) >= 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(points: &[(u32, P2)], t: &[[u32; 3]]) -> (f64, f64) {
        let at = |k: u32| points.iter().find(|p| p.0 == k).unwrap().1;
        let own: Vec<f64> = t.iter().map(|t| 0.5 * turn(at(t[0]), at(t[1]), at(t[2]))).collect();
        (own.iter().sum(), own.iter().copied().fold(f64::INFINITY, f64::min))
    }

    #[test]
    fn a_star_with_two_holes_is_cut_whole() {
        let ring = |from: u32, n: usize, r: &dyn Fn(usize) -> f64, c: P2, back: bool| -> Vec<(u32, P2)> {
            let mut l: Vec<(u32, P2)> = (0..n).map(|i| { let a = std::f64::consts::TAU * i as f64 / n as f64; (from + i as u32, [c[0] + r(i) * a.cos(), c[1] + r(i) * a.sin()]) }).collect();
            if back { l.reverse(); }
            l
        };
        let star = ring(0, 24, &|i| if i % 2 == 0 { 20.0 } else { 14.0 }, [0.0; 2], false);
        let holes = [ring(100, 16, &|_| 4.0, [0.0; 2], true), ring(200, 4, &|_| 2.0, [8.0, 0.0], true)];
        let t = triangles(&star, &holes).unwrap();
        assert_eq!(t.len(), 24 + 16 + 4 + 2 * 2 - 2);
        let all: Vec<_> = star.iter().chain(holes.iter().flatten()).copied().collect();
        let of = |l: &[(u32, P2)]| (0..l.len()).map(|i| 0.5 * turn([0.0; 2], l[i].1, l[(i + 1) % l.len()].1)).sum::<f64>();
        let (sum, least) = area(&all, &t);
        assert!((sum - of(&star) - of(&holes[0]) - of(&holes[1])).abs() < 1e-9 && least > 0.0, "{sum} {least}");
        // A hole that isn't inside has no bridge.
        assert!(triangles(&star, &[ring(100, 4, &|_| 1.0, [40.0, 0.0], true)]).is_none());
    }
}
