//! The union of sections: the material any of several sections of one slab has, as exact lines
//! and arcs (decision 154). A 2.5D slab's stock before the features from other sides and the
//! blends take material away is the union of its sections at every height, not the fullest one:
//! the user's perno stond has a full round at its end and a pin hole through the round's middle,
//! so its fullest section (by area) is read where the round has curved 0.8 mm back.
//!
//! Method: every segment is split where it meets a segment of another section (crossings, and
//! the ends of segments lying along it), and a piece is kept when the union has material on
//! exactly one side of it (two points just off its middle). Pieces two sections share are kept
//! once. The kept pieces are chained into loops, and pieces of one line or circle are joined
//! again.

use crate::profile::{self, Loop, P2, Seg};

fn sub(a: P2, b: P2) -> P2 {
    [a[0] - b[0], a[1] - b[1]]
}
fn add(a: P2, b: P2) -> P2 {
    [a[0] + b[0], a[1] + b[1]]
}
fn mul(a: P2, s: f64) -> P2 {
    [a[0] * s, a[1] * s]
}
fn dot(a: P2, b: P2) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
fn cross(a: P2, b: P2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}
fn len(a: P2) -> f64 {
    a[0].hypot(a[1])
}
fn dist(a: P2, b: P2) -> f64 {
    len(sub(a, b))
}

/// A circle as two half arcs, so it can be split like any arc.
fn split_circles(lp: &Loop) -> Vec<Seg> {
    lp.segs
        .iter()
        .flat_map(|s| match s {
            Seg::Circle { c, r } => {
                let (e, w) = ([c[0] + r, c[1]], [c[0] - r, c[1]]);
                vec![Seg::Arc { c: *c, r: *r, a: e, b: w, ccw: true }, Seg::Arc { c: *c, r: *r, a: w, b: e, ccw: true }]
            }
            s => vec![s.clone()],
        })
        .collect()
}

/// Angle of `p` about `c`.
fn angle(p: P2, c: P2) -> f64 {
    (p[1] - c[1]).atan2(p[0] - c[0])
}

/// An arc's start angle and signed sweep.
fn arc_span(c: P2, a: P2, b: P2, ccw: bool) -> (f64, f64) {
    let ta = angle(a, c);
    let tb = angle(b, c);
    let tau = std::f64::consts::TAU;
    let s = if ccw { (tb - ta).rem_euclid(tau) } else { -((ta - tb).rem_euclid(tau)) };
    let s = if s == 0.0 { if ccw { tau } else { -tau } } else { s };
    (ta, s)
}

/// Where along `s` (0 at its start, 1 at its end) the point `p` lies, if it is on it within `eps`.
fn param_on(s: &Seg, p: P2, eps: f64) -> Option<f64> {
    match s {
        Seg::Line { a, b } => {
            let d = sub(*b, *a);
            let l2 = dot(d, d);
            if l2 <= 0.0 {
                return None;
            }
            let t = dot(sub(p, *a), d) / l2;
            let q = add(*a, mul(d, t));
            (dist(p, q) <= eps && t >= -eps / l2.sqrt() && t <= 1.0 + eps / l2.sqrt()).then_some(t.clamp(0.0, 1.0))
        }
        Seg::Arc { c, r, a, b, ccw } => {
            if (dist(p, *c) - r).abs() > eps {
                return None;
            }
            let (t0, sw) = arc_span(*c, *a, *b, *ccw);
            let rel = angle(p, *c) - t0;
            let tau = std::f64::consts::TAU;
            let u = if sw > 0.0 { rel.rem_euclid(tau) / sw } else { (-rel).rem_euclid(tau) / -sw };
            let slack = eps / (r * sw.abs()).max(1e-300);
            if u <= 1.0 + slack {
                Some(u.clamp(0.0, 1.0))
            } else if u >= tau / sw.abs() - slack {
                // Just before the start, the long way round.
                Some(0.0)
            } else {
                None
            }
        }
        Seg::Circle { .. } => None,
    }
}

