//! Region fits (DESIGN.md §4.4, T3 part 7, decision 241): faces no other proposal explains, each
//! region given the one plain feature that makes it, never a stack.
//!
//! Two parallel plane faces that face each other across empty space, with the same outline, are
//! the sides of a slot cut between them: one cut along their normal, from one to the other, its
//! profile their outline. A slot sketched in a plane and cut evenly either side of it (the golden
//! net cup's wall slots, through its conical wall) has no wall running along the cut, so the
//! extrude recogniser, which traces a profile from such walls, never proposes it.

use crate::geom::{self, V3};
use crate::profile::{Loop, Seg, P2};
use crate::surface::Surface;

use super::{Candidate, Frame, Kind, Part, Prism, Shape};

/// The convex hull of `pts`, counter-clockwise.
fn hull(pts: &[P2]) -> Vec<P2> {
    let mut p: Vec<P2> = pts.to_vec();
    p.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    p.dedup_by(|a, b| (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9);
    if p.len() < 3 {
        return p;
    }
    let cross = |o: P2, a: P2, b: P2| (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
    let mut lower: Vec<P2> = Vec::new();
    for &q in &p {
        while lower.len() >= 2 && cross(lower[lower.len() - 2], lower[lower.len() - 1], q) <= 0.0 {
            lower.pop();
        }
        lower.push(q);
    }
    let mut upper: Vec<P2> = Vec::new();
    for &q in p.iter().rev() {
        while upper.len() >= 2 && cross(upper[upper.len() - 2], upper[upper.len() - 1], q) <= 0.0 {
            upper.pop();
        }
        upper.push(q);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

/// The rectangle that holds the convex polygon `h` with one side along unit `u`: its corners,
/// counter-clockwise, and its area.
fn boxed(h: &[P2], u: P2) -> (f64, [P2; 4]) {
    let v = [-u[1], u[0]];
    let (mut s0, mut s1, mut t0, mut t1) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for q in h {
        let (s, t) = (q[0] * u[0] + q[1] * u[1], q[0] * v[0] + q[1] * v[1]);
        (s0, s1, t0, t1) = (s0.min(s), s1.max(s), t0.min(t), t1.max(t));
    }
    let at = |s: f64, t: f64| [s * u[0] + t * v[0], s * u[1] + t * v[1]];
    ((s1 - s0) * (t1 - t0), [at(s0, t0), at(s1, t0), at(s1, t1), at(s0, t1)])
}

/// The smallest rectangle that holds the convex polygon `h`: one side along one of its edges
/// (rotating calipers). Its corners, counter-clockwise.
fn rectangle(h: &[P2]) -> Option<[P2; 4]> {
    let mut best: Option<(f64, [P2; 4])> = None;
    for k in 0..h.len() {
        let (a, b) = (h[k], h[(k + 1) % h.len()]);
        let l = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
        if l < 1e-12 {
            continue;
        }
        let u = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
        let (area, r) = boxed(h, u);
        if best.as_ref().is_none_or(|(x, _)| area < *x) {
            best = Some((area, r));
        }
    }
    best.map(|(_, r)| r)
}

/// The region fits for the faces that none of `others` explains.
pub fn fits(part: &Part, others: &[Candidate]) -> Vec<Candidate> {
    let tol = part.tol.max(1e-3);
    let explained = |f: u32| others.iter().any(|c| c.faces.contains(&f) || c.walls.iter().any(|w| w.face == f));
    // Unexplained plane faces: (face, a point on it, its outward normal).
    let planes: Vec<(u32, V3, V3)> = (0..part.model.faces.len() as u32)
        .filter(|&f| part.sharp.kept(f) && !explained(f))
        .filter_map(|f| match part.surface(f) {
            Some(Surface::Plane { point, .. }) => geom::unit(part.outward.get(f as usize).copied().unwrap_or([0.0; 3])).map(|n| (f, *point, n)),
            _ => None,
        })
        .collect();
    let mut out = Vec::new();
    let mut used: Vec<u32> = Vec::new();
    for (i, &(a, pa, na)) in planes.iter().enumerate() {
        for &(b, pb, nb) in planes.iter().skip(i + 1) {
            if used.contains(&a) || used.contains(&b) || geom::dot(na, nb) > -0.999 {
                continue;
            }
            // Facing each other: each in front of the other along its own outward normal.
            let gap = geom::dot(geom::sub(pb, pa), na);
            if gap <= tol || geom::dot(geom::sub(pa, pb), nb) <= tol {
                continue;
            }
            let frame = Frame::along(na);
            let n = frame.normal;
            let flat = |f: u32| -> Vec<P2> { part.verts.get(f as usize).map(|vs| vs.iter().map(|p| frame.to2(*p)).collect()).unwrap_or_default() };
            let (ha, hb) = (hull(&flat(a)), hull(&flat(b)));
            if ha.len() < 3 || hb.len() < 3 {
                continue;
            }
            let poly = |h: &[P2]| Loop { segs: (0..h.len()).map(|k| Seg::Line { a: h[k], b: h[(k + 1) % h.len()] }).collect() };
            let (la, lb) = (poly(&ha), poly(&hb));
            // One outline: the same area, each one's middle inside the other.
            let mid = |h: &[P2]| [h.iter().map(|q| q[0]).sum::<f64>() / h.len() as f64, h.iter().map(|q| q[1]).sum::<f64>() / h.len() as f64];
            let (ma, mb) = (mid(&ha), mid(&hb));
            if (la.area() - lb.area()).abs() > 0.2 * la.area().max(lb.area()) || !la.contains(mb) || !lb.contains(ma) {
                continue;
            }
            // Empty between them.
            let centre = frame.to3(ma, 0.5 * (geom::dot(pa, n) + geom::dot(pb, n)));
            if part.mesh.contains(centre) {
                continue;
            }
            // Drawn as a slot is: the smallest rectangle round the outline. Where the outline
            // runs along a curved wall the rectangle passes just outside it, in empty space.
            // Square to the slot's own ends where it has them: plane faces beside it that run
            // along the cut (the net cup's slot ends, level while its wall slants).
            let end = part.sharp.neighbours(a).iter().find_map(|(g, _)| match part.surface(*g) {
                Some(Surface::Plane { normal, .. }) if geom::dot(*normal, n).abs() < 0.05 => {
                    let q = frame.to2(*normal);
                    let l = (q[0] * q[0] + q[1] * q[1]).sqrt();
                    (l > 0.5).then_some([q[0] / l, q[1] / l])
                }
                _ => None,
            });
            let Some(r) = (match end {
                Some(u) => Some(boxed(&ha, u).1),
                None => rectangle(&ha),
            }) else {
                continue;
            };
            let outline = Loop { segs: (0..4).map(|k| Seg::Line { a: r[k], b: r[(k + 1) % 4] }).collect() };
            let (ha_level, hb_level) = (geom::dot(pa, n), geom::dot(pb, n));
            used.extend([a, b]);
            out.push(Candidate {
                kind: Kind::Pocket,
                shape: Shape::Prism(Prism {
                    frame,
                    outer: outline,
                    islands: Vec::new(),
                    sketch: ha_level.min(hb_level),
                    to: Some(ha_level.max(hb_level)),
                    towards: 1.0,
                    adds: false,
                    face_point: None,
                    taper: 0.0,
                    draft: None,
                }),
                faces: vec![a, b],
                walls: Vec::new(),
                needs: Vec::new(),
                short: Vec::new(),
                confidence: 0.75,
            });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slots_outline_is_held_square_to_its_level_ends() {
        // A slot through a wall that leans: its outline runs from (15, 8) up the wall's slant to
        // (21, 50), 2 wide, its ends level.
        let pts = [[15.0, 8.0], [17.0, 8.0], [23.0, 50.0], [21.0, 50.0], [19.0, 29.0], [16.0, 15.0]];
        let h = hull(&pts);
        assert_eq!(h.len(), 4, "{h:?}");
        let (area, r) = boxed(&h, [1.0, 0.0]);
        // Square to the ends: from x 15 to 23 and y 8 to 50.
        assert!((area - 8.0 * 42.0).abs() < 1e-9, "{area}");
        assert!(r.iter().all(|q| [15.0, 23.0].iter().any(|x| (q[0] - x).abs() < 1e-9) && [8.0, 50.0].iter().any(|y| (q[1] - y).abs() < 1e-9)), "{r:?}");
        // The smallest rectangle leans with the wall instead, and is smaller.
        let small = rectangle(&h).expect("a rectangle");
        let l = Loop { segs: (0..4).map(|k| Seg::Line { a: small[k], b: small[(k + 1) % 4] }).collect() };
        assert!(l.area() < area, "{}", l.area());
    }
}
