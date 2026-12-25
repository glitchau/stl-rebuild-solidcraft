//! A turned body cut off at a slant (issue #235, part 12): a funnel's spout, a scarfed pipe. The
//! walls that run into the slanted end meet no face that turns with them, so the profile stays open
//! there and the whole body is lost with it. Here the body is turned on to the slant's farthest
//! point, square, and what is past the slant is a cut of its own.

use crate::faces::EdgeKind;
use crate::geom::{self, V3};
use crate::profile::{Loop, Seg};
use crate::surface::Surface;

use super::revolve::{axes, revolve_of};
use super::{Candidate, Frame, Kind, Part, Prism, Shape};

/// The flattest and the steepest slant (the angle between the face and a square end, degrees):
/// less is a square end, more is a side.
const SLANT: std::ops::RangeInclusive<f64> = 1.0..=75.0;

/// The slanted cuts across turned bodies, and those bodies where nothing else closes their profile.
pub fn slanted(part: &Part) -> Vec<Candidate> {
    let mut out = Vec::new();
    for (o, d, _) in axes(part).into_iter().take(3) {
        for f in 0..part.model.faces.len() as u32 {
            let Some((up, radius)) = across(part, f, o, d) else { continue };
            let Some(cut) = cut(part, f, o, up, radius) else { continue };
            out.push(cut);
            if crate::turn_faces::half_profile(part.mesh, part.model, o, d, part.tol).is_ok() {
                continue;
            }
            let root = part.span(f, up).0 - geom::dot(o, up);
            if let Ok(half) = crate::turn_faces::branch_profile(part.mesh, part.model, o, up, part.tol, root) {
                out.extend(revolve_of(part, o, up, &half));
            }
        }
    }
    out
}

/// When flat face `f` ends a body that turns about the axis through `o` along `d` at a slant: the
/// way along the axis into the body, and the radius of the largest wall that runs into it.
fn across(part: &Part, f: u32, o: V3, d: V3) -> Option<(V3, f64)> {
    if !part.sharp.kept(f) || !matches!(part.surface(f), Some(Surface::Plane { .. })) {
        return None;
    }
    let out = *part.outward.get(f as usize)?;
    let along = geom::dot(out, d);
    if !SLANT.contains(&along.abs().min(1.0).acos().to_degrees()) {
        return None;
    }
    let loops = part.sharp.loops.get(f as usize)?;
    if loops.iter().flat_map(|l| &l.edges).any(|x| x.kind != EdgeKind::Convex) {
        return None;
    }
    // Its outline is on one wall round the axis, right round.
    let mut radius: f64 = 0.0;
    for x in &loops.iter().find(|l| l.outer)?.edges {
        match part.surface(x.other)? {
            Surface::Cylinder { origin, axis, radius: r } if geom::dot(*axis, d).abs() >= super::CAP_COS && off(*origin, o, d) <= part.tol => radius = radius.max(*r),
            _ => return None,
        }
    }
    (radius > 0.0).then_some((geom::scale(d, -along.signum()), radius))
}

/// How far `p` is from the axis through `o` along `d`.
fn off(p: V3, o: V3, d: V3) -> f64 {
    let w = geom::sub(p, o);
    geom::norm(geom::sub(w, geom::scale(d, geom::dot(w, d))))
}

