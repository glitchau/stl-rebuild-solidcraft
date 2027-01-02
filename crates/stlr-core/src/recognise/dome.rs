//! Curved domes and dishes on a flat (#435 part 8).
//!
//! Half an ellipse standing on a box has no cylinder that gives its axis. The axis is the middle of
//! the circle where it leaves the flat, square to the flat. From there it is read as a turned part
//! whose profile follows a curve is: from a cut through the axis ([`super::spun`]).

use std::collections::HashSet;

use crate::geom::{self, V3};
use crate::profile::{P2, Seg};

use super::revolve::RevolveShape;
use super::spun;
use super::trace::dist;
use super::{Candidate, Frame, Kind, Part, Shape};

/// The most circles to cut through: each cut goes through the whole mesh.
const MOST: usize = 24;

/// The confidence of a dish that is part of a ball or a cone.
const DISH: f64 = 0.87;

/// The domes and dishes that `found` doesn't explain.
pub(super) fn domes(part: &Part, found: &[Candidate]) -> Vec<Candidate> {
    let known: HashSet<u32> = found.iter().flat_map(|c| c.walls.iter().map(|w| w.face).chain(c.faces.iter().copied())).collect();
    circles(part, &known).into_iter().take(MOST).filter_map(|(c, o, d, r)| dome(part, c, (o, d, r))).collect()
}

/// The circles round something that stands on a flat or goes down into it, where the faces beyond are
/// not all in `known`: the flat, the circle's middle, the flat's outward normal and the radius.
fn circles(part: &Part, known: &HashSet<u32>) -> Vec<(u32, V3, V3, f64)> {
    let tol = part.tol.max(1e-3);
    let mut out = Vec::new();
    for c in (0..part.model.faces.len() as u32).filter(|&c| part.sharp.kept(c)) {
        let Some(crate::surface::Surface::Plane { point, .. }) = part.surface(c) else { continue };
        let frame = Frame::along(part.outward[c as usize]);
        let d = frame.normal;
        for l in part.model.loops[c as usize].iter().filter(|l| !l.outer) {
            if l.edges.iter().all(|e| e.other == u32::MAX || known.contains(&e.other)) {
                continue;
            }
            let points: Vec<P2> = l.edges.iter().flat_map(|e| e.points.iter().map(|p| frame.to2(*p))).collect();
            let Some((m, r)) = crate::fit::circle_fit(&points) else { continue };
            // A square's corners are on a circle too, and the middles of its sides are not.
            let on = |p: P2| (dist(p, m) - r).abs() <= tol;
            let bows = |w: &[P2]| r - (r * r - 0.25 * dist(w[0], w[1]).powi(2)).max(0.0).sqrt() <= 0.05 * r;
            if r > 4.0 * tol && points.iter().all(|p| on(*p)) && points.windows(2).all(bows) {
                let at = geom::add(geom::scale(frame.x, m[0]), geom::scale(frame.y, m[1]));
                out.push((c, geom::add(at, geom::scale(d, geom::dot(*point, d))), d, r));
            }
        }
    }
    out
}

/// What of the cut `ps` lies between the circle, at (`r`, 0), and the axis, closed along the flat; and
/// whether it stands on the flat. `None` where the cut doesn't get to the axis on one side of the flat.
fn beyond(ps: &[P2], r: f64, tol: f64) -> Option<(Vec<P2>, bool)> {
    let n = ps.len();
    let rim = (0..n).min_by(|&i, &j| dist(ps[i], [r, 0.0]).total_cmp(&dist(ps[j], [r, 0.0])))?;
    if dist(ps[rim], [r, 0.0]) > 3.0 * tol {
        return None;
    }
    [1, n - 1].into_iter().find_map(|step| {
        let mut out = vec![[0.0, 0.0], [r, 0.0]];
        for k in 1..n {
            let p = ps[(rim + k * step) % n];
            // The other way is along the flat, away from the axis.
            if k == 1 && p[1].abs() <= 0.01 * (p[0] - r) {
                return None;
            }
            out.push(p);
            if p[0] == 0.0 {
                break;
            }
        }
        let top = out.last().filter(|p| p[0] == 0.0 && p[1].abs() > 4.0 * tol)?[1];
        out.iter().all(|p| p[1] * top.signum() >= -0.1 * tol).then_some((out, top > 0.0))
    })
}

/// Whether the piece `s` of a profile is neither along the axis nor square to it.
fn sloped(s: &Seg) -> bool {
    !matches!(s, Seg::Line { a, b } if (a[0] - b[0]).abs() <= 1e-3 || (a[1] - b[1]).abs() <= 1e-3)
}