/// The points where the lines or circles carrying two segments meet (not yet limited to the
/// segments themselves).
fn carrier_points(s: &Seg, o: &Seg) -> Vec<P2> {
    match (s, o) {
        (Seg::Line { a, b }, Seg::Line { a: c, b: d }) => {
            let (u, v) = (sub(*b, *a), sub(*d, *c));
            let den = cross(u, v);
            if den.abs() <= 1e-12 * len(u) * len(v) {
                return Vec::new();
            }
            vec![add(*a, mul(u, cross(sub(*c, *a), v) / den))]
        }
        (Seg::Line { a, b }, Seg::Arc { c, r, .. }) | (Seg::Arc { c, r, .. }, Seg::Line { a, b }) => {
            let d = sub(*b, *a);
            let f = sub(*a, *c);
            let (qa, qb, qc) = (dot(d, d), 2.0 * dot(f, d), dot(f, f) - r * r);
            let disc = qb * qb - 4.0 * qa * qc;
            if qa <= 0.0 || disc < 0.0 {
                return Vec::new();
            }
            let sq = disc.sqrt();
            vec![add(*a, mul(d, (-qb - sq) / (2.0 * qa))), add(*a, mul(d, (-qb + sq) / (2.0 * qa)))]
        }
        (Seg::Arc { c: c1, r: r1, .. }, Seg::Arc { c: c2, r: r2, .. }) => {
            let d = dist(*c1, *c2);
            if d <= 1e-12 || d > r1 + r2 || d < (r1 - r2).abs() {
                return Vec::new();
            }
            let a = (r1 * r1 - r2 * r2 + d * d) / (2.0 * d);
            let h = (r1 * r1 - a * a).max(0.0).sqrt();
            let e = mul(sub(*c2, *c1), 1.0 / d);
            let m = add(*c1, mul(e, a));
            vec![add(m, mul([-e[1], e[0]], h)), add(m, mul([e[1], -e[0]], h))]
        }
        _ => Vec::new(),
    }
}

/// `s` from `u0` to `u1` along it.
fn piece(s: &Seg, u0: f64, u1: f64) -> Seg {
    match s {
        Seg::Line { a, b } => {
            let d = sub(*b, *a);
            Seg::Line { a: add(*a, mul(d, u0)), b: add(*a, mul(d, u1)) }
        }
        Seg::Arc { c, r, a, b, ccw } => {
            let (t0, sw) = arc_span(*c, *a, *b, *ccw);
            let at = |u: f64| [c[0] + r * (t0 + sw * u).cos(), c[1] + r * (t0 + sw * u).sin()];
            Seg::Arc { c: *c, r: *r, a: if u0 == 0.0 { *a } else { at(u0) }, b: if u1 == 1.0 { *b } else { at(u1) }, ccw: *ccw }
        }
        Seg::Circle { .. } => s.clone(),
    }
}

/// The middle of a segment and a unit normal there.
fn middle(s: &Seg) -> (P2, P2) {
    match s {
        Seg::Line { a, b } => {
            let d = sub(*b, *a);
            let l = len(d).max(1e-300);
            (mul(add(*a, *b), 0.5), [-d[1] / l, d[0] / l])
        }
        Seg::Arc { c, r, a, b, ccw } => {
            let (t0, sw) = arc_span(*c, *a, *b, *ccw);
            let t = t0 + 0.5 * sw;
            ([c[0] + r * t.cos(), c[1] + r * t.sin()], [t.cos(), t.sin()])
        }
        Seg::Circle { c, r } => ([c[0] + r, c[1]], [1.0, 0.0]),
    }
}

/// How many times the ray from `p` along +x crosses the segment (exact for lines and arcs).
fn crossings(s: &Seg, p: P2) -> usize {
    match s {
        Seg::Line { a, b } => usize::from((a[1] > p[1]) != (b[1] > p[1]) && a[0] + (p[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1]) > p[0]),
        Seg::Arc { c, r, a, b, ccw } => {
            let dy = p[1] - c[1];
            if dy.abs() >= *r {
                return 0;
            }
            let dx = (r * r - dy * dy).sqrt();
            let (t0, sw) = arc_span(*c, *a, *b, *ccw);
            [c[0] - dx, c[0] + dx]
                .iter()
                .filter(|&&x| x > p[0])
                .filter(|&&x| {
                    let rel = angle([x, p[1]], *c) - t0;
                    let tau = std::f64::consts::TAU;
                    let u = if sw > 0.0 { rel.rem_euclid(tau) / sw } else { (-rel).rem_euclid(tau) / -sw };
                    u < 1.0
                })
                .count()
        }
        Seg::Circle { c, r } => {
            let dy = p[1] - c[1];
            if dy.abs() >= *r {
                return 0;
            }
            let dx = (r * r - dy * dy).sqrt();
            usize::from(c[0] - dx > p[0]) + usize::from(c[0] + dx > p[0])
        }
    }
}

