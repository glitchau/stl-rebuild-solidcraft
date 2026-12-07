//! Outlines put on the STL's walls (WP2.1, decision 163). A 2.5D part's walls along a direction
//! are planes parallel to it and cylinders about axes along it, and each one's trace in a section
//! is exact: a line or a circle. A section read from sampled cuts (SolidCraft's fit, or the cut
//! here) is a few hundredths off a coarse mesh's walls, and short of them under a round's band
//! (enclosure-lid's top edge). Each piece of such an outline goes onto the wall it lies along,
//! where one spans the slab, and its ends move to where the walls meet.

use crate::faces::FaceModel;
use crate::geom::{self, V3};
use crate::mesh::Mesh;
use crate::profile::{Loop, P2, Seg};
use crate::surface::Surface;

#[derive(Debug, Clone, PartialEq)]
pub enum Trace {
    /// The line through `p` along unit `dir`; the wall reaches from `t0` to `t1` along it.
    Line { p: P2, dir: P2, t0: f64, t1: f64 },
    Circle { c: P2, r: f64 },
}

/// One wall of the STL along the direction: its trace and the heights it spans.
#[derive(Debug, Clone, PartialEq)]
pub struct Wall {
    pub trace: Trace,
    pub lo: f64,
    pub hi: f64,
    pub area: f64,
}

/// How far a wall may lean from the direction and still be one (sine).
const UPRIGHT: f64 = 1e-3;

/// The walls of `model` along `d`, in the frame (`x`, `y`, `d`).
pub fn walls(mesh: &Mesh, model: &FaceModel, d: V3, x: V3, y: V3) -> Vec<Wall> {
    let mut out = Vec::new();
    for face in &model.faces {
        let Some(surface) = &face.surface else { continue };
        let pts: Vec<V3> = face
            .triangles
            .iter()
            .filter_map(|&t| mesh.triangles.get(t as usize))
            .flat_map(|t| t.iter().filter_map(|&v| mesh.vertices.get(v as usize).copied()))
            .collect();
        if pts.is_empty() {
            continue;
        }
        let hs = pts.iter().map(|p| geom::dot(*p, d));
        let (lo, hi) = hs.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), h| (a.min(h), b.max(h)));
        let flat = |p: V3| -> P2 { [geom::dot(p, x), geom::dot(p, y)] };
        let trace = match *surface {
            Surface::Plane { point, normal } if geom::dot(normal, d).abs() < UPRIGHT => {
                let n = flat(normal);
                let l = (n[0] * n[0] + n[1] * n[1]).sqrt();
                if l < 0.5 {
                    continue;
                }
                let dir = [-n[1] / l, n[0] / l];
                let p = flat(point);
                let ts = pts.iter().map(|q| {
                    let q = flat(*q);
                    (q[0] - p[0]) * dir[0] + (q[1] - p[1]) * dir[1]
                });
                let (t0, t1) = ts.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), t| (a.min(t), b.max(t)));
                Trace::Line { p, dir, t0, t1 }
            }
            Surface::Cylinder { origin, axis, radius } if geom::norm(geom::cross(axis, d)) < UPRIGHT * geom::norm(axis).max(1e-12) => {
                Trace::Circle { c: flat(origin), r: radius }
            }
            _ => continue,
        };
        out.push(Wall { trace, lo, hi, area: face.area });
    }
    out
}

fn dist(a: P2, b: P2) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

/// How much of `from..to` the wall spans.
fn overlap(w: &Wall, from: f64, to: f64) -> f64 {
    (w.hi.min(to) - w.lo.max(from)).max(0.0)
}

/// The carrier a piece goes onto: a line (point, unit direction) or a circle.
#[derive(Debug, Clone, Copy)]
enum Carrier {
    Line(P2, P2),
    Circle(P2, f64),
}

/// The wall `seg` lies along, if one spans 90% of `from..to` within `within` of it.
fn carrier(seg: &Seg, walls: &[Wall], from: f64, to: f64, within: f64) -> Option<Carrier> {
    let need = 0.9 * (to - from).abs();
    let mut best: Option<(f64, f64, Carrier)> = None;
    let mut consider = |span: f64, off: f64, c: Carrier| {
        if span + 1e-9 >= need && best.as_ref().is_none_or(|b| span > b.0 + 1e-6 || (span > b.0 - 1e-6 && off < b.1)) {
            best = Some((span, off, c));
        }
    };
    match seg {
        Seg::Line { a, b } => {
            let len = dist(*a, *b);
            if len < 4.0 * within {
                return None;
            }
            for w in walls {
                let Trace::Line { p, dir, t0, t1 } = &w.trace else { continue };
                let off = |q: P2| ((q[0] - p[0]) * dir[1] - (q[1] - p[1]) * dir[0]).abs();
                let (oa, ob) = (off(*a), off(*b));
                if oa > within || ob > within {
                    continue;
                }
                let along = |q: P2| (q[0] - p[0]) * dir[0] + (q[1] - p[1]) * dir[1];
                let (sa, sb) = (along(*a), along(*b));
                let shared = (sa.max(sb).min(*t1) - sa.min(sb).max(*t0)).max(0.0);
                if shared < 0.5 * len {
                    continue;
                }
                consider(overlap(w, from, to), oa.max(ob), Carrier::Line(*p, *dir));
            }
        }
        Seg::Arc { c, r, .. } | Seg::Circle { c, r } => {
            for w in walls {
                let Trace::Circle { c: wc, r: wr } = &w.trace else { continue };
                let off = dist(*c, *wc) + (r - wr).abs();
                if off > within || (r - wr).abs() > 0.25 * r {
                    continue;
                }
                consider(overlap(w, from, to), off, Carrier::Circle(*wc, *wr));
            }
        }
    }
    best.map(|b| b.2)
}

