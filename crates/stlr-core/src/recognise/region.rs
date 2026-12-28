//! Region fits (DESIGN.md §4.4, T3 part 7, decision 241): faces no other proposal explains, each
//! region given the one plain feature that makes it, never a stack.
//!
//! Two parallel plane faces that face each other across empty space, with the same outline, are
//! the sides of a slot cut between them: one cut along their normal, from one to the other, its
//! profile their outline. A slot sketched in a plane and cut evenly either side of it (the golden
//! net cup's wall slots, through its conical wall) has no wall running along the cut, so the
//! extrude recogniser, which traces a profile from such walls, never proposes it.

use crate::faces::EdgeKind;
use crate::geom::{self, V3};
use crate::profile::{Loop, Seg, P2};
use crate::surface::Surface;

use super::extrude::past;
use super::lettering::drawn;
use super::{Candidate, Frame, Kind, Part, Prism, Shape, WallSpan};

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

/// Slots cut across a ridge down to the face it stands on: a cable's way through a stand's lip.
///
/// The slot's floor is level with the face beside the ridge, so the two are one face of the part,
/// and no floor of its own shows where the slot is. What shows is its two sides: plane faces that
/// face each other across empty space, both standing on that one face, each with the ridge's own
/// faces round the rest of it. Each slot is one cut from the ridge's top down to the floor.
pub fn ridge_slots(part: &Part, others: &[Candidate]) -> Vec<Candidate> {
    let same = part.same_level();
    let n = part.model.faces.len() as u32;
    let flat = |f: u32| matches!(part.surface(f), Some(Surface::Plane { .. })) && part.sharp.kept(f);
    let around = |f: u32, kind: EdgeKind| -> Vec<u32> { part.sharp.neighbours(f).into_iter().filter(|(_, k)| *k == kind).map(|(g, _)| g).collect() };
    // A slot's side: its foot, the one face it stands on, and the ridge's faces round it.
    let sides: Vec<(u32, u32, Vec<u32>)> = (0..n)
        .filter(|&f| flat(f))
        .filter_map(|f| {
            let feet = around(f, EdgeKind::Concave);
            let ([foot], ridge) = (feet.as_slice(), around(f, EdgeKind::Convex)) else { return None };
            (flat(*foot) && ridge.len() + 1 == part.sharp.neighbours(f).len() && !ridge.is_empty()).then_some((f, *foot, ridge))
        })
        .collect();
    // Cut already by one of about the slot's size, `room`. One far larger takes in what lies over the
    // whole foot, or beside the ridge, and is another reading of the part.
    let cut_already = |a: u32, b: u32, room: f64| {
        let on = |c: &Candidate, f: u32| c.faces.contains(&f) || c.walls.iter().any(|w| w.face == f);
        let small = |c: &Candidate| !matches!(&c.shape, Shape::Prism(Prism { outer, sketch, to: Some(to), .. }) if outer.area() * (to - sketch).abs() > 2.0 * room);
        others.iter().any(|c| matches!(c.kind, Kind::Pocket | Kind::Step | Kind::Through) && small(c) && on(c, a) && on(c, b))
    };
    let mut out = Vec::new();
    for (i, (a, foot, ridge)) in sides.iter().enumerate() {
        for (b, other, ridge_b) in sides.iter().skip(i + 1) {
            let (na, up) = (part.outward[*a as usize], part.outward[*foot as usize]);
            // The ridge goes on past the slot: each of its faces beside one side has its like
            // beside the other.
            let goes_on = ridge.len() == ridge_b.len() && ridge.iter().all(|&g| ridge_b.iter().any(|&h| g == h || part.one_surface(g, h)));
            if other != foot || !goes_on || geom::dot(na, part.outward[*b as usize]) > -1.0 + 1e-6 || geom::dot(na, up).abs() > 1e-6 {
                continue;
            }
            let frame = Frame::along(up);
            let e = frame.normal;
            let s = if geom::dot(e, up) > 0.0 { 1.0 } else { -1.0 };
            let across = geom::cross(e, na);
            let (la, lb) = (part.level(*a, na), part.level(*b, na));
            let floor = part.level(*foot, e);
            let (span_a, span_b) = (part.sharp_span(*a, e), part.sharp_span(*b, e));
            let top = if s > 0.0 { span_a.1.max(span_b.1) } else { span_a.0.min(span_b.0) };
            let (wa, wb) = (part.sharp_span(*a, across), part.sharp_span(*b, across));
            let (w0, w1) = (wa.0.min(wb.0), wa.1.max(wb.1));
            if lb - la <= same || (top - floor).abs() <= same {
                continue;
            }
            let at = |along: f64, side: f64, level: f64| geom::add(geom::add(geom::scale(na, along), geom::scale(across, side)), geom::scale(e, level));
            // Empty between the sides, and as far past the ridge as the sketch is drawn.
            let gap = past(part);
            let empty = |lo: f64, hi: f64| {
                let steps = |lo: f64, hi: f64| [0.05, 0.35, 0.65, 0.95].map(|k| lo + k * (hi - lo));
                !steps(la, lb).iter().any(|&x| steps(lo, hi).iter().any(|&y| steps(floor, top).iter().any(|&z| part.mesh.contains(at(x, y, z)))))
            };
            if !empty(w0, w1) {
                continue;
            }
            let (w0, w1) = (if empty(w0 - gap, w0) { w0 - gap } else { w0 }, if empty(w1, w1 + gap) { w1 + gap } else { w1 });
            if cut_already(*a, *b, (lb - la) * (w1 - w0) * (top - floor).abs()) {
                continue;
            }
            let mut corners = [(la, w0), (lb, w0), (lb, w1), (la, w1)].map(|(x, y)| frame.to2(at(x, y, floor)));
            let turn = (corners[1][0] - corners[0][0]) * (corners[2][1] - corners[1][1]) - (corners[1][1] - corners[0][1]) * (corners[2][0] - corners[1][0]);
            if turn < 0.0 {
                corners.reverse();
            }
            let wall = |f: u32| {
                let (lo, hi) = part.sharp_span(f, e);
                WallSpan { face: f, dir: e, lo: lo.max(floor.min(top)), hi: hi.min(floor.max(top)) }
            };
            out.push(Candidate {
                kind: Kind::Step,
                shape: Shape::Prism(Prism {
                    frame,
                    outer: Loop { segs: (0..4).map(|k| Seg::Line { a: corners[k], b: corners[(k + 1) % 4] }).collect() },
                    islands: Vec::new(),
                    sketch: top,
                    to: Some(floor),
                    towards: -s,
                    adds: false,
                    face_point: None,
                    taper: 0.0,
                    draft: None,
                }),
                faces: Vec::new(),
                walls: vec![wall(*a), wall(*b)],
                needs: Vec::new(),
                short: Vec::new(),
                confidence: 0.8,
            });
        }
    }
    out
}