/// Whether `p` is in a section's material (even-odd over all its loops).
fn in_material(loops: &[Loop], p: P2) -> bool {
    loops.iter().flat_map(|l| &l.segs).map(|s| crossings(s, p)).sum::<usize>() % 2 == 1
}

/// The loops' total length.
pub fn perimeter(loops: &[Loop]) -> f64 {
    loops
        .iter()
        .flat_map(|l| &l.segs)
        .map(|s| match s {
            Seg::Line { a, b } => dist(*a, *b),
            Seg::Arc { c, r, a, b, ccw } => r * arc_span(*c, *a, *b, *ccw).1.abs(),
            Seg::Circle { r, .. } => std::f64::consts::TAU * r,
        })
        .sum()
}

/// The union of the sections' material, as loops. `eps` is how near two points must be to be one
/// (well below the tolerance: the sections' joints are exact to about 1e-9). `None` when the
/// pieces don't chain into closed loops.
pub fn union(sections: &[Vec<Loop>], eps: f64) -> Option<Vec<Loop>> {
    combine(sections, eps, &|inside: &[bool]| inside.iter().any(|x| *x))
}

/// The material `a` has and `b` doesn't, as loops (decision 155: a trim's region is checked
/// against it). `None` when the pieces don't chain into closed loops.
pub fn difference(a: &[Loop], b: &[Loop], eps: f64) -> Option<Vec<Loop>> {
    combine(&[a.to_vec(), b.to_vec()], eps, &|inside: &[bool]| inside.first() == Some(&true) && inside.get(1) != Some(&true))
}

/// The region `rule` gives from which sections have material at a point, as loops.
fn combine(sections: &[Vec<Loop>], eps: f64, rule: &dyn Fn(&[bool]) -> bool) -> Option<Vec<Loop>> {
    let segs: Vec<Vec<Seg>> = sections.iter().map(|s| s.iter().flat_map(split_circles).collect()).collect();
    let inside = |p: P2| rule(&sections.iter().map(|s| in_material(s, p)).collect::<Vec<bool>>());
    let probe = (10.0 * eps).max(1e-6);
    let mut kept: Vec<Seg> = Vec::new();
    for (i, own) in segs.iter().enumerate() {
        for s in own {
            // Where the other sections' segments meet this one.
            let mut cuts: Vec<f64> = vec![0.0, 1.0];
            for (j, other) in segs.iter().enumerate() {
                if i == j {
                    continue;
                }
                for o in other {
                    let mut pts = carrier_points(s, o);
                    pts.push(o.start());
                    pts.push(o.end());
                    for p in pts {
                        if let (Some(_), Some(u)) = (param_on(o, p, eps), param_on(s, p, eps)) {
                            cuts.push(u);
                        }
                    }
                }
            }
            cuts.sort_by(f64::total_cmp);
            cuts.dedup_by(|a, b| (*a - *b).abs() <= 1e-12);
            for w in cuts.windows(2) {
                let p = piece(s, w[0], w[1]);
                if dist(p.start(), p.end()) <= eps && !matches!(p, Seg::Arc { .. }) {
                    continue;
                }
                let (m, n) = middle(&p);
                if inside(add(m, mul(n, probe))) == inside(sub(m, mul(n, probe))) {
                    continue;
                }
                // Once where two sections share it.
                let twin = kept.iter().any(|k| {
                    let (km, _) = middle(k);
                    dist(km, m) <= eps && ((dist(k.start(), p.start()) <= eps && dist(k.end(), p.end()) <= eps) || (dist(k.start(), p.end()) <= eps && dist(k.end(), p.start()) <= eps))
                });
                if !twin {
                    kept.push(p);
                }
            }
        }
    }
    let loops = profile::chain(kept, 100.0 * eps)?;
    Some(loops.iter().map(|l| joined(l, eps)).collect())
}

