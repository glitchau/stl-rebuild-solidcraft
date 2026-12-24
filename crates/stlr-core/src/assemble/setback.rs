//! Setback corners: where three or more fillets of one feature stop short of the vertex their
//! edges meet at, and a smooth patch closes the corner (decision 9-p13.1). The fillet feature
//! makes the patches itself, from each corner's vertex and one distance along the edges.

use super::{add_param, round6};
use crate::blends::Setback;
use crate::faces::EdgeKind;
use crate::geom::{self, V3};
use crate::profile;
use crate::program::{self, Corner, Fillet, Parameter, Size, Unit};
use crate::recognise::Part;
use crate::surface::Surface;

/// The setback corners whose every fillet is one of `members`: a patch needs all its edges in
/// one feature.
pub(super) fn corners<'a>(part: &'a Part, members: &[usize]) -> Vec<&'a Setback> {
    part.blends.setbacks.iter().filter(|s| s.blends.iter().all(|b| members.contains(b))).collect()
}

/// How far the patch of `s` reaches from its vertex: to the ends of its fillets, `r` across from
/// their edges.
pub(crate) fn reach(distance: f64, r: f64) -> f64 {
    distance.hypot(r)
}

/// The one distance `corners` are set back by: the furthest the STL shows. Near its seam a patch is
/// all but the fillet's cylinder, which can only read longer than it is, never shorter.
fn distance(corners: &[&Setback]) -> Option<f64> {
    corners.iter().map(|s| s.distance).reduce(f64::max).map(|far| profile::snap(far, (0.05 * far).max(0.005)))
}

/// The faces of `corners`' patches: those left out of the sharp body, and curved scraps with no
/// sharp edge, that lie wholly within a patch's reach of its vertex.
pub(super) fn patches(part: &Part, corners: &[&Setback], r: f64, tol: f64) -> Vec<u32> {
    let Some(reach) = distance(corners).map(|d| reach(d, r) + tol) else { return Vec::new() };
    let near = |v: &V3| corners.iter().any(|s| geom::norm(geom::sub(*v, s.vertex)) <= reach);
    let smooth = |f: usize| {
        !matches!(part.model.faces[f].surface, Some(Surface::Plane { .. })) && part.model.loops.get(f).is_some_and(|ls| ls.iter().flat_map(|l| l.edges.iter()).all(|e| e.kind == EdgeKind::Tangent))
    };
    (0..part.verts.len()).filter(|&f| part.sharp.blend_of[f].is_none() && !part.verts[f].is_empty() && part.verts[f].iter().all(near) && (!part.sharp.kept(f as u32) || smooth(f))).map(|f| f as u32).collect()
}

