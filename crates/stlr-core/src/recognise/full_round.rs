//! Full rounds (T6, decision 9-p18.1): an end of a plate rounded over its whole thickness, from one
//! flat side to the other. It is a cylinder lying across the plate, tangent to both sides, so the
//! plate's outline has no wall there and never closes. The outline runs along the round's outermost
//! line instead ([`super::extrude`]), and the two corners it then has too much are cut away.

use crate::faces::EdgeKind;
use crate::geom::{self, V3};
use crate::profile::{Loop, P2, Seg};
use crate::sharp::SharpLoop;
use crate::surface::Surface;

use super::extrude;
use super::flat::past;
use super::trace::Trace;
use super::{Candidate, Frame, Kind, Part, Prism, Shape, WALL_SIN, WallSpan};

/// A cylinder across a plate, tangent to its two sides.
#[derive(Debug, Clone, Copy)]
pub struct FullRound {
    pub origin: V3,
    pub axis: V3,
    pub radius: f64,
    /// Out of the plate, square to the axis and to the plate's sides.
    pub out: V3,
}

/// Face `f` as a full round of a plate whose sides are square to `e`.
pub fn full_round(part: &Part, f: u32, e: V3) -> Option<FullRound> {
    let Surface::Cylinder { origin, axis, radius } = part.surface(f)? else { return None };
    if !part.sharp.kept(f) || geom::dot(*axis, e).abs() > WALL_SIN {
        return None;
    }
    let out = geom::unit(geom::cross(*axis, e))?;
    let side = geom::dot(*part.outward.get(f as usize)?, out);
    let out = if side < 0.0 { geom::scale(out, -1.0) } else { out };
    // Facing out of the plate over a half turn, and round it, not a groove into it.
    let vs = part.verts.get(f as usize)?;
    if side.abs() < 0.5 || vs.iter().any(|p| geom::dot(geom::sub(*p, *origin), out) < -part.tol) {
        return None;
    }
    // Tangent to both sides, each a cap the round runs into smoothly.
    let middle = geom::dot(*origin, e);
    let on = |s: f64| part.sharp.neighbours(f).iter().any(|(g, k)| *k == EdgeKind::Tangent && part.cap_side(*g, e) == Some(s) && (part.level(*g, e) - middle - s * radius).abs() <= part.tol);
    (on(1.0) && on(-1.0)).then_some(FullRound { origin: *origin, axis: *axis, radius: *radius, out })
}

/// Whether face `f` is a full round between two flats.
pub fn is_full_round(part: &Part, f: u32) -> bool {
    part.sharp.neighbours(f).iter().any(|(g, k)| *k == EdgeKind::Tangent && matches!(part.surface(*g), Some(Surface::Plane { .. })) && full_round(part, f, part.outward[*g as usize]).is_some())
}

impl FullRound {
    /// Its outermost line, seen along the frame's normal.
    pub fn trace(&self, frame: &Frame) -> Option<Trace> {
        let (p, t) = (frame.to2(geom::add(self.origin, geom::scale(self.out, self.radius))), frame.to2(self.axis));
        let l = t[0].hypot(t[1]);
        (l > 0.5).then(|| Trace::Line { p, t: [t[0] / l, t[1] / l] })
    }
}

/// The round walls at the two ends of the full round that is edge `i` of a side's outline: a corner
/// round of the outline between it and the wall before, and the wall after. The full round leaves
/// neither of them an edge on the side.
pub fn corners(part: &Part, l: &SharpLoop, i: usize, e: V3) -> [Option<u32>; 2] {
    let n = l.edges.len();
    let f = l.edges[i].other;
    [(i + n - 1) % n, (i + 1) % n].map(|j| {
        let wall = l.edges[j].other;
        part.sharp.neighbours(f).iter().map(|x| x.0).find(|&g| {
            g != wall && part.sharp.kept(g) && part.is_wall(g, e) && matches!(part.surface(g), Some(Surface::Cylinder { .. })) && part.sharp.neighbours(g).iter().any(|(o, k)| *o == wall && *k == EdgeKind::Tangent)
        })
    })
}