/// The outline of `f`, and those of what stands on it, where walls rise from it all round: a pocket's
/// floor. `None` where the outline runs out into the open anywhere, as a slot's side does.
fn walled(part: &Part, f: u32, frame: &Frame) -> Option<(Loop, Vec<Loop>)> {
    let loops = part.sharp.loops.get(f as usize)?;
    if loops.iter().flat_map(|l| &l.edges).any(|e| e.kind != EdgeKind::Concave) {
        return None;
    }
    let tol = part.tol.max(1e-3);
    let draw = |l: &crate::sharp::SharpLoop| {
        let points: Vec<P2> = l.edges.iter().flat_map(|e| e.points.iter().map(|p| frame.to2(*p))).collect();
        // Six points or more, all round one middle: a rectangle's corners lie on a circle too.
        let round = crate::fit::circle_fit(&points).filter(|(c, r)| {
            let off = |q: &P2| ((q[0] - c[0]).hypot(q[1] - c[1]) - r).abs();
            let bow = |w: &[P2]| r - (r * r - 0.25 * ((w[1][0] - w[0][0]).powi(2) + (w[1][1] - w[0][1]).powi(2))).max(0.0).sqrt();
            points.len() >= 6 && points.iter().all(|q| off(q) <= 0.25 * tol) && points.windows(2).all(|w| bow(w) <= 0.05 * r)
        });
        round.map(|(c, r)| Loop { segs: vec![Seg::Circle { c, r }] }).or_else(|| drawn(&points, tol))
    };
    let outer = loops.iter().find(|l| l.outer).and_then(draw)?;
    let islands = loops.iter().filter(|l| !l.outer).map(draw).collect::<Option<Vec<_>>>()?;
    Some((outer, islands))
}