/// Sets `fl`, fillet `k`, back at `corners`, all by one named distance.
pub(super) fn set_back(fl: &mut Fillet, corners: &[&Setback], k: usize, params: &mut Vec<Parameter>) {
    let Some(far) = distance(corners) else { return };
    let name = add_param(params, format!("fillet_{k}_setback"), far, "fillet.setback", Unit::Mm);
    fl.corner = Some(Corner::G2);
    fl.setbacks = corners.iter().map(|s| program::Setback { vertex: s.vertex.map(round6), distance: Size::Expr(name.clone()) }).collect();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program::Op;

    /// A block with the three edges at the origin rounded by `r` and that corner set back by `d`:
    /// a smooth patch from the rounds' ends to a point on the corner's diagonal. `arc`, `side` and
    /// `rings`: how many facets round a round, along a patch's side and in to its middle.
    fn block(size: V3, r: f64, d: f64, [arc, side, rings]: [usize; 3]) -> crate::mesh::Mesh {
        let mut soup = crate::stl::Soup::default();
        let mid = geom::scale(size, 0.5);
        // The block is convex: a triangle faces away from its middle.
        let mut tri = |t: [V3; 3]| {
            let n = geom::cross(geom::sub(t[1], t[0]), geom::sub(t[2], t[0]));
            if geom::norm(n) > 1e-9 {
                soup.triangles.push(if geom::dot(n, geom::sub(t[0], mid)) > 0.0 { t } else { [t[0], t[2], t[1]] });
            }
        };
        let share = |i: usize, n: usize| i as f64 / n as f64;
        // A round's profile, as distances in from its two faces.
        let round: Vec<[f64; 2]> = (0..=arc).map(|i| (std::f64::consts::FRAC_PI_2 * share(i, arc)).sin_cos()).map(|(s, c)| [r * (1.0 - c), r * (1.0 - s)]).collect();
        // The patch's rim, and with each point the one its curve to the middle leaves towards.
        let mut rim: Vec<(V3, V3)> = Vec::new();
        for x in 0..3 {
            let (y, z) = ((x + 1) % 3, (x + 2) % 3);
            let at = |a: f64, b: f64, c: f64| {
                let mut p = [0.0; 3];
                (p[x], p[y], p[z]) = (a, b, c);
                p
            };
            rim.extend(round[..arc].iter().map(|&[u, v]| (at(d, u, v), at(2.0 * r - u - v, u, v))));
            rim.extend((0..side).map(|i| (at(d + (r - d) * share(i, side), r + (d - r) * share(i, side), 0.0), at(r, r, 0.0))));
            // The round along x, from the patch to the block's far end.
            for w in round.windows(2) {
                let [a, b] = [w[0], w[1]];
                tri([at(d, a[0], a[1]), at(d, b[0], b[1]), at(size[x], b[0], b[1])]);
                tri([at(d, a[0], a[1]), at(size[x], b[0], b[1]), at(size[x], a[0], a[1])]);
            }
            // The two faces square to x: the one at 0, cut by the patch, and the far one.
            let mut near: Vec<V3> = vec![at(0.0, size[y], r)];
            near.extend((0..=side).map(|i| at(0.0, d + (r - d) * share(i, side), r + (d - r) * share(i, side))));
            near.push(at(0.0, r, size[z]));
            let mut far: Vec<V3> = vec![at(size[x], 0.0, size[z])];
            far.extend(round.iter().map(|&[u, v]| at(size[x], u, v)));
            far.push(at(size[x], size[y], 0.0));
            for (rim, x) in [(near, 0.0), (far, size[x])] {
                rim.windows(2).for_each(|w| tri([w[0], w[1], at(x, size[y], size[z])]));
            }
        }
        let point = |(b, m): (V3, V3), k: usize| -> V3 {
            let t = share(k, rings);
            std::array::from_fn(|i| (1.0 - t) * (1.0 - t) * b[i] + 2.0 * t * (1.0 - t) * m[i] + t * t * 2.0 * r / 3.0)
        };
        for i in 0..rim.len() {
            let (a, b) = (rim[i], rim[(i + 1) % rim.len()]);
            for k in 0..rings {
                tri([point(a, k), point(b, k), point(b, k + 1)]);
                tri([point(a, k), point(b, k + 1), point(a, k + 1)]);
            }
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    /// Decision 9-p13.1: a box, and one fillet that is set back at the corner.
    #[test]
    fn a_block_with_a_setback_corner_is_a_box_and_one_fillet() {
        let mesh = block([40.0, 30.0, 20.0], 3.0, 6.0, [24, 16, 24]);
        assert!(mesh.stats().volume > 23_700.0 && mesh.stats().volume < 24_000.0, "{:?}", mesh.stats());
        let t = crate::assemble::Reading::new(&mesh, 0.05, u64::MAX).tree(Some(crate::assemble::search::WORK), "Block", &[]).0;
        let [base, round] = t.program.features.as_slice() else { panic!("{:?}", t.program.features) };
        assert!(matches!(base.op, Op::Extrude { .. }), "{base:?}");
        let Op::Fillet(fl) = &round.op else { panic!("{round:?}") };
        assert_eq!((fl.edges.len(), fl.corner, fl.setbacks.len()), (3, Some(Corner::G2), 1));
        assert!(geom::norm(fl.setbacks[0].vertex) < 1e-3, "{:?}", fl.setbacks);
        let size = |n: &str| t.program.parameters.iter().find(|p| p.name == n).map(|p| p.value);
        assert_eq!((size("fillet_1_radius"), size("fillet_1_setback")), (Some(3.0), Some(6.0)));
        // The patch is the fillet's: at most scraps of it are left over.
        assert!(t.explained > 0.99 && t.gaps.iter().all(|g| g.area < 6.0), "{} {:?}", t.explained, t.gaps);
    }

    /// Decision 9-p22.3: the patch three fillets leave is a corner, though it bends where it meets
    /// the top.
    #[test]
    fn a_patch_between_three_blends_that_bends_at_one_face_is_a_corner() {
        use crate::faces::EdgeKind;
        let mesh = block([40.0, 30.0, 20.0], 3.0, 3.0, [24, 1, 24]);
        let mut model = crate::faces::faces_within(&mesh, u64::MAX);
        let blends = crate::blends::blends(&mesh, &model);
        assert_eq!(blends.blends.len(), 3);
        let rounds: Vec<u32> = blends.blends.iter().map(|b| b.face).collect();
        let patch = (0..model.faces.len()).find(|&f| rounds.iter().all(|r| model.loops[f].iter().flat_map(|l| &l.edges).any(|e| e.other == *r))).expect("the patch");
        let top = blends.blends[0].supports[0];
        let mut bend = model.loops[patch][0].edges[0].clone();
        (bend.other, bend.kind) = (top, EdgeKind::Convex);
        model.loops[patch][0].edges.push(bend.clone());
        assert!(crate::sharp::sharp(&model, &blends, 0.05).corner_patch[patch]);
        // A second face it bends at makes it a face of the shape.
        bend.other = blends.blends[0].supports[1];
        model.loops[patch][0].edges.push(bend);
        assert!(!crate::sharp::sharp(&model, &blends, 0.05).corner_patch[patch]);
    }
}
