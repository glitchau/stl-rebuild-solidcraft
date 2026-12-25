//! Bores in steps that no drill makes (decision 9-p17.7): a hole that opens through a cone into a
//! wider one, whose own mouth may lie on a slant. A drill needs a flat face to start on and leaves
//! the same width all the way, so such a bore is one cut turned about its axis.

use crate::faces::EdgeKind;
use crate::geom::{self, V3};
use crate::profile::{Loop, Seg};
use crate::program::Plane;
use crate::surface::Surface;

use super::hole::{MIN_TURN_DEG, coaxial, concave, first_crossing, turn};
use super::revolve::RevolveShape;
use super::{CAP_COS, Candidate, Kind, Part, Shape};

/// How far past a slanted mouth the cut goes where nothing is in its way.
const PAST: f64 = 1.0;

/// The bores that widen through a cone, open at both ends.
pub(super) fn stepped_bores(part: &Part) -> Vec<Candidate> {
    let eps = (0.5 * part.tol).max(1e-3);
    let mut out = Vec::new();
    for f in (0..part.model.faces.len() as u32).filter(|&f| part.sharp.kept(f)) {
        let Some(&Surface::Cylinder { origin: o, axis: a, radius: r }) = part.surface(f) else { continue };
        if turn(part, f, o, a) < MIN_TURN_DEG || !concave(part, f, o, a) {
            continue;
        }
        // The cone it opens into, and the wider bore past that.
        let Some((cone, _)) = part.sharp.neighbours(f).into_iter().find(|&(g, k)| k == EdgeKind::Convex && matches!(part.surface(g), Some(s @ Surface::Cone { .. }) if coaxial(s, o, a, eps))) else { continue };
        let wider = |g: u32| matches!(part.surface(g), Some(s @ Surface::Cylinder { radius, .. }) if *radius > r + eps && coaxial(s, o, a, eps));
        let Some((wide, _)) = part.sharp.neighbours(cone).into_iter().find(|&(g, k)| k == EdgeKind::Concave && wider(g) && turn(part, g, o, a) >= MIN_TURN_DEG && concave(part, g, o, a)) else { continue };
        let Some(&Surface::Cylinder { radius: rw, .. }) = part.surface(wide) else { continue };
        // Both ends are mouths: every other face beside the two is met convex.
        let own = [f, cone, wide];
        let beside = |g: u32| part.sharp.neighbours(g).into_iter().filter(|(h, _)| !own.contains(h)).collect::<Vec<_>>();
        let (narrow_mouth, wide_mouth) = (beside(f), beside(wide));
        if [&narrow_mouth, &wide_mouth].iter().any(|m| m.is_empty() || m.iter().any(|(_, k)| *k != EdgeKind::Convex)) {
            continue;
        }
        // From the narrow mouth to the wide one.
        let middle = |g: u32| 0.5 * (part.span(g, a).0 + part.span(g, a).1);
        let d = if middle(wide) > middle(f) { a } else { geom::scale(a, -1.0) };
        let zero = geom::dot(o, d);
        let at = |h: f64| geom::add(o, geom::scale(d, h));
        let levels = |g: u32| (part.span(g, d).0 - zero, part.span(g, d).1 - zero);
        // A mouth that isn't flat is cut from past it.
        let flat = |m: &[(u32, EdgeKind)]| matches!(m, [(g, _)] if matches!(part.surface(*g), Some(Surface::Plane { normal, .. }) if geom::dot(*normal, d).abs() >= CAP_COS));
        let past = |h: f64, out: V3, r: f64| if first_crossing(part, at(h), out, r, eps).is_none_or(|x| x > 2.0 * PAST) { PAST } else { 0.0 };
        let (mut from, step) = (levels(f).0, levels(f).1);
        let (widened, mut to) = levels(wide);
        if !flat(&narrow_mouth) {
            from -= past(from, geom::scale(d, -1.0), r);
        }
        if !flat(&wide_mouth) {
            to += past(to, d, rw);
        }
        if !(from < step && step < widened && widened < to) {
            continue;
        }
        let points = [[0.0, from], [r, from], [r, step], [rw, widened], [rw, to], [0.0, to]];
        let segs = (0..points.len()).map(|i| Seg::Line { a: points[i], b: points[(i + 1) % points.len()] }).collect();
        let x = geom::frame(d).0;
        out.push(Candidate {
            kind: Kind::Hole,
            shape: Shape::Revolve(RevolveShape {
                plane: Plane::Frame { origin: o, x_dir: x, y_dir: d },
                x,
                y: d,
                loops: vec![Loop { segs }],
                origin: o,
                dir: d,
                up: true,
                angle: None,
                adds: false,
                radial: x,
                branch: false,
                opening: None,
            }),
            faces: own.to_vec(),
            walls: Vec::new(),
            needs: Vec::new(),
            short: Vec::new(),
            confidence: 0.95,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 20 x 20 block, 20 high, its underside a slant (0 to 10 along x), with a bore of 4 from the
    /// top that opens through a cone (14 to 12 high) into one of 8.
    fn block() -> crate::mesh::Mesh {
        const N: usize = 96;
        let turn = |j: usize| std::f64::consts::TAU * (j % N) as f64 / N as f64;
        let slant = |x: f64| 5.0 + 0.5 * x;
        let at = |j: usize, r: f64, z: Option<f64>| {
            let (x, y) = (r * turn(j).cos(), r * turn(j).sin());
            [x, y, z.unwrap_or(slant(x))]
        };
        let edge = |j: usize| 10.0 / turn(j).cos().abs().max(turn(j).sin().abs());
        let mut soup = crate::stl::Soup::default();
        for j in 0..N {
            // Down the bore, out along the slant, up the side and in over the top.
            let row = |j: usize| [at(j, 2.0, Some(20.0)), at(j, 2.0, Some(14.0)), at(j, 4.0, Some(12.0)), at(j, 4.0, None), at(j, edge(j), None), at(j, edge(j), Some(20.0))];
            let (p, q) = (row(j), row(j + 1));
            for k in 0..p.len() {
                let n = (k + 1) % p.len();
                soup.triangles.extend([[p[k], q[k], q[n]], [p[k], q[n], p[n]]]);
            }
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_bore_that_widens_through_a_cone_to_a_slant_is_one_turned_cut() {
        let mesh = block();
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let read = crate::assemble::Reading::new(&mesh, 0.05, u64::MAX);
        let bores: Vec<_> = read.candidates.iter().filter_map(|c| if let (Kind::Hole, Shape::Revolve(r)) = (c.kind, &c.shape) { Some(r) } else { None }).collect();
        let [bore] = bores.as_slice() else { panic!("{} bores", bores.len()) };
        // By the world's height, a millimetre past the slant's lowest place (3 high) below.
        let mut points: Vec<[f64; 2]> = bore.loops[0].segs.iter().map(|s| [s.start()[0], bore.origin[2] + bore.dir[2] * s.start()[1]].map(|v| (v * 1e2).round() / 1e2 + 0.0)).collect();
        points.sort_by(|a, b| a[1].total_cmp(&b[1]).then(a[0].total_cmp(&b[0])));
        assert_eq!(points, [[0.0, 2.0], [4.0, 2.0], [4.0, 12.0], [2.0, 14.0], [0.0, 20.0], [2.0, 20.0]]);
    }
}
