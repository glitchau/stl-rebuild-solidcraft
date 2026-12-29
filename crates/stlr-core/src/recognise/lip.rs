//! A lip that stands on a face all the way round (issue #541), with something standing on it: a
//! lid's snap hooks. They break the lip's top in pieces, and each piece read on its own is a C with
//! no wall across its ends. Where the lip's walls meet the face, both its outlines are whole.

use crate::faces::EdgeKind;
use crate::geom::{self, V3};
use crate::profile::{Loop, P2};

use super::extrude::{inside_point, reach, runs};
use super::trace::trace_loop;
use super::{Candidate, Frame, Kind, Part, Prism, Shape, WallSpan};

/// How sure a lip is. No other candidate has this value: what stands on a lip shares its sides, and
/// the search tells a lip by it.
pub const CONFIDENCE: f64 = 0.92;

/// The lips along `d` whose top is in pieces: each a ring between two outlines, up from the face
/// both are drawn on. A lip whose top is whole is read from its top.
pub fn lips(part: &Part, d: V3) -> Vec<Candidate> {
    let frame = Frame::along(d);
    let e = frame.normal;
    let (tol, same) = (part.tol.max(1e-3), part.same_level());
    let n = part.model.faces.len() as u32;
    let caps: Vec<(u32, f64, f64)> = (0..n).filter(|&f| part.sharp.kept(f)).filter_map(|f| Some((f, part.cap_side(f, e)?, part.level(f, e)))).collect();
    let foot = |f: u32, outer: bool| {
        let loops = part.sharp.loops.get(f as usize).map_or(&[][..], |l| l);
        loops.iter().filter(move |l| l.outer == outer && l.edges.iter().all(|x| x.kind == EdgeKind::Concave)).filter_map(|l| {
            let (rs, walls, lean) = runs(part, &frame, l, &|_| true, &|_| 0.0, 0.0, 0.0)?;
            (lean == 0.0).then_some((trace_loop(&rs, tol, reach(part))?, walls))
        })
    };
    let mut out = Vec::new();
    for &(c, s, h) in &caps {
        for (outer, outside) in foot(c, false) {
            // The floor inside the lip, on a level with the face round it.
            let floor = caps.iter().filter(|&&(g, t, l)| g != c && t == s && (l - h).abs() <= same).find_map(|&(g, ..)| {
                let (inner, inside) = foot(g, true).next()?;
                (outer.contains(frame.to2(inside_point(part, g)?)) && inner.area() < outer.area()).then_some((g, inner, inside))
            });
            let Some((floor, inner, inside)) = floor else { continue };
            // The pieces of its top run from an outside wall to an inside one.
            let meets = |g: u32, walls: &[u32]| part.sharp.neighbours(g).iter().any(|(o, k)| *k == EdgeKind::Convex && walls.contains(o));
            let tops: Vec<(u32, f64)> = caps.iter().filter(|&&(g, t, l)| t == s && s * (l - h) > same && meets(g, &outside) && meets(g, &inside)).map(|x| (x.0, x.2)).collect();
            let Some(top) = tops.iter().map(|x| x.1).min_by(|a, b| (s * a).total_cmp(&(s * b))) else { continue };
            let pieces: Vec<u32> = tops.iter().filter(|x| (x.1 - top).abs() <= same).map(|x| x.0).collect();
            // What stands on it stands on its top: a merlon between two notches doesn't.
            let stood = |g: &u32| part.sharp.neighbours(*g).iter().any(|(_, k)| *k == EdgeKind::Concave);
            let whole = |g: &u32| part.sharp.loops.get(*g as usize).is_some_and(|l| l.iter().any(|l| !l.outer && l.edges.iter().any(|x| inside.contains(&x.other))));
            if pieces.iter().any(whole) || !pieces.iter().all(stood) {
                continue;
            }
            let (lo, hi) = (h.min(top), h.max(top));
            let spans = outside.iter().chain(&inside).map(|&w| WallSpan { face: w, dir: e, lo, hi }).collect();
            // Tops notched lower than most of them are the notches' floors.
            let area = |of: &[u32]| of.iter().map(|&g| part.area(g)).sum::<f64>();
            if 2.0 * area(&pieces) < area(&tops.iter().map(|x| x.0).collect::<Vec<_>>()) {
                continue;
            }
            out.push(Candidate {
                kind: Kind::Boss,
                shape: Shape::Prism(Prism { frame, outer, islands: vec![inner], sketch: h, to: Some(top), towards: 1.0, adds: true, face_point: inside_point(part, c), taper: 0.0, draft: None }),
                faces: pieces,
                walls: spans,
                needs: vec![c, floor],
                short: Vec::new(),
                confidence: CONFIDENCE,
            });
        }
    }
    out
}

/// Whether the solid `c` holds some of the lip `lip`, or air over its top: a side of the lip drawn
/// with its hooks, or a hook drawn on along the lip and cut back. What stands on a lip starts at its
/// top, and is as long as it is there.
pub fn redraws(part: &Part, c: &Candidate, lip: &Candidate) -> bool {
    let (Shape::Prism(p), Shape::Prism(l)) = (&c.shape, &lip.shape) else { return false };
    let (Some(to), Some(top), Some(inner)) = (p.to, l.to, l.islands.first()) else { return false };
    let on = |f: u32| lip.walls.iter().any(|x| x.face == f);
    if !p.adds || !c.walls.iter().any(|w| on(w.face)) && !c.faces.iter().any(|&f| on(f)) {
        return false;
    }
    let holds = |at: V3| {
        let h = p.frame.level(at);
        h > p.sketch.min(to) && h < p.sketch.max(to) && p.outer.contains(p.frame.to2(at))
    };
    let (middle, over) = (0.5 * (l.sketch + top), top + 0.1 * (top - l.sketch));
    along(&l.outer, inner).into_iter().any(|q| holds(l.frame.to3(q, middle)) || {
        let at = l.frame.to3(q, over);
        holds(at) && !part.mesh.contains(at)
    })
}