/// The dome or dish of the flat `c` about the axis through `o` along `d`, `r` wide at the flat.
fn dome(part: &Part, c: u32, (o, d, r): (V3, V3, f64)) -> Option<Candidate> {
    let tol = part.tol.max(1e-3);
    let read = |out: V3| {
        let (ps, stands) = spun::cut(part, o, d, out)?.iter().find_map(|ps| beyond(ps, r, tol))?;
        // A ball's cap and a cone on a flat are turned bosses (`standing_revolves`). A ball's or a cone's
        // dish has no other reading, but a pocket with square walls has (decision 606-p2b.1).
        let lp = super::lettering::drawn(&ps, tol).filter(|lp| spun::curved(lp) || !stands && lp.segs.iter().any(sloped))?;
        // The flat isn't there under a dome, nor over a dish.
        let open = |s: &Seg| s.start()[1].abs() <= tol && s.end()[1].abs() <= tol;
        let segs: Vec<&Seg> = lp.segs.iter().filter(|s| !open(s)).collect();
        let (faces, area) = spun::turned_faces(part, o, d, &segs, tol)?;
        Some((lp, stands, faces, area))
    };
    let (lp, stands, faces, _) = spun::ways(o, d).filter_map(read).max_by(|a, b| a.3.total_cmp(&b.3))?;
    // Only an outline drawn along a curve is kept as one group: a ball's radius is a size.
    let confidence = if spun::curved(&lp) { super::drawn::CONFIDENCE } else { DISH };
    Some(Candidate {
        kind: if stands { Kind::Revolve } else { Kind::Pocket },
        shape: Shape::Revolve(RevolveShape { adds: stands, branch: stands, ..spun::shape(&[lp], o, d) }),
        faces,
        walls: Vec::new(),
        needs: vec![c],
        short: Vec::new(),
        confidence,
    })
}

#[cfg(test)]
mod tests {
    use crate::program::{Op, Operation};
    use crate::stl::Soup;

    /// A block 40 x 40 x 30 whose top has half an ellipse, 12 in radius and `high`, in its middle: a
    /// dish where that is below zero.
    fn block(high: f64) -> crate::mesh::Mesh {
        on_block((0..30).map(|k| (3.0 * f64::from(k)).to_radians()).map(|t| (12.0 * t.cos(), high * t.sin())).chain([(0.0, high)]))
    }

    /// The block with the rings of these radii and heights over its top, from the flat to the axis.
    fn on_block(profile: impl Iterator<Item = (f64, f64)>) -> crate::mesh::Mesh {
        const ROUND: usize = 48;
        let turn = |k: usize| (k as f64 * 360.0 / ROUND as f64).to_radians();
        let square = |k: usize, z: f64| {
            let (s, c) = turn(k).sin_cos();
            let r = 20.0 / s.abs().max(c.abs());
            [r * c, r * s, z]
        };
        let ring = |r: f64, z: f64| (0..ROUND).map(|k| [r * turn(k).cos(), r * turn(k).sin(), z]).collect::<Vec<_>>();
        let mut rings = vec![ring(0.0, 0.0)];
        rings.extend([0.0, 30.0].map(|z| (0..ROUND).map(|k| square(k, z)).collect()));
        rings.extend(profile.map(|(r, h)| ring(r, 30.0 + h)));
        let mut triangles = Vec::new();
        for w in rings.windows(2) {
            for k in 0..ROUND {
                let j = (k + 1) % ROUND;
                triangles.extend([[w[0][k], w[0][j], w[1][j]], [w[0][k], w[1][j], w[1][k]]].into_iter().filter(|t| t[0] != t[1] && t[1] != t[2] && t[2] != t[0]));
            }
        }
        crate::mesh::Mesh::weld(&Soup { triangles, ascii: false }, 1e-6)
    }

    #[test]
    fn a_dome_and_a_dish_on_a_block_are_turned() {
        for (high, wanted) in [(8.0, Operation::Join), (-8.0, Operation::Cut)] {
            let mesh = block(high);
            assert!(mesh.stats().closed(), "{:?}", mesh.stats());
            let (t, _, _) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Part");
            let [base, dome] = t.program.features.as_slice() else { panic!("{:?}", t.program.features) };
            assert!(matches!(base.op, Op::Extrude { .. }), "{base:?}");
            let Op::Revolve { sketch, operation, .. } = &dome.op else { panic!("{dome:?}") };
            assert!(*operation == wanted && sketch.group && sketch.loops[0].len() < 10, "{dome:?}");
            assert!(t.explained > 0.999, "{}", t.explained);
        }
    }

    #[test]
    fn a_balls_dish_and_a_pointed_pit_are_turned_with_their_sizes() {
        // Of a ball of radius 20 whose centre is 16 over the top.
        let ball = (0..=20).map(|k| 0.6f64.asin() * (1.0 - f64::from(k) / 20.0)).map(|t| (20.0 * t.sin(), 16.0 - 20.0 * t.cos()));
        let pit = [(12.0, 0.0), (0.0, -9.0)].into_iter();
        for mesh in [on_block(ball), on_block(pit)] {
            let (t, _, _) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Part");
            let [_, dish] = t.program.features.as_slice() else { panic!("{:?}", t.program.features) };
            let Op::Revolve { sketch, operation: Operation::Cut, .. } = &dish.op else { panic!("{dish:?}") };
            assert!(!sketch.group && sketch.loops[0].len() == 3 && !sketch.dimensions.is_empty(), "{sketch:?}");
            assert!(t.explained > 0.999, "{}", t.explained);
        }
    }

    #[test]
    fn a_cut_that_misses_the_axis_is_no_dome() {
        // A hole down the middle of a dome: the profile never gets to the axis.
        let ps = [[2.0, -5.0], [20.0, -5.0], [20.0, 0.0], [12.0, 0.0], [9.0, 4.0], [2.0, 6.0]];
        assert!(super::beyond(&ps, 12.0, 0.05).is_none());
        let ps = [[0.0, -5.0], [20.0, -5.0], [20.0, 0.0], [12.0, 0.0], [9.0, 4.0], [0.0, 6.0]];
        assert_eq!(super::beyond(&ps, 12.0, 0.05), Some((vec![[0.0, 0.0], [12.0, 0.0], [9.0, 4.0], [0.0, 6.0]], true)));
    }
}