/// `q` on the carrier, nearest it.
fn onto(c: Carrier, q: P2) -> P2 {
    match c {
        Carrier::Line(p, dir) => {
            let t = (q[0] - p[0]) * dir[0] + (q[1] - p[1]) * dir[1];
            [p[0] + t * dir[0], p[1] + t * dir[1]]
        }
        Carrier::Circle(c, r) => {
            let d = dist(q, c);
            if d > 0.0 { [c[0] + (q[0] - c[0]) * r / d, c[1] + (q[1] - c[1]) * r / d] } else { q }
        }
    }
}

/// Where two carriers meet nearest `q`; for ones that miss (a tangent line a little off its
/// circle), the point on the first nearest the second's foot of `q`. A line within `near` of
/// tangent to a circle meets it at the touching point: a crossing of nearly tangent carriers
/// slides far along the line for a small change of radius (the Dyson mount: 0.8 mm for 0.02).
fn meet(a: Carrier, b: Carrier, q: P2, near: f64) -> P2 {
    match (a, b) {
        (Carrier::Line(p0, d0), Carrier::Line(p1, d1)) => {
            let den = d0[0] * d1[1] - d0[1] * d1[0];
            if den.abs() < 1e-9 {
                return onto(a, onto(b, q));
            }
            let t = ((p1[0] - p0[0]) * d1[1] - (p1[1] - p0[1]) * d1[0]) / den;
            [p0[0] + t * d0[0], p0[1] + t * d0[1]]
        }
        (Carrier::Line(p, dir), Carrier::Circle(c, r)) | (Carrier::Circle(c, r), Carrier::Line(p, dir)) => {
            let f = onto(Carrier::Line(p, dir), c);
            let h = dist(f, c);
            if h >= r - near {
                // Tangent (or nearly): the touching point.
                return onto(Carrier::Circle(c, r), f);
            }
            let s = (r * r - h * h).sqrt();
            let (u, v) = ([f[0] + s * dir[0], f[1] + s * dir[1]], [f[0] - s * dir[0], f[1] - s * dir[1]]);
            if dist(u, q) <= dist(v, q) { u } else { v }
        }
        (Carrier::Circle(c0, r0), Carrier::Circle(c1, r1)) => {
            let d = dist(c0, c1);
            if d <= 0.0 || d > r0 + r1 || d < (r0 - r1).abs() {
                return onto(a, onto(b, q));
            }
            let m = (r0 * r0 - r1 * r1 + d * d) / (2.0 * d);
            let h = (r0 * r0 - m * m).max(0.0).sqrt();
            let (ux, uy) = ((c1[0] - c0[0]) / d, (c1[1] - c0[1]) / d);
            let f = [c0[0] + m * ux, c0[1] + m * uy];
            let (s, t) = ([f[0] - h * uy, f[1] + h * ux], [f[0] + h * uy, f[1] - h * ux]);
            if dist(s, q) <= dist(t, q) { s } else { t }
        }
    }
}

