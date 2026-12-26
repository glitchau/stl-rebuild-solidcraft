//! A step rounded over its whole height (decision 9-p16d.1).
//!
//! A post stands out of a wall by as much as the round between them is wide, so the round takes up
//! the whole side of the post: the side's own plane is gone, and neither a fillet nor the post's
//! outline has two walls to be read from. The corner is filled by a boss with the round in its
//! outline, drawn on along the wall and the post so that it overlaps both.

use crate::geom::{self, V3};
use crate::profile::{self, Loop, P2, Seg};
use crate::surface::Surface;

use super::{Candidate, Frame, Kind, Part, Prism, Shape, WALL_SIN};

/// How much of the boss has to lie in the part: a hole through the post may take some of it.
const MOST: f64 = 0.9;

/// The bosses that fill the part's fully rounded steps, but not a step whose sharp corner one of
/// `known` makes: that one is rounded by a fillet (decision 9-p21.23).
pub fn coves(part: &Part, known: &[Candidate]) -> Vec<Candidate> {
    (0..part.model.faces.len() as u32).filter(|&f| part.sharp.kept(f)).filter_map(|f| cove(part, f, known)).collect()
}

/// Whether the solid prism `c` has a side square to `on` through `q`: the wall a round took up.
fn walls_at(c: &Candidate, q: V3, on: V3, tol: f64) -> bool {
    let Shape::Prism(p) = &c.shape else { return false };
    let Some(to) = p.to.filter(|_| p.adds) else { return false };
    let level = p.frame.level(q);
    if level < p.sketch.min(to) - tol || level > p.sketch.max(to) + tol {
        return false;
    }
    let (at, tip) = (p.frame.to2(q), p.frame.to2(geom::add(q, on)));
    let n = [tip[0] - at[0], tip[1] - at[1]];
    p.outer.segs.iter().any(|s| {
        let Seg::Line { a, b } = s else { return false };
        let (d, w) = ([b[0] - a[0], b[1] - a[1]], [at[0] - a[0], at[1] - a[1]]);
        let long = d[0].hypot(d[1]).max(1e-12);
        let (t, off) = ((w[0] * d[0] + w[1] * d[1]) / long, (w[0] * d[1] - w[1] * d[0]) / long);
        n[0].hypot(n[1]) >= super::CAP_COS && (n[0] * d[0] + n[1] * d[1]).abs() / long <= WALL_SIN && off.abs() <= tol && t >= -tol && t <= long + tol
    })
}

