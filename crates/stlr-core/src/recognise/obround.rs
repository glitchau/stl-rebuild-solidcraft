//! Obround slots read from their walls (decision 9-p21.7): two flat sides that face each other and
//! the two half rounds that join them. Where a slot's rim is cut by something else (a rounded edge
//! it runs into, a recess behind it), no face has its whole outline as a loop, so
//! [`super::extrude`] can't trace it; its four walls say all of it.

use crate::geom::{self, V3};
use crate::profile::{Loop, P2, Seg};
use crate::surface::Surface;

use super::{Candidate, Frame, Kind, Part, Prism, Shape, WallSpan};

/// The obround slots with a side or a round end that no cut in `others` makes.
pub fn slots(part: &Part, others: &[Candidate]) -> Vec<Candidate> {
    let made = |w: u32| others.iter().any(|o| !o.adds() && o.walls.iter().any(|x| x.face == w));
    let n = part.model.faces.len() as u32;
    // Each cylinder that is hollow (its facets face its axis): origin, axis, radius.
    let hollow: Vec<(u32, V3, V3, f64)> = (0..n)
        .filter_map(|f| match part.surface(f)? {
            Surface::Cylinder { origin, axis, radius } => {
                let t = *part.model.faces[f as usize].triangles.first()? as usize;
                let (out, c) = (part.mesh.normal_area(t)?.0, part.mesh.corners(t)?);
                let m = geom::sub(geom::scale(geom::add(geom::add(c[0], c[1]), c[2]), 1.0 / 3.0), *origin);
                let radial = geom::sub(m, geom::scale(*axis, geom::dot(m, *axis)));
                (geom::dot(radial, out) < 0.0).then_some((f, *origin, *axis, *radius))
            }
            _ => None,
        })
        .collect();
    let planes: Vec<(u32, V3, V3)> = (0..n).filter(|&f| part.sharp.kept(f)).filter_map(|f| if let Some(Surface::Plane { point, .. }) = part.surface(f) { Some((f, *point, part.outward[f as usize])) } else { None }).collect();
    let mut out: Vec<Candidate> = Vec::new();
    for (i, &(a, pa, na)) in planes.iter().enumerate() {
        for &(b, pb, nb) in &planes[i + 1..] {
            let gap = geom::dot(geom::sub(pb, pa), na);
            // They face each other over the slot.
            if geom::dot(na, nb) > -super::CAP_COS || gap <= part.tol {
                continue;
            }
            // Where a slot shares its end's round with a recess, a step is read between its sides
            // that goes on past that end, square (decision 9-p21.20).
            if let Some(c) = slot(part, (a, pa, na), b, gap, &hollow).filter(|c| !c.walls.iter().all(|w| made(w.face))) {
                out.push(c);
            }
        }
    }
    out
}

/// Takes out the steps between a slot's sides whose every face is that slot's: the slot has both
/// its ends (decision 9-p21.20).
pub fn drop_steps(all: &mut Vec<Candidate>, slots: &[Candidate]) {
    all.retain(|c| c.kind != Kind::Step || !slots.iter().any(|s| c.faces.iter().copied().chain(c.walls.iter().map(|w| w.face)).all(|f| s.walls.iter().any(|w| w.face == f))));
}