/// A union's loops tidied to `tol`: pieces shorter than it dropped (the next one starts where
/// the one before ended), and neighbouring lines or arcs that agree within it joined. Two
/// heights' fits of one arc differ by microns (perno stond: centres 0.005 mm apart), and their
/// union is that arc in slivers.
pub fn tidy(loops: &[Loop], tol: f64) -> Vec<Loop> {
    loops
        .iter()
        .map(|lp| {
            if lp.circle().is_some() {
                return lp.clone();
            }
            let mut segs: Vec<Seg> = Vec::new();
            for s in &lp.segs {
                // Short: its end and its middle both within `tol` of its start (an arc's ends can
                // meet with the arc all the way round).
                if dist(s.start(), s.end()) < tol && dist(middle(s).0, s.start()) < tol {
                    continue;
                }
                segs.push(s.clone());
            }
            let n = segs.len();
            for i in 0..n {
                let end = segs[i].end();
                match &mut segs[(i + 1) % n] {
                    Seg::Line { a, .. } | Seg::Arc { a, .. } => *a = end,
                    Seg::Circle { .. } => {}
                }
            }
            let mut i = 0;
            while segs.len() > 2 && i < segs.len() {
                let j = (i + 1) % segs.len();
                let merged = match (&segs[i], &segs[j]) {
                    (Seg::Line { a, b }, Seg::Line { b: d, .. }) => {
                        // The joint within `tol` of the line through the outer ends.
                        let u = sub(*d, *a);
                        let off = cross(u, sub(*b, *a)).abs() / len(u).max(1e-300);
                        (off <= tol && dot(sub(*b, *a), u) > 0.0 && dot(sub(*d, *b), u) > 0.0).then_some(Seg::Line { a: *a, b: *d })
                    }
                    (Seg::Arc { c, r, a, ccw, .. }, Seg::Arc { c: c2, r: r2, b, ccw: ccw2, .. }) => (ccw == ccw2 && dist(*c, *c2) <= tol && (r - r2).abs() <= tol && dist(*a, *b) > tol).then_some(Seg::Arc { c: *c, r: *r, a: *a, b: *b, ccw: *ccw }),
                    _ => None,
                };
                match merged {
                    Some(m) => {
                        segs[i] = m;
                        segs.remove(j);
                        if j < i {
                            i -= 1;
                        }
                    }
                    None => i += 1,
                }
            }
            Loop { segs }
        })
        .collect()
}