/// The cuts that make each full round of a plate among `plates`: a corner of it each, along the
/// round's axis. So for a wall of a body among them that ends in one, as far as the round runs.
pub fn full_rounds(part: &Part, plates: &[Candidate]) -> Vec<Candidate> {
    let mut out = Vec::new();
    for f in 0..part.model.faces.len() as u32 {
        // A plate whose outline runs along the round's outermost line, over the round's thickness.
        let found = plates.iter().find_map(|c| {
            let Shape::Prism(p) = &c.shape else { return None };
            let round = full_round(part, f, p.frame.normal).filter(|_| p.adds)?;
            let line = round.trace(&p.frame)?;
            let runs = p.outer.segs.iter().any(|s| matches!(s, Seg::Line { a, b } if line.distance(*a) <= part.tol && line.distance(*b) <= part.tol));
            runs.then_some((p.frame.normal, round))
        });
        let Some((e, round)) = found.or_else(|| crest(part, f, plates)) else { continue };
        out.extend([1.0, -1.0].into_iter().filter_map(|s| corner_cut(part, f, &round, e, s)));
    }
    out
}

/// The full round `f` along the top of a wall, where a body among `plates` ends at its crest: the
/// way across the wall, and the round.
fn crest(part: &Part, f: u32, plates: &[Candidate]) -> Option<(V3, FullRound)> {
    let side = part.sharp.neighbours(f).into_iter().find(|(g, k)| *k == EdgeKind::Tangent && matches!(part.surface(*g), Some(Surface::Plane { .. })))?.0;
    let e = part.outward[side as usize];
    let round = full_round(part, f, e)?;
    let top = geom::add(round.origin, geom::scale(round.out, round.radius));
    let ends = |c: &Candidate| {
        let Shape::Prism(p) = &c.shape else { return false };
        let at = |l: f64| (p.frame.level(top) - l).abs() <= part.tol;
        p.adds && geom::dot(p.frame.normal, round.out).abs() >= super::CAP_COS && (at(p.sketch) || p.to.is_some_and(at))
    };
    plates.iter().any(ends).then_some((e, round))
}

/// The cut of the corner between the round `f` and the plate's side at `s` along `e`.
fn corner_cut(part: &Part, f: u32, round: &FullRound, e: V3, s: f64) -> Option<Candidate> {
    // Out past the plate's end by more than a tenth of its length, and past its side by more than a
    // tenth of its thickness: a plate made 10% larger leaves no sliver outside the cut (decision
    // 235-p7.2). Where something else of the part stands there, a hair past, as any step.
    let (lo, hi) = part.extent(round.out);
    let near = extrude::past(part);
    let hair = corner_cut_past(part, f, round, e, s, [near; 2])?;
    let wide = corner_cut_past(part, f, round, e, s, [near.max(past(0.5 * (hi - lo))), near.max(past(round.radius))]);
    Some(wide.filter(|w| as_long_and_free(part, w, &hair)).unwrap_or(hair))
}

/// Whether the cut `wide` runs as far along the round as the cut `hair`, with nothing of the part in
/// it.
fn as_long_and_free(part: &Part, wide: &Candidate, hair: &Candidate) -> bool {
    let (Shape::Prism(w), Shape::Prism(h)) = (&wide.shape, &hair.shape) else { return false };
    let inside = |p: &V3| {
        let (l, q) = (w.frame.level(*p), w.frame.to2(*p));
        l > w.sketch + part.tol && w.to.is_none_or(|to| l < to - part.tol) && w.outer.contains(q) && w.outer.boundary_distance(q) > part.tol
    };
    w.sketch == h.sketch && w.to == h.to && !part.mesh.vertices.iter().any(inside)
}

