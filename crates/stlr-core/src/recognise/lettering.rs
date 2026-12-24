//! Lettering cut into a flat (decision 9-p16c.1).
//!
//! A letter's sides stand square to its floor, but they follow a font's curves: no plane and no
//! cylinder runs along them, so no outline can be traced from its walls' surfaces. Here the outline
//! is drawn along the floor's own edge, in the fewest lines and arcs that stay on it.

use crate::faces::EdgeKind;
use crate::geom;
use crate::profile::{Loop, P2, Seg};

use super::extrude::inside_point;
use super::trace::valid;
use super::{Candidate, Frame, Kind, Part, Prism, Shape, WallSpan};

/// How near the drawn outline keeps to the mesh's points, as a share of the tolerance.
const NEAR: f64 = 0.25;
/// The most lines and arcs an outline may take: a letter's, not a scanned relief's.
const MOST: usize = 80;

/// The arc from `a` to `b` by way of `m`, unless the three lie on a line.
fn arc(a: P2, m: P2, b: P2) -> Option<Seg> {
    let (u, v) = ([m[0] - a[0], m[1] - a[1]], [b[0] - a[0], b[1] - a[1]]);
    let turn = u[0] * v[1] - u[1] * v[0];
    let (uu, vv) = (u[0] * u[0] + u[1] * u[1], v[0] * v[0] + v[1] * v[1]);
    if turn.abs() <= 1e-9 * vv.max(1e-300) {
        return None;
    }
    let c = [a[0] + (uu * v[1] - vv * u[1]) / (2.0 * turn), a[1] + (vv * u[0] - uu * v[0]) / (2.0 * turn)];
    Some(Seg::Arc { c, r: super::trace::dist(a, c), a, b, ccw: turn > 0.0 })
}

/// How far `q` is from the line through `a` and `b`, to its left.
fn beside(a: P2, b: P2, q: P2) -> f64 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let l = d[0].hypot(d[1]).max(1e-300);
    (d[0] * (q[1] - a[1]) - d[1] * (q[0] - a[0])) / l
}

/// One line or arc through all of `run`, from its first point to its last: every point within
/// `near` of it, and it no further than `tol` from the straight pieces between them.
fn one(run: &[P2], near: f64, tol: f64) -> Option<Seg> {
    let (&a, &b) = (run.first()?, run.last()?);
    if super::trace::dist(a, b) <= near {
        return None;
    }
    let off = |q: &P2| beside(a, b, *q);
    if run.iter().all(|q| off(q).abs() <= near) {
        return Some(Seg::Line { a, b });
    }
    let far = run.iter().max_by(|p, q| off(p).abs().total_cmp(&off(q).abs()))?;
    let seg = arc(a, *far, b)?;
    let Seg::Arc { c, r, .. } = seg else { return None };
    let bows = |w: &[P2]| r - (r * r - 0.25 * super::trace::dist(w[0], w[1]).powi(2)).max(0.0).sqrt();
    let on = run.iter().all(|q| (super::trace::dist(*q, c) - r).abs() <= near) && run.windows(2).all(|w| bows(w) <= tol);
    (on && seg.sweep().abs() <= std::f64::consts::PI).then_some(seg)
}

/// The closed outline through `points` in the fewest lines and arcs, from its sharpest corner on.
pub fn drawn(points: &[P2], tol: f64) -> Option<Loop> {
    let mut ps: Vec<P2> = Vec::with_capacity(points.len());
    for p in points {
        if ps.last().is_none_or(|l| super::trace::dist(*l, *p) > 1e-6) {
            ps.push(*p);
        }
    }
    while ps.len() > 1 && super::trace::dist(ps[0], ps[ps.len() - 1]) <= 1e-6 {
        ps.pop();
    }
    let n = ps.len();
    if n < 3 {
        return None;
    }
    let turn = |i: usize| {
        let (a, b, c) = (ps[(i + n - 1) % n], ps[i], ps[(i + 1) % n]);
        let (u, v) = ([b[0] - a[0], b[1] - a[1]], [c[0] - b[0], c[1] - b[1]]);
        (u[0] * v[1] - u[1] * v[0]).atan2(u[0] * v[0] + u[1] * v[1]).abs()
    };
    let start = (0..n).max_by(|&i, &j| turn(i).total_cmp(&turn(j)))?;
    ps.rotate_left(start);
    ps.push(ps[0]);
    let mut segs = Vec::new();
    let mut i = 0;
    while i < n {
        // The next point is always reached in a line.
        let (mut to, mut best) = (i + 1, Seg::Line { a: ps[i], b: ps[i + 1] });
        for j in i + 2..=n {
            let Some(seg) = one(&ps[i..=j], NEAR * tol, tol) else { break };
            (to, best) = (j, seg);
        }
        segs.push(best);
        if segs.len() > MOST {
            return None;
        }
        i = to;
    }
    let lp = Loop { segs };
    (lp.segs.len() >= 2 && valid(&lp, tol)).then_some(lp)
}

