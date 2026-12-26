//! Blocks read from their large flat walls (T6, decision 9-p19.3). The outline of a block's top is
//! broken where a bore opens through its side or small rounds were left at its corners. Its large
//! walls, carried on until they meet, still give the block; what broke the outline is left to other
//! features, or to the gaps.

use crate::faces::EdgeKind;
use crate::geom::{self, V3};
use crate::profile::P2;
use crate::surface::Surface;

use super::extrude::reach;
use super::trace::{Run, Trace, trace_loop};
use super::{Candidate, Frame, Kind, Part, Prism, Shape, WallSpan};

/// A wall shorter than this share of its cap's width is a detail.
const LARGE: f64 = 0.1;
/// At least this much of the outline is on its large walls.
const SHOWN: f64 = 0.6;

/// The blocks along `d` on caps that nothing in `known` explains by itself. A body whose outline
/// also goes round another part of the solid explains more than twice the block's own faces, and
/// the block is then proposed beside it (decision 9-p19.13).
pub fn blocks(part: &Part, d: V3, known: &[Candidate]) -> Vec<Candidate> {
    let frame = Frame::along(d);
    let whole: f64 = (0..part.model.faces.len() as u32).map(|f| part.area(f)).sum();
    let size = |c: &Candidate| c.faces.iter().copied().chain(c.walls.iter().map(|w| w.face)).map(|f| part.area(f)).sum::<f64>();
    (0..part.model.faces.len() as u32)
        .filter(|&c| part.sharp.kept(c) && part.area(c) >= 0.005 * whole && !known.iter().any(|k| k.faces.contains(&c) && !k.adds()))
        .filter_map(|c| Some((c, block(part, &frame, c)?)))
        .filter(|(c, b)| !known.iter().any(|k| k.faces.contains(c) && size(k) <= 2.0 * size(b)))
        .map(|(_, b)| b)
        .collect()
}