/// The slot between side `a` and side `b`, `gap` apart.
fn slot(part: &Part, (a, pa, na): (u32, V3, V3), b: u32, gap: f64, hollow: &[(u32, V3, V3, f64)]) -> Option<Candidate> {
    let r = 0.5 * gap;
    // The rounds midway between the sides.
    let rounds: Vec<&(u32, V3, V3, f64)> = hollow.iter().filter(|(_, o, d, q)| (q - r).abs() <= part.tol && geom::dot(*d, na).abs() <= super::WALL_SIN && (geom::dot(geom::sub(*o, pa), na) - r).abs() <= part.tol).collect();
    let axis = rounds.first()?.2;
    let frame = Frame::along([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].into_iter().find(|w| geom::dot(*w, axis).abs() >= super::CAP_COS).unwrap_or(axis));
    let e = frame.normal;
    // Its two ends' centres.
    let mut ends: Vec<(P2, Vec<u32>)> = Vec::new();
    for (f, o, d, _) in rounds {
        if geom::dot(*d, e).abs() < super::CAP_COS {
            return None;
        }
        let c = frame.to2(*o);
        match ends.iter_mut().find(|(q, _)| (q[0] - c[0]).hypot(q[1] - c[1]) <= part.tol) {
            Some(x) => x.1.push(*f),
            None => ends.push((c, vec![*f])),
        }
    }
    let [(c0, _), (c1, _)] = ends.as_slice() else { return None };
    // Where all its walls are.
    let walls: Vec<u32> = [a, b].into_iter().chain(ends.iter().flat_map(|x| x.1.iter().copied())).collect();
    let (lo, hi) = walls.iter().map(|&w| part.span(w, e)).fold((f64::NEG_INFINITY, f64::INFINITY), |(l, h), (x, y)| (l.max(x), h.min(y)));
    if hi - lo <= part.tol {
        return None;
    }
    // A flat that runs into a round where it is furthest out is the slot's too, where the slot goes
    // on past what else made it (a recess as wide as two slots). The round's edges are the mesh's:
    // the sharp model has none for one that is a fillet of the recess (decision 9-p21.24).
    let near = |f: u32| part.model.loops.get(f as usize).into_iter().flatten().flat_map(|l| l.edges.iter().map(|x| x.other)).filter(|&g| g != u32::MAX);
    let mut beside: Vec<u32> = ends.iter().flat_map(|(c, fs)| fs.iter().flat_map(|&f| near(f)).map(move |g| (*c, g))).filter(|(c, g)| {
        !walls.contains(g) && part.sharp.kept(*g) && part.is_wall(*g, e) && matches!(part.surface(*g), Some(Surface::Plane { point, .. }) if {
            let n = part.outward[*g as usize];
            (geom::dot(geom::sub(*point, frame.to3(*c, frame.level(*point))), n).abs() - r).abs() <= part.tol
        })
    }).map(|x| x.1).collect();
    beside.sort_unstable();
    beside.dedup();
    let l = (c1[0] - c0[0]).hypot(c1[1] - c0[1]);
    let t = [(c1[0] - c0[0]) / l, (c1[1] - c0[1]) / l];
    let m = [-t[1], t[0]];
    let at = |c: &P2, u: f64, v: f64| [c[0] + u * t[0] + v * m[0], c[1] + u * t[1] + v * m[1]];
    // Empty between its ends, a little in from its walls, and past an end that is open.
    let empty = |h: f64| (0..=8).all(|k| [-0.9, 0.0, 0.9].iter().all(|v| !part.mesh.contains(frame.to3(at(c0, l * f64::from(k) / 8.0, v * r), h)))) && !part.mesh.contains(frame.to3(at(c0, -0.9 * r, 0.0), h)) && !part.mesh.contains(frame.to3(at(c1, 0.9 * r, 0.0), h));
    if !empty(0.5 * (lo + hi)) {
        return None;
    }
    let past = if part.size >= 40.0 { 1.0 } else { (0.025 * part.size).max(0.01) };
    let open = |h: f64, s: f64| [0.1, 0.5, 1.0].iter().all(|k| empty(h + s * k * past));
    let (up, down) = (open(hi, 1.0), open(lo, -1.0));
    let (from, to) = match (up, down) {
        (true, d) => (hi + past, if d { lo - past } else { lo }),
        (false, true) => (lo - past, hi),
        (false, false) => return None,
    };
    let q = [at(c0, 0.0, -r), at(c1, 0.0, -r), at(c1, 0.0, r), at(c0, 0.0, r)];
    let segs = vec![Seg::Line { a: q[0], b: q[1] }, Seg::Arc { a: q[1], b: q[2], c: *c1, r, ccw: true }, Seg::Line { a: q[2], b: q[3] }, Seg::Arc { a: q[3], b: q[0], c: *c0, r, ccw: true }];
    Some(Candidate {
        kind: if up && down { Kind::Through } else { Kind::Pocket },
        shape: Shape::Prism(Prism { frame, outer: Loop { segs }, islands: Vec::new(), sketch: from, to: Some(to), towards: (to - from).signum(), adds: false, face_point: None, taper: 0.0, draft: None }),
        faces: Vec::new(),
        walls: walls.iter().chain(&beside).map(|&w| WallSpan { face: w, dir: e, lo, hi }).collect(),
        needs: Vec::new(),
        short: Vec::new(),
        confidence: 0.9,
    })
}

#[cfg(test)]
mod tests {
    use super::super::tests::{bounds, extruded, seen};
    use super::*;

