//! Grooves and slots over part of a turn, each read from its floor (decision 9-p17.5): a wall
//! round the axis inside the turned body, from an edge below to an edge above. What the body has
//! between that floor, the faces beside it and its own outline is cut over the turn the two edges
//! share. A floor whose lower edge changes on the way (a bayonet's entry, then its groove) is a
//! cut for each.

use crate::geom::{self, V3};
use crate::profile::{self, Loop, Seg};
use crate::program::Plane;
use crate::surface::Surface;

use super::revolve::{RevolveShape, SPAN_GAP, rh_trace, seg_distance};
use super::trace::Trace;
use super::{Candidate, Kind, Part, Shape};

type P2 = [f64; 2];

/// One edge of a floor at one height, over the turn from `from` to `to`.
struct Rim {
    at: P2,
    from: f64,
    to: f64,
    other: u32,
}

/// The cuts whose floors no candidate of `found` explains, in the body `half` turns.
pub(super) fn floor_cuts(part: &Part, o: V3, d: V3, half: &[Loop], found: &[Candidate]) -> Vec<Candidate> {
    let tol = part.tol.max(1e-3);
    let mut out = Vec::new();
    for f in (0..part.model.faces.len() as u32).filter(|&f| part.sharp.kept(f) && matches!(part.surface(f), Some(Surface::Cylinder { .. }))) {
        let Some(Trace::Line { p, t }) = rh_trace(part, f, o, d) else { continue };
        let taken = found.iter().any(|c| c.faces.contains(&f) && matches!(&c.shape, Shape::Revolve(r) if r.angle.is_some()));
        if taken || t[0].abs() > 1e-6 {
            continue;
        }
        // Inside the body: a floor of the body's own is on its outline.
        let hs = part.verts[f as usize].iter().map(|q| geom::dot(geom::sub(*q, o), d));
        let (lo, hi) = hs.fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| (l.min(v), h.max(v)));
        let middle = [p[0], 0.5 * (lo + hi)];
        let Some(lp) = half.iter().find(|l| l.contains(middle) && l.boundary_distance(middle) > tol) else { continue };
        let Some((m, rims)) = rims(part, f, o, d, middle[1]) else { continue };
        let (below, above): (Vec<&Rim>, Vec<&Rim>) = rims.iter().partition(|r| r.at[1] < middle[1]);
        for (b, a) in below.iter().flat_map(|b| above.iter().map(move |a| (b, a))) {
            let (from, to) = (b.from.max(a.from), b.to.min(a.to));
            if to - from >= SPAN_GAP {
                out.extend(region(part, o, d, lp, b, a).and_then(|r| cut(part, o, d, m, lp, r, (from, to), [f, b.other, a.other])));
            }
        }
    }
    out
}

/// Floor `f`'s edges at one height each, with their turn about its middle direction, which comes first.
fn rims(part: &Part, f: u32, o: V3, d: V3, level: f64) -> Option<(V3, Vec<Rim>)> {
    let tol = part.tol.max(1e-3);
    let flat = |p: V3| {
        let w = geom::sub(p, o);
        geom::sub(w, geom::scale(d, geom::dot(w, d)))
    };
    let m = geom::unit(part.verts[f as usize].iter().filter_map(|p| geom::unit(flat(*p))).fold([0.0; 3], geom::add))?;
    let side = geom::cross(d, m);
    let outer = part.sharp.loops.get(f as usize)?.iter().find(|l| l.outer)?;
    let mut out: Vec<Rim> = Vec::new();
    for e in &outer.edges {
        let (Some(first), true) = (e.points.first(), e.other != u32::MAX) else { continue };
        let at = [geom::norm(flat(*first)), geom::dot(geom::sub(*first, o), d)];
        if (at[1] - level).abs() <= tol || e.points.iter().any(|p| (geom::dot(geom::sub(*p, o), d) - at[1]).abs() > tol) {
            continue;
        }
        let turns = e.points.iter().map(|p| geom::dot(flat(*p), side).atan2(geom::dot(flat(*p), m)));
        let (from, to) = turns.fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| (l.min(v), h.max(v)));
        // A rim in pieces is one.
        match out.iter_mut().find(|r| r.other == e.other && (r.at[1] - at[1]).abs() <= tol && from <= r.to + 1e-3 && r.from <= to + 1e-3) {
            Some(r) => (r.from, r.to) = (r.from.min(from), r.to.max(to)),
            None => out.push(Rim { at, from, to, other: e.other }),
        }
    }
    Some((m, out))
}

/// Where the face beside `rim` leaves the outline: the rim itself when it is on it, else on along
/// the face to its first crossing, which the face must reach.
fn mouth(part: &Part, o: V3, d: V3, lp: &Loop, rim: &Rim) -> Option<P2> {
    let tol = part.tol.max(1e-3);
    if lp.boundary_distance(rim.at) <= tol {
        return Some(rim.at);
    }
    let Trace::Line { t, .. } = rh_trace(part, rim.other, o, d)? else { return None };
    let along = |q: P2| (q[0] - rim.at[0]) * t[0] + (q[1] - rim.at[1]) * t[1];
    let reach = part.verts[rim.other as usize].iter().map(|p| {
        let w = geom::sub(*p, o);
        let h = geom::dot(w, d);
        along([geom::norm(geom::sub(w, geom::scale(d, h))), h])
    });
    let far = reach.max_by(|x, y| x.abs().total_cmp(&y.abs()))?;
    let t = [t[0] * far.signum(), t[1] * far.signum()];
    lp.segs
        .iter()
        .filter_map(|s| {
            let Seg::Line { a, b } = s else { return None };
            let (u, w) = ([b[0] - a[0], b[1] - a[1]], [a[0] - rim.at[0], a[1] - rim.at[1]]);
            let det = u[0] * t[1] - u[1] * t[0];
            if det.abs() < 1e-9 {
                return None;
            }
            let s = (u[0] * w[1] - u[1] * w[0]) / det;
            let q = [rim.at[0] + s * t[0], rim.at[1] + s * t[1]];
            (s > tol && seg_distance(&Seg::Line { a: *a, b: *b }, q) <= tol).then_some((s, q))
        })
        .min_by(|x, y| x.0.total_cmp(&y.0))
        .and_then(|(s, q)| (s <= far.abs() + tol).then_some(q))
}

