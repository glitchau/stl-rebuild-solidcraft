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
/// round's axis.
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
        let Some((e, round)) = found else { continue };
        out.extend([1.0, -1.0].into_iter().filter_map(|s| corner_cut(part, f, &round, e, s)));
    }
    out
}

/// The cut of the corner between the round `f` and the plate's side at `s` along `e`.
fn corner_cut(part: &Part, f: u32, round: &FullRound, e: V3, s: f64) -> Option<Candidate> {
    // Out past the plate's end by more than a tenth of its length, and past its side by more than a
    // tenth of its thickness: a plate made 10% larger leaves no sliver outside the cut (decision
    // 235-p7.2). Where something else of the part stands there, a hair past, as any step.
    let (lo, hi) = part.extent(round.out);
    let near = extrude::past(part);
    corner_cut_past(part, f, round, e, s, [near.max(past(0.5 * (hi - lo))), near.max(past(round.radius))]).or_else(|| corner_cut_past(part, f, round, e, s, [near; 2]))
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
    // Right through where the round runs the whole part, else as far as the round goes.
    let ((lo, hi), (from, to)) = (part.sharp_span(f, frame.normal), part.extent(frame.normal));
    let through = lo - from <= part.tol && to - hi <= part.tol;
    let (sketch, end) = if through { (from - extrude::past(part), None) } else { (lo, Some(hi)) };
    // Nothing of the part may stand where the cut goes.
    let taken = |p: &V3| (through || (lo + part.tol..=hi - part.tol).contains(&frame.level(*p))) && outer.contains(frame.to2(*p)) && outer.boundary_distance(frame.to2(*p)) > part.tol;
    if part.mesh.vertices.iter().any(taken) {
        return None;
    }
    let (middle, side) = (geom::dot(round.origin, e), geom::dot(round.origin, e) + s * r);
    Some(Candidate {
        kind: Kind::Step,
        shape: Shape::Prism(Prism { frame, outer, islands: Vec::new(), sketch, to: end, towards: 1.0, adds: false, face_point: None, taper: 0.0, draft: None }),
        faces: Vec::new(),
        walls: vec![WallSpan { face: f, dir: e, lo: middle.min(side), hi: middle.max(side) }],
        needs: Vec::new(),
        short: Vec::new(),
        confidence: 0.9,
    })
}

#[cfg(test)]
mod tests {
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
}
