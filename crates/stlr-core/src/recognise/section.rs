//! Sweeps whose section isn't a round (issue #439 part 4): a half-round handle, an angle or a flat
//! bar with round edges, along a path of straight legs and bends.
//!
//! In a bend every face turns about the bend's axis, and along a leg every face runs the leg's way.
//! So the section is read off a leg, next to a bend, and the path goes from there both ways as long
//! as what comes next has that section.

use super::sweep::{self, Flat, Piece, Ring, SweepShape};
use super::{CAP_COS, Candidate, Kind, Part, Shape};
use crate::evaluate::rotate;
use crate::geom::{self, V3};
use crate::profile::{Loop, Seg};
use crate::program::Curve;
use crate::surface::Surface;

type P2 = [f64; 2];

/// Faces that turn about one axis from `a0` through `span`, seen as a bend about no radius yet.
struct Bend {
    ring: Ring,
    /// The points where it starts and where it ends.
    ends: [Vec<V3>; 2],
}

/// How a piece of the path goes on: straight, or about an axis.
enum Go {
    Straight(f64),
    Round { centre: V3, axis: V3, turn: f64 },
}

/// The section, about the path: where a point of it is from the path's, along `u` and `v`.
#[derive(Clone, Copy)]
struct At {
    p: V3,
    dir: V3,
    u: V3,
    v: V3,
}

impl At {
    fn seen(&self, p: V3) -> P2 {
        let w = geom::sub(p, self.p);
        [geom::dot(w, self.u), geom::dot(w, self.v)]
    }
    fn on(&self, len: f64) -> At {
        At { p: geom::add(self.p, geom::scale(self.dir, len)), ..*self }
    }
}

pub(super) fn sections(part: &Part) -> Vec<Candidate> {
    let tol = part.tol.max(1e-3);
    let bends = bends(part, tol);
    let mut used = vec![false; bends.len()];
    let mut out = Vec::new();
    for k in 0..bends.len() {
        if !used[k] {
            out.extend(from(part, &bends, k, &mut used, tol));
        }
    }
    out
}

fn bends(part: &Part, tol: f64) -> Vec<Bend> {
    let mut groups: Vec<(V3, V3, Vec<u32>)> = Vec::new();
    for f in 0..part.model.faces.len() as u32 {
        let (origin, axis) = match part.surface(f) {
            Some(Surface::Torus { centre, axis, .. }) => (*centre, *axis),
            Some(Surface::Cylinder { origin, axis, .. }) => (*origin, *axis),
            Some(Surface::Cone { apex, axis, .. }) => (*apex, *axis),
            _ => continue,
        };
        if part.area(f) < tol {
            continue;
        }
        match groups.iter_mut().find(|g| geom::dot(g.1, axis).abs() >= 1.0 - 1e-4 && sweep::off_line(origin, g.0, g.1) <= 2.0 * tol) {
            Some(g) => g.2.push(f),
            None => groups.push((origin, axis, vec![f])),
        }
    }
    let tau = std::f64::consts::TAU;
    let mut out = Vec::new();
    for (centre, axis, faces) in groups {
        let (ex, _) = geom::frame(axis);
        let ey = geom::cross(axis, ex);
        let points: Vec<V3> = faces.iter().flat_map(|&f| part.verts[f as usize].iter().copied()).collect();
        let angle = |p: &V3| {
            let w = geom::sub(*p, centre);
            geom::dot(w, ey).atan2(geom::dot(w, ex)).rem_euclid(tau)
        };
        let mut angles: Vec<f64> = points.iter().map(angle).collect();
        angles.sort_by(f64::total_cmp);
        if angles.len() < 4 {
            continue;
        }
        let (widest, gap) = sweep::widest_gap(&angles);
        let (a0, span) = (angles[(widest + 1) % angles.len()], tau - gap);
        if !(0.05..=1.5 * std::f64::consts::PI).contains(&span) {
            continue;
        }
        // How far round from the start, a hair before it counted as before it.
        let past = |p: &V3| (angle(p) - a0 + 1.0).rem_euclid(tau) - 1.0;
        let ends = [0.0, span].map(|a| points.iter().copied().filter(|p| (past(p) - a).abs() * sweep::off_line(*p, centre, axis) <= tol).collect::<Vec<V3>>());
        if ends.iter().all(|e| e.len() > 1) {
            out.push(Bend { ring: Ring { centre, axis, ex, ey, major: 1.0, minor: 0.0, a0, span, groove: false }, ends });
        }
    }
    out
}

