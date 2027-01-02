//! An arm that stops at the round side of a hub, drawn into it (decision 235-p1.1).
//!
//! A lever's arm shows its top, its bottom and its two sides, and they end where the hub's side
//! begins. Its outline is read from them, so it has a round notch where the hub stands, and the
//! two solids share a wall and no space. A designer draws the arm from the hub's axis: the two are
//! then one body, and stay one when a size changes.

use crate::faces::EdgeKind;
use crate::geom;
use crate::profile::{P2, Seg};
use crate::surface::Surface;

use super::{Candidate, Kind, Part, Prism, Shape};

/// How far inside an arm's side the part is looked for, in mm.
const HAIR: f64 = 0.01;

/// Draws the solid prism `c` into each round piece of the part that its outline is notched by.
pub fn into_hubs(part: &Part, c: &mut Candidate) {
    let Shape::Prism(p) = &mut c.shape else { return };
    if c.kind != Kind::Prism || !p.adds || p.to.is_none() || p.draft.is_some() || p.taper != 0.0 {
        return;
    }
    for k in 0..p.outer.segs.len() {
        if let Some([before, across, after]) = drawn_in(part, p, k) {
            let n = p.outer.segs.len();
            p.outer.segs[(k + n - 1) % n] = before;
            p.outer.segs[k] = across;
            p.outer.segs[(k + 1) % n] = after;
        }
    }
}

/// The notch `k` of `p`'s outline, and the lines before and after it, with the lines carried on
/// into the round piece as far as its axis, or halfway to a bore in it that is wider than the arm.
fn drawn_in(part: &Part, p: &Prism, k: usize) -> Option<[Seg; 3]> {
    let segs = &p.outer.segs;
    let n = segs.len();
    let Seg::Arc { c, r, ccw, .. } = segs[k] else { return None };
    let (Seg::Line { a: a0, b: a1 }, Seg::Line { a: b0, b: b1 }) = (&segs[(k + n - 1) % n], &segs[(k + 1) % n]) else { return None };
    if n < 4 || ccw == (p.outer.signed_area() > 0.0) || !stands_there(part, p, c, r) {
        return None;
    }
    let dot = |u: P2, v: P2| u[0] * v[0] + u[1] * v[1];
    let sub = |u: P2, v: P2| [u[0] - v[0], u[1] - v[1]];
    let unit = |u: P2| Some(dot(u, u).sqrt()).filter(|l| *l > 1e-9).map(|l| [u[0] / l, u[1] / l]);
    // Into the piece along each side, and between the two.
    let (da, db) = (unit(sub(*a1, *a0))?, unit(sub(*b0, *b1))?);
    let into = unit([da[0] + db[0], da[1] + db[1]])?;
    if dot(da, db) < 0.5 {
        return None;
    }
    // Where the two sides, carried on, are at `depth` along `into`, measured from the axis.
    let at = |depth: f64| {
        let on = |q: P2, d: P2| {
            // A side as far out as the piece is wide ends beside its axis already.
            let t = (depth - dot(sub(q, c), into)) / dot(d, into);
            (t > -1e-2).then(|| [q[0] + t.max(0.0) * d[0], q[1] + t.max(0.0) * d[1]])
        };
        let (qa, qb) = (on(*a1, da)?, on(*b0, db)?);
        let inside = |q: P2| dot(sub(q, c), sub(q, c)).sqrt() <= r + 1e-3;
        // The sides don't cross on the way.
        (inside(qa) && inside(qb) && dot(sub(qb, qa), sub(*b0, *a1)) > 0.0).then_some((qa, qb))
    };
    let to = p.to.unwrap_or(p.sketch);
    // Whether the part is solid along both sides down to `depth`, a hair inside them: a side that runs
    // along the piece's own wall is on the STL's surface (decision 556-p21.1).
    let solid = |(qa, qb): (P2, P2)| {
        let Some(u) = unit(sub(qb, qa)) else { return false };
        [(*a1, qa), (*b0, qb)].iter().filter(|(from, end)| dot(sub(*end, *from), sub(*end, *from)).sqrt() > 0.02).all(|(from, end)| {
            [0.25, 0.5, 0.75, 0.98].iter().all(|t| {
                let side = if *from == *a1 { HAIR } else { -HAIR };
                let q = [from[0] + t * (end[0] - from[0]) + side * u[0], from[1] + t * (end[1] - from[1]) + side * u[1]];
                [0.02, 0.5, 0.98].iter().all(|w| part.mesh.contains(p.frame.to3(q, p.sketch + w * (to - p.sketch))))
            })
        })
    };
    let bore = part
        .model
        .faces
        .iter()
        .filter_map(|f| if let Some(Surface::Cylinder { origin, axis, radius }) = &f.surface { Some((origin, axis, *radius)) } else { None })
        .filter(|(o, d, b)| *b < r - 1e-3 && geom::dot(**d, p.frame.normal).abs() > 1.0 - 1e-6 && dot(sub(p.frame.to2(**o), c), sub(p.frame.to2(**o), c)).sqrt() < 1e-2)
        .map(|x| x.2)
        .fold(0.0, f64::max);
    // Whether the piece is there across the arm's new end, but for its bore: a spanner's jaws, cut into
    // the piece, leave it solid beside the two sides alone (decision 235-p18.1).
    let across = |(qa, qb): (P2, P2)| {
        let on = [0.1, 0.3, 0.5, 0.7, 0.9].map(|t| [qa[0] + t * (qb[0] - qa[0]), qa[1] + t * (qb[1] - qa[1])]);
        let judged: Vec<bool> = on.into_iter().filter(|q| bore == 0.0 || dot(sub(*q, c), sub(*q, c)).sqrt() > bore + 0.02).map(|q| part.mesh.contains(p.frame.to3(q, 0.5 * (p.sketch + to)))).collect();
        judged.is_empty() || 2 * judged.iter().filter(|x| !**x).count() < judged.len()
    };
    let (qa, qb) = [0.0, -0.5 * (r + bore)].iter().filter_map(|&d| at(d)).find(|&q| solid(q) && across(q))?;
    Some([Seg::Line { a: *a0, b: qa }, Seg::Line { a: qa, b: qb }, Seg::Line { a: qb, b: *b1 }])
}

