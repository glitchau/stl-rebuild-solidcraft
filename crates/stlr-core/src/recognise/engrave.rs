//! Engraved shapes (T6, decision 9-p22.8): a flat floor sunk straight into a flat face, in any
//! outline. A letter's curves are walls of a few facets each that fit no surface, or fit a wrong one,
//! so [`super::extrude`] can't trace them. The floor's own points are its outline: they are read as
//! lines and arcs, as a section through the part is.

use crate::faces::{BoundaryLoop, EdgeKind};
use crate::profile::{Loop, P2};

use super::extrude::inside_point;
use super::trace::valid;
use super::{Candidate, Frame, Kind, Part, Prism, Shape, WallSpan};

/// The most lines and arcs an outline may take: more is no drawing a person could change.
const MOST: usize = 80;

/// The points of a face's boundary, seen along the frame.
fn points(frame: &Frame, l: &BoundaryLoop) -> Vec<P2> {
    let mut out: Vec<P2> = l.edges.iter().flat_map(|e| e.points.iter()).map(|p| frame.to2(*p)).collect();
    out.dedup_by(|a, b| (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-9);
    if out.len() > 1 && out.first().zip(out.last()).is_some_and(|(a, b)| (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-9) {
        out.pop();
    }
    out
}

/// The cut whose floor is face `f`, a cap at level `h` facing `s` along the frame's normal.
pub fn engraved(part: &Part, frame: &Frame, f: u32, s: f64, h: f64) -> Option<Candidate> {
    let e = frame.normal;
    let same = part.same_level();
    let loops = part.model.loops.get(f as usize)?;
    if loops.is_empty() || !loops.iter().flat_map(|l| &l.edges).all(|x| x.kind == EdgeKind::Concave) {
        return None;
    }
    // Every wall goes straight up from the floor to one level, the mouth's.
    let mut walls: Vec<u32> = loops.iter().flat_map(|l| &l.edges).map(|x| x.other).collect();
    walls.sort_unstable();
    walls.dedup();
    let rims: Vec<Vec<P2>> = loops.iter().map(|l| points(frame, l)).collect();
    let vertices = || walls.iter().filter_map(|&w| part.verts.get(w as usize)).flatten();
    let mouth = vertices().map(|p| frame.level(*p)).fold(h, |m, l| if s * (l - m) > 0.0 { l } else { m });
    if (mouth - h).abs() <= same {
        return None;
    }
    let polygon = |r: &[P2]| Loop { segs: (0..r.len()).map(|k| crate::profile::Seg::Line { a: r[k], b: r[(k + 1) % r.len()] }).collect() };
    let sharp: Vec<Loop> = rims.iter().map(|r| polygon(r)).collect();
    let straight = vertices().all(|p| {
        let l = frame.level(*p);
        ((l - h).abs() <= same || (l - mouth).abs() <= same) && sharp.iter().any(|lp| lp.boundary_distance(frame.to2(*p)) <= same)
    });
    if !straight {
        return None;
    }
    let band = 0.5 * part.tol;
    let mut outer = None;
    let mut islands = Vec::new();
    for (l, r) in loops.iter().zip(&rims) {
        let lp = crate::slice::read_loop(r, band);
        if lp.segs.is_empty() || !valid(&lp, part.tol) {
            return None;
        }
        if l.outer { outer = Some(lp) } else { islands.push(lp) }
    }
    let outer = outer?;
    // A round one alone is a hole.
    if outer.circle().is_some() && islands.is_empty() || outer.segs.len() + islands.iter().map(|l| l.segs.len()).sum::<usize>() > MOST {
        return None;
    }
    // The caps at the mouth beside its walls: one with no other neighbour is the top of an island, which
    // the cut leaves standing; the others are the face it is sunk into.
    let beside = |g: u32| part.model.loops.get(g as usize).into_iter().flatten().flat_map(|l| &l.edges).map(|x| walls.contains(&x.other));
    let (tops, on): (Vec<u32>, Vec<u32>) = (0..part.model.faces.len() as u32)
        .filter(|&g| part.sharp.kept(g) && part.cap_side(g, e) == Some(s) && (part.level(g, e) - mouth).abs() <= same && beside(g).any(|w| w))
        .partition(|&g| beside(g).all(|w| w));
    let spans = walls.iter().map(|&w| WallSpan { face: w, dir: e, lo: h.min(mouth), hi: h.max(mouth) }).collect();
    let mut faces = vec![f];
    faces.extend(&walls);
    faces.extend(tops);
    Some(Candidate {
        kind: Kind::Pocket,
        shape: Shape::Prism(Prism { frame: *frame, outer, islands, sketch: mouth, to: Some(h), towards: -s, adds: false, face_point: on.first().and_then(|&g| inside_point(part, g)), taper: 0.0, draft: None }),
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

    /// A block 20 x 20 x 5 with a letter O sunk 1 into its top: an outline and an island, each a
    /// squeezed ring of `n` facets, which fits no cylinder.
    fn lettered(n: usize) -> Mesh {
        let ring = |a: f64, b: f64, k: usize| {
            let t = std::f64::consts::TAU * (k % n) as f64 / n as f64;
            [10.0 + a * t.cos(), 10.0 + b * t.sin()]
        };
        let square = |k: usize| {
            let t = std::f64::consts::TAU * (k % n) as f64 / n as f64;
            let r = 10.0 / t.cos().abs().max(t.sin().abs());
            [10.0 + r * t.cos(), 10.0 + r * t.sin()]
        };
        let up = |p: P2, z: f64| -> V3 { [p[0], p[1], z] };
        let mut soup = crate::stl::Soup::default();
        let quad = |soup: &mut crate::stl::Soup, a: V3, b: V3, c: V3, d: V3| soup.triangles.extend([[a, b, c], [a, c, d]]);
        for k in 0..n {
            let (o0, o1, i0, i1) = (ring(3.0, 5.0, k), ring(3.0, 5.0, k + 1), ring(1.5, 3.5, k), ring(1.5, 3.5, k + 1));
            let (s0, s1, m) = (square(k), square(k + 1), [10.0, 10.0]);
            quad(&mut soup, up(s0, 5.0), up(s1, 5.0), up(o1, 5.0), up(o0, 5.0));
            quad(&mut soup, up(o0, 4.0), up(o1, 4.0), up(i1, 4.0), up(i0, 4.0));
            quad(&mut soup, up(o0, 5.0), up(o1, 5.0), up(o1, 4.0), up(o0, 4.0));
            quad(&mut soup, up(i1, 5.0), up(i0, 5.0), up(i0, 4.0), up(i1, 4.0));
            quad(&mut soup, up(s1, 5.0), up(s0, 5.0), up(s0, 0.0), up(s1, 0.0));
            soup.triangles.extend([[up(i0, 5.0), up(i1, 5.0), up(m, 5.0)], [up(s1, 0.0), up(s0, 0.0), up(m, 0.0)]]);
        }
        Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_letter_sunk_into_a_face_is_one_pocket() {
        let mesh = lettered(24);
        assert!(mesh.stats().closed() && mesh.stats().volume > 0.0, "{:?}", mesh.stats());
        let model = crate::faces::faces_within(&mesh, u64::MAX);
        let blends = crate::blends::blends(&mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let part = Part::new(&mesh, &model, &sharp, &blends, 0.05);
        let frame = Frame::along([0.0, 0.0, 1.0]);
        let floor = (0..model.faces.len() as u32).find(|&f| part.cap_side(f, [0.0, 0.0, 1.0]) == Some(1.0) && (part.level(f, [0.0, 0.0, 1.0]) - 4.0).abs() < 1e-9).expect("the floor");
        let cut = engraved(&part, &frame, floor, 1.0, 4.0).expect("a pocket");
        let Shape::Prism(p) = &cut.shape else { panic!("{cut:?}") };
        assert_eq!((p.sketch, p.to, p.adds, p.islands.len()), (5.0, Some(4.0), false, 1));
        // The island's top is the cut's own, and the sketch is on the face around the letter.
        let around = p.face_point.expect("a face to sketch on");
        let island = (0..model.faces.len() as u32).find(|&f| part.cap_side(f, [0.0, 0.0, 1.0]) == Some(1.0) && part.area(f) < 20.0 && (part.level(f, [0.0, 0.0, 1.0]) - 5.0).abs() < 1e-9).expect("the island's top");
        assert!(cut.faces.contains(&island) && (around[0] - 10.0).hypot(around[1] - 10.0) > 3.0, "{around:?}");
        // The area of its floor, to half the tolerance along its edge.
        let area = p.outer.area() - p.islands[0].area();
        assert!((area - part.area(floor)).abs() < 0.025 * 45.0, "{area} {}", part.area(floor));
        assert!(p.outer.segs.len() < 24, "{} pieces", p.outer.segs.len());
        // The block's own top is no floor.
        let top = (0..model.faces.len() as u32).find(|&f| part.cap_side(f, [0.0, 0.0, 1.0]) == Some(1.0) && (part.level(f, [0.0, 0.0, 1.0]) - 5.0).abs() < 1e-9).expect("the top");
        assert!(engraved(&part, &frame, top, 1.0, 5.0).is_none());
    }
}