/// The sweep through the bend `k`, if a leg beside it has a section that goes on round it.
fn from(part: &Part, bends: &[Bend], k: usize, used: &mut [bool], tol: f64) -> Option<Candidate> {
    let bend = &bends[k];
    // The section just past an end of the bend, seen from the bend's axis: x is how far out.
    let (outline, at) = bend.ring.ends().into_iter().enumerate().find_map(|(e, (p, dir))| {
        let out = geom::sub(p, bend.ring.centre);
        let frame = At { p: bend.ring.centre, dir, u: out, v: bend.ring.axis };
        let h = geom::dot(bend.ring.centre, dir) + 5.0 * tol;
        let loops = crate::slice::section(part.mesh, dir, frame.u, frame.v, h, 0.5 * tol)?;
        let by = [-geom::dot(frame.p, frame.u), -geom::dot(frame.p, frame.v)];
        let loops: Vec<Loop> = loops.iter().map(|l| moved(l, |p| [p[0] + by[0], p[1] + by[1]])).collect();
        let around = |l: &&Loop| bend.ends[e].iter().filter(|p| l.boundary_distance(frame.seen(**p)) <= 3.0 * tol).count();
        let outer = loops.iter().filter(|l| around(l) > 0).max_by(|a, b| a.area().total_cmp(&b.area()))?;
        let holes = loops.iter().filter(|l| !std::ptr::eq(*l, outer) && outer.contains(l.interior_point()));
        let all: Vec<Loop> = std::iter::once(outer).chain(holes).cloned().collect();
        // A round of a solid turns about a line in it or on it, a bend about one beside it.
        (outer.circle().is_none() && outer.polygon().iter().all(|p| p[0] > 3.0 * tol)).then_some((all, frame))
    })?;
    let middle = middle(&outline[0]);
    let section: Vec<Loop> = outline.iter().map(|l| moved(l, |p| [p[0] - middle[0], p[1] - middle[1]])).collect();
    let reach = section[0].polygon().iter().map(|p| p[0].hypot(p[1])).fold(0.0, f64::max);
    let mut rings = vec![Ring { centre: geom::add(at.p, geom::scale(at.v, middle[1])), major: middle[0], minor: reach, ..bend.ring.clone() }];
    used[k] = true;
    let mut sides: Vec<Vec<Piece>> = Vec::new();
    let mut frames = Vec::new();
    for e in 0..2 {
        let (p, dir) = rings[0].ends()[e];
        let u = geom::unit(geom::sub(p, rings[0].centre))?;
        let mut at = At { p, dir, u, v: at.v };
        let mut pieces = Vec::new();
        // The next bend with that section, else the flat face where the leg ends.
        while let Some((len, next)) = stop(part, bends, used, &at, &section, reach, tol) {
            if len > tol {
                pieces.push(Piece::Leg { from: at.p, dir: at.dir, len });
            }
            at = at.on(len);
            let Some((j, entry)) = next else { break };
            used[j] = true;
            let g = &bends[j].ring;
            let w = geom::sub(at.p, g.centre);
            let level = geom::dot(w, g.axis);
            let major = geom::norm(geom::sub(w, geom::scale(g.axis, level)));
            rings.push(Ring { centre: geom::add(g.centre, geom::scale(g.axis, level)), major, minor: reach, ..g.clone() });
            pieces.push(Piece::Bend { ring: rings.len() - 1, entry });
            let turn = if entry == 0 { g.span } else { -g.span };
            let turned = |x: V3| rotate(x, [0.0; 3], g.axis, turn);
            at = At { p: rings.last()?.ends()[1 - entry].0, dir: turned(at.dir), u: turned(at.u), v: turned(at.v) };
        }
        sides.push(pieces);
        frames.push(at);
    }
    let mut path = sweep::backwards(&sides[0]);
    path.push(Piece::Bend { ring: 0, entry: 0 });
    path.extend(sides[1].iter().copied());
    if !path.iter().any(|p| matches!(p, Piece::Leg { .. })) {
        return None;
    }
    let mut flats = sweep::flats(part, &rings, &path, tol, false)?.into_iter();
    let Flat { start, dir, normal, path } = flats.next()?;
    let mut shape = SweepShape { start, dir, normal, path, then: flats.collect(), radii: Vec::new(), section: Vec::new(), cuts: false };
    // A bar with flat sides along the bends' one plane is an outline pushed across it, and its round
    // edges are fillets (decision 439-p4.2).
    let across = geom::dot(frames[0].v, shape.normal).abs() > 0.5;
    if shape.then.is_empty() && boxed(&section, across, tol) {
        return None;
    }
    // As the section's sketch sees it, at the path's start.
    let (x, y) = (shape.normal, geom::cross(shape.dir, shape.normal));
    let seen = |p: P2| {
        let w = geom::add(geom::scale(frames[0].u, p[0]), geom::scale(frames[0].v, p[1]));
        [geom::dot(w, x), geom::dot(w, y)]
    };
    let snap_tol = (0.2 * part.tol).min(0.01);
    shape.section = section.iter().map(|l| moved(l, seen)).map(|l| if l.signed_area() < 0.0 { l.reversed() } else { l }).map(|l| crate::profile::typed_loop(&l, snap_tol, part.tol)).collect();
    let faces = made(part, &shape, tol);
    // All round the section, or it is a piece of something else.
    if faces.is_empty() {
        return None;
    }
    Some(Candidate { kind: Kind::Sweep, shape: Shape::Sweep(shape), faces, walls: Vec::new(), needs: Vec::new(), short: Vec::new(), confidence: 0.85 })
}