    /// A plate 30 x 50, 6 thick, with a slot 10 wide through it: ends' centres at (15, 15) and
    /// (15, 35).
    fn slotted() -> crate::mesh::Mesh {
        let turn = |k: usize| std::f64::consts::PI * k as f64 / 32.0;
        let mut half: Vec<P2> = (0..=16).map(|k| [5.0 * turn(k).sin(), 15.0 - 5.0 * turn(k).cos()]).collect();
        half.extend((16..=32).map(|k| [5.0 * turn(k).sin(), 35.0 - 5.0 * turn(k).cos()]));
        let mut quads: Vec<[P2; 4]> = Vec::new();
        for w in half.windows(2) {
            let ([a, y0], [b, y1]) = (w[0], w[1]);
            quads.push([[0.0, y0], [15.0 - a, y0], [15.0 - b, y1], [0.0, y1]]);
            quads.push([[15.0 + a, y0], [30.0, y0], [30.0, y1], [15.0 + b, y1]]);
        }
        for (y0, y1) in [(0.0, 10.0), (40.0, 50.0)] {
            quads.push([[0.0, y0], [15.0, y0], [15.0, y1], [0.0, y1]]);
            quads.push([[15.0, y0], [30.0, y0], [30.0, y1], [15.0, y1]]);
        }
        extruded(&quads, 6.0)
    }

    #[test]
    fn a_slot_is_read_from_its_sides_and_its_round_ends() {
        seen(&slotted(), |part| {
            let found = slots(part, &[]);
            assert_eq!(found.len(), 1, "{found:?}");
            let Shape::Prism(p) = &found[0].shape else { panic!("no prism") };
            assert!(!p.adds && found[0].kind == Kind::Through);
            assert!((p.outer.area() - (200.0 + 25.0 * std::f64::consts::PI)).abs() < 0.1, "{}", p.outer.area());
            assert!(bounds(&p.outer).iter().zip([10.0, 20.0, 15.0, 35.0]).all(|(a, b)| (a - b).abs() < 1e-2), "{:?}", bounds(&p.outer));
            // A cut that has all its walls already is that slot.
            assert!(slots(part, &found).is_empty());
            // One with its sides and one end only is not, and gives way to it.
            let mut step = found[0].clone();
            step.kind = Kind::Step;
            step.walls.truncate(3);
            assert_eq!(slots(part, &[step.clone()]).len(), 1);
            // A step that has a face of its own as well stays.
            let mut more = step.clone();
            more.faces.push(u32::MAX);
            let mut all = vec![step, more];
            drop_steps(&mut all, &found);
            assert!(all.len() == 1 && all[0].faces == [u32::MAX]);
        });
    }

    /// [`slotted`] with a room beside the slot's far end: x 15 to 25, y 30 to 40. Half of that end's
    /// round is left, between the slot's side and the room's far wall.
    fn slotted_beside_a_room() -> crate::mesh::Mesh {
        let turn = |k: usize| std::f64::consts::PI * k as f64 / 32.0;
        let mut half: Vec<[f64; 3]> = (0..=16).map(|k| [10.0 + 5.0 * (1.0 - turn(k).sin()), 15.0 + 5.0 * turn(k).sin(), 15.0 - 5.0 * turn(k).cos()]).collect();
        half.push([10.0, 20.0, 30.0]);
        half.extend((16..=32).map(|k| [10.0 + 5.0 * (1.0 - turn(k).sin()), 25.0, 35.0 - 5.0 * turn(k).cos()]));
        let mut quads: Vec<[P2; 4]> = Vec::new();
        for w in half.windows(2) {
            let ([a, right, y0], [b, next, y1]) = (w[0], w[1]);
            quads.push([[0.0, y0], [a, y0], [b, y1], [0.0, y1]]);
            quads.push([[25.0, y0], [30.0, y0], [30.0, y1], [25.0, y1]]);
            if y0 < 30.0 {
                quads.push([[right, y0], [25.0, y0], [25.0, y1], [next, y1]]);
            }
        }
        for (y0, y1) in [(0.0, 10.0), (40.0, 50.0)] {
            for (x0, x1) in [(0.0, 15.0), (15.0, 25.0), (25.0, 30.0)] {
                quads.push([[x0, y0], [x1, y0], [x1, y1], [x0, y1]]);
            }
        }
        extruded(&quads, 6.0)
    }

    #[test]
    fn a_flat_beside_a_slots_end_is_the_slots_where_that_end_is_a_fillet() {
        seen(&slotted_beside_a_room(), |part| {
            let far = (0..part.model.faces.len() as u32).find(|&f| matches!(part.surface(f), Some(Surface::Plane { point, .. }) if (point[1] - 40.0).abs() < 1e-6 && part.outward[f as usize][1] < -0.99)).expect("the room's far wall");
            assert!(part.model.loops[far as usize].iter().flat_map(|l| &l.edges).any(|x| x.other != u32::MAX && part.sharp.blend_of[x.other as usize].is_some()), "the end's round is a fillet");
            let found = slots(part, &[]);
            assert!(found.iter().any(|c| c.walls.iter().any(|w| w.face == far)), "{found:?}");
        });
    }
}
