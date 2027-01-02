//! Turned parts whose profile follows a curve (#435 part 6).
//!
//! A knob whose top is half an ellipse has no torus or cone there, so no profile can be put together
//! from its faces' surfaces. The profile is read from a cut through the axis instead, and drawn as
//! the other outlines that follow a curve are, in the fewest lines and arcs that stay on it.

use crate::geom::{self, V3};
use crate::profile::{Loop, P2, Seg};

use super::lettering::drawn;
use super::revolve::{RevolveShape, mapped, seg_distance, sketch_plane};
use super::trace::dist;
use super::{Candidate, Frame, Kind, Part, Shape};

/// The least of what the profile sweeps that the STL must have: holes may go through it.
const COVERS: f64 = 0.8;

/// The least of what one straight piece of the profile sweeps that the STL must have.
const PIECE_COVERS: f64 = 0.3;

/// The half profile in (radius, height) about the axis through `o` along `d`, where the half plane
/// towards `out` cuts the mesh.
pub(super) fn cut(part: &Part, o: V3, d: V3, out: V3) -> Option<Vec<Vec<P2>>> {
    let across = geom::cross(d, out);
    let rel = |p: V3| {
        let w = geom::sub(p, o);
        let h = geom::dot(w, d);
        (geom::sub(w, geom::scale(d, h)), h)
    };
    // A facet of a round wall runs inside it, so its middle is nearer the axis than its corners. The
    // profile is at the corners: between their radii, not at the facet.
    let place = |a: V3, b: V3, t: f64| {
        let ((u, hu), (v, hv)) = (rel(a), rel(b));
        let (ru, rv) = (geom::norm(u), geom::norm(v));
        let along = geom::dot(u, out) + t * (geom::dot(v, out) - geom::dot(u, out));
        let near = geom::dot(u, v) > 0.7 * ru * rv && along > 0.0;
        [if near { ru + t * (rv - ru) } else { along }, hu + t * (hv - hu)]
    };
    let all = crate::slice::polygons_by(part.mesh, across, geom::dot(o, across), &place)?;
    Some(all.iter().map(|p| corners(right_half(p))).filter(|p| p.len() > 2).collect())
}

/// What of the polygon `ps` is right of the axis, closed along it. A point as good as on the axis is
/// on it: how a slanted axis lies is known to a few hundred-thousandths, and SolidCraft refuses a
/// profile that ends that far from it.
fn right_half(ps: &[P2]) -> Vec<P2> {
    const ON: f64 = 1e-3;
    let mut out = Vec::with_capacity(ps.len());
    for (k, &a) in ps.iter().enumerate() {
        let b = ps[(k + 1) % ps.len()];
        if a[0] >= 0.0 {
            out.push([if a[0] <= ON { 0.0 } else { a[0] }, a[1]]);
        }
        if (a[0] >= 0.0) != (b[0] >= 0.0) {
            out.push([0.0, a[1] + (b[1] - a[1]) * a[0] / (a[0] - b[0])]);
        }
    }
    out
}

/// The polygon `ps` without the points inside its straight runs. A facet's edge can cross a flat a
/// hair from its corner, and the outline drawn would then turn there: a hair off the axis, that is a
/// hole right through the part.
fn corners(mut ps: Vec<P2>) -> Vec<P2> {
    const STRAIGHT: f64 = 1e-5;
    // The first in both coordinates is a corner.
    let Some(first) = (0..ps.len()).min_by(|&i, &j| ps[i][0].total_cmp(&ps[j][0]).then(ps[i][1].total_cmp(&ps[j][1]))) else { return ps };
    ps.rotate_left(first);
    ps.push(ps[0]);
    let straight = |i: usize, j: usize| ps[i + 1..j].iter().all(|q| seg_distance(&Seg::Line { a: ps[i], b: ps[j] }, *q) <= STRAIGHT);
    let mut out = vec![ps[0]];
    let mut i = 0;
    while i + 1 < ps.len() {
        let mut j = i + 1;
        while j + 1 < ps.len() && straight(i, j + 1) {
            j += 1;
        }
        out.push(ps[j]);
        i = j;
    }
    out.pop();
    out
}

