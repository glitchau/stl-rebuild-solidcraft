//! Slits down a round collar (issue #235, part 13): a cable gland's, a collet's. [`super::extrude`]
//! reads each as a cut from its floor up; this tells such a floor from the top of a boss.

use crate::profile::Loop;
use crate::surface::Surface;

use super::{Frame, Part};

/// Whether `profile`, a cap's between the sides it meets, is a sector of a ring whose round walls go on
/// past it: the cap is the floor of a slit through a collar, not the top of a boss. As a boss it
/// would explain the whole of both walls below it (decision 235-p13.2).
pub(super) fn slit_floor(part: &Part, frame: &Frame, walls: &[u32], profile: &Loop, tol: f64) -> bool {
    walls.len() >= 2
        && walls.iter().all(|&w| {
            let round = matches!(part.surface(w), Some(Surface::Cylinder { .. })) && part.is_wall(w, frame.normal);
            let verts = part.verts.get(w as usize).map_or(&[][..], |v| v.as_slice());
            let past = verts.iter().filter(|p| profile.boundary_distance(frame.to2(**p)) > tol).count();
            round && 2 * past > verts.len()
        })
}

#[cfg(test)]
mod tests {
    /// A disc 30 across and 6 thick with a collar 18 across on it up to z 18, and a hole 10
    /// across through both that is 14 across down to z 4. `n` slits 2 wide go down the collar
    /// from its top to z 10.
    fn slitted(n: usize) -> crate::mesh::Mesh {
        // Each part of the turn: `ACROSS` columns of the mesh over the slit, its sides 1 from its
        // middle at the collar's two walls, and the rest to the next slit.
        const ACROSS: usize = 4;
        let each = 96 / n;
        let whole = std::f64::consts::TAU / n as f64;
        let at = |j: usize, p: [f64; 2]| {
            let (q, k) = ((j / each % n) as f64, j % each);
            let r = p[0].clamp(7.0, 9.0);
            let half = (1.0 / r).asin();
            let a = q * whole + if k <= ACROSS { ((2.0 * k as f64 / ACROSS as f64 - 1.0) / r).asin() } else { half + (whole - 2.0 * half) * (k - ACROSS) as f64 / (each - ACROSS) as f64 };
            [p[0] * a.cos(), p[0] * a.sin(), p[1]]
        };
        let mut soup = crate::stl::Soup::default();
        for j in 0..n * each {
            let strip = |ps: &[[f64; 2]]| -> Vec<[crate::geom::V3; 3]> {
                let quad = |w: &[[f64; 2]]| [at(j, w[0]), at(j + 1, w[0]), at(j + 1, w[1]), at(j, w[1])];
                ps.windows(2).map(quad).flat_map(|[a, b, c, d]| [[a, b, c], [a, c, d]]).collect()
            };
            soup.triangles.extend(strip(&[[7.0, 4.0], [5.0, 4.0], [5.0, 0.0], [15.0, 0.0], [15.0, 6.0], [9.0, 6.0], [9.0, 10.0]]));
            soup.triangles.extend(strip(&[[7.0, 10.0], [7.0, 4.0]]));
            let side = |j: usize| [[7.0, 10.0], [9.0, 10.0], [9.0, 18.0], [7.0, 18.0]].map(|p| at(j, p));
            if j % each == 0 {
                let [a, b, c, d] = side(j);
                soup.triangles.extend([[a, c, b], [a, d, c]]);
            }
            if j % each == ACROSS {
                let [a, b, c, d] = side(j);
                soup.triangles.extend([[a, b, c], [a, c, d]]);
            }
            if j % each < ACROSS {
                soup.triangles.extend(strip(&[[9.0, 10.0], [7.0, 10.0]]));
            } else {
                soup.triangles.extend(strip(&[[9.0, 10.0], [9.0, 18.0], [7.0, 18.0], [7.0, 10.0]]));
            }
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn slits_through_a_collar_are_one_cut_and_a_pattern() {
        for n in [3, 8] {
            let mesh = slitted(n);
            assert!(mesh.stats().closed(), "{:?}", mesh.stats());
            let (t, off, _) = crate::assemble::search::search_tree(&mesh, 0.05, u64::MAX, crate::assemble::search::WORK, "Gland");
            let kinds: Vec<&str> = t.kinds.iter().map(|k| k.1).collect();
            assert!(off < 0.01 && t.gaps.is_empty(), "{n}: {off} {:?} {kinds:?}", t.gaps);
            assert!(kinds.iter().filter(|k| **k == "cut").count() == 1 && kinds.contains(&"pattern") && kinds.len() <= 5, "{n}: {kinds:?}");
        }
    }
    #[test]
    fn a_slits_floor_is_no_boss_and_the_bore_starts_at_the_collars_top() {
        let mesh = slitted(8);
        let model = crate::faces::faces_within(&mesh, u64::MAX);
        let blends = crate::blends::blends(&mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let part = super::Part::new(&mesh, &model, &sharp, &blends, 0.05);
        let all = super::super::extrude::along(&part, [0.0, 0.0, 1.0]);
        let floors = |k: super::super::Kind| all.iter().filter(|c| c.kind == k && c.faces.iter().all(|&f| (part.level(f, [0.0, 0.0, 1.0]) - 10.0).abs() < 1e-6)).count();
        assert_eq!((floors(super::super::Kind::Boss), floors(super::super::Kind::Step)), (0, 8));
        let holes = super::super::hole::holes(&part);
        let [super::super::Candidate { shape: super::super::Shape::Hole(h), .. }] = holes.as_slice() else { panic!("{holes:?}") };
        assert!((h.at[2] - 18.0).abs() < 1e-6 && h.counterbore.is_some_and(|(d, l)| (d - 14.0).abs() < 1e-6 && (l - 14.0).abs() < 1e-6), "{h:?}");
    }
    #[test]
    fn a_slit_at_any_angle_meets_the_collar() {
        let mesh = slitted(8);
        let model = crate::faces::faces_within(&mesh, u64::MAX);
        let blends = crate::blends::blends(&mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let part = super::super::Part::new(&mesh, &model, &sharp, &blends, 0.05);
        let all = super::super::extrude::along(&part, [0.0, 0.0, 1.0]);
        let prisms = |k: super::super::Kind| all.iter().filter(|c| c.kind == k).filter_map(|c| if let super::super::Shape::Prism(p) = &c.shape { Some(p) } else { None }).collect::<Vec<_>>();
        let (slits, bosses) = (prisms(super::super::Kind::Step), prisms(super::super::Kind::Boss));
        assert_eq!((slits.len(), bosses.len()), (8, 1));
        assert!(slits.iter().all(|s| crate::assemble::meets(s, bosses[0])));
    }
}