/// A solid drawn across the lip `lip` whose sides are the lip's own, from the lip's top up, is a boss
/// on it and no branch of the part.
pub fn stand_on(part: &Part, c: &mut Candidate, lip: &Candidate) {
    let (Shape::Prism(p), Shape::Prism(l)) = (&c.shape, &lip.shape) else { return };
    let Some(top) = l.to else { return };
    let (n, up) = (l.frame.normal, if top > l.sketch { 1.0 } else { -1.0 });
    let foot = p.outer.segs.iter().map(|s| up * geom::dot(p.frame.to3(s.start(), p.sketch), n)).fold(f64::INFINITY, f64::min);
    let on = c.walls.iter().any(|w| lip.walls.iter().any(|x| x.face == w.face));
    if c.kind == Kind::Prism && p.adds && on && geom::dot(p.frame.normal, n).abs() < 1e-6 && (foot - up * top).abs() <= part.same_level() {
        c.kind = Kind::Boss;
        c.needs = lip.faces.clone();
    }
}

/// Points all along the wall between two outlines, near the inner one.
fn along(outer: &Loop, inner: &Loop) -> Vec<P2> {
    const STEPS: usize = 16;
    let thick = inner.segs.iter().map(|s| outer.boundary_distance(s.start())).fold(f64::INFINITY, f64::min);
    let mut out = Vec::new();
    for s in &inner.segs {
        let (a, b) = (s.start(), s.end());
        let len = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-9);
        let off = [0.25 * thick * (b[1] - a[1]) / len, -0.25 * thick * (b[0] - a[0]) / len];
        for k in 0..STEPS {
            let t = (k as f64 + 0.5) / STEPS as f64;
            let q = [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])];
            out.extend([[q[0] + off[0], q[1] + off[1]], [q[0] - off[0], q[1] - off[1]]].into_iter().filter(|q| outer.contains(*q) && !inner.contains(*q)));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Mesh;
    use crate::mesh::tests::cells;

    /// A lid 90 x 60 x 2 with a lip 82 x 52, 2 thick and 3 high; on it `hooks` along each long side,
    /// 10 wide and 7 high, whose barbs stand 1.2 out.
    fn lid(hooks: &[f64]) -> Mesh {
        let mut xs = vec![0.0, 4.0, 6.0, 84.0, 86.0, 90.0];
        xs.extend(hooks.iter().flat_map(|x| [x - 5.0, x + 5.0]));
        xs.sort_by(f64::total_cmp);
        let ys = [0.0, 4.0, 6.0, 54.0, 56.0, 60.0];
        let zs = [0.0, 2.0, 5.0, 10.0, 11.0, 12.0];
        let solid = |[i, j, k]: [usize; 3]| {
            let (x, side) = (0.5 * (xs[i] + xs[i + 1]), j == 1 || j == 3);
            match k {
                0 => true,
                1 => x > 4.0 && x < 86.0 && (1..=3).contains(&j) && (side || !(6.0..84.0).contains(&x)),
                _ => side && hooks.iter().any(|h| (x - h).abs() < 5.0),
            }
        };
        let barb = |p: V3| if p[2] == 11.0 && p[1] == 4.0 { [p[0], 2.8, 11.0] } else if p[2] == 11.0 && p[1] == 56.0 { [p[0], 57.2, 11.0] } else { p };
        cells([&xs, &ys, &zs], &solid, &barb)
    }

    fn tree(mesh: &Mesh) -> crate::assemble::Tree {
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let t = crate::assemble::tree_and_candidates(mesh, 0.05, u64::MAX, "Part").0;
        let (off, _) = crate::evaluate::score(&t.program, mesh, 0.05).expect("a score");
        assert!(off.surface_share < 1e-3, "{off:?}");
        t
    }

    #[test]
    fn a_lip_with_hooks_is_a_ring_and_the_hooks_stand_on_it() {
        let t = tree(&lid(&[30.0, 60.0]));
        assert_eq!(t.kinds.iter().map(|k| k.1).collect::<Vec<_>>(), ["extrude", "extrude", "extrude", "pattern"], "{:?}", t.program.parameters);
        let value = |name: &str| t.program.parameters.iter().find(|p| p.name == name).map(|p| p.value);
        assert_eq!(["boss_1_length", "boss_1_width", "boss_1_wall", "boss_1_height"].map(value), [82.0, 52.0, 2.0, 3.0].map(Some));
        assert_eq!(["boss_2_height", "boss_2_spacing"].map(value), [10.0, 30.0].map(Some), "{:?}", t.program.parameters);
        assert!(t.gaps.is_empty(), "{:?}", t.gaps);
    }

    #[test]
    fn a_lip_nothing_stands_on_is_read_from_its_top() {
        let mesh = lid(&[]);
        let t = tree(&mesh);
        assert!(t.kinds.iter().all(|k| k.1 != "pattern") && t.kinds.len() <= 3, "{:?}", t.kinds);
    }
}