/// The revolve about the axis through `o` along `d` of a profile that follows a curve.
pub(super) fn spun(part: &Part, o: V3, d: V3) -> Option<Candidate> {
    let tol = part.tol.max(1e-3);
    let (loops, faces) = ways(o, d).filter_map(|w| profile(part, o, d, w, tol)).max_by(|a, b| a.2.total_cmp(&b.2)).map(|(l, f, _)| (l, f))?;
    Some(Candidate { kind: Kind::Revolve, shape: Shape::Revolve(shape(&loops, o, d)), faces, walls: Vec::new(), needs: Vec::new(), short: Vec::new(), confidence: super::drawn::CONFIDENCE })
}

/// The ways from the axis to cut in: off the sketch's plane, where a mesh tends to have its corners.
/// Holes may be in the way there, so several cuts are tried.
pub(super) fn ways(o: V3, d: V3) -> impl Iterator<Item = V3> {
    let (_, _, _, ex) = sketch_plane(o, d);
    let ey = geom::cross(d, ex);
    (0..5u32).map(move |k| {
        let (s, c) = (0.137 + f64::from(k) * std::f64::consts::TAU * 0.382).sin_cos();
        geom::add(geom::scale(ex, c), geom::scale(ey, s))
    })
}

/// The whole turn of `loops`, in (radius, height) about the axis through `o` along `d`.
pub(super) fn shape(loops: &[Loop], o: V3, d: V3) -> RevolveShape {
    let (plane, x, y, ex) = sketch_plane(o, d);
    let world = matches!(plane, crate::program::Plane::World { .. });
    let frame = Frame { normal: geom::cross(x, y), x, y };
    let map = |q: P2| -> P2 {
        let p = geom::add(o, geom::add(geom::scale(ex, q[0]), geom::scale(d, q[1])));
        if world { frame.to2(p) } else { [geom::dot(geom::sub(p, o), x), geom::dot(geom::sub(p, o), y)] }
    };
    let loops: Vec<Loop> = loops.iter().map(|lp| mapped(lp, &map)).collect();
    let up = geom::dot(y, d).abs() > 0.9;
    RevolveShape { plane, x, y, loops, origin: o, dir: d, up, angle: None, adds: true, radial: ex, branch: false, opening: None }
}

/// Whether face `f` is a flat side beside the axis, such as a hexagon's: turned round it, only a
/// facet's width of a wall is flat. Its corners can all be on a profile that it isn't on itself.
fn side(part: &Part, f: u32, o: V3, d: V3) -> bool {
    let Some(crate::surface::Surface::Plane { point, normal }) = part.surface(f) else { return false };
    let wall = geom::sub(*normal, geom::scale(d, geom::dot(*normal, d)));
    let Some(across) = geom::unit(geom::cross(d, wall)).filter(|_| geom::norm(wall) > 0.5) else { return false };
    let away = geom::dot(geom::sub(*point, o), wall).abs() / geom::norm(wall);
    // How wide it is, against how far from the axis: 30 degrees of turn.
    let (lo, hi) = part.verts[f as usize].iter().map(|p| geom::dot(geom::sub(*p, o), across)).fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), t| (lo.min(t), hi.max(t)));
    hi - lo > 2.0 * 15f64.to_radians().tan() * away
}

/// The profile cut towards `out`, the faces on it and their area; `None` where it follows no curve
/// or the part doesn't turn about the axis.
fn profile(part: &Part, o: V3, d: V3, out: V3, tol: f64) -> Option<(Vec<Loop>, Vec<u32>, f64)> {
    let loops: Vec<Loop> = cut(part, o, d, out)?.iter().map(|p| drawn(p, tol)).collect::<Option<_>>()?;
    if !loops.iter().any(curved) {
        return None;
    }
    let segs: Vec<&Seg> = loops.iter().flat_map(|l| &l.segs).collect();
    let (faces, area) = turned_faces(part, o, d, &segs, tol)?;
    Some((loops, faces, area))
}

/// Whether the outline follows a curve: at least three of its arcs run smoothly on into each other.
pub(super) fn curved(lp: &Loop) -> bool {
    !crate::free_curve::longer(&crate::assemble::curves(lp), 0, 2).is_empty()
}