/// What lies past face `f`, as a cut right across a body of `radius`, drawn from its side.
fn cut(part: &Part, f: u32, o: V3, up: V3, radius: f64) -> Option<Candidate> {
    let out = *part.outward.get(f as usize)?;
    // The way the slant looks, square to the axis; the sketch holds it and the axis.
    let side = geom::unit(geom::sub(out, geom::scale(up, geom::dot(out, up))))?;
    let n = geom::cross(side, up);
    let axis = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].into_iter().find(|w| geom::dot(*w, n).abs() >= super::CAP_COS);
    let frame = Frame::along(axis.unwrap_or(n));
    let past = super::flat::past(radius);
    let w = radius + past;
    let level = part.verts.get(f as usize)?.first().map(|p| geom::dot(geom::sub(*p, o), out))?;
    // Nothing of the part may be where the cut goes.
    let beyond = |p: &V3| {
        let q = geom::sub(*p, o);
        geom::dot(q, out) > level + part.tol && geom::dot(q, side).abs() <= w && geom::dot(q, n).abs() <= w
    };
    if part.mesh.vertices.iter().any(beyond) {
        return None;
    }
    // The slant's height along the axis at `s` to its side.
    let at = |s: f64| (level - s * geom::dot(out, side)) / geom::dot(out, up);
    let low = at(-w).min(at(w)) - past;
    let q = [(-w, at(-w)), (w, at(w)), (w, low), (-w, low)].map(|(s, h)| frame.to2(geom::add(o, geom::add(geom::scale(side, s), geom::scale(up, h)))));
    let segs = (0..4).map(|i| Seg::Line { a: q[i], b: q[(i + 1) % 4] }).collect();
    let middle = frame.level(o);
    Some(Candidate {
        kind: Kind::Step,
        shape: Shape::Prism(Prism { frame, outer: Loop { segs }, islands: Vec::new(), sketch: middle - w, to: Some(middle + w), towards: 1.0, adds: false, face_point: None, taper: 0.0, draft: None }),
        faces: vec![f],
        walls: Vec::new(),
        needs: Vec::new(),
        short: Vec::new(),
        confidence: 0.9,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A turned body with profile `rh` (a closed loop, counter-clockwise in radius and height),
    /// the points at height 0 moved down onto a plane that slopes `slope` across x.
    fn body(rh: &[[f64; 2]], slope: f64) -> crate::mesh::Mesh {
        const N: usize = 72;
        let at = |j: usize, p: [f64; 2]| -> V3 {
            let a = std::f64::consts::TAU * (j % N) as f64 / N as f64;
            let (x, y) = (p[0] * a.cos(), p[0] * a.sin());
            [x, y, if p[1] == 0.0 { slope * x } else { p[1] }]
        };
        let mut soup = crate::stl::Soup::default();
        for j in 0..N {
            for i in 0..rh.len() {
                let (p, q) = (rh[i], rh[(i + 1) % rh.len()]);
                let (a, b, c, d) = (at(j, p), at(j + 1, p), at(j + 1, q), at(j, q));
                soup.triangles.extend([[a, b, c], [a, c, d]]);
            }
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    fn tree(mesh: &crate::mesh::Mesh) -> (f64, usize, Vec<String>) {
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (t, off, _) = crate::assemble::search::search_tree(mesh, 0.05, u64::MAX, crate::assemble::search::WORK, "Body");
        (off, t.gaps.len(), t.kinds.iter().map(|k| k.1.to_string()).collect())
    }

    #[test]
    fn a_funnel_with_a_slanted_spout_is_a_revolve_and_a_cut() {
        let (off, gaps, kinds) = tree(&body(&[[5.0, 0.0], [7.0, 0.0], [7.0, 25.0], [40.0, 58.0], [40.0, 63.0], [38.0, 63.0], [38.0, 58.83], [5.0, 25.83]], 0.45));
        assert!(off < 0.01 && gaps == 0, "{off} {gaps} {kinds:?}");
        assert_eq!(kinds, ["revolve", "cut"]);
    }

    #[test]
    fn a_pipe_cut_off_at_a_slant_is_whole_but_for_a_cut() {
        let (off, gaps, kinds) = tree(&body(&[[8.0, 0.0], [10.0, 0.0], [10.0, 40.0], [8.0, 40.0]], 0.5));
        assert!(off < 0.01 && gaps == 0, "{off} {gaps} {kinds:?}");
        assert!(kinds.len() <= 3 && kinds.iter().filter(|k| *k == "cut").count() == 1, "{kinds:?}");
    }

    #[test]
    fn a_square_end_is_no_slant() {
        let mesh = body(&[[5.0, 0.0], [7.0, 0.0], [7.0, 25.0], [40.0, 58.0], [40.0, 63.0], [38.0, 63.0], [38.0, 58.83], [5.0, 25.83]], 0.0);
        let model = crate::faces::faces_within(&mesh, u64::MAX);
        let blends = crate::blends::blends(&mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        assert!(slanted(&Part::new(&mesh, &model, &sharp, &blends, 0.05)).is_empty());
    }
}