/// Neighbouring pieces of one line, or of one circle turning the same way, joined again.
fn joined(lp: &Loop, eps: f64) -> Loop {
    let mut segs = lp.segs.clone();
    let mut i = 0;
    while segs.len() > 2 && i < segs.len() {
        let j = (i + 1) % segs.len();
        let merged = match (&segs[i], &segs[j]) {
            (Seg::Line { a, b }, Seg::Line { a: _, b: d }) => {
                let (u, v) = (sub(*b, *a), sub(*d, *b));
                (cross(u, v).abs() <= eps * len(u).max(len(v)) && dot(u, v) > 0.0).then_some(Seg::Line { a: *a, b: *d })
            }
            (Seg::Arc { c, r, a, ccw, .. }, Seg::Arc { c: c2, r: r2, b, ccw: ccw2, .. }) => (ccw == ccw2 && dist(*c, *c2) <= eps && (r - r2).abs() <= eps && dist(*a, *b) > eps).then_some(Seg::Arc { c: *c, r: *r, a: *a, b: *b, ccw: *ccw }),
            _ => None,
        };
        match merged {
            Some(m) => {
                segs[i] = m;
                segs.remove(j);
                if j < i {
                    i -= 1;
                }
            }
            None => i += 1,
        }
    }
    profile::as_circle(Loop { segs }, eps.max(1e-6))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Loop {
        let p = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
        Loop { segs: (0..4).map(|i| Seg::Line { a: p[i], b: p[(i + 1) % 4] }).collect() }
    }

    #[test]
    fn an_l_shaped_difference() {
        // A 10 x 10 square less its bottom-left 6 x 6: an L of 64.
        let a = vec![rect(0.0, 0.0, 10.0, 10.0)];
        let b = vec![rect(-1.0, -1.0, 6.0, 6.0)];
        let d = difference(&a, &b, 1e-9).unwrap();
        let area: f64 = d.iter().map(Loop::signed_area).sum::<f64>().abs();
        assert_eq!(d.len(), 1);
        assert!((area - 64.0).abs() < 1e-9, "{area}");
        // Nothing left where b covers a.
        let d = difference(&b, &[rect(-2.0, -2.0, 7.0, 7.0)], 1e-9).unwrap();
        assert!(d.is_empty());
    }

    #[test]
    fn tidy_joins_slivers_of_one_line() {
        let lp = Loop {
            segs: vec![
                Seg::Line { a: [0.0, 0.0], b: [5.0, 0.0] },
                Seg::Line { a: [5.0, 0.0], b: [5.0, 0.0] },
                Seg::Line { a: [5.0, 0.0], b: [10.0, 0.001] },
                Seg::Line { a: [10.0, 0.001], b: [10.0, 10.0] },
                Seg::Line { a: [10.0, 10.0], b: [0.0, 10.0] },
                Seg::Line { a: [0.0, 10.0], b: [0.0, 0.0] },
            ],
        };
        let t = tidy(&[lp], 0.01);
        assert_eq!(t[0].segs.len(), 4);
    }

    #[test]
    fn two_overlapping_rectangles() {
        let u = union(&[vec![rect(0.0, 0.0, 10.0, 10.0)], vec![rect(5.0, 2.0, 15.0, 8.0)]], 1e-9).unwrap();
        assert_eq!(u.len(), 1);
        assert!((profile::material_area(&u) - 130.0).abs() < 1e-9);
        assert_eq!(u[0].segs.len(), 8);
    }

    #[test]
    fn a_shared_edge_and_a_hole_inside_one_only() {
        // The same plate at two heights; the hole is in one only, so the union has none, and
        // the lower one sticks out 1 mm on the right.
        let hole = Loop { segs: vec![Seg::Circle { c: [5.0, 5.0], r: 2.0 }] };
        let u = union(&[vec![rect(0.0, 0.0, 10.0, 10.0), hole], vec![rect(0.0, 0.0, 11.0, 10.0)]], 1e-9).unwrap();
        assert_eq!(u.len(), 1);
        assert!((profile::material_area(&u) - 110.0).abs() < 1e-9);
        assert_eq!(u[0].segs.len(), 4);
    }

    #[test]
    fn a_hole_in_both_stays() {
        let hole = || Loop { segs: vec![Seg::Circle { c: [5.0, 5.0], r: 2.0 }] };
        let u = union(&[vec![rect(0.0, 0.0, 10.0, 10.0), hole()], vec![rect(0.0, 0.0, 11.0, 10.0), hole()]], 1e-9).unwrap();
        assert_eq!(u.len(), 2);
        assert!((profile::material_area(&u) - (110.0 - std::f64::consts::PI * 4.0)).abs() < 1e-6);
    }

    #[test]
    fn a_section_split_in_two_by_a_cross_hole() {
        // perno stond in plan: at mid-height a hole across cuts a 3 mm band out of the end, and
        // the end reaches 0.8 mm further than at the height without the band.
        let mid = vec![rect(0.0, -0.8, 10.0, 2.0), rect(0.0, 5.0, 10.0, 30.0)];
        let low = vec![rect(0.0, 0.0, 10.0, 30.0)];
        let u = union(&[low, mid], 1e-9).unwrap();
        assert_eq!(u.len(), 1);
        assert!((profile::material_area(&u) - 308.0).abs() < 1e-9);
    }

    #[test]
    fn an_arc_end_beyond_a_flat_one() {
        // A flat end at y = 0 and, at another height, a round end bulging 1 mm below it.
        let flat = vec![rect(0.0, 0.0, 10.0, 20.0)];
        // R12.5 about (5, 11.5): lowest at y = -1, its ends at y = 0.044.
        let r: f64 = 12.5;
        let c = [5.0, r - 1.0];
        let a = [0.0, c[1] - (r * r - 25.0f64).sqrt()];
        let b = [10.0, a[1]];
        let round = vec![Loop {
            segs: vec![
                Seg::Arc { c, r, a, b, ccw: true },
                Seg::Line { a: b, b: [10.0, 20.0] },
                Seg::Line { a: [10.0, 20.0], b: [0.0, 20.0] },
                Seg::Line { a: [0.0, 20.0], b: a },
            ],
        }];
        let u = union(&[flat, round.clone()], 1e-9).unwrap();
        assert_eq!(u.len(), 1);
        // The round end's loop is all the union where it reaches (its ends are above y = 0, so
        // the flat end's corners stick out beyond it).
        let area = profile::material_area(&u);
        assert!(area > profile::material_area(&round) && area > 200.0, "{area}");
        assert!(u[0].segs.iter().any(|s| matches!(s, Seg::Arc { .. })));
    }
}