/// [`corner_cut`], `gap` past the plate's end and past its side.
fn corner_cut_past(part: &Part, f: u32, round: &FullRound, e: V3, s: f64, gap: [f64; 2]) -> Option<Candidate> {
    let up = geom::scale(e, s);
    let frame = Frame::along(round.axis);
    let r = round.radius;
    let (c, x, y) = (frame.to2(round.origin), frame.to2(round.out), frame.to2(up));
    let at = |a: f64, b: f64| -> P2 { [c[0] + a * x[0] + b * y[0], c[1] + a * x[1] + b * y[1]] };
    // From the side's tangent line out past both faces of the corner, and back along the round.
    let q = [at(0.0, r), at(0.0, r + gap[1]), at(r + gap[0], r + gap[1]), at(r + gap[0], 0.0), at(r, 0.0)];
    let mut segs: Vec<Seg> = (0..4).map(|i| Seg::Line { a: q[i], b: q[i + 1] }).collect();
    segs.push(Seg::Arc { c, r, a: q[4], b: q[0], ccw: x[0] * y[1] - x[1] * y[0] > 0.0 });
    let outer = Loop { segs };
    // Right through where the round runs the whole part, else as far as the round goes. An end of
    // the part can have its own corners rounded, and the round stops short of it by them.
    let ((lo, hi), (from, to)) = (part.sharp_span(f, frame.normal), part.extent(frame.normal));
    // Nothing of the part may stand where the cut goes: it takes the longest stretch that is free
    // (a web that meets the wall at its crest leaves nothing to cut there, decision 9-p22.2).
    let mut stops: Vec<f64> = part.mesh.vertices.iter().filter(|p| outer.contains(frame.to2(**p)) && outer.boundary_distance(frame.to2(**p)) > part.tol).map(|p| frame.level(*p)).filter(|l| *l > lo + part.tol && *l < hi - part.tol).collect();
    stops.extend([lo, hi]);
    stops.sort_by(f64::total_cmp);
    let (lo, hi) = stops.windows(2).map(|w| (w[0], w[1])).max_by(|x, y| (x.1 - x.0).total_cmp(&(y.1 - y.0)))?;
    // A round in an inside corner of the plate starts where the flat side ends: the cut stops there,
    // though the sharp corner lies further on (decision 9-p22.7).
    let flat = part.sharp.neighbours(f).into_iter().map(|x| x.0).find(|&g| part.cap_side(g, e) == Some(s));
    let (lo, hi) = part.blends.blends.iter().filter(|b| !b.convex && flat.is_some_and(|g| b.supports.contains(&g))).fold((lo, hi), |(lo, hi), b| {
        let (Some(at), Some(g)) = (b.sharp_edge.first(), flat) else { return (lo, hi) };
        let (from, to) = part.span(g, frame.normal);
        if frame.level(*at) > 0.5 * (from + to) { (lo, hi.min(to)) } else { (lo.max(from), hi) }
    });
    if hi - lo < 2.0 * r {
        return None;
    }
    let (first, last) = (lo - from <= r, to - hi <= r);
    let (lo, hi) = (if first { from - extrude::past(part) } else { lo }, if last { to + extrude::past(part) } else { hi });
    let end = (!first || !last).then_some(hi);
    let (middle, side) = (geom::dot(round.origin, e), geom::dot(round.origin, e) + s * r);
    Some(Candidate {
        kind: Kind::Step,
        shape: Shape::Prism(Prism { frame, outer, islands: Vec::new(), sketch: lo, to: end, towards: 1.0, adds: false, face_point: None, taper: 0.0, draft: None }),
        faces: Vec::new(),
        walls: vec![WallSpan { face: f, dir: e, lo: middle.min(side), hi: middle.max(side) }],
        needs: Vec::new(),
        short: Vec::new(),
        confidence: 0.9,
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::mesh::Mesh;

    /// A plate 24 wide (x) and 10 thick (z), from y 0 to 40, its two front corners rounded 5 mm. Its
    /// front end is a full round of 5, or with `whole` false the round stops short and leaves a
    /// flat 2 high.
    fn plate(whole: bool) -> Mesh {
        const N: usize = 24;
        let r = if whole { 5.0 } else { 4.0 };
        let turn = |j: usize| 0.5 * std::f64::consts::PI * j as f64 / N as f64;
        let mut ys: Vec<f64> = (0..=N).flat_map(|j| [5.0 * (1.0 - turn(j).cos()), r * (1.0 - turn(j).cos())]).chain([40.0]).collect();
        ys.sort_by(f64::total_cmp);
        ys.dedup_by(|a, b| (*a - *b).abs() < 1e-9);
        let arc = |r: f64, y: f64| if y < r { (r * r - (r - y) * (r - y)).max(0.0).sqrt() } else { r };
        // The section at each y: a rectangle.
        let ring = |y: f64| -> [V3; 4] {
            let (w, h) = (7.0 + arc(5.0, y), 5.0 - r + arc(r, y));
            [[-w, y, 5.0 - h], [w, y, 5.0 - h], [w, y, 5.0 + h], [-w, y, 5.0 + h]]
        };
        let mut soup = crate::stl::Soup::default();
        let mut quad = |p: V3, q: V3, r: V3, s: V3| soup.triangles.extend([[p, q, r], [p, r, s]].into_iter().filter(|t| t[0] != t[1] && t[1] != t[2] && t[2] != t[0]));
        for w in ys.windows(2) {
            let (a, b) = (ring(w[0]), ring(w[1]));
            for k in 0..4 {
                let m = (k + 1) % 4;
                quad(a[k], b[k], b[m], a[m]);
            }
        }
        let (first, last) = (ring(0.0), ring(40.0));
        if !whole {
            quad(first[0], first[1], first[2], first[3]);
        }
        quad(last[3], last[2], last[1], last[0]);
        Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_plate_with_a_full_round_end_is_an_extrude_and_a_cut_of_two_corners() {
        let mesh = plate(true);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (tree, off, _) = crate::assemble::search::search_tree(&mesh, 0.05, u64::MAX, crate::assemble::search::WORK, "Plate");
        let kinds: Vec<&str> = tree.kinds.iter().map(|k| k.1).collect();
        assert_eq!(kinds, ["extrude", "cut"], "{:?}", tree.gaps);
        assert!(off < 3e-3 && tree.gaps.is_empty(), "{off} {:?}", tree.gaps);
        let crate::program::Op::Extrude { sketch, .. } = &tree.program.features[0].op else { panic!("an extrude") };
        // Made 10% longer, the plate still ends inside the corner cuts, which start at y -5.
        let crate::program::Op::Extrude { sketch: cut, .. } = &tree.program.features[1].op else { panic!("a cut") };
        let far = cut.loops.iter().flatten().map(|c| c.start()[0]).fold(f64::INFINITY, f64::min);
        assert!(far < -4.9, "{cut:?}");
        // Four sides and the two corner rounds: the front runs along the round's outermost line.
        assert_eq!(sketch.loops[0].len(), 6);
        let front = sketch.loops[0].iter().map(|c| c.start()[1]).fold(f64::INFINITY, f64::min);
        assert!(front.abs() < 0.02, "{front}");
        let crate::program::Op::Extrude { sketch, extent, .. } = &tree.program.features[1].op else { panic!("a cut") };
        assert!(sketch.loops.len() == 2 && extent.distance.is_none(), "{sketch:?} {extent:?}");
    }

    #[test]
    fn a_round_that_leaves_a_flat_is_no_full_round() {
        let mesh = plate(false);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (_, model, _) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Plate");
        let blends = crate::blends::blends(&mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let part = Part::new(&mesh, &model, &sharp, &blends, 0.05);
        assert!((0..model.faces.len() as u32).all(|f| full_round(&part, f, [0.0, 0.0, 1.0]).is_none()));
    }

    /// A wall 4 thick (x), 40 long (y) and 12 high, its top a full round of 2.
    pub(crate) fn wall() -> crate::stl::Soup {
        const N: usize = 48;
        let arc = |k: usize| std::f64::consts::PI * k as f64 / N as f64;
        let mut section = vec![[-2.0, 0.0], [2.0, 0.0]];
        section.extend((0..=N).map(|k| [2.0 * arc(k).cos(), 10.0 + 2.0 * arc(k).sin()]));
        let at = |p: P2, y: f64| [p[0], y, p[1]];
        let mut soup = crate::stl::Soup::default();
        let n = section.len();
        for k in 0..n {
            let (a, b) = (section[k], section[(k + 1) % n]);
            soup.triangles.extend([[at(a, 0.0), at(b, 40.0), at(b, 0.0)], [at(a, 0.0), at(a, 40.0), at(b, 40.0)]]);
            if k > 0 && k + 1 < n {
                soup.triangles.extend([[at(section[0], 0.0), at(a, 0.0), at(b, 0.0)], [at(section[0], 40.0), at(b, 40.0), at(a, 40.0)]]);
            }
        }
        soup
    }

    #[test]
    fn a_wall_with_a_full_round_top_is_as_high_as_its_crest() {
        let mesh = Mesh::weld(&wall(), 1e-9);
        assert!(mesh.stats().closed() && mesh.stats().volume > 0.0, "{:?}", mesh.stats());
        let model = crate::faces::faces_within(&mesh, u64::MAX);
        let blends = crate::blends::blends(&mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let part = Part::new(&mesh, &model, &sharp, &blends, 0.05);
        let all = crate::recognise::candidates(&part, 6);
        let up = |c: &&Candidate| matches!(&c.shape, Shape::Prism(p) if p.adds && p.frame.normal[2].abs() > 0.99);
        let heights: Vec<f64> = all.iter().filter(up).filter_map(|c| match &c.shape { Shape::Prism(p) => p.to.map(|t| (t - p.sketch).abs()), _ => None }).collect();
        assert!(!heights.is_empty() && heights.iter().all(|h| (h - 12.0).abs() < 0.01), "{heights:?}");
        // The two corners over the round are cut off along it.
        let cuts = all.iter().filter(|c| matches!(&c.shape, Shape::Prism(p) if !p.adds && p.frame.normal[1].abs() > 0.99 && p.outer.segs.len() == 5)).count();
        assert_eq!(cuts, 2);
    }

    #[test]
    fn a_corner_is_cut_only_where_nothing_stands_beside_the_round() {
        // Beside the wall's one side, a block from y 25 on, as high as its crest.
        let mut soup = wall();
        soup.triangles.extend(crate::mesh::tests::box_soup([2.1, 25.0, 0.0], [8.0, 40.0, 12.0]).triangles);
        let mesh = Mesh::weld(&soup, 1e-9);
        let model = crate::faces::faces_within(&mesh, u64::MAX);
        let blends = crate::blends::blends(&mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let part = Part::new(&mesh, &model, &sharp, &blends, 0.05);
        let all = crate::recognise::candidates(&part, 6);
        let mut ends: Vec<Option<f64>> = all.iter().filter_map(|c| if let Shape::Prism(p) = &c.shape { (!p.adds && p.outer.segs.len() == 5).then_some(p.to) } else { None }).collect();
        ends.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert!(ends.len() == 2 && ends[0].is_none() && ends[1].is_some_and(|y| (y - 25.0).abs() < 0.01), "{ends:?}");
    }

    /// An L of wall 4 thick and 12 high, its top a full round of 2: one side of it a sharp corner,
    /// the other a round of 12 about the origin.
    fn bent_wall() -> Mesh {
        const N: usize = 24;
        const STEPS: usize = 5;
        let quarter = |k: usize| std::f64::consts::FRAC_PI_2 * k as f64 / N as f64;
        // Each leg in steps of 8, from its end at 40 to where the round starts.
        let leg = |f: &dyn Fn(f64) -> P2| -> Vec<P2> { (0..STEPS).map(|k| f(40.0 - 8.0 * k as f64)).collect() };
        let joined = |first: Vec<P2>, middle: Vec<P2>, last: Vec<P2>| -> Vec<P2> { first.into_iter().chain(middle).chain(last.into_iter().rev()).collect() };
        // The two sides, `o` in from the wall's own.
        let round = |o: f64| joined(leg(&|l| [-l, -12.0 - o]), (0..=N).map(|k| [(12.0 + o) * quarter(k).sin(), -(12.0 + o) * quarter(k).cos()]).collect(), leg(&|l| [12.0 + o, l]));
        let sharp = |o: f64| joined(leg(&|l| [-l, -16.0 + o]), vec![[0.0, -16.0 + o], [16.0 - o, -16.0 + o], [16.0 - o, 0.0]], leg(&|l| [16.0 - o, l]));
        // (Inset, height) up each side.
        let up: Vec<(f64, f64)> = std::iter::once((0.0, 0.0)).chain((0..=N).map(|k| (2.0 - 2.0 * quarter(k).cos(), 10.0 + 2.0 * quarter(k).sin()))).collect();
        let at = |q: P2, z: f64| -> V3 { [q[0], q[1], z] };
        let mut soup = crate::stl::Soup::default();
        let mut push = |t: [V3; 3], flip: bool| soup.triangles.push(if flip { [t[0], t[2], t[1]] } else { t });
        for (side, flip) in [(&round as &dyn Fn(f64) -> Vec<P2>, true), (&sharp, false)] {
            for w in up.windows(2) {
                let (a, b) = (side(w[0].0), side(w[1].0));
                for k in 0..a.len() - 1 {
                    push([at(a[k], w[0].1), at(a[k + 1], w[0].1), at(b[k + 1], w[1].1)], flip);
                    push([at(a[k], w[0].1), at(b[k + 1], w[1].1), at(b[k], w[1].1)], flip);
                }
            }
        }
        // The flat between the two crests at the corner, and the bottom with its two legs.
        for (o, z, flip) in [(2.0, 12.0, false), (0.0, 0.0, true)] {
            let (a, l) = (round(o), sharp(o));
            for w in a[STEPS..=STEPS + N].windows(2) {
                push([at(l[STEPS + 1], z), at(w[1], z), at(w[0], z)], flip);
            }
            if z == 0.0 {
                push([at(l[STEPS], z), at(l[STEPS + 1], z), at(a[STEPS], z)], flip);
                push([at(l[STEPS + 1], z), at(l[STEPS + 2], z), at(a[STEPS + N], z)], flip);
                for (i, j) in (0..STEPS).map(|k| (k, k)).chain((0..STEPS).map(|k| (STEPS + 2 + k, STEPS + N + k))) {
                    push([at(l[i], z), at(l[i + 1], z), at(a[j + 1], z)], flip);
                    push([at(l[i], z), at(a[j + 1], z), at(a[j], z)], flip);
                }
            }
        }
        // The two ends: a fan round the foot of the sharp side.
        for (last, flip) in [(false, false), (true, true)] {
            let end = |v: Vec<P2>| if last { v[v.len() - 1] } else { v[0] };
            let rim: Vec<V3> = up.iter().map(|&(o, z)| at(end(sharp(o)), z)).chain(up.iter().rev().skip(1).map(|&(o, z)| at(end(round(o)), z))).collect();
            for w in rim[1..].windows(2) {
                push([rim[0], w[0], w[1]], flip);
            }
        }
        Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_walls_corner_is_rounded_before_its_top_is() {
        let mesh = bent_wall();
        assert!(mesh.stats().closed() && mesh.stats().volume > 0.0, "{:?}", mesh.stats());
        let model = crate::faces::faces_within(&mesh, u64::MAX);
        let blends = crate::blends::blends(&mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let part = Part::new(&mesh, &model, &sharp, &blends, 0.05);
        // From its outline seen from above alone: its ends' own outline would give it too.
        let mut all = crate::recognise::candidates(&part, 6);
        all.retain(|c| matches!(&c.shape, Shape::Prism(p) if !p.adds || p.frame.normal[2].abs() > 0.99));
        let ends: Vec<f64> = all.iter().filter_map(|c| if let Shape::Prism(p) = &c.shape { (!p.adds).then_some([Some(p.sketch), p.to]) } else { None }).flatten().flatten().filter(|l| l.abs() < 40.0).collect();
        assert!(ends.iter().filter(|l| l.abs() < 1e-3).count() == 2, "the cuts beside the round stop where it starts: {ends:?}");
        let tree = crate::assemble::assemble(&part, &all, "Wall");
        let f = &tree.program.features;
        let rounds: Vec<usize> = (0..f.len()).filter(|&i| matches!(f[i].op, crate::program::Op::Fillet(_))).collect();
        assert_eq!((rounds, f.len()), (vec![1, 6], 7), "{:?}", f.iter().map(|x| &x.id).collect::<Vec<_>>());
        assert!(tree.gaps.is_empty() && tree.explained > 0.999, "{} {:?}", tree.explained, tree.gaps);
    }
}
