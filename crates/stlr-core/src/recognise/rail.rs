//! Round bars that run between two walls (T6, decision 9-p11.1): the rails across golden
//! rail-frame's channel. A boss is read from its flat end ([`super::extrude`]), and a bar whose ends
//! are inside the walls, or flush with their far sides, shows none of its own.

use crate::faces::EdgeKind;
use crate::geom;
use crate::profile::{Loop, Seg};
use crate::surface::Surface;

use super::{Candidate, Frame, Kind, Part, Prism, Shape, WallSpan};

/// The widest part of a turn a whole bar may show no vertex in: a coarse STL's six sides.
const GAP: f64 = std::f64::consts::FRAC_PI_3 + 1e-3;

/// Every bar, each an extruded circle joined to the walls at its ends.
pub fn rails(part: &Part) -> Vec<Candidate> {
    let mut out: Vec<Candidate> = Vec::new();
    for f in 0..part.model.faces.len() as u32 {
        if !out.iter().any(|c| c.faces.contains(&f)) {
            out.extend(rail(part, f));
        }
    }
    out
}

/// Whether `c` is an extrude along one of the bars with a part of the bar's circle in its outline: a
/// wall seen from the side, with the tops of the rails that end on it. It would explain the bar,
/// and draw only a piece of it (decision 9-p11.1).
pub fn traces(c: &Candidate, rails: &[Candidate], tol: f64) -> bool {
    let Shape::Prism(p) = &c.shape else { return false };
    rails.iter().any(|r| {
        let Shape::Prism(bar) = &r.shape else { return false };
        let [Seg::Circle { c: o, r: radius }] = bar.outer.segs.as_slice() else { return false };
        let o = p.frame.to2(bar.frame.to3(*o, bar.sketch));
        let on = |s: &Seg| matches!(s, Seg::Arc { c, r, .. } if (c[0] - o[0]).hypot(c[1] - o[1]) <= tol && (r - radius).abs() <= tol);
        geom::dot(p.frame.normal, bar.frame.normal).abs() >= super::CAP_COS && p.outer.segs.iter().any(on)
    })
}

/// Adds to the walls of extrude `c` the pieces that the features with the faces `by` cut them into:
/// a rail across the top of a wall, or a slot across a ridge, leaves that top as several faces, and
/// the outline that draws one draws them all.
pub fn split_walls(part: &Part, c: &mut Candidate, by: &[u32]) {
    let Shape::Prism(p) = &c.shape else { return };
    let Some(to) = p.to.filter(|_| p.adds && p.taper == 0.0 && p.draft.is_none()) else { return };
    let (d, lo, hi) = (p.frame.normal, p.sketch.min(to), p.sketch.max(to));
    // On one of the outline's straight sides.
    let drawn = |v: &geom::V3| {
        let q = p.frame.to2(*v);
        p.outer.segs.iter().any(|s| {
            let Seg::Line { a, b } = s else { return false };
            let (u, w) = ([b[0] - a[0], b[1] - a[1]], [q[0] - a[0], q[1] - a[1]]);
            let t = ((u[0] * w[0] + u[1] * w[1]) / (u[0] * u[0] + u[1] * u[1]).max(1e-12)).clamp(0.0, 1.0);
            (w[0] - t * u[0]).hypot(w[1] - t * u[1]) <= part.tol
        })
    };
    let mut more: Vec<WallSpan> = Vec::new();
    for g in by.iter().flat_map(|&f| part.sharp.neighbours(f)).map(|x| x.0) {
        let known = c.faces.contains(&g) || c.walls.iter().chain(&more).any(|w| w.face == g);
        let faces_as = |w: u32| part.one_surface(w, g) && geom::dot(part.outward[w as usize], part.outward[g as usize]) > 0.0;
        if known || !part.sharp.kept(g) || !part.is_wall(g, d) || !c.walls.iter().any(|w| faces_as(w.face)) || !part.verts[g as usize].iter().all(drawn) {
            continue;
        }
        let (a, b) = part.sharp_span(g, d);
        if b.min(hi) > a.max(lo) {
            more.push(WallSpan { face: g, dir: d, lo: a.max(lo), hi: b.min(hi) });
        }
    }
    c.walls.extend(more);
}