/// How far from `at` the section goes on, and the bend it goes into, by its end.
fn stop(part: &Part, bends: &[Bend], used: &[bool], at: &At, section: &[Loop], reach: f64, tol: f64) -> Option<(f64, Option<(usize, usize)>)> {
    let next = (0..bends.len()).filter(|&j| !used[j]).flat_map(|j| (0..2).map(move |e| (j, e))).filter_map(|(j, e)| {
        let (p, away) = bends[j].ring.ends()[e];
        let t = geom::dot(geom::sub(p, at.p), at.dir);
        let fits = || bends[j].ends[e].iter().all(|p| section.iter().any(|l| l.boundary_distance(at.seen(*p)) <= 3.0 * tol));
        (t > -2.0 * tol && geom::dot(away, at.dir) <= -(1.0 - 1e-3) && fits()).then_some((t.max(0.0), Some((j, e))))
    });
    let caps = (0..part.model.faces.len() as u32).filter_map(|f| {
        let Some(Surface::Plane { point, normal }) = part.surface(f) else { return None };
        let t = geom::dot(geom::sub(*point, at.p), at.dir);
        let near = || part.verts[f as usize].iter().any(|p| { let q = at.seen(*p); q[0].hypot(q[1]) <= reach + tol });
        (t > tol && geom::dot(*normal, at.dir).abs() >= CAP_COS && near()).then_some((t, None))
    });
    next.chain(caps).min_by(|a, b| a.0.total_cmp(&b.0))
}