/// Whether face `f` is a wall that runs along `n`.
fn along(part: &Part, f: u32, n: V3) -> bool {
    match part.surface(f) {
        Some(Surface::Plane { normal, .. }) => geom::dot(*normal, n).abs() < 1e-3,
        Some(Surface::Cylinder { axis, .. }) => geom::dot(*axis, n).abs() > 1.0 - 1e-6,
        _ => false,
    }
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
            // Between walls all round it is a pocket, and has the outline they give it.
            let real = walled(part, a, &frame);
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
            let slot = Loop { segs: (0..4).map(|k| Seg::Line { a: r[k], b: r[(k + 1) % 4] }).collect() };
            let mut walls: Vec<u32> = if real.is_some() { [a, b].iter().flat_map(|&f| part.sharp.neighbours(f)).map(|(g, _)| g).filter(|&g| along(part, g, n)).collect() } else { Vec::new() };
            walls.sort_unstable();
            walls.dedup();
            let (outline, islands) = real.unwrap_or((slot, Vec::new()));
            let (ha_level, hb_level) = (geom::dot(pa, n), geom::dot(pb, n));
            used.extend([a, b]);
            out.push(Candidate {
                kind: Kind::Pocket,
                shape: Shape::Prism(Prism {
                    frame,
                    outer: outline,
                    islands,
                    sketch: ha_level.min(hb_level),
                    to: Some(ha_level.max(hb_level)),
                    towards: 1.0,
                    adds: false,
                    face_point: None,
                    taper: 0.0,
                    draft: None,
                }),
                faces: vec![a, b],
                walls: walls
                    .into_iter()
                    .map(|f| {
                        let (lo, hi) = part.sharp_span(f, n);
                        WallSpan { face: f, dir: n, lo, hi }
                    })
                    .collect(),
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
    fn a_slot_across_a_lip_down_to_the_floor_is_one_cut() {
        // A stand 70 wide: a plate 5 thick with a lip 15 high along its front and an upright along
        // its back with a hook at its top, and a slot 14 wide through the lip down to the plate.
        let solid = |i: i32, j: i32, k: i32| j < 3 && k == 0 || j == 0 && k == 1 && i != 1 || j == 2 || j == 3 && k == 3;
        let mesh = crate::recognise::extrude::walled_tests::cells(&[0.0, 28.0, 42.0, 70.0], &[0.0, 5.0, 35.0, 40.0, 50.0], &[0.0, 5.0, 15.0, 30.0, 40.0], &solid);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let model = crate::faces::faces_within(&mesh, u64::MAX);
        let blends = crate::blends::blends(&mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let part = Part::new(&mesh, &model, &sharp, &blends, 0.05);
        let found = ridge_slots(&part, &[]);
        let [Candidate { shape: Shape::Prism(p), walls, .. }] = found.as_slice() else { panic!("{found:?}") };
        // From the lip's top to the plate's, 14 wide, and 1 past the lip on both sides.
        assert!(!p.adds && p.sketch == 15.0 && p.to == Some(5.0) && walls.len() == 2, "{p:?}");
        assert!((p.outer.area() - 14.0 * 7.0).abs() < 1e-9 && p.outer.contains(p.frame.to2([28.1, -0.9, 5.0])) && p.outer.contains(p.frame.to2([41.9, 5.9, 5.0])), "{p:?}");
        // One that another cut makes already is not proposed again.
        assert!(ridge_slots(&part, &found).is_empty());
        // The stand is its side view and the cut, with no piece of the lip as a solid of its own.
        let (tree, off, _) = crate::assemble::search::search_tree(&mesh, 0.05, u64::MAX, crate::assemble::search::WORK, "Stand");
        let made: Vec<&String> = tree.program.features.iter().map(|f| &f.id).collect();
        assert!(off <= 1e-3 && tree.gaps.is_empty() && made.len() == 2, "{off} {made:?}");
    }

    #[test]
    fn a_closed_round_hollow_is_a_round_pocket() {
        // A tube 40 across and 50 long, closed at both ends, its wall 2.
        let mesh = crate::recognise::tests::closed_tube(20.0, 50.0, 2.0);
        let found = crate::recognise::tests::seen(&mesh, |part| fits(part, &[]));
        let hollow: Vec<_> = found.iter().filter_map(|c| if let Shape::Prism(p) = &c.shape { Some((p, c.walls.len())) } else { None }).collect();
        let [(p, 1)] = hollow.as_slice() else { panic!("{found:?}") };
        assert!(p.outer.circle().is_some_and(|(_, r)| (r - 18.0).abs() < 1e-3) && (p.to.unwrap_or(0.0) - p.sketch - 46.0).abs() < 1e-6, "{p:?}");
    }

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