/// The bar whose side is face `f`, with the other pieces of that side.
fn rail(part: &Part, f: u32) -> Option<Candidate> {
    if !part.sharp.kept(f) {
        return None;
    }
    let Surface::Cylinder { origin, axis, radius } = part.surface(f)? else { return None };
    let frame = Frame::along(*axis);
    let d = frame.normal;
    let c = frame.to2(*origin);
    // The material is inside it.
    let from = |p: geom::V3| {
        let q = frame.to2(p);
        [q[0] - c[0], q[1] - c[1]]
    };
    let solid = |g: u32| {
        part.model.faces[g as usize].triangles.first().is_some_and(|&t| {
            let (Some([a, _, _]), Some((n, _))) = (part.mesh.corners(t as usize), part.mesh.normal_area(t as usize)) else { return false };
            let (r, n) = (from(a), [geom::dot(n, frame.x), geom::dot(n, frame.y)]);
            r[0] * n[0] + r[1] * n[1] > 0.0
        })
    };
    let faces: Vec<u32> = (0..part.model.faces.len() as u32).filter(|&g| part.sharp.kept(g) && part.one_surface(f, g) && solid(g)).collect();
    if !faces.contains(&f) {
        return None;
    }
    // Whole all round: the round top of a rib between two walls is no bar.
    let mut turns: Vec<f64> = faces.iter().flat_map(|&g| &part.verts[g as usize]).map(|p| from(*p)).map(|q| q[1].atan2(q[0])).collect();
    turns.sort_by(f64::total_cmp);
    let around = turns.first()? + std::f64::consts::TAU - turns.last()?;
    if turns.windows(2).map(|w| w[1] - w[0]).fold(around, f64::max) > GAP {
        return None;
    }
    // The walls it runs into: one faces along the axis, and one further on faces back.
    let walls: Vec<(u32, f64)> = faces
        .iter()
        .flat_map(|&g| part.sharp.neighbours(g))
        .filter(|(_, k)| *k == EdgeKind::Concave)
        .filter_map(|(w, _)| part.cap_side(w, d).map(|s| (w, s)))
        .collect();
    let at = |s: f64| walls.iter().filter(move |w| w.1 == s).map(|w| part.level(w.0, d));
    let (near, far) = (at(1.0).fold(f64::NEG_INFINITY, f64::max), at(-1.0).fold(f64::INFINITY, f64::min));
    if !near.is_finite() || !far.is_finite() || far - near <= part.tol {
        return None;
    }
    let (lo, hi) = faces.iter().map(|&g| part.sharp_span(g, d)).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), (x, y)| (a.min(x), b.max(y)));
    let mut needs: Vec<u32> = walls.iter().map(|w| w.0).collect();
    needs.sort_unstable();
    needs.dedup();
    let outer = Loop { segs: vec![Seg::Circle { c, r: *radius }] };
    Some(Candidate {
        kind: Kind::Boss,
        shape: Shape::Prism(Prism { frame, outer, islands: Vec::new(), sketch: lo, to: Some(hi), towards: 1.0, adds: true, face_point: None, taper: 0.0, draft: None }),
        faces,
        walls: Vec::new(),
        needs,
        short: Vec::new(),
        confidence: 0.9,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::V3;

    /// Two plates 40 x 40, x 0 to 4 and 56 to 60, and between them a bar of radius 3: whole, or
    /// (`half`) the round top of a rib with straight sides that goes down to 10 below its middle.
    fn plates(half: bool) -> crate::mesh::Mesh {
        const N: usize = 32;
        let turn = |j: usize| std::f64::consts::TAU * (j % N) as f64 / N as f64;
        let bar = |j: usize, x: f64| {
            let (y, z) = (3.0 * turn(j).cos(), 3.0 * turn(j).sin());
            let z = if !half || j % N <= N / 2 { z } else { -10.0 };
            [x, y, z]
        };
        // The plate's edge, straight out from the middle.
        let edge = |j: usize, x: f64| {
            let (y, z) = (turn(j).cos(), turn(j).sin());
            let s = 20.0 / y.abs().max(z.abs());
            [x, s * y, s * z]
        };
        let mut soup = crate::stl::Soup::default();
        for j in 0..N {
            let i = j + 1;
            let mut quad = |p: V3, q: V3, r: V3, s: V3| soup.triangles.extend([[p, q, r], [p, r, s]]);
            quad(bar(j, 4.0), bar(i, 4.0), bar(i, 56.0), bar(j, 56.0));
            quad(bar(j, 4.0), edge(j, 4.0), edge(i, 4.0), bar(i, 4.0));
            quad(bar(i, 56.0), edge(i, 56.0), edge(j, 56.0), bar(j, 56.0));
            for (a, b) in [(0.0, 4.0), (56.0, 60.0)] {
                quad(edge(j, a), edge(i, a), edge(i, b), edge(j, b));
            }
            soup.triangles.push([[0.0; 3], edge(i, 0.0), edge(j, 0.0)]);
            soup.triangles.push([[60.0, 0.0, 0.0], edge(j, 60.0), edge(i, 60.0)]);
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    fn rails_of(mesh: &crate::mesh::Mesh) -> Vec<Candidate> {
        let (_, model, _) = crate::assemble::tree_and_candidates(mesh, 0.05, u64::MAX, "Rack");
        let blends = crate::blends::blends(mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        rails(&Part::new(mesh, &model, &sharp, &blends, 0.05))
    }

    #[test]
    fn a_round_bar_between_two_walls_is_one_extrude() {
        let mesh = plates(false);
        assert!(mesh.stats().closed() && mesh.stats().volume > 0.0, "{:?}", mesh.stats());
        let found = rails_of(&mesh);
        let [Candidate { shape: Shape::Prism(p), needs, .. }] = found.as_slice() else { panic!("{found:?}") };
        assert!(p.adds && (p.sketch - 4.0).abs() < 1e-6 && p.to.is_some_and(|t| (t - 56.0).abs() < 1e-6), "{p:?}");
        assert!(matches!(p.outer.segs.as_slice(), [Seg::Circle { c, r }] if c[0].hypot(c[1]) < 1e-3 && (r - 3.0).abs() < 1e-3), "{p:?}");
        assert_eq!(needs.len(), 2);
    }

    #[test]
    fn the_round_top_of_a_rib_between_two_walls_is_no_bar() {
        let mesh = plates(true);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        assert!(rails_of(&mesh).is_empty());
    }
}
