//! Webs (decision 9-p21.4): a thin plate that fills the space between posts and the body under
//! them, and runs into them by rounds. Its two sides face away from each other over one
//! thickness and share the walls of its free edge. Where a round as deep as the step beside it
//! joins it to a post, nothing is left of the post's wall there, so the side's loop shows only the
//! round, and [`super::extrude`] finds no wall to trace. The round says where the wall was: one
//! radius past its axis. The web is the plate between its sides, out to those walls.

use crate::faces::EdgeKind;
use crate::geom;
use crate::profile::P2;
use crate::surface::Surface;

use super::trace::{Run, Trace, trace_loop};
use super::{Candidate, Frame, Kind, Part, Prism, Shape};

/// A web's thickness is at most this share of its side's size (the square root of its area).
const THIN: f64 = 0.25;

/// The webs nothing in `others` makes.
pub fn webs(part: &Part, others: &[Candidate]) -> Vec<Candidate> {
    let mut out: Vec<Candidate> = Vec::new();
    for f in 0..part.model.faces.len() as u32 {
        if let Some(c) = web(part, f)
            && !others.iter().chain(&out).any(|o| o.adds() && c.faces.iter().all(|x| o.faces.contains(x)))
        {
            out.push(c);
        }
    }
    out
}

/// The web with side `f`, whose loop shows every edge of it.
fn web(part: &Part, f: u32) -> Option<Candidate> {
    if !part.sharp.kept(f) {
        return None;
    }
    let Surface::Plane { normal, .. } = part.surface(f)? else { return None };
    let frame = Frame::along(*normal);
    let e = frame.normal;
    let s = part.cap_side(f, e)?;
    let h = part.level(f, e);
    let [outer] = part.sharp.loops.get(f as usize)?.as_slice() else { return None };
    let inside = frame.to2(super::extrude::inside_point(part, f)?);
    let mut runs = Vec::new();
    let (mut free, mut rounds) = (Vec::new(), 0);
    for x in &outer.edges {
        let (trace, own) = match part.surface(x.other)? {
            Surface::Plane { .. } if part.is_wall(x.other, e) => (Trace::of(part.surface(x.other)?, &frame)?, !x.restored),
            // A round across the side, its axis on the outside: the wall it ran up to is one radius
            // past the axis.
            Surface::Cylinder { origin, axis, radius } if geom::dot(*axis, e).abs() <= super::WALL_SIN && (s * (frame.level(*origin) - h) - radius).abs() <= part.tol => {
                let (p, t) = (frame.to2(*origin), frame.to2(*axis));
                let l = t[0].hypot(t[1]);
                let (t, n): (P2, P2) = ([t[0] / l, t[1] / l], [-t[1] / l, t[0] / l]);
                let away = if (inside[0] - p[0]) * n[0] + (inside[1] - p[1]) * n[1] > 0.0 { -radius } else { *radius };
                rounds += 1;
                (Trace::Line { p: [p[0] + away * n[0], p[1] + away * n[1]], t }, false)
            }
            _ => return None,
        };
        if x.kind == EdgeKind::Convex {
            free.push(x.other);
        }
        let points = x.points.iter().map(|q| if own { frame.to2(*q) } else { trace.foot(frame.to2(*q)) }).collect();
        runs.push(Run { trace, points, own, push: 0.0 });
    }
    if free.is_empty() || rounds == 0 {
        return None;
    }
    // The other side: the nearest face the other way that shares the free edge.
    let thickness = |g: u32| s * (h - part.level(g, e));
    let g = (0..part.model.faces.len() as u32)
        .filter(|&g| part.sharp.kept(g) && part.cap_side(g, e) == Some(-s) && thickness(g) > part.tol)
        .filter(|&g| free.iter().all(|w| part.sharp.neighbours(g).contains(&(*w, EdgeKind::Convex))))
        .min_by(|&a, &b| thickness(a).total_cmp(&thickness(b)))?;
    if thickness(g) > THIN * part.area(f).sqrt() {
        return None;
    }
    let profile = trace_loop(&runs, part.tol.max(1e-3), part.size)?;
    let far = part.level(g, e);
    Some(Candidate {
        kind: Kind::Boss,
        shape: Shape::Prism(Prism { frame, outer: profile, islands: Vec::new(), sketch: h, to: Some(far), towards: -s, adds: true, face_point: None, taper: 0.0, draft: None }),
        // The walls of its free edge go on over the rounds beside it, which are its own.
        faces: [f, g].into_iter().chain(free).collect(),
        walls: Vec::new(),
        needs: Vec::new(),
        short: Vec::new(),
        confidence: 0.8,
    })
}

#[cfg(test)]
mod tests {
    use super::super::tests::{bounds, extruded, seen};
    use super::*;

    /// Two posts (y 0 to 7 and 27 to 34, x 0 to 4) with a 1 mm plate between them (x 3 to 4), and
    /// a round of 3 mm at each end of the plate that takes all of the post's step: 40 mm long.
    fn webbed() -> crate::mesh::Mesh {
        let mut cols: Vec<P2> = vec![[0.0, 0.0], [0.0, 7.0]];
        let turn = |k: usize| (90.0 * k as f64 / 16.0).to_radians();
        cols.extend((1..=16).map(|k| [3.0 * turn(k).sin(), 10.0 - 3.0 * turn(k).cos()]));
        cols.extend((0..=16).map(|k| [3.0 * turn(k).cos(), 24.0 + 3.0 * turn(k).sin()]));
        cols.push([0.0, 34.0]);
        let quads: Vec<[P2; 4]> = cols.windows(2).map(|w| [w[0], [4.0, w[0][1]], [4.0, w[1][1]], w[1]]).collect();
        extruded(&quads, 40.0)
    }

    #[test]
    fn a_plate_that_runs_into_its_posts_by_deep_rounds_is_one_web() {
        seen(&webbed(), |part| {
            // Nothing is left of the post's wall: each round has one plane it runs into.
            assert_eq!(part.blends.deep.len(), 2, "{:?}", part.blends.deep);
            for b in &part.blends.deep {
                let q = b.sharp_edge[0];
                assert!((q[0] - 3.0).abs() < 1e-6 && ((q[1] - 7.0).abs() < 1e-6 || (q[1] - 27.0).abs() < 1e-6), "{q:?}");
            }
            let webs = webs(part, &[]);
            assert_eq!(webs.len(), 1, "{webs:?}");
            let Shape::Prism(p) = &webs[0].shape else { panic!("no prism") };
            assert!(p.adds && (p.sketch - 3.0).abs() < 1e-6 && p.to.is_some_and(|t| (t - 4.0).abs() < 1e-6));
            let want = [7.0, 27.0, 0.0, 40.0];
            assert!(bounds(&p.outer).iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-3), "{:?}", bounds(&p.outer));
        });
    }

    #[test]
    fn a_web_another_feature_makes_is_not_proposed_again() {
        seen(&webbed(), |part| {
            let found = webs(part, &[]);
            assert!(webs(part, &found).is_empty());
        });
    }

    #[test]
    fn a_step_with_a_web_for_its_wall_is_rounded_and_not_filled() {
        seen(&webbed(), |part| {
            assert_eq!(super::super::cove::coves(part, &[]).len(), 2, "without the web nothing has the step's wall");
            assert!(super::super::cove::coves(part, &webs(part, &[])).is_empty());
        });
    }
}