/// Whether every facet of `f` stands square to a floor facing along `e`.
fn square(part: &Part, f: u32, e: geom::V3) -> bool {
    const LEAN: f64 = 0.0175;
    part.model.faces[f as usize].triangles.iter().filter_map(|&t| part.mesh.normal_area(t as usize)).all(|(n, _)| geom::dot(n, e).abs() <= LEAN)
}

/// The pockets no other cut in `found` explains the floor of, whose sides follow curves.
pub fn letters(part: &Part, found: &[Candidate]) -> Vec<Candidate> {
    let faces = 0..part.model.faces.len() as u32;
    faces.filter(|&f| part.sharp.kept(f) && !found.iter().any(|c| !c.adds() && c.faces.contains(&f))).filter_map(|f| letter(part, f)).collect()
}

fn letter(part: &Part, f: u32) -> Option<Candidate> {
    let crate::surface::Surface::Plane { normal, .. } = part.surface(f)? else { return None };
    let frame = Frame::along(*normal);
    let e = frame.normal;
    let s = part.cap_side(f, e)?;
    let h = part.level(f, e);
    let same = part.same_level();
    // The mesh's own edge of the floor: a short piece of a curve can be out of the sharp model as a
    // round between its neighbours.
    let loops = part.model.loops.get(f as usize)?;
    // The mouth is one level over the floor, and every side of the floor stands up to it.
    let mut mouth: Option<f64> = None;
    let mut spans: Vec<WallSpan> = Vec::new();
    let mut curved = false;
    for edge in loops.iter().flat_map(|l| &l.edges) {
        let w = edge.other;
        if edge.kind != EdgeKind::Concave || w == u32::MAX || !square(part, w, e) {
            return None;
        }
        if spans.iter().any(|x| x.face == w) {
            continue;
        }
        let (lo, hi) = part.span(w, e);
        let (foot, top) = if s > 0.0 { (lo, hi) } else { (hi, lo) };
        let m = *mouth.get_or_insert(top);
        if (foot - h).abs() > same || (top - m).abs() > same || (top - h) * s <= same {
            return None;
        }
        curved |= !part.is_wall(w, e);
        spans.push(WallSpan { face: w, dir: e, lo, hi });
    }
    let hm = mouth.filter(|_| curved)?;
    let walls: Vec<u32> = spans.iter().map(|w| w.face).collect();
    // The flat it is cut into.
    let flat = (0..part.model.faces.len() as u32)
        .filter(|&g| part.sharp.kept(g) && part.cap_side(g, e) == Some(s) && (part.level(g, e) - hm).abs() <= same)
        .find(|&g| part.model.loops[g as usize].iter().flat_map(|l| &l.edges).any(|x| walls.contains(&x.other)))?;
    let outline = |l: &crate::faces::BoundaryLoop| drawn(&l.edges.iter().flat_map(|x| x.points.iter().map(|p| frame.to2(*p))).collect::<Vec<_>>(), part.tol.max(1e-3));
    let outer = outline(loops.iter().find(|l| l.outer)?)?;
    let islands = loops.iter().filter(|l| !l.outer).map(outline).collect::<Option<Vec<Loop>>>()?;
    Some(Candidate {
        kind: Kind::Pocket,
        shape: Shape::Prism(Prism { frame, outer, islands, sketch: hm, to: Some(h), towards: -s, adds: false, face_point: inside_point(part, flat), taper: 0.0, draft: None }),
        faces: vec![f],
        walls: spans,
        needs: Vec::new(),
        short: Vec::new(),
        confidence: 0.9,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Mesh;
    use crate::stl::Soup;

    const POINTS: usize = 64;

    /// A plate 40 by 30 by 6 with an oval groove 2 deep round an oval island: a "0". The groove is
    /// `lean` wider at its mouth.
    fn zero(lean: f64) -> Mesh {
        let turn = |k: usize| std::f64::consts::TAU * k as f64 / POINTS as f64;
        let oval = |k: usize, a: f64, b: f64, z: f64| [a * turn(k).cos(), b * turn(k).sin(), z];
        let edge = |k: usize, z: f64| {
            let (c, s) = (turn(k).cos(), turn(k).sin());
            let r = (20.0 / c.abs().max(1e-12)).min(15.0 / s.abs().max(1e-12));
            [r * c, r * s, z]
        };
        let mut soup = Soup::default();
        for k in 0..POINTS {
            let j = (k + 1) % POINTS;
            let mut band = |a: &dyn Fn(usize) -> geom::V3, b: &dyn Fn(usize) -> geom::V3| {
                soup.triangles.push([a(k), a(j), b(j)]);
                soup.triangles.push([a(k), b(j), b(k)]);
            };
            band(&|i| edge(i, 0.0), &|i| edge(i, 6.0));
            band(&|i| edge(i, 6.0), &|i| oval(i, 7.0 + lean, 10.0 + lean, 6.0));
            band(&|i| oval(i, 7.0 + lean, 10.0 + lean, 6.0), &|i| oval(i, 7.0, 10.0, 4.0));
            band(&|i| oval(i, 7.0, 10.0, 4.0), &|i| oval(i, 4.0, 7.5, 4.0));
            band(&|i| oval(i, 4.0, 7.5, 4.0), &|i| oval(i, 4.0, 7.5, 6.0));
            soup.triangles.push([oval(k, 4.0, 7.5, 6.0), oval(j, 4.0, 7.5, 6.0), [0.0, 0.0, 6.0]]);
            soup.triangles.push([edge(j, 0.0), edge(k, 0.0), [0.0, 0.0, 0.0]]);
        }
        // The plate's corners, which the points round it miss.
        Mesh::weld(&soup, 1e-9)
    }

    fn found(mesh: &Mesh) -> (Vec<Candidate>, crate::assemble::Tree) {
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (tree, _, all) = crate::assemble::tree_and_candidates(mesh, 0.05, u64::MAX, "Part");
        (all, tree)
    }

    fn ringed(all: &[Candidate]) -> Vec<&Prism> {
        all.iter().filter(|c| c.kind == Kind::Pocket).filter_map(|c| if let Shape::Prism(p) = &c.shape { (p.islands.len() == 1).then_some(p) } else { None }).collect()
    }

    #[test]
    fn an_oval_groove_round_an_island_is_one_pocket() {
        let mesh = zero(0.0);
        let (all, tree) = found(&mesh);
        let pockets = ringed(&all);
        let [p] = pockets[..] else { panic!("{} pockets", pockets.len()) };
        assert!((p.sketch - 6.0).abs() < 1e-6 && p.to.is_some_and(|t| (t - 4.0).abs() < 1e-6), "{} to {:?}", p.sketch, p.to);
        assert!(p.outer.segs.len() <= 16 && p.islands[0].segs.len() <= 16, "{} and {}", p.outer.segs.len(), p.islands[0].segs.len());
        assert!((p.outer.area() - std::f64::consts::PI * 70.0).abs() < 0.5, "{}", p.outer.area());
        assert!(tree.kinds.iter().any(|k| k.0.starts_with("Pocket")), "{:?}", tree.kinds);
    }

    #[test]
    fn a_groove_with_leaning_sides_is_no_lettering() {
        assert!(ringed(&found(&zero(0.5)).0).is_empty());
    }

    #[test]
    fn an_outline_keeps_its_corners() {
        // A square with one side bowed out in an arc of radius 13 over 10.
        let bow = |k: i32| {
            let a = (f64::from(k) / 6.0) * (5.0f64 / 13.0).asin();
            [13.0 * a.sin(), 13.0 * a.cos() - 12.0 + 10.0]
        };
        let mut ps: Vec<P2> = vec![[-5.0, 0.0], [5.0, 0.0]];
        ps.extend((-6..=6).rev().map(bow));
        let lp = drawn(&ps, 0.05).unwrap_or_else(|| panic!("no outline"));
        let arcs: Vec<f64> = lp.segs.iter().filter_map(|s| if let Seg::Arc { r, .. } = s { Some(*r) } else { None }).collect();
        assert_eq!(lp.segs.len(), 4, "{lp:?}");
        assert!(matches!(arcs[..], [r] if (r - 13.0).abs() < 1e-6), "{arcs:?}");
    }
}