/// `lp` with each piece on the wall it lies along (see the module), or `lp` itself when no piece
/// has one, or when moving them would move a corner more than `3 × within`, turn a line round or
/// shrink a piece to nothing.
/// `from..to`: the slab's heights.
pub fn onto_walls(lp: &Loop, walls: &[Wall], from: f64, to: f64, within: f64) -> Loop {
    let n = lp.segs.len();
    if let [Seg::Circle { .. }] = lp.segs.as_slice() {
        return match carrier(&lp.segs[0], walls, from, to, within) {
            Some(Carrier::Circle(c, r)) => Loop { segs: vec![Seg::Circle { c, r }] },
            _ => lp.clone(),
        };
    }
    if lp.segs.iter().any(|s| matches!(s, Seg::Circle { .. })) {
        return lp.clone();
    }
    let found: Vec<Option<Carrier>> = lp.segs.iter().map(|s| carrier(s, walls, from, to, within)).collect();
    if found.iter().all(Option::is_none) {
        return lp.clone();
    }
    // Each piece's carrier: its wall's, or its own.
    let own = |s: &Seg| match s {
        Seg::Line { a, b } => {
            let l = dist(*a, *b).max(1e-300);
            Carrier::Line(*a, [(b[0] - a[0]) / l, (b[1] - a[1]) / l])
        }
        Seg::Arc { c, r, .. } | Seg::Circle { c, r } => Carrier::Circle(*c, *r),
    };
    let carriers: Vec<Carrier> = lp.segs.iter().zip(&found).map(|(s, f)| f.unwrap_or_else(|| own(s))).collect();
    let mut segs = lp.segs.clone();
    for k in 0..n {
        let j = (k + 1) % n;
        if found[k].is_none() && found[j].is_none() {
            continue;
        }
        let q = lp.segs[k].end();
        let m = meet(carriers[k], carriers[j], q, within);
        if !(m[0].is_finite() && m[1].is_finite()) || dist(m, q) > 3.0 * within {
            return lp.clone();
        }
        match &mut segs[k] {
            Seg::Line { b, .. } | Seg::Arc { b, .. } => *b = m,
            Seg::Circle { .. } => {}
        }
        match &mut segs[j] {
            Seg::Line { a, .. } | Seg::Arc { a, .. } => *a = m,
            Seg::Circle { .. } => {}
        }
    }
    for (k, s) in segs.iter_mut().enumerate() {
        if dist(s.start(), s.end()) < 1e-4 {
            return lp.clone();
        }
        match (s, &lp.segs[k], carriers[k]) {
            (Seg::Line { a, b }, Seg::Line { a: a0, b: b0 }, _) => {
                let dot = (b[0] - a[0]) * (b0[0] - a0[0]) + (b[1] - a[1]) * (b0[1] - a0[1]);
                if dot <= 0.0 {
                    return lp.clone();
                }
            }
            (Seg::Arc { c, r, .. }, _, Carrier::Circle(wc, wr)) => {
                *c = wc;
                *r = wr;
            }
            _ => {}
        }
    }
    Loop { segs }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line_wall(p: P2, dir: P2, t0: f64, t1: f64) -> Wall {
        Wall { trace: Trace::Line { p, dir, t0, t1 }, lo: 0.0, hi: 10.0, area: 1.0 }
    }

    fn rect(w: f64, h: f64) -> Loop {
        let p = [[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]];
        Loop { segs: (0..4).map(|k| Seg::Line { a: p[k], b: p[(k + 1) % 4] }).collect() }
    }

    #[test]
    fn a_side_read_short_goes_out_onto_its_wall() {
        let lp = rect(80.0, 49.65);
        let walls = vec![line_wall([0.0, 50.0], [1.0, 0.0], 0.0, 80.0)];
        let out = onto_walls(&lp, &walls, 2.0, 8.0, 0.4);
        assert_eq!(out.segs[1].end(), [80.0, 50.0]);
        assert_eq!(out.segs[2].start(), [80.0, 50.0]);
        assert_eq!(out.segs[3].start(), [0.0, 50.0]);
        assert!((out.area() - 4000.0).abs() < 1e-9);
    }

    #[test]
    fn a_wall_of_other_heights_or_too_far_is_left_alone() {
        let lp = rect(80.0, 49.65);
        let mut low = line_wall([0.0, 50.0], [1.0, 0.0], 0.0, 80.0);
        low.hi = 7.0;
        assert_eq!(onto_walls(&lp, &[low], 2.0, 8.0, 0.4), lp);
        let far = line_wall([0.0, 50.5], [1.0, 0.0], 0.0, 80.0);
        assert_eq!(onto_walls(&lp, &[far], 2.0, 8.0, 0.4), lp);
        let short = line_wall([0.0, 50.0], [1.0, 0.0], 0.0, 20.0);
        assert_eq!(onto_walls(&lp, &[short], 2.0, 8.0, 0.4), lp);
    }

    #[test]
    fn a_rounded_corner_follows_its_cylinder() {
        // A 20 × 10 rectangle whose (20, 10) corner is rounded r = 2, read 0.02 off.
        let segs = vec![
            Seg::Line { a: [0.0, 0.0], b: [20.0, 0.0] },
            Seg::Line { a: [20.0, 0.0], b: [20.0, 8.02] },
            Seg::Arc { c: [18.02, 8.02], r: 1.98, a: [20.0, 8.02], b: [18.02, 10.0], ccw: true },
            Seg::Line { a: [18.02, 10.0], b: [0.0, 10.0] },
            Seg::Line { a: [0.0, 10.0], b: [0.0, 0.0] },
        ];
        let lp = Loop { segs };
        let walls = vec![Wall { trace: Trace::Circle { c: [18.0, 8.0], r: 2.0 }, lo: 0.0, hi: 10.0, area: 1.0 }];
        let out = onto_walls(&lp, &walls, 0.0, 10.0, 0.1);
        let Seg::Arc { c, r, a, b, .. } = out.segs[2] else { panic!() };
        assert_eq!((c, r), ([18.0, 8.0], 2.0));
        assert!((a[0] - 20.0).abs() < 1e-9 && (a[1] - 8.0).abs() < 1e-9, "{a:?}");
        assert!((b[0] - 18.0).abs() < 1e-9 && (b[1] - 10.0).abs() < 1e-9, "{b:?}");
    }
}
