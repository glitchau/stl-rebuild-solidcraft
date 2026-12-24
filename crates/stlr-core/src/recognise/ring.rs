//! A body read from the ring of its outer walls (T6, decision 9-p19.1): walls that each run the
//! part's whole height, joined end to end all the way round. A box whose bottom also covers a lower
//! nose on its front, and whose top is only the rims between its cuts, has no end face that shows
//! its outline; its outer walls do.

use crate::geom::V3;
use crate::profile::{Loop, P2};

use super::extrude::reach;
use super::trace::{Run, Trace, trace_loop};
use super::{Candidate, Frame, Kind, Part, Prism, Shape, WallSpan};

/// The body along `d` whose outer walls close a ring over the part's whole height, where no end
/// face shows that outline.
pub fn ringed(part: &Part, d: V3) -> Option<Candidate> {
    let frame = Frame::along(d);
    let e = frame.normal;
    let tol = part.tol.max(1e-3);
    let (lo, hi) = part.extent(e);
    let n = part.model.faces.len() as u32;
    let full = |f: u32| {
        let (a, b) = part.sharp_span(f, e);
        a - lo <= tol && hi - b <= tol
    };
    let mut walls: Vec<u32> = (0..n).filter(|&f| part.sharp.kept(f) && part.is_wall(f, e) && full(f)).collect();
    // Only walls between two others: the ends of a row of walls are dropped until none is left.
    let beside = |f: u32, walls: &[u32]| -> Vec<u32> {
        let mut g: Vec<u32> = part.sharp.neighbours(f).iter().map(|x| x.0).filter(|g| *g != f && walls.contains(g)).collect();
        g.sort_unstable();
        g.dedup();
        g
    };
    loop {
        let kept: Vec<u32> = walls.iter().copied().filter(|&f| beside(f, &walls).len() >= 2).collect();
        if kept.len() == walls.len() {
            break;
        }
        walls = kept;
    }
    // Each ring by itself; walls that branch make none.
    let mut left = walls.clone();
    let mut best: Option<(Vec<u32>, Loop)> = None;
    while let Some(first) = left.first().copied() {
        let mut ring = vec![first];
        loop {
            let at = ring[ring.len() - 1];
            match beside(at, &walls).into_iter().find(|g| !ring.contains(g)) {
                Some(g) => ring.push(g),
                None => break,
            }
        }
        left.retain(|f| !ring.contains(f));
        let closed = ring.len() >= 3 && ring.iter().all(|&f| beside(f, &walls).len() == 2) && beside(first, &walls).contains(&ring[ring.len() - 1]);
        let Some(outer) = closed.then(|| outline(part, &frame, &ring, lo, tol)).flatten() else { continue };
        if best.as_ref().is_none_or(|b| outer.area() > b.1.area()) {
            best = Some((ring, outer));
        }
    }
    let (ring, outer) = best?;
    // The whole part's outline or most of it, material inside: not a bore's ring.
    let inside = |f: u32| {
        let Some(p) = part.verts.get(f as usize).and_then(|v| v.first()) else { return false };
        let q = frame.to2(*p);
        let o = frame.to2(part.outward[f as usize]);
        let l = o[0].hypot(o[1]);
        let step = 10.0 * tol;
        l < 0.5 || !outer.contains([q[0] + step * o[0] / l, q[1] + step * o[1] / l]) || outer.boundary_distance(q) > tol
    };
    if !ring.iter().all(|&f| inside(f)) {
        return None;
    }
    let mut sorted = ring.clone();
    sorted.sort_unstable();
    let shown = (0..n).filter(|&f| part.sharp.kept(f) && part.cap_side(f, e).is_some()).any(|f| {
        part.sharp.loops.get(f as usize).is_some_and(|ls| {
            ls.iter().filter(|l| l.outer).any(|l| {
                let mut o: Vec<u32> = l.edges.iter().map(|x| x.other).collect();
                o.sort_unstable();
                o.dedup();
                o == sorted
            })
        })
    });
    if shown {
        return None;
    }
    // Its end faces: those at its two levels that lie within its outline.
    let ends = (0..n).filter(|&g| {
        part.sharp.kept(g)
            && part.cap_side(g, e).is_some_and(|s| (part.level(g, e) - if s > 0.0 { hi } else { lo }).abs() <= tol)
            && part.verts[g as usize].iter().all(|v| {
                let q = frame.to2(*v);
                outer.contains(q) || outer.boundary_distance(q) <= tol
            })
    });
    Some(Candidate {
        kind: Kind::Prism,
        faces: ends.collect(),
        walls: ring.iter().map(|&w| WallSpan { face: w, dir: e, lo, hi }).collect(),
        shape: Shape::Prism(Prism { frame, outer, islands: Vec::new(), sketch: lo, to: Some(hi), towards: 1.0, adds: true, face_point: None, taper: 0.0, draft: None }),
        needs: Vec::new(),
        short: Vec::new(),
        confidence: 0.8,
    })
}

