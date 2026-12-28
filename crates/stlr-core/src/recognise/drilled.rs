//! Pockets that were drilled first (#438): the hexagon socket of a screw. The drill is as wide as
//! the pocket or a little less, so it leaves nothing of its wall, only the cone of its point below
//! the pocket's floor.

use crate::faces::EdgeKind;
use crate::geom;
use crate::surface::Surface;

use super::{Candidate, HoleShape, Kind, Part, Shape};

/// The drills whose points are left in the floors of the pockets in `all`: each a hole from the
/// pocket's mouth to its floor. The pocket is cut after its drill, so it needs the point's cone,
/// which the hole explains (decision 438-p2.1).
pub fn drills(part: &Part, all: &mut [Candidate]) -> Vec<Candidate> {
    let mut out: Vec<Candidate> = Vec::new();
    for c in all.iter_mut().filter(|c| c.kind == Kind::Pocket && !c.adds()) {
        let Shape::Prism(p) = &c.shape else { continue };
        // A round pocket over a cone is a drill itself: a hole's.
        let Some(floor) = p.to.filter(|_| p.taper == 0.0 && p.draft.is_none() && p.outer.circle().is_none()) else { continue };
        let e = p.frame.normal;
        let down = (floor - p.sketch).signum();
        let found = part.model.faces.iter().enumerate().find_map(|(f, face)| {
            let Some(Surface::Cone { apex, axis, half_angle }) = face.surface.as_ref() else { return None };
            let (f, depth) = (f as u32, down * (geom::dot(*apex, e) - floor));
            if geom::dot(*axis, e).abs() < super::CAP_COS || depth <= part.same_level() || !part.sharp.kept(f) {
                return None;
            }
            // From the floor to its point, and an edge of the floor all round.
            let (lo, hi) = part.span(f, e);
            let ends = if down > 0.0 { (lo, hi) } else { (hi, lo) };
            let stands = part.sharp.neighbours(f).iter().all(|(g, k)| *k == EdgeKind::Convex && c.faces.contains(g));
            if (ends.0 - floor).abs() > part.tol || (ends.1 - geom::dot(*apex, e)).abs() > part.tol || !stands {
                return None;
            }
            let (centre, radius) = (p.frame.to2(*apex), depth * half_angle.tan());
            let fits = p.outer.contains(centre) && p.outer.boundary_distance(centre) >= radius - part.tol;
            fits.then(|| (f, HoleShape { at: p.frame.to3(centre, p.sketch), into: geom::scale(e, down), diameter: 2.0 * radius, depth: Some((floor - p.sketch).abs()), counterbore: None, countersink: None, tip_angle: Some(2.0 * half_angle.to_degrees()), mouth_face: None }))
        });
        let Some((cone, shape)) = found else { continue };
        c.needs.push(cone);
        if !out.iter().any(|o| o.faces == [cone]) {
            out.push(Candidate { kind: Kind::Hole, shape: Shape::Hole(shape), faces: vec![cone], walls: Vec::new(), needs: Vec::new(), short: Vec::new(), confidence: 1.0 });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A round head of 16, 10 high, with a hexagon socket 6 across its flats and 4 deep, drilled
    /// first by a drill of `drill` whose point (120 degrees) goes on below the floor.
    fn head(drill: f64) -> crate::mesh::Mesh {
        const N: usize = 96;
        let turn = |j: usize| std::f64::consts::TAU * (j % N) as f64 / N as f64;
        let at = |j: usize, r: f64, z: f64| [r * turn(j).cos(), r * turn(j).sin(), z];
        // Its flats face 0, 60, ... degrees.
        let flat = |j: usize| 3.0 / (turn(j) - (turn(j) * 3.0 / std::f64::consts::PI).round() * std::f64::consts::PI / 3.0).cos();
        let r = 0.5 * drill;
        let tip = 6.0 - r / 60_f64.to_radians().tan();
        let mut soup = crate::stl::Soup::default();
        for j in 0..N {
            let row = |j: usize| [[0.0, 0.0, tip], at(j, r, 6.0), at(j, flat(j), 6.0), at(j, flat(j), 10.0), at(j, 8.0, 10.0), at(j, 8.0, 0.0), [0.0; 3]];
            let (p, q) = (row(j), row(j + 1));
            for k in 0..p.len() - 1 {
                soup.triangles.extend([[p[k], p[k + 1], q[k + 1]], [p[k], q[k + 1], q[k]]].into_iter().filter(|t| geom::norm(geom::cross(geom::sub(t[1], t[0]), geom::sub(t[2], t[0]))) > 1e-9));
            }
        }
        crate::mesh::Mesh::weld(&soup, 1e-7)
    }

    /// The drill touches the flats, so the floor is six pieces; or it leaves a ring of floor.
    #[test]
    fn a_drilled_hexagon_socket_is_its_drill_and_one_pocket() {
        for drill in [6.0, 5.0] {
            let mesh = head(drill);
            assert!(mesh.stats().closed(), "{:?}", mesh.stats());
            let read = crate::assemble::Reading::new(&mesh, 0.05, u64::MAX);
            let holes: Vec<_> = read.candidates.iter().filter_map(|c| if let Shape::Hole(h) = &c.shape { Some((c, h)) } else { None }).collect();
            let [(hole, h)] = holes.as_slice() else { panic!("{} holes", holes.len()) };
            assert!((h.diameter - drill).abs() < 0.01 && h.depth.is_some_and(|d| (d - 4.0).abs() < 1e-6) && h.tip_angle.is_some_and(|a| (a - 120.0).abs() < 0.2) && (h.at[2] - 10.0).abs() < 1e-6, "{h:?}");
            // The pocket has the socket's six sides, and is cut after its drill.
            let pocket = read.candidates.iter().find(|c| c.kind == Kind::Pocket && c.needs == hole.faces).expect("a pocket that needs the drill's point");
            let Shape::Prism(p) = &pocket.shape else { panic!("no prism") };
            // Six equal sides round the largest area they can have: regular, and 6 across the flats.
            let side = 6.0 / 3_f64.sqrt();
            let equal = p.outer.segs.iter().all(|s| (geom::norm([s.end()[0] - s.start()[0], s.end()[1] - s.start()[1], 0.0]) - side).abs() < 1e-4);
            assert!(p.outer.segs.len() == 6 && equal && (p.outer.area() - 18.0 * 3_f64.sqrt()).abs() < 1e-3, "{:?}", p.outer);
            assert!(p.to.is_some_and(|t| (t - 6.0).abs() < 1e-6), "{:?}", p.to);
        }
    }
}