/// The point of a section that the path runs through: the middle of its one great arc (a half-round
/// is drawn about it), or of the box round it.
fn middle(l: &Loop) -> P2 {
    let great: Vec<P2> = l.segs.iter().filter_map(|s| if let Seg::Arc { c, .. } = s { (s.sweep().abs() > 2.6).then_some(*c) } else { None }).collect();
    if let [c] = great[..] {
        return c;
    }
    let (lo, hi) = l.polygon().iter().fold(([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]), |(lo, hi), p| ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])]));
    [0.5 * (lo[0] + hi[0]), 0.5 * (lo[1] + hi[1])]
}

/// Whether a section is a plain bar's: flat on both sides across the bends' axis (`across`: that is
/// its y), and nothing but rounds between them.
fn boxed(section: &[Loop], across: bool, tol: f64) -> bool {
    let [l] = section else { return false };
    let k = usize::from(across);
    let sides = |i: usize| l.segs.iter().filter(|s| matches!(s, Seg::Line { a, b } if (a[i] - b[i]).abs() <= tol)).count();
    let square = l.segs.iter().all(|s| match s {
        Seg::Line { a, b } => (a[0] - b[0]).abs() <= tol || (a[1] - b[1]).abs() <= tol,
        _ => s.sweep().abs() <= 3.2,
    });
    square && sides(k) == 2 && sides(1 - k) != 1 && l.segs.len() <= 8 && l.segs.len() != 6
}

fn moved(l: &Loop, to: impl Fn(P2) -> P2) -> Loop {
    let [o, x, y] = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]].map(&to);
    let flips = (x[0] - o[0]) * (y[1] - o[1]) < (x[1] - o[1]) * (y[0] - o[0]);
    let segs = l.segs.iter().map(|s| match s {
        Seg::Line { a, b } => Seg::Line { a: to(*a), b: to(*b) },
        Seg::Arc { c, r, a, b, ccw } => Seg::Arc { c: to(*c), r: *r, a: to(*a), b: to(*b), ccw: *ccw != flips },
        Seg::Circle { c, r } => Seg::Circle { c: to(*c), r: *r },
    });
    Loop { segs: segs.collect() }
}

/// The faces the sweep makes: with every point on the section's outline where the path passes it, or
/// on an end of it.
fn made(part: &Part, s: &SweepShape, tol: f64) -> Vec<u32> {
    let mut at = At { p: s.start, dir: s.dir, u: s.normal, v: geom::cross(s.dir, s.normal) };
    // Each piece, with the frame at its start.
    let mut pieces: Vec<(At, Go)> = Vec::new();
    for f in s.flats() {
        for c in &f.path {
            match c {
                Curve::Arc { center, start, end, ccw, .. } => {
                    let a = |q: &P2| (q[1] - center[1]).atan2(q[0] - center[0]);
                    let turn = (a(end) - a(start)) * if *ccw { 1.0 } else { -1.0 };
                    let (centre, axis, turn) = (f.world(*center), geom::scale(f.normal, if *ccw { 1.0 } else { -1.0 }), turn.rem_euclid(std::f64::consts::TAU));
                    pieces.push((at, Go::Round { centre, axis, turn }));
                    let turned = |x: V3| rotate(x, [0.0; 3], axis, turn);
                    at = At { p: rotate(at.p, centre, axis, turn), dir: turned(at.dir), u: turned(at.u), v: turned(at.v) };
                }
                _ => {
                    let len = (c.end()[0] - c.start()[0]).hypot(c.end()[1] - c.start()[1]);
                    pieces.push((at, Go::Straight(len)));
                    at = at.on(len);
                }
            }
        }
    }
    let first = At { p: s.start, dir: s.dir, u: s.normal, v: geom::cross(s.dir, s.normal) };
    let band = 3.0 * tol;
    let off = |q: P2| s.section.iter().map(|l| l.boundary_distance(q)).fold(f64::INFINITY, f64::min);
    let on_side = |p: V3| {
        pieces.iter().any(|(at, go)| match *go {
            Go::Straight(len) => (-band..=len + band).contains(&geom::dot(geom::sub(p, at.p), at.dir)) && off(at.seen(p)) <= band,
            Go::Round { centre, axis, turn } => {
                // Turned back to where the bend starts.
                let (x, y) = (geom::cross(at.dir, axis), at.dir);
                let w = geom::sub(p, centre);
                let far = geom::norm(geom::sub(w, geom::scale(axis, geom::dot(w, axis))));
                let angle = geom::dot(w, y).atan2(geom::dot(w, x));
                let angle = if angle < -band / far.max(band) { angle + std::f64::consts::TAU } else { angle };
                angle <= turn + band / far.max(band) && off(at.seen(rotate(p, centre, axis, -angle))) <= band
            }
        })
    };
    let on_end = |p: V3| {
        [first, at].iter().any(|e| {
            let q = e.seen(p);
            geom::dot(geom::sub(p, e.p), e.dir).abs() <= band && (off(q) <= band || s.section[0].contains(q))
        })
    };
    let all = |f: u32, on: &dyn Fn(V3) -> bool| !part.verts[f as usize].is_empty() && part.verts[f as usize].iter().all(|p| on(*p));
    (0..part.model.faces.len() as u32).filter(|&f| all(f, &on_side) || all(f, &on_end)).collect()
}