/// The outline through the walls of `ring`, in their order.
fn outline(part: &Part, frame: &Frame, ring: &[u32], level: f64, tol: f64) -> Option<Loop> {
    // Where wall `a` meets wall `b`: the middle of the edge they share.
    let corner = |a: u32, b: u32| -> Option<P2> {
        let edges = part.sharp.loops.get(a as usize)?.iter().flat_map(|l| &l.edges).filter(|x| x.other == b);
        let ps: Vec<P2> = edges.flat_map(|x| x.points.iter().map(|p| frame.to2(*p))).collect();
        let k = ps.len() as f64;
        (k > 0.0).then(|| [ps.iter().map(|p| p[0]).sum::<f64>() / k, ps.iter().map(|p| p[1]).sum::<f64>() / k])
    };
    let n = ring.len();
    let mut runs = Vec::with_capacity(n);
    for i in 0..n {
        let (from, to) = (corner(ring[(i + n - 1) % n], ring[i])?, corner(ring[i], ring[(i + 1) % n])?);
        let far = |q: &P2| (q[0] - from[0]).hypot(q[1] - from[1]);
        let mut points: Vec<P2> = part.verts.get(ring[i] as usize)?.iter().map(|p| frame.to2(*p)).collect();
        points.sort_by(|a, b| far(a).total_cmp(&far(b)));
        points.insert(0, from);
        points.push(to);
        runs.push(Run { trace: Trace::at(part.surface(ring[i])?, frame, level)?, points, own: true, push: 0.0 });
    }
    trace_loop(&runs, tol, reach(part))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Mesh;
    use crate::mesh::tests::cells;

    /// A box 40 x 30 x 20 with a nose 6 high on its front, or without. A channel from front to back
    /// leaves two rims for its top.
    fn nosed(nose: bool) -> Mesh {
        let (x, y, z) = ([0.0, 10.0, 15.0, 25.0, 30.0, 40.0], [-8.0, 0.0, 30.0], [0.0, 6.0, 12.0, 20.0]);
        let solid = |[i, j, k]: [usize; 3]| if j == 0 { nose && (1..4).contains(&i) && k == 0 } else { !(i == 2 && k == 2) };
        cells([&x, &y, &z], &solid, &|p| p)
    }

    fn rings(mesh: &Mesh) -> Vec<Candidate> {
        let (_, _, cands) = crate::assemble::tree_and_candidates(mesh, 0.05, u64::MAX, "Box");
        // The box along z, over its whole height.
        cands.into_iter().filter(|c| matches!(&c.shape, Shape::Prism(p) if p.adds && p.frame.normal[2].abs() > 0.9 && (p.outer.area() - 1200.0).abs() < 1.0 && p.to.is_some_and(|t| ((t - p.sketch).abs() - 20.0).abs() < 1e-6))).collect()
    }

    #[test]
    fn a_box_whose_ends_do_not_show_its_outline_is_read_from_its_walls() {
        let mesh = nosed(true);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let found = rings(&mesh);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].walls.len(), 4);
        // Without the nose the bottom shows the outline, and the walls propose nothing more.
        let plain = rings(&nosed(false));
        assert!(plain.iter().all(|c| c.confidence != found[0].confidence), "{}", plain.len());
    }
}
