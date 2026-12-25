//! Troughs (T6, decision 9-p19.2): a cavity as wide as its round bottom, a U seen from its end. Its
//! two long walls face each other and run smoothly into a cylinder of half the distance between
//! them. No flat floor shows the cut. Its end walls show it only where nothing else runs into them.

use crate::geom;
use crate::profile::{Loop, P2, Seg};
use crate::surface::Surface;

use super::extrude::past;
use super::{Candidate, Frame, Kind, Part, Prism, Shape, WALL_SIN, WallSpan};

/// Every trough that no cut in `known` makes, each once: a cut of its U along its length.
pub fn troughs(part: &Part, known: &[Candidate]) -> Vec<Candidate> {
    let mut out: Vec<Candidate> = Vec::new();
    for f in 0..part.model.faces.len() as u32 {
        let Some(c) = trough(part, f) else { continue };
        let shared = |o: &Candidate| c.walls.iter().any(|w| o.walls.iter().any(|x| x.face == w.face));
        let along = |o: &Candidate| match (&c.shape, &o.shape) {
            (Shape::Prism(p), Shape::Prism(q)) => !q.adds && geom::dot(p.frame.normal, q.frame.normal).abs() >= super::CAP_COS,
            _ => false,
        };
        let made = |o: &Candidate| along(o) && c.walls.iter().all(|w| o.walls.iter().any(|x| x.face == w.face));
        if !out.iter().any(shared) && !known.iter().any(made) {
            out.push(c);
        }
    }
    out
}