#[cfg(test)]
mod tests {
    use super::super::sweep::tests::{carried, circle};

    fn tree(mesh: &crate::mesh::Mesh) -> (Vec<&'static str>, Vec<(String, f64)>) {
        let t = crate::assemble::tree_and_candidates(mesh, 0.05, u64::MAX, "Part").0;
        let (off, _) = crate::evaluate::score(&t.program, mesh, 0.05).expect("a score");
        assert!(off.surface_share < 1e-3, "{off:?}");
        (t.kinds.iter().map(|k| k.1).collect(), t.program.parameters.iter().map(|p| (p.name.clone(), p.value)).collect())
    }

    #[test]
    fn a_half_round_handle_is_one_sweep() {
        let half: Vec<[f64; 2]> = circle(5.0, 0.0, 190.0, 19).into_iter().map(|p| [p[0], p[1] - 2.0]).collect();
        let (kinds, sizes) = tree(&carried(&[(20.0, None), (12.0, Some(true)), (50.0, None), (12.0, Some(true)), (20.0, None)], &half, false));
        assert_eq!(kinds, ["sweep"]);
        let has = |n: &str, v: f64| sizes.iter().any(|(m, w)| m == n && *w == v);
        assert!(has("base_radius", 5.0) && has("base_bend_radius", 12.0) && has("base_leg_2", 50.0), "{sizes:?}");
    }

    #[test]
    fn a_square_bar_bent_in_two_planes_is_one_sweep_and_in_one_plane_an_outline() {
        let square = [[-3.0, -3.0], [3.0, -3.0], [3.0, 3.0], [-3.0, 3.0]];
        let (kinds, sizes) = tree(&carried(&[(30.0, None), (12.0, Some(true)), (25.0, None), (12.0, Some(false)), (30.0, None)], &square, false));
        assert_eq!(kinds, ["sweep"], "{sizes:?}");
        let (kinds, _) = tree(&carried(&[(30.0, None), (12.0, Some(true)), (25.0, None)], &square, false));
        assert!(!kinds.contains(&"sweep"), "{kinds:?}");
    }

    #[test]
    fn an_angle_keeps_its_section_round_a_bend() {
        let angle = [[0.0, 0.0], [12.0, 0.0], [12.0, 2.0], [2.0, 2.0], [2.0, 12.0], [0.0, 12.0]];
        let (kinds, _) = tree(&carried(&[(30.0, None), (20.0, Some(true)), (40.0, None)], &angle.map(|p| [p[0] - 1.0, p[1] - 1.0]), false));
        assert_eq!(kinds, ["sweep"]);
    }
}