/// The closed region between the floor from `b` to `a`, the faces beside it and the outline, by
/// the shorter way round the outline.
fn region(part: &Part, o: V3, d: V3, lp: &Loop, b: &Rim, a: &Rim) -> Option<Loop> {
    let tol = part.tol.max(1e-3);
    let (from, to) = (mouth(part, o, d, lp, a)?, mouth(part, o, d, lp, b)?);
    let ways = [lp.clone(), lp.reversed()].into_iter().filter_map(|l| {
        let segs = [vec![Seg::Line { a: to, b: b.at }, Seg::Line { a: b.at, b: a.at }, Seg::Line { a: a.at, b: from }], way(&l, from, to, tol)?].concat();
        let segs = segs.into_iter().filter(|s| (s.start()[0] - s.end()[0]).hypot(s.start()[1] - s.end()[1]) > tol).collect();
        Some(Loop { segs })
    });
    ways.filter(|l| l.area() > tol * tol).min_by(|x, y| x.area().total_cmp(&y.area()))
}

/// Along the loop from `from` to `to`, both on straight parts of it.
fn way(lp: &Loop, from: P2, to: P2, tol: f64) -> Option<Vec<Seg>> {
    let n = lp.segs.len();
    let on = |q: P2| (0..n).filter(|&i| matches!(lp.segs[i], Seg::Line { .. })).min_by(|&i, &j| seg_distance(&lp.segs[i], q).total_cmp(&seg_distance(&lp.segs[j], q))).filter(|&i| seg_distance(&lp.segs[i], q) <= tol);
    let (i, j) = (on(from)?, on(to)?);
    let ahead = |q: P2| (q[0] - lp.segs[i].start()[0]).hypot(q[1] - lp.segs[i].start()[1]);
    if i == j && ahead(to) >= ahead(from) {
        return Some(vec![Seg::Line { a: from, b: to }]);
    }
    let mut out = vec![Seg::Line { a: from, b: lp.segs[i].end() }];
    let between = if i == j { n - 1 } else { (j + n - i) % n - 1 };
    out.extend((1..=between).map(|k| lp.segs[(i + k) % n].clone()));
    out.push(Seg::Line { a: lp.segs[j].start(), b: to });
    Some(out)
}

/// `region` cut over the turn `(from, to)` about direction `m`, where the part is empty there.
#[allow(clippy::too_many_arguments)]
fn cut(part: &Part, o: V3, d: V3, m: V3, lp: &Loop, region: Loop, (from, to): (f64, f64), beside: [u32; 3]) -> Option<Candidate> {
    let tol = part.tol.max(1e-3);
    let dir = |a: f64| geom::add(geom::scale(m, a.cos()), geom::scale(geom::cross(d, m), a.sin()));
    let mid = dir(0.5 * (from + to));
    let q = region.region_point(&[])?;
    if !lp.contains(q) || part.mesh.contains(geom::add(o, geom::add(geom::scale(mid, q[0]), geom::scale(d, q[1])))) {
        return None;
    }
    let rh = |p: V3| {
        let w = geom::sub(p, o);
        let h = geom::dot(w, d);
        [geom::norm(geom::sub(w, geom::scale(d, h))), h]
    };
    // Its own faces: not those the body's outline makes. Its walls: planes through the axis at its ends.
    let own = |f: u32| part.sharp.kept(f) && part.verts[f as usize].iter().any(|p| lp.boundary_distance(rh(*p)) > tol && region.boundary_distance(rh(*p)) <= tol);
    let ends = [dir(from), dir(to)];
    let wall = |g: u32| match part.surface(g) {
        Some(Surface::Plane { normal, .. }) => {
            geom::dot(*normal, d).abs() <= super::WALL_SIN
                && ends.iter().any(|e| {
                    let n = geom::cross(d, *e);
                    part.verts[g as usize].iter().all(|p| geom::dot(geom::sub(*p, o), n).abs() <= tol && geom::dot(geom::sub(*p, o), *e) > 0.0)
                })
        }
        _ => false,
    };
    let mut faces: Vec<u32> = beside.into_iter().filter(|&f| own(f)).collect();
    faces.extend(part.sharp.neighbours(beside[0]).into_iter().map(|(g, _)| g).filter(|&g| part.sharp.kept(g) && wall(g)));
    faces.sort_unstable();
    faces.dedup();
    Some(Candidate {
        kind: Kind::Pocket,
        shape: Shape::Revolve(RevolveShape {
            plane: Plane::Frame { origin: o, x_dir: mid, y_dir: d },
            x: mid,
            y: d,
            loops: vec![if region.signed_area() < 0.0 { region.reversed() } else { region }],
            origin: o,
            dir: d,
            up: true,
            angle: Some(profile::snap((to - from).to_degrees(), 0.01)),
            adds: false,
            radial: mid,
            branch: false,
            opening: None,
        }),
        faces,
        walls: Vec::new(),
        needs: Vec::new(),
        short: Vec::new(),
        confidence: 0.85,
    })
}