fn block(part: &Part, frame: &Frame, c: u32) -> Option<Candidate> {
    let e = frame.normal;
    let s = part.cap_side(c, e)?;
    let h = part.level(c, e);
    let outer = part.sharp.loops.get(c as usize)?.iter().find(|l| l.outer)?;
    let length = |ps: &[V3]| ps.windows(2).map(|w| geom::norm(geom::sub(w[1], w[0]))).sum::<f64>();
    let ps: Vec<P2> = part.verts.get(c as usize)?.iter().map(|p| frame.to2(*p)).collect();
    let side = |k: usize| ps.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p[k]), b.max(p[k])));
    let ((x0, x1), (y0, y1)) = (side(0), side(1));
    let width = (x1 - x0).max(y1 - y0);
    // Its large walls, in order, pieces of one plane as one: the wall, its kind and its run.
    let mut walls: Vec<(u32, EdgeKind, Run)> = Vec::new();
    let mut shown = 0.0;
    for x in &outer.edges {
        if x.other == u32::MAX || !part.sharp.kept(x.other) || !part.is_wall(x.other, e) || !matches!(part.surface(x.other), Some(Surface::Plane { .. })) {
            continue;
        }
        let l = length(&x.points);
        if l < LARGE * width {
            continue;
        }
        shown += l;
        let points: Vec<P2> = x.points.iter().map(|p| frame.to2(*p)).collect();
        if let Some(last) = walls.last_mut().filter(|w| part.one_surface(w.0, x.other)) {
            last.2.points.extend(points);
            continue;
        }
        walls.push((x.other, x.kind, Run { trace: Trace::at(part.surface(x.other)?, frame, h)?, points, own: true, push: 0.0 }));
    }
    if walls.len() > 3 && part.one_surface(walls[0].0, walls[walls.len() - 1].0) {
        let last = walls.pop()?;
        let mut points = last.2.points;
        points.append(&mut walls[0].2.points);
        walls[0].2.points = points;
    }
    // Two neighbours that face each other are the sides of a slot into the block, not its own.
    let facing = |a: u32, b: u32| {
        let (na, nb) = (part.outward[a as usize], part.outward[b as usize]);
        let (Some(p), Some(q)) = (part.verts[a as usize].first(), part.verts[b as usize].first()) else { return false };
        geom::dot(na, nb) <= -super::CAP_COS && geom::dot(geom::sub(*q, *p), na) > part.tol
    };
    while let Some(i) = (0..walls.len()).find(|&i| walls.len() > 3 && facing(walls[i].0, walls[(i + 1) % walls.len()].0)) {
        let j = (i + 1) % walls.len();
        for k in [i.max(j), i.min(j)] {
            let w = walls.remove(k);
            shown -= geom::norm(geom::sub(frame.to3(*w.2.points.last()?, 0.0), frame.to3(*w.2.points.first()?, 0.0)));
        }
    }
    let own: Vec<u32> = walls.iter().filter(|w| w.1 == EdgeKind::Convex).map(|w| w.0).collect();
    let against: Vec<u32> = walls.iter().filter(|w| w.1 == EdgeKind::Concave).map(|w| w.0).collect();
    if own.len() < 3 || own.len() + against.len() != walls.len() || against.len() > 1 {
        return None;
    }
    // From corner to corner round the outline.
    let around: f64 = walls.iter().zip(walls.iter().cycle().skip(1)).filter_map(|(a, b)| Some((a.2.points.last()?, b.2.points.first()?))).map(|(a, b)| (a[0] - b[0]).hypot(a[1] - b[1])).sum();
    if shown < SHOWN * (shown + around) {
        return None;
    }
    let runs: Vec<Run> = walls.into_iter().map(|w| w.2).collect();
    let profile = trace_loop(&runs, part.tol.max(1e-3), reach(part))?;
    // Down to where most of its walls end.
    let end = |w: u32| {
        let (a, b) = part.sharp_span(w, e);
        if s > 0.0 { a } else { b }
    };
    let foot = own.iter().map(|&w| end(w)).max_by(|a, b| {
        let held = |l: f64| own.iter().filter(|&&w| (end(w) - l).abs() <= part.tol).map(|&w| part.area(w)).sum::<f64>();
        held(*a).total_cmp(&held(*b))
    })?;
    if (h - foot) * s <= part.tol {
        return None;
    }
    let (lo, hi) = (h.min(foot), h.max(foot));
    let spans = own.iter().map(|&w| {
        let (a, b) = part.sharp_span(w, e);
        WallSpan { face: w, dir: e, lo: a.max(lo), hi: b.min(hi) }
    });
    Some(Candidate {
        kind: if against.is_empty() { Kind::Prism } else { Kind::Boss },
        shape: Shape::Prism(Prism { frame: *frame, outer: profile, islands: Vec::new(), sketch: lo, to: Some(hi), towards: 1.0, adds: true, face_point: None, taper: 0.0, draft: None }),
        faces: vec![c],
        walls: spans.collect(),
        needs: against,
        short: Vec::new(),
        confidence: 0.7,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Mesh;
    use crate::mesh::tests::cells;

    /// A plate 40 x 30 x 10 with a slot `wide` in its front, 12 deep.
    fn slotted(wide: f64) -> Mesh {
        let x = [0.0, 20.0 - 0.5 * wide, 20.0 + 0.5 * wide, 40.0];
        cells([&x, &[0.0, 12.0, 30.0], &[0.0, 10.0]], &|[i, j, _]| i != 1 || j == 1, &|p| p)
    }

    fn found(mesh: &Mesh) -> Vec<Candidate> {
        let (_, model, _) = crate::assemble::tree_and_candidates(mesh, 0.05, u64::MAX, "Part");
        let blends = crate::blends::blends(mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        blocks(&Part::new(mesh, &model, &sharp, &blends, 0.05), [0.0, 0.0, 1.0], &[])
    }

    #[test]
    fn a_slot_in_its_side_is_left_out_of_a_block() {
        let all = found(&slotted(3.0));
        assert!(!all.is_empty());
        for c in &all {
            let Shape::Prism(p) = &c.shape else { panic!("a prism") };
            assert!((p.outer.area() - 1200.0).abs() < 1.0 && p.outer.segs.len() == 4, "{:?}", p.outer);
            assert!(((p.to.unwrap() - p.sketch).abs() - 10.0).abs() < 1e-6);
        }
    }

    #[test]
    fn a_block_is_proposed_beside_a_body_that_goes_round_more_than_it() {
        // A plate 60 long and 50 high, and a nose 30 x 20 x 10 on its front.
        let mesh = cells([&[0.0, 15.0, 45.0, 60.0], &[0.0, 20.0, 40.0], &[0.0, 10.0, 50.0]], &|[i, j, k]| j == 1 || (i == 1 && k == 0), &|p| p);
        let (_, model, _) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Part");
        let blends = crate::blends::blends(&mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let part = Part::new(&mesh, &model, &sharp, &blends, 0.05);
        let up = [0.0, 0.0, 1.0];
        let nose = blocks(&part, up, &[]).into_iter().find(|c| matches!(&c.shape, Shape::Prism(p) if (p.outer.area() - 600.0).abs() < 1.0)).expect("the nose");
        // The same body again, with the plate's faces as well.
        let mut wide = nose.clone();
        wide.faces = (0..model.faces.len() as u32).collect();
        wide.walls.clear();
        assert!(blocks(&part, up, &[wide]).iter().any(|c| c.faces == nose.faces));
        assert!(blocks(&part, up, std::slice::from_ref(&nose)).iter().all(|c| c.faces != nose.faces));
    }
}
