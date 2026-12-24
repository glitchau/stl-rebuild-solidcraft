//! Troughs (T6, decision 9-p19.2): a cavity as wide as its round bottom, a U seen from its end. Its
//! two long walls face each other and run smoothly into a cylinder of half the distance between
//! them. No flat floor shows the cut, and its ends are walls too, so nothing else proposes it.

use crate::geom;
use crate::profile::{Loop, P2, Seg};
use crate::surface::Surface;

use super::extrude::past;
use super::{Candidate, Frame, Kind, Part, Prism, Shape, WALL_SIN, WallSpan};

/// Every trough, each once: a cut of its U along its length.
pub fn troughs(part: &Part) -> Vec<Candidate> {
    let mut out: Vec<Candidate> = Vec::new();
    for f in 0..part.model.faces.len() as u32 {
        let Some(c) = trough(part, f) else { continue };
        let known = |o: &Candidate| c.walls.iter().any(|w| o.walls.iter().any(|x| x.face == w.face));
        if !out.iter().any(known) {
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
    // Hollow: the face looks at its axis.
    let p = *part.verts.get(f as usize)?.first()?;
    let w = geom::sub(p, origin);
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
    // The walls tangent to it and facing its axis; the widest one sets the direction.
    let beside = |g: &u32| plane(*g).is_some_and(|(q, o)| geom::dot(o, e).abs() <= WALL_SIN && (geom::dot(geom::sub(origin, q), o) - r).abs() <= rough);
    let walls: Vec<u32> = (0..n).filter(kept).filter(beside).collect();
    let largest = |of: &mut dyn Iterator<Item = u32>| of.max_by(|&a, &b| part.area(a).total_cmp(&part.area(b)));
    let left = largest(&mut walls.iter().copied())?;
    let (lp, ln) = plane(left)?;
    let faces_it = |g: u32| plane(g).is_some_and(|(_, o)| geom::dot(o, ln) <= -super::CAP_COS);
    let right = largest(&mut walls.iter().copied().filter(|&g| faces_it(g)))?;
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
    let of_it: Vec<u32> = walls.iter().copied().filter(|&g| faces_it(g) || plane(g).is_some_and(|(_, o)| geom::dot(o, ln) >= super::CAP_COS)).collect();
    // Its length is its walls': from end wall to end wall, or past the part where it runs out.
    let (lo, hi) = [left, right].iter().map(|&g| part.span(g, e)).fold((f64::INFINITY, f64::NEG_INFINITY), |a, b| (a.0.min(b.0), a.1.max(b.1)));
    let end = |at: f64, s: f64| (0..n).filter(kept).find(|&g| part.cap_side(g, e) == Some(-s) && (part.level(g, e) - at).abs() <= part.tol);
    let (first, last) = (end(lo, -1.0), end(hi, 1.0));
    let gap = past(part);
    let (from, to) = (if first.is_some() { lo } else { lo - gap }, if last.is_some() { hi } else { hi + gap });
    let height = |g: u32| part.sharp_span(g, up);
    let base = geom::dot(origin, up);
    let mouth = of_it.iter().map(|&g| height(g).1).fold(f64::NEG_INFINITY, f64::max) - base;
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
    // Both walls run into the round, and it lies along at least half of the trough: walls that only
    // happen to stand in its two planes elsewhere on the part are no trough's.
    let meets = |w: u32| part.sharp.neighbours(w).iter().any(|x| faces.contains(&x.0));
    let mut along: Vec<(f64, f64)> = faces.iter().map(|&g| part.span(g, e)).collect();
    along.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (covered, _) = along.iter().fold((0.0, lo), |(sum, at), &(a, b)| (sum + (b.min(hi) - a.max(at)).max(0.0), b.max(at)));
    if !meets(left) || !meets(right) || covered < 0.5 * (hi - lo) {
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