/// The trough whose round bottom the cylinder `f` is, or is a piece of.
fn trough(part: &Part, f: u32) -> Option<Candidate> {
    let Surface::Cylinder { origin, axis, radius: r } = *part.surface(f)? else { return None };
    let n = part.model.faces.len() as u32;
    let kept = |g: &u32| part.sharp.kept(*g);
    // Hollow: the face looks at its axis, from its middle (at a half round's edges it looks past it).
    let vs = part.verts.get(f as usize)?;
    let w = geom::scale(vs.iter().fold([0.0; 3], |s, v| geom::add(s, geom::sub(*v, origin))), 1.0 / vs.len().max(1) as f64);
    let to_axis = geom::sub(geom::scale(axis, geom::dot(w, axis)), w);
    if !kept(&f) || geom::dot(part.outward[f as usize], to_axis) <= 0.0 {
        return None;
    }
    // A piece of the round only roughly gives its axis: the end walls it runs between do exactly.
    let square = (0..n).filter(kept).filter_map(|g| match part.surface(g) {
        Some(Surface::Plane { normal, .. }) if geom::dot(*normal, axis).abs() >= 0.999 => Some((*normal, part.area(g))),
        _ => None,
    });
    let axis = square.max_by(|a, b| a.1.total_cmp(&b.1)).map_or(axis, |x| x.0);
    let frame = Frame::along(axis);
    let e = frame.normal;
    // A mesh of few facets places a piece of the round only roughly.
    let rough = (4.0 * part.tol).max(0.02 * r);
    let plane = |g: u32| match part.surface(g) {
        Some(Surface::Plane { point, .. }) => Some((*point, part.outward[g as usize])),
        _ => None,
    };
    // Every piece of the round: hollow cylinders on the same axis.
    let piece = |g: &u32| {
        matches!(part.surface(*g), Some(Surface::Cylinder { axis, .. }) if geom::dot(*axis, e).abs() >= 0.999)
            && part.verts[*g as usize].iter().all(|v| {
                let d = geom::sub(*v, origin);
                (geom::norm(geom::sub(d, geom::scale(e, geom::dot(d, e)))) - r).abs() <= rough
            })
    };
    let pieces: Vec<u32> = (0..n).filter(kept).filter(piece).collect();
    let meets = |w: u32| part.sharp.neighbours(w).iter().any(|x| pieces.contains(&x.0));
    // The walls tangent to it and facing its axis; the largest that meets it sets the direction.
    let beside = |g: &u32| plane(*g).is_some_and(|(q, o)| geom::dot(o, e).abs() <= WALL_SIN && (geom::dot(geom::sub(origin, q), o) - r).abs() <= rough);
    let walls: Vec<u32> = (0..n).filter(kept).filter(beside).collect();
    let largest = |of: &mut dyn Iterator<Item = u32>| of.max_by(|&a, &b| part.area(a).total_cmp(&part.area(b)));
    let left = largest(&mut walls.iter().copied().filter(|&g| meets(g)))?;
    let (lp, ln) = plane(left)?;
    let faces_it = |g: u32| plane(g).is_some_and(|(_, o)| geom::dot(o, ln) <= -super::CAP_COS);
    let right = largest(&mut walls.iter().copied().filter(|&g| faces_it(g) && meets(g)))?;
    let (rp, _) = plane(right)?;
    let wide = geom::dot(geom::sub(rp, lp), ln);
    if (wide - 2.0 * r).abs() > rough {
        return None;
    }
    let half = 0.5 * wide;
    let across = geom::unit(geom::sub(ln, geom::scale(e, geom::dot(ln, e))))?;
    // Out of the trough's mouth: from its bottom to its axis.
    let up = geom::unit(geom::cross(e, across))?;
    let bottom = part.verts[f as usize].iter().map(|v| geom::dot(geom::sub(*v, origin), up)).sum::<f64>();
    let up = if bottom > 0.0 { geom::scale(up, -1.0) } else { up };
    // Its length is its walls': from end wall to end wall, or past the part where it runs out.
    let (lo, hi) = [left, right].iter().map(|&g| part.span(g, e)).fold((f64::INFINITY, f64::NEG_INFINITY), |a, b| (a.0.min(b.0), a.1.max(b.1)));
    let end = |at: f64, s: f64| (0..n).filter(kept).find(|&g| part.cap_side(g, e) == Some(-s) && (part.level(g, e) - at).abs() <= part.tol);
    let (first, last) = (end(lo, -1.0), end(hi, 1.0));
    let gap = past(part);
    let (from, to) = (if first.is_some() { lo } else { lo - gap }, if last.is_some() { hi } else { hi + gap });
    let height = |g: u32| part.sharp_span(g, up);
    let base = geom::dot(origin, up);
    // Its walls stand one on the next from the round up. Others in the same two planes past a gap
    // are another cut's, as across a disc with a slot on each side.
    let mut rest: Vec<u32> = walls.iter().copied().filter(|&g| faces_it(g) || plane(g).is_some_and(|(_, o)| geom::dot(o, ln) >= super::CAP_COS)).collect();
    rest.sort_by(|&a, &b| height(a).0.total_cmp(&height(b).0));
    let (mut of_it, mut top) = (Vec::new(), base + rough);
    for g in rest.into_iter().filter(|&g| height(g).1 > base) {
        if height(g).0 > top + rough {
            break;
        }
        top = top.max(height(g).1);
        of_it.push(g);
    }
    if !of_it.contains(&left) || !of_it.contains(&right) {
        return None;
    }
    let mouth = top - base;
    if mouth <= rough || to - from <= part.tol {
        return None;
    }
    // The U, in the frame across the trough, its walls where they are.
    let middle = geom::add(origin, geom::scale(ln, geom::dot(geom::sub(lp, origin), ln) + half));
    let (c, x, y) = (frame.to2(middle), frame.to2(across), frame.to2(up));
    let at = |a: f64, b: f64| -> P2 { [c[0] + a * x[0] + b * y[0], c[1] + a * x[1] + b * y[1]] };
    let q = [at(half, 0.0), at(half, mouth + gap), at(-half, mouth + gap), at(-half, 0.0)];
    let mut segs: Vec<Seg> = (0..3).map(|i| Seg::Line { a: q[i], b: q[i + 1] }).collect();
    segs.push(Seg::Arc { c, r: half, a: q[3], b: q[0], ccw: x[0] * y[1] - x[1] * y[0] > 0.0 });
    let outer = Loop { segs };
    // Every piece of its round bottom.
    let round = |g: &u32| {
        matches!(part.surface(*g), Some(Surface::Cylinder { axis, .. } ) if geom::dot(*axis, e).abs() >= 0.999)
            && part.verts[*g as usize].iter().all(|v| {
                let d = geom::sub(*v, middle);
                let (a, b) = (geom::dot(d, across), geom::dot(d, up));
                (a.hypot(b) - half).abs() <= rough && b <= rough
            })
    };
    let mut faces: Vec<u32> = (0..n).filter(kept).filter(round).collect();
    // The round lies along at least half of the trough.
    let mut along: Vec<(f64, f64)> = faces.iter().map(|&g| part.span(g, e)).collect();
    along.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (covered, _) = along.iter().fold((0.0, lo), |(sum, at), &(a, b)| (sum + (b.min(hi) - a.max(at)).max(0.0), b.max(at)));
    if covered < 0.5 * (hi - lo) {
        return None;
    }
    faces.extend(first.into_iter().chain(last));
    let spans = of_it.iter().map(|&g| WallSpan { face: g, dir: e, lo: part.span(g, e).0.max(from), hi: part.span(g, e).1.min(to) }).collect();
    Some(Candidate {
        kind: Kind::Step,
        shape: Shape::Prism(Prism { frame, outer, islands: Vec::new(), sketch: from, to: Some(to), towards: 1.0, adds: false, face_point: None, taper: 0.0, draft: None }),
        faces,
        walls: spans,
        needs: Vec::new(),
        short: Vec::new(),
        confidence: 0.9,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::V3;
    use crate::mesh::Mesh;
    use crate::mesh::tests::cells;

    /// A block 40 x 30 x 20 with a cavity 24 x 10 in its top, round-bottomed (r 5, its axis 12 up).
    /// With `flat` its bottom is flat at that height instead.
    fn block(flat: bool) -> Mesh {
        const N: usize = 24;
        let turn = |j: usize| std::f64::consts::PI * j as f64 / N as f64;
        let y: Vec<f64> = std::iter::once(0.0).chain((0..=N).map(|j| 15.0 - 5.0 * turn(j).cos())).chain([30.0]).collect();
        let bottom = |y: f64| if flat { 12.0 } else { 12.0 - (25.0 - (y - 15.0) * (y - 15.0)).max(0.0).sqrt() };
        cells([&[0.0, 8.0, 32.0, 40.0], &y, &[0.0, 12.0, 20.0]], &|[i, j, k]| !(i == 1 && (1..=N).contains(&j) && k == 1), &|p| [p[0], p[1], if p[2] == 12.0 { bottom(p[1]) } else { p[2] }])
    }

    /// The troughs read, and those left when every proposal is known.
    fn found(mesh: &Mesh) -> (Vec<Candidate>, usize) {
        let (_, model, cands) = crate::assemble::tree_and_candidates(mesh, 0.05, u64::MAX, "Block");
        let blends = crate::blends::blends(mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let part = Part::new(mesh, &model, &sharp, &blends, 0.05);
        (troughs(&part, &[]), troughs(&part, &cands).len())
    }

    #[test]
    fn a_cavity_with_a_round_bottom_is_one_cut_along_it() {
        let mesh = block(false);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (cuts, more) = found(&mesh);
        // Its end walls are whole here, so they show it already.
        assert_eq!((cuts.len(), more), (1, 0));
        let Shape::Prism(p) = &cuts[0].shape else { unreachable!() };
        assert!((p.sketch.abs().min(p.to.unwrap().abs()) - 8.0).abs() < 0.05 && ((p.to.unwrap() - p.sketch).abs() - 24.0).abs() < 0.1, "{} {:?}", p.sketch, p.to);
        assert!(p.outer.segs.iter().any(|s| matches!(s, Seg::Arc { r, .. } if (r - 5.0).abs() < 0.02)));
        assert!(found(&block(true)).0.is_empty());
    }

    #[test]
    fn a_slot_does_not_run_on_into_the_one_across_from_it() {
        // A plate 30 x 40 x 5 with a slot 10 wide and round-ended in from each end, 10 mm apart.
        const N: usize = 24;
        let turn = |j: usize| std::f64::consts::PI * j as f64 / N as f64;
        let x: Vec<f64> = std::iter::once(0.0).chain((0..=N).map(|j| 15.0 - 5.0 * turn(j).cos())).chain([30.0]).collect();
        let round = |x: f64| (25.0 - (x - 15.0) * (x - 15.0)).max(0.0).sqrt();
        let to = |p: V3| [p[0], if p[1] == 10.0 { 10.0 + round(p[0]) } else if p[1] == 30.0 { 30.0 - round(p[0]) } else { p[1] }, p[2]];
        let mesh = cells([&x, &[0.0, 10.0, 30.0, 40.0], &[0.0, 5.0]], &|[i, j, _]| !((1..=N).contains(&i) && j != 1), &to);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (cuts, _) = found(&mesh);
        assert!(!cuts.is_empty());
        for c in &cuts {
            let Shape::Prism(p) = &c.shape else { unreachable!() };
            // 10 x 10, the half round, and at most 1 mm past the plate's end.
            assert!(p.outer.area() < 150.0, "{}", p.outer.area());
        }
    }
}