/// Whether a round solid piece of the part, about `c` with radius `r`, stands at the notch over the
/// whole height of `p`: a round wall that the arm's sides meet at an inside corner.
fn stands_there(part: &Part, p: &Prism, c: P2, r: f64) -> bool {
    let e = p.frame.normal;
    let to = p.to.unwrap_or(p.sketch);
    let (lo, hi) = (p.sketch.min(to), p.sketch.max(to));
    let same = part.same_level();
    (0..part.model.faces.len() as u32).filter(|&f| part.sharp.kept(f)).any(|f| {
        let Some(Surface::Cylinder { origin, axis, radius }) = part.surface(f) else { return false };
        let o = p.frame.to2(*origin);
        let span = part.sharp_span(f, e);
        geom::dot(*axis, e).abs() > 1.0 - 1e-6
            && (radius - r).abs() <= 1e-2
            && (o[0] - c[0]).hypot(o[1] - c[1]) <= 1e-2
            && span.0 <= lo + same
            && span.1 >= hi - same
            && part.sharp.neighbours(f).iter().any(|(_, k)| *k == EdgeKind::Concave)
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::geom::V3;
    use crate::mesh::Mesh;

    /// A lever: a round hub, 28 across, and a round end, 14 across and 80 away, each over its own
    /// heights, joined by an arm that narrows from the hub to the end, from z 6 to 14.
    pub(crate) fn round_lever(hub: [f64; 2], end: [f64; 2]) -> Mesh {
        const N: usize = 16;
        let ring = |cx: f64, r: f64, from: f64, to: f64, n: usize| -> Vec<P2> { (0..=n).map(|i| from + (to - from) * i as f64 / n as f64).map(|t: f64| [cx + r * t.to_radians().cos(), r * t.to_radians().sin()]).collect() };
        // The arm between its two notches, and the rest of each round piece, both turning left.
        let (hub_side, end_side) = (ring(0.0, 14.0, -36.0, 36.0, N), ring(80.0, 7.0, 270.0, 90.0, N));
        let (hub_rest, end_rest) = (ring(0.0, 14.0, 36.0, 324.0, 4 * N), ring(80.0, 7.0, -90.0, 90.0, 2 * N));
        let zs: Vec<f64> = { let mut z = vec![hub[0], hub[1], end[0], end[1], 6.0, 14.0]; z.sort_by(f64::total_cmp); z.dedup(); z };
        let mut soup = crate::stl::Soup::default();
        let at = |q: P2, z: f64| -> V3 { [q[0], q[1], z] };
        let mut wall = |a: P2, b: P2, z: [f64; 2], skip: Option<[f64; 2]>| {
            for w in zs.windows(2).filter(|w| w[0] >= z[0] && w[1] <= z[1] && !skip.is_some_and(|s| w[0] >= s[0] && w[1] <= s[1])) {
                soup.triangles.extend([[at(a, w[0]), at(b, w[0]), at(b, w[1])], [at(a, w[0]), at(b, w[1]), at(a, w[1])]]);
            }
        };
        let arm = [6.0, 14.0];
        for (rest, side, z) in [(&hub_rest, &hub_side, hub), (&end_rest, &end_side.iter().rev().copied().collect(), end)] {
            rest.windows(2).for_each(|w| wall(w[0], w[1], z, None));
            side.windows(2).for_each(|w| wall(w[0], w[1], z, Some(arm)));
        }
        wall(hub_side[0], end_side[0], arm, None);
        wall(end_side[N], hub_side[N], arm, None);
        for i in 0..N {
            let (a, b, c, d) = (hub_side[i], end_side[i], end_side[i + 1], hub_side[i + 1]);
            for t in [[a, b, c], [a, c, d]] {
                soup.triangles.extend([t.map(|q| at(q, 14.0)), [t[2], t[1], t[0]].map(|q| at(q, 6.0))]);
            }
        }
        for (rest, side, z) in [(&hub_rest, &hub_side, hub), (&end_rest, &end_side.iter().rev().copied().collect(), end)] {
            let whole: Vec<P2> = side.iter().chain(&rest[1..rest.len() - 1]).copied().collect();
            for i in 1..whole.len() - 1 {
                let t = [whole[0], whole[i], whole[i + 1]];
                soup.triangles.extend([t.map(|q| at(q, z[1])), [t[2], t[1], t[0]].map(|q| at(q, z[0]))]);
            }
        }
        Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_levers_arm_is_drawn_from_its_hubs_axis_to_its_ends() {
        // Both round pieces stand out above and below the arm; then the arm is flush with them
        // below; then the end stands out above and the hub below.
        for (hub, end) in [([0.0, 20.0], [3.0, 17.0]), ([6.0, 26.0], [6.0, 18.0]), ([0.0, 14.0], [6.0, 26.0])] {
            let mesh = round_lever(hub, end);
            assert!(mesh.stats().closed(), "{:?}", mesh.stats());
            let (tree, off, _) = crate::assemble::search::search_tree(&mesh, 0.05, u64::MAX, crate::assemble::search::WORK, "Lever");
            let made: Vec<&String> = tree.program.features.iter().map(|f| &f.id).collect();
            assert!(off <= 1e-3 && tree.gaps.is_empty() && made.len() == 3, "{hub:?} {end:?} {off} {made:?}");
        }
    }

    /// The corner of the arm's side and the end's wall is found 0.03 mm before the end's axis.
    #[test]
    fn an_arm_whose_side_stops_short_of_the_axis_is_drawn_into_its_end() {
        let mesh = round_lever([0.0, 20.0], [3.0, 17.0]);
        let (tree, model, cands) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Lever");
        assert!(!tree.program.features.is_empty());
        let (blends, tol) = (crate::blends::blends(&mesh, &model), 0.05);
        let sharp = crate::sharp::sharp(&model, &blends, tol);
        let part = Part::new(&mesh, &model, &sharp, &blends, tol);
        let mut arm = cands.into_iter().find(|c| matches!(&c.shape, Shape::Prism(p) if c.kind == Kind::Prism && p.outer.segs.len() == 4)).expect("the arm");
        let Shape::Prism(p) = &mut arm.shape else { unreachable!() };
        let near = |q: P2| (q[0] - 80.0).abs() < 1e-6 && q[1].abs() > 6.9;
        let k = p.outer.segs.iter().position(|s| near(s.start()) && near(s.end())).expect("its end at the axis");
        let n = p.outer.segs.len();
        let (a, b) = (p.outer.segs[k].start(), p.outer.segs[k].end());
        let back = |q: P2| [79.97, q[1] * (1.0 + 0.03 * 0.0247 / 7.0)];
        let (a, b) = (back(a), back(b));
        if let Seg::Line { b: e, .. } = &mut p.outer.segs[(k + n - 1) % n] { *e = a }
        if let Seg::Line { a: e, .. } = &mut p.outer.segs[(k + 1) % n] { *e = b }
        p.outer.segs[k] = Seg::Arc { c: [80.0, 0.0], r: 7.0, a, b, ccw: p.outer.signed_area() < 0.0 };
        into_hubs(&part, &mut arm);
        let Shape::Prism(p) = &arm.shape else { unreachable!() };
        assert!(matches!(&p.outer.segs[k], Seg::Line { a, b } if (a[0] - 80.0).abs() < 1e-6 && (b[0] - 80.0).abs() < 1e-6), "{:?}", p.outer.segs);
    }

    #[test]
    fn an_arm_is_not_drawn_into_the_jaws_of_its_head() {
        // A head of 30, 10 thick, with a square opening of 13 about its axis and a mouth out of it on
        // the far side, and an arm 15 wide and 6 thick: solid beside the opening, along both sides.
        let at = |j: usize, r: f64| { let t = (5.0 * j as f64).to_radians(); [r * t.cos(), r * t.sin()] };
        let square = |j: usize| { let t = (5.0 * j as f64).to_radians(); at(j, 6.5 / t.cos().abs().max(t.sin().abs())) };
        let mut cells: Vec<([P2; 4], [f64; 2])> = (0..72).filter(|j| !(32..40).contains(j)).map(|j| ([square(j), at(j, 15.0), at(j + 1, 15.0), square(j + 1)], [0.0, 10.0])).collect();
        cells.extend((66..78).map(|j| ([at(j, 15.0), [60.0, at(j, 15.0)[1]], [60.0, at(j + 1, 15.0)[1]], at(j + 1, 15.0)], [2.0, 8.0])));
        let mesh = crate::recognise::tests::stepped(&cells);
        let read = crate::assemble::Reading::new(&mesh, 0.05, u64::MAX);
        let ends: Vec<f64> = read.candidates.iter().filter_map(|c| match &c.shape {
            Shape::Prism(p) if c.kind == Kind::Prism && p.sketch.min(p.to?) > 1.0 && p.frame.normal[2].abs() > 0.99 => Some(crate::recognise::tests::bounds(&p.outer)[0]),
            _ => None,
        }).collect();
        assert!(!ends.is_empty() && ends.iter().all(|x| (x - 7.5).abs() < 0.01), "{ends:?}");
    }
}