/// The faces on what `segs` sweep about the axis, and their area; `None` where the STL has too little
/// of it.
pub(super) fn turned_faces(part: &Part, o: V3, d: V3, segs: &[&Seg], tol: f64) -> Option<(Vec<u32>, f64)> {
    let rh = |p: V3| {
        let w = geom::sub(p, o);
        let h = geom::dot(w, d);
        [geom::norm(geom::sub(w, geom::scale(d, h))), h]
    };
    // An arc counts between its ends alone: many of them cross each other's circles.
    let near = |s: &Seg, q: P2| match s {
        Seg::Arc { c, a, b, ccw, .. } => {
            let at = |p: P2| (p[1] - c[1]).atan2(p[0] - c[0]);
            let turn = |p: P2| if *ccw { at(p) - at(*a) } else { at(*a) - at(p) }.rem_euclid(std::f64::consts::TAU);
            if turn(q) <= turn(*b) { seg_distance(s, q) } else { dist(q, *a).min(dist(q, *b)) }
        }
        _ => seg_distance(s, q),
    };
    // Pieces of a curve can look like the rounds between their neighbours: those are in the profile too.
    let faces: Vec<u32> = (0..part.model.faces.len() as u32).filter(|&f| !side(part, f, o, d) && part.verts[f as usize].iter().all(|p| segs.iter().any(|s| near(s, rh(*p)) <= tol))).collect();
    let area: f64 = faces.iter().map(|&f| part.area(f)).sum();
    let swept: f64 = segs.iter().map(|s| crate::turn_faces::turned_area(s)).sum();
    // A hexagon round the axis is cut in a line that no face follows (decision 435-p6.3).
    let follows = |s: &Seg| {
        let Seg::Line { a, b } = s else { return true };
        let l = dist(*a, *b);
        let along = |q: P2| ((q[0] - a[0]) * (b[0] - a[0]) + (q[1] - a[1]) * (b[1] - a[1])) / (l * l);
        let on = |f: u32| {
            let (lo, hi) = part.verts[f as usize].iter().map(|p| rh(*p)).filter(|q| seg_distance(s, *q) <= tol).map(along).fold((1.0f64, 0.0f64), |(lo, hi), t| (lo.min(t), hi.max(t)));
            hi - lo > 0.2
        };
        l <= 4.0 * tol || a[0].max(b[0]) <= tol || faces.iter().filter(|&&f| on(f)).map(|&f| part.area(f)).sum::<f64>() >= PIECE_COVERS * crate::turn_faces::turned_area(s)
    };
    (area >= COVERS * swept && segs.iter().all(|s| follows(s))).then_some((faces, area))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stl::Soup;

    /// `rh` turned about Z in 48 steps, each ring turned on a little further than the one before.
    fn turned(rh: &[P2]) -> crate::mesh::Mesh {
        const ROUND: usize = 48;
        let at = |i: usize, k: usize| {
            let t = (k as f64 + 0.3 * i as f64) * std::f64::consts::TAU / ROUND as f64;
            [rh[i][0] * t.cos(), rh[i][0] * t.sin(), rh[i][1]]
        };
        let n = rh.len();
        let mut triangles: Vec<[V3; 3]> = Vec::new();
        for i in 0..n {
            let j = (i + 1) % n;
            for k in 0..ROUND {
                let (a, b, c, d) = (at(i, k), at(i, k + 1), at(j, k + 1), at(j, k));
                triangles.extend([[a, b, c], [a, c, d]].into_iter().filter(|t| t[0] != t[1] && t[1] != t[2] && t[2] != t[0]));
            }
        }
        crate::mesh::Mesh::weld(&Soup { triangles, ascii: false }, 1e-6)
    }

    #[test]
    fn a_dome_of_half_an_ellipse_is_one_revolve() {
        let mut rh = vec![[0.0, 0.0], [20.0, 0.0]];
        rh.extend((0..=45).map(|k| (2.0 * f64::from(k)).to_radians()).map(|t| [20.0 * t.cos(), 5.0 + 12.0 * t.sin()]));
        rh.last_mut().expect("points")[0] = 0.0;
        let (t, _, _) = crate::assemble::tree_and_candidates(&turned(&rh), 0.05, u64::MAX, "Part");
        let [f] = t.program.features.as_slice() else { panic!("{:?}", t.program.features) };
        let crate::program::Op::Revolve { sketch, .. } = &f.op else { panic!("{f:?}") };
        assert!(sketch.group && sketch.loops[0].len() < 10, "{sketch:?}");
        assert!(t.explained > 0.999);
    }

    #[test]
    fn a_dome_on_a_hexagon_is_no_revolve_of_both() {
        const ROUND: usize = 48;
        // A low hexagon, 10 to its corners, under a round neck and a dome of half an
        // ellipse, both of radius 8. One of the cuts passes a hair from a corner.
        let hexagon = |k: usize| {
            let t = (k as f64 * 360.0 / ROUND as f64).to_radians();
            let r = 10.0 * 30f64.to_radians().cos() / (t.rem_euclid(60f64.to_radians()) - 30f64.to_radians()).cos();
            [r * t.cos(), r * t.sin()]
        };
        let circle = |k: usize, r: f64| {
            let t = (k as f64 * 360.0 / ROUND as f64).to_radians();
            [r * t.cos(), r * t.sin()]
        };
        let dome: Vec<P2> = (0..=30).map(|k| (3.0 * f64::from(k)).to_radians()).map(|t| [8.0 * t.cos(), 5.5 + 12.0 * t.sin()]).collect();
        let mut rings: Vec<Vec<V3>> = vec![(0..ROUND).map(|_| [0.0; 3]).collect()];
        rings.extend([0.0, 1.5].map(|z| (0..ROUND).map(|k| [hexagon(k)[0], hexagon(k)[1], z]).collect()));
        rings.push((0..ROUND).map(|k| [circle(k, 8.0)[0], circle(k, 8.0)[1], 1.5]).collect());
        rings.extend(dome.iter().enumerate().map(|(i, q)| (0..ROUND).map(|k| if i == 30 { [0.0, 0.0, 17.5] } else { [circle(k, q[0])[0], circle(k, q[0])[1], q[1]] }).collect()));
        let mut triangles: Vec<[V3; 3]> = Vec::new();
        for w in rings.windows(2) {
            for k in 0..ROUND {
                let j = (k + 1) % ROUND;
                triangles.extend([[w[0][k], w[0][j], w[1][j]], [w[0][k], w[1][j], w[1][k]]].into_iter().filter(|t| t[0] != t[1] && t[1] != t[2] && t[2] != t[0]));
            }
        }
        let mesh = crate::mesh::Mesh::weld(&Soup { triangles, ascii: false }, 1e-6);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (_, model, found) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Part");
        let sides: Vec<u32> = (0..model.faces.len() as u32).filter(|&f| matches!(model.faces[f as usize].surface, Some(crate::surface::Surface::Plane { normal, .. }) if normal[2].abs() < 0.1)).collect();
        assert_eq!(sides.len(), 6);
        for c in found.iter().filter(|c| matches!(&c.shape, Shape::Revolve(r) if r.adds && !r.branch)) {
            let Shape::Revolve(r) = &c.shape else { unreachable!() };
            assert!(r.loops.iter().flat_map(|l| &l.segs).all(|s| s.start()[0].abs() < 8.1), "{:?}", r.loops);
        }
    }

    #[test]
    fn a_point_a_hair_from_a_corner_is_left_out() {
        let ps = vec![[0.004, 0.0], [5.0, 0.0], [20.0, 0.0], [20.0, 3.0], [0.0, 3.0], [0.0, 0.0]];
        assert_eq!(corners(ps), [[0.0, 0.0], [20.0, 0.0], [20.0, 3.0], [0.0, 3.0]]);
    }

    #[test]
    fn a_polygon_over_the_axis_is_closed_along_it() {
        assert_eq!(right_half(&[[-2.0, 0.0], [2.0, 0.0], [2.0, 3.0], [-2.0, 1.0]]), [[0.0, 0.0], [2.0, 0.0], [2.0, 3.0], [0.0, 2.0]]);
        assert_eq!(right_half(&[[7e-6, 0.0], [2.0, 0.0], [2.0, 3.0], [0.0, 3.0]])[0], [0.0, 0.0]);
        assert!(right_half(&[[-2.0, 0.0], [-1.0, 0.0], [-1.0, 3.0]]).is_empty());
    }
}