fn cove(part: &Part, f: u32, known: &[Candidate]) -> Option<Candidate> {
    let tol = part.tol.max(1e-3);
    let Some(Surface::Cylinder { origin, axis, radius }) = part.surface(f) else { return None };
    let frame = Frame::along(*axis);
    let r = profile::snap(*radius, tol);
    if r < 4.0 * tol {
        return None;
    }
    let from_axis = |p: V3| {
        let w = geom::sub(p, *origin);
        geom::sub(w, geom::scale(*axis, geom::dot(w, *axis)))
    };
    // A quarter turn, hollow: the material lies away from the axis.
    let mid = geom::unit(part.verts[f as usize].iter().fold([0.0; 3], |s, p| geom::add(s, from_axis(*p))))?;
    if geom::dot(part.outward[f as usize], mid) > -0.8 {
        return None;
    }
    let plane = |g: u32| if let Some(Surface::Plane { point, .. }) = part.surface(g) { Some((*point, part.outward[g as usize])) } else { None };
    let faces = 0..part.model.faces.len() as u32;
    // The wall it runs into, `out` of the part, and the post's outer side, which faces the same way
    // and lies at the round's middle: the post stands out by the round's radius.
    let (wall, out) = part.model.loops.get(f as usize)?.iter().flat_map(|l| &l.edges).find_map(|x| {
        let (p, n) = plane(x.other).filter(|_| part.sharp.kept(x.other))?;
        (geom::dot(n, *axis).abs() <= WALL_SIN && (geom::dot(from_axis(p), n) + r).abs() <= tol).then_some((x.other, n))
    })?;
    // From the wall along to the post.
    let on = geom::unit(geom::sub(mid, geom::scale(out, geom::dot(mid, out))))?;
    let (lo, hi) = part.sharp_span(f, frame.normal);
    let ends = |g: u32| part.verts[g as usize].iter().any(|p| geom::norm(geom::sub(from_axis(*p), geom::scale(on, r))) <= 0.5 * r);
    faces.clone().filter(|&g| g != wall && part.sharp.kept(g)).find(|&g| plane(g).is_some_and(|(p, n)| geom::dot(n, out) >= super::CAP_COS && geom::dot(from_axis(p), out).abs() <= tol) && ends(g))?;
    if part.verts[f as usize].iter().any(|p| {
        let w = from_axis(*p);
        geom::dot(w, out) > tol || geom::dot(w, on) < -tol
    }) {
        return None;
    }
    let at = |a: f64, b: f64| geom::add(*origin, geom::add(geom::scale(out, a * r), geom::scale(on, b * r)));
    let sharp = at(-1.0, 1.0);
    let sharp = geom::add(sharp, geom::scale(frame.normal, 0.5 * (lo + hi) - geom::dot(sharp, frame.normal)));
    if part.blends.deep.iter().any(|b| b.face == f) && known.iter().any(|c| walls_at(c, sharp, on, tol)) {
        return None;
    }
    let solid = |more: f64| {
        let (mut held, mut all) = (0, 0);
        for level in [0.1, 0.3, 0.5, 0.7, 0.9] {
            for i in 0..9 {
                for j in 0..9 {
                    let (a, b) = (-(1.0 + more) * (f64::from(i) + 0.5) / 9.0, (1.0 + more) * (f64::from(j) + 0.5) / 9.0);
                    if a.hypot(b) * r <= r + tol {
                        continue;
                    }
                    let q = at(a, b);
                    let q = geom::add(q, geom::scale(frame.normal, lo + level * (hi - lo) - geom::dot(q, frame.normal)));
                    all += 1;
                    held += usize::from(part.mesh.contains(q));
                }
            }
        }
        f64::from(held as u32) >= MOST * f64::from(all)
    };
    let more = [0.5, 0.25].into_iter().find(|m| solid(*m))?;
    let p = |a: f64, b: f64| -> P2 { frame.to2(at(a, b)) };
    let (foot, tip) = (p(-1.0, 0.0), p(0.0, 1.0));
    let corners = [tip, p(0.0, 1.0 + more), p(-1.0 - more, 1.0 + more), p(-1.0 - more, 0.0), foot];
    let c = p(0.0, 0.0);
    let turn = (foot[0] - c[0]) * (tip[1] - c[1]) - (foot[1] - c[1]) * (tip[0] - c[0]);
    let mut segs = vec![Seg::Arc { c, r, a: foot, b: tip, ccw: turn > 0.0 }];
    segs.extend(corners.windows(2).map(|w| Seg::Line { a: w[0], b: w[1] }));
    Some(Candidate {
        kind: Kind::Boss,
        shape: Shape::Prism(Prism { frame, outer: Loop { segs }, islands: Vec::new(), sketch: lo, to: Some(hi), towards: 1.0, adds: true, face_point: None, taper: 0.0, draft: None }),
        faces: vec![f],
        walls: Vec::new(),
        needs: vec![wall],
        short: Vec::new(),
        confidence: 0.9,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Mesh;
    use crate::stl::Soup;

    /// A wall 4 thick and 20 long with a post on its end that stands 4 further out, 10 high. A round
    /// of radius `r` between the two, about the middle (4 + r, 12 - r).
    fn stepped(r: f64) -> Mesh {
        let mut ps = vec![[0.0, 0.0], [4.0, 0.0]];
        ps.extend((0..=12).map(|k| {
            let a = std::f64::consts::PI - std::f64::consts::FRAC_PI_2 * f64::from(k) / 12.0;
            [4.0 + r + r * a.cos(), 12.0 - r + r * a.sin()]
        }));
        if r < 4.0 {
            ps.push([8.0, 12.0]);
        }
        ps.extend([[8.0, 20.0], [0.0, 20.0]]);
        let mut soup = Soup::default();
        let at = |p: [f64; 2], z: f64| [p[0], p[1], z];
        for (k, &a) in ps.iter().enumerate() {
            let b = ps[(k + 1) % ps.len()];
            soup.triangles.extend([[at(a, 0.0), at(b, 0.0), at(b, 10.0)], [at(a, 0.0), at(b, 10.0), at(a, 10.0)]]);
            soup.triangles.extend([[at(a, 10.0), at(b, 10.0), [3.0, 15.0, 10.0]], [at(b, 0.0), at(a, 0.0), [3.0, 15.0, 0.0]]]);
        }
        Mesh::weld(&soup, 1e-9)
    }

    fn found(mesh: &Mesh) -> Vec<Candidate> {
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let model = crate::faces::faces_within(mesh, u64::MAX);
        let blends = crate::blends::blends(mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        coves(&Part::new(mesh, &model, &sharp, &blends, 0.05), &[])
    }

    #[test]
    fn a_step_rounded_over_its_whole_height_is_filled_by_a_boss() {
        let all = found(&stepped(4.0));
        let [c] = &all[..] else { panic!("{} coves", all.len()) };
        let Shape::Prism(p) = &c.shape else { panic!("{:?}", c.shape) };
        assert!(p.adds && p.to.is_some_and(|t| ((t - p.sketch).abs() - 10.0).abs() < 1e-6));
        // 6 by 6 with a quarter of a disc of radius 4 out of its corner.
        assert!((p.outer.area() - (36.0 - 4.0 * std::f64::consts::PI)).abs() < 0.05, "{}", p.outer.area());
        assert!(crate::recognise::trace::valid(&p.outer, 0.05), "{:?}", p.outer);
    }

    #[test]
    fn a_round_with_some_of_the_side_left_is_a_fillet() {
        assert!(found(&stepped(2.5)).is_empty());
    }
}
