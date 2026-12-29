//! Sweeps (issue #9 part 8b, decision 9-p8b2.1): a round section carried along a path of straight
//! legs and bends, as a bent tube or rod is drawn. A bend alone is a partial revolve (`revolve`);
//! a bend with a leg is a sweep.
//!
//! The bends are rings of torus faces that share a centre, an axis and a major radius. A leg is
//! a cylinder of the bend's minor radius whose axis runs on from a bend's end, along the bend's
//! direction there. Legs and bends chain end to end, each bend in a plane of its own if need be
//! (decision 439-p3.1); the path starts at a free end.
//!
//! A round-bottomed groove is the same seen from inside, half a section or so, and often closed: a
//! cut along the path (decision 439-p1.1).

use crate::geom::{self, V3};
use crate::program::{Curve, Plane, WorldPlane};
use crate::surface::Surface;

use super::{Candidate, Kind, Part, Shape};

/// A sweep: its path in the plane through `start`, square to `normal`, with x along `dir`.
#[derive(Debug, Clone)]
pub struct SweepShape {
    pub start: V3,
    /// The path's direction at its start.
    pub dir: V3,
    /// The path plane's normal.
    pub normal: V3,
    /// Lines and arcs in the path plane's coordinates, from (0, 0) along +x.
    pub path: Vec<Curve>,
    /// Where the path goes on in other planes, in order.
    pub then: Vec<Flat>,
    /// The section's circles, largest first: a tube's outside and its bore, or a rod's outside.
    pub radii: Vec<f64>,
    /// Any other section, in its plane's coordinates: its outline, then its holes (`section.rs`).
    pub section: Vec<crate::profile::Loop>,
    /// Whether it cuts a groove.
    pub cuts: bool,
}

/// A stretch of a path in one plane: as [`SweepShape`]'s own.
#[derive(Debug, Clone)]
pub struct Flat {
    pub start: V3,
    pub dir: V3,
    pub normal: V3,
    pub path: Vec<Curve>,
}

impl Flat {
    pub(super) fn world(&self, q: [f64; 2]) -> V3 {
        geom::add(self.start, self.along(q))
    }

    /// `q` as a direction.
    fn along(&self, q: [f64; 2]) -> V3 {
        geom::add(geom::scale(self.dir, q[0]), geom::scale(geom::cross(self.normal, self.dir), q[1]))
    }

    pub fn plane(&self) -> Plane {
        Plane::Frame { origin: self.start, x_dir: self.dir, y_dir: geom::cross(self.normal, self.dir) }
    }
}

impl SweepShape {
    /// Every stretch of the path.
    pub(super) fn flats(&self) -> Vec<Flat> {
        let first = Flat { start: self.start, dir: self.dir, normal: self.normal, path: self.path.clone() };
        std::iter::once(first).chain(self.then.iter().cloned()).collect()
    }

    /// The path drawn on the world plane it lies in, if it lies in one: so that it can follow the
    /// face it is cut into.
    pub fn on_world_plane(&self) -> Option<(Plane, Vec<Curve>)> {
        let world = [WorldPlane::XY, WorldPlane::XZ, WorldPlane::YZ].into_iter().find(|w| geom::dot(w.axes().0, self.normal).abs() > 1.0 - 1e-9)?;
        let (n, x, y) = world.axes();
        let flat = Flat { start: self.start, dir: self.dir, normal: self.normal, path: Vec::new() };
        let round = |v: f64| (v * 1e9).round() / 1e9 + 0.0;
        let at = |q: [f64; 2]| {
            let p = flat.world(q);
            [round(geom::dot(p, x)), round(geom::dot(p, y))]
        };
        let same = geom::dot(n, self.normal) > 0.0;
        let path = self.path.iter().map(|c| match c {
            Curve::Line([a, b]) => Curve::Line([at(*a), at(*b)]),
            Curve::Arc { center, radius, start, end, ccw } => Curve::Arc { center: at(*center), radius: *radius, start: at(*start), end: at(*end), ccw: *ccw == same },
            Curve::Circle { center, radius } => Curve::Circle { center: at(*center), radius: *radius },
        });
        Some((Plane::World { world, offset: round(geom::dot(self.start, n)).into() }, path.collect()))
    }

    /// The path's plane: x along the start's direction, y = normal × x.
    pub fn path_plane(&self) -> Plane {
        Plane::Frame { origin: self.start, x_dir: self.dir, y_dir: geom::cross(self.normal, self.dir) }
    }

    /// The section's plane, square to the path at its start (x × y is `dir`).
    pub fn section_plane(&self) -> Plane {
        Plane::Frame { origin: self.start, x_dir: self.normal, y_dir: geom::cross(self.dir, self.normal) }
    }
}

/// A bend: a ring of tori, from angle `a0` turning `span` radians about `axis`.
#[derive(Debug, Clone)]
pub(super) struct Ring {
    pub(super) centre: V3,
    pub(super) axis: V3,
    pub(super) ex: V3,
    pub(super) ey: V3,
    pub(super) major: f64,
    pub(super) minor: f64,
    pub(super) a0: f64,
    pub(super) span: f64,
    /// Whether it is a groove's: seen from inside, with part of its section open.
    pub(super) groove: bool,
}

/// How much of its section a groove shows, in radians: half when its middle is on the face it is
/// cut into.
const GROOVE: std::ops::RangeInclusive<f64> = 0.7 * std::f64::consts::PI..=1.5 * std::f64::consts::PI;

/// Whether the cylinder `f` about `axis` is seen from outside.
fn outside(part: &Part, f: u32, origin: V3, axis: V3) -> Option<bool> {
    let t = *part.model.faces[f as usize].triangles.first()? as usize;
    let (normal, _) = part.mesh.normal_area(t)?;
    let from = geom::sub(part.mesh.corners(t)?[0], origin);
    Some(geom::dot(normal, geom::sub(from, geom::scale(axis, geom::dot(from, axis)))) > 0.0)
}

impl Ring {
    /// Its two ends, each with the direction leading away from the bend there.
    pub(super) fn ends(&self) -> [(V3, V3); 2] {
        let at = |a: f64| geom::add(self.centre, geom::add(geom::scale(self.ex, self.major * a.cos()), geom::scale(self.ey, self.major * a.sin())));
        let out = |a: f64| geom::add(geom::scale(self.ex, -a.sin()), geom::scale(self.ey, a.cos()));
        let a1 = self.a0 + self.span;
        [(at(self.a0), geom::scale(out(self.a0), -1.0)), (at(a1), out(a1))]
    }
}

/// A piece of the path in the world.
#[derive(Debug, Clone, Copy)]
pub(super) enum Piece {
    Leg { from: V3, dir: V3, len: f64 },
    /// A ring, entered at end `entry` (0 or 1).
    Bend { ring: usize, entry: usize },
}

/// The bends of the part: torus faces of one centre, axis and major radius, by their outside
/// (largest) minor radius, with the turn their vertices cover.
fn rings(part: &Part, tol: f64) -> Vec<Ring> {
    let mut groups: Vec<(V3, V3, f64, f64, Vec<u32>)> = Vec::new();
    for f in 0..part.model.faces.len() as u32 {
        let Some(Surface::Torus { centre, axis, major, minor }) = part.surface(f) else { continue };
        if *major <= *minor + tol || part.area(f) < tol * tol {
            continue;
        }
        let near = |g: &(V3, V3, f64, f64, Vec<u32>)| {
            geom::norm(geom::sub(g.0, *centre)) <= 2.0 * tol && geom::dot(g.1, *axis).abs() >= 1.0 - 1e-4 && (g.2 - major).abs() <= 2.0 * tol && (g.3 - minor).abs() <= 2.0 * tol
        };
        match groups.iter_mut().find(|g| near(g)) {
            Some(g) => g.4.push(f),
            None => groups.push((*centre, *axis, *major, *minor, vec![f])),
        }
    }
    let mut out: Vec<Ring> = Vec::new();
    for (centre, axis, major, minor, faces) in groups {
        let (ex, _) = geom::frame(axis);
        let ey = geom::cross(axis, ex);
        // Each vertex's angle round the axis, and round the section's circle.
        let tau = std::f64::consts::TAU;
        let (mut angles, mut round): (Vec<f64>, Vec<f64>) = faces
            .iter()
            .flat_map(|&f| part.verts[f as usize].iter())
            .map(|p| {
                let w = geom::sub(*p, centre);
                let h = geom::dot(w, axis);
                (geom::dot(w, ey).atan2(geom::dot(w, ex)).rem_euclid(tau), h.atan2(geom::norm(geom::sub(w, geom::scale(axis, h))) - major).rem_euclid(tau))
            })
            .unzip();
        angles.sort_by(f64::total_cmp);
        round.sort_by(f64::total_cmp);
        if angles.len() < 3 {
            continue;
        }
        let (widest, gap) = widest_gap(&angles);
        let span = tau - gap;
        // A bend goes all round its section, a groove's about half; a round along an edge (a blend)
        // a quarter at most.
        let open = widest_gap(&round).1;
        let inside = || {
            let t = part.model.faces[faces[0] as usize].triangles[0] as usize;
            part.mesh.normal_area(t).zip(part.mesh.corners(t)).is_some_and(|((n, _), c)| {
                let w = geom::sub(c[0], centre);
                let out = geom::sub(w, geom::scale(axis, geom::dot(w, axis)));
                let middle = geom::scale(out, major / geom::norm(out).max(1e-12));
                geom::dot(n, geom::sub(w, middle)) < 0.0
            })
        };
        let groove = open > std::f64::consts::FRAC_PI_2;
        if span < 1e-2 || gap < 1e-2 || groove && !(GROOVE.contains(&(tau - open)) && inside()) {
            continue;
        }
        let ring = Ring { centre, axis, ex, ey, major, minor, a0: angles[(widest + 1) % angles.len()], span, groove };
        // A tube's bore is a smaller ring on the same centre: the outside's is the bend.
        match out.iter_mut().find(|r| r.groove == groove && geom::norm(geom::sub(r.centre, centre)) <= 2.0 * tol && geom::dot(r.axis, axis).abs() >= 1.0 - 1e-4 && (r.major - major).abs() <= 2.0 * tol) {
            Some(r) if r.minor < minor => *r = ring,
            Some(_) => {}
            None => out.push(ring),
        }
    }
    out
}

/// The legs a path can be read from: whole cylinders seen from outside, or a groove's (the last of the
/// five), each with its face, a point on its axis, the axis and the radius.
fn whole_legs(part: &Part) -> Vec<(u32, V3, V3, f64, bool)> {
    (0..part.model.faces.len() as u32)
        .filter_map(|f| {
            let Some(Surface::Cylinder { origin, axis, radius }) = part.surface(f) else { return None };
            let outside = outside(part, f, *origin, *axis)?;
            let round = turn(&part.verts[f as usize], *origin, *axis);
            let whole = if outside { round >= 1.5 * std::f64::consts::PI } else { GROOVE.contains(&round) };
            whole.then_some((f, *origin, *axis, *radius, !outside))
        })
        .collect()
}

/// Moves each end of a bend to where the leg or the bend after it touches it (decision 439-p3.2). A
/// facet or two of a bend can be read as the next piece's: where no leg parts two bends, both then
/// seem to end some degrees early, each along a line of its own.
fn tangent_ends(part: &Part, rings: &mut [Ring], tol: f64) {
    // How far an end is moved, in radians: less is as read, and more is another bend.
    const MOVED: std::ops::Range<f64> = 0.01..0.3;
    let legs = whole_legs(part);
    let old = rings.to_vec();
    for (i, g) in rings.iter_mut().enumerate() {
        let on = |p: V3| (geom::norm(geom::sub(p, g.centre)) - g.major).abs() <= 2.0 * tol;
        let mut at: Vec<V3> = Vec::new();
        for (_, o, a, ..) in legs.iter().filter(|l| l.4 == g.groove && (l.3 - g.minor).abs() <= 2.0 * tol && geom::dot(l.2, g.axis).abs() <= 1e-3) {
            at.push(geom::add(*o, geom::scale(*a, geom::dot(geom::sub(g.centre, *o), *a))));
        }
        for (_, h) in old.iter().enumerate().filter(|(k, h)| *k != i && h.groove == g.groove && (h.minor - g.minor).abs() <= 2.0 * tol) {
            // Two circles that touch do so along the line both planes share, or, in one plane, on the
            // line through both centres.
            let along = geom::unit(geom::cross(g.axis, h.axis)).filter(|_| geom::dot(g.axis, h.axis).abs() < 1.0 - 1e-4);
            let out = along.map(|t| geom::cross(t, g.axis)).or_else(|| geom::unit(geom::sub(h.centre, g.centre)));
            let Some(out) = out else { continue };
            let touch = [1.0, -1.0].map(|s| geom::add(g.centre, geom::scale(out, s * g.major)));
            at.extend(touch.into_iter().filter(|p| {
                let w = geom::sub(*p, h.centre);
                (geom::norm(w) - h.major).abs() <= 2.0 * tol && geom::dot(w, h.axis).abs() <= 2.0 * tol && along.is_none_or(|t| geom::dot(w, t).abs() <= 2.0 * tol)
            }));
        }
        for p in at.into_iter().filter(|p| on(*p)) {
            let w = geom::sub(p, g.centre);
            let a = geom::dot(w, g.ey).atan2(geom::dot(w, g.ex));
            let near = |b: f64| (a - b + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
            let (from, to) = (near(g.a0), near(g.a0 + g.span));
            if MOVED.contains(&from.abs()) {
                g.a0 += from;
                g.span -= from;
            } else if MOVED.contains(&to.abs()) {
                g.span += to;
            }
        }
    }
}

/// The widest gap between sorted angles in `[0, 2π)`: the angle it follows, and its size.
pub(super) fn widest_gap(a: &[f64]) -> (usize, f64) {
    let n = a.len();
    (0..n).map(|k| (k, (a[(k + 1) % n] - a[k]).rem_euclid(std::f64::consts::TAU))).max_by(|x, y| x.1.total_cmp(&y.1)).unwrap_or((0, std::f64::consts::TAU))
}

/// How much of a circle about the axis through `origin` the points `ps` cover, in radians.
pub(super) fn turn(ps: &[V3], origin: V3, axis: V3) -> f64 {
    let (ex, _) = geom::frame(axis);
    let ey = geom::cross(axis, ex);
    let tau = std::f64::consts::TAU;
    let mut round: Vec<f64> = ps.iter().map(|p| geom::sub(*p, origin)).map(|w| geom::dot(w, ey).atan2(geom::dot(w, ex)).rem_euclid(tau)).collect();
    round.sort_by(f64::total_cmp);
    tau - widest_gap(&round).1
}

/// How far `p` is from the line through `origin` along the unit `axis`.
pub(super) fn off_line(p: V3, origin: V3, axis: V3) -> f64 {
    let w = geom::sub(p, origin);
    geom::norm(geom::sub(w, geom::scale(axis, geom::dot(w, axis))))
}

/// The cylinders of radius `r` whose axis runs through `at` along `dir`: how far past `at` they
/// reach along `dir`, if they do. A groove's are seen from inside.
fn leg(part: &Part, at: V3, dir: V3, (r, groove): (f64, bool), tol: f64) -> Option<f64> {
    let mut reach: Option<f64> = None;
    for f in 0..part.model.faces.len() as u32 {
        let Some(Surface::Cylinder { origin, axis, radius }) = part.surface(f) else { continue };
        if (radius - r).abs() > 2.0 * tol || geom::dot(*axis, dir).abs() < 1.0 - 1e-4 {
            continue;
        }
        if off_line(at, *origin, *axis) > 2.0 * tol || groove && outside(part, f, *origin, *axis) != Some(false) {
            continue;
        }
        let far = part.verts[f as usize].iter().map(|p| geom::dot(geom::sub(*p, at), dir)).fold(f64::NEG_INFINITY, f64::max);
        if far > 2.0 * tol {
            reach = Some(reach.map_or(far, |x: f64| x.max(far)));
        }
    }
    reach
}

/// Every sweep the part's bends and legs make.
pub fn sweeps(part: &Part) -> Vec<Candidate> {
    let tol = part.tol.max(1e-3);
    let mut rings = rings(part, tol);
    tangent_ends(part, &mut rings, tol);
    between_legs(part, &mut rings, tol);
    let mut used = vec![false; rings.len()];
    let mut out = Vec::new();
    let mut seed = 0;
    while seed < rings.len() {
        if used[seed] {
            seed += 1;
            continue;
        }
        used[seed] = true;
        let (r, groove) = (rings[seed].minor, rings[seed].groove);
        let first = seed;
        seed += 1;
        // From each end of the seed outwards: a leg, then a bend that starts on its line, and on.
        let mut sides: Vec<Vec<Piece>> = Vec::new();
        let mut closed = false;
        for end in 0..2 {
            let mut pieces = Vec::new();
            let (mut at, mut dir) = rings[first].ends()[end];
            let mut normal = rings[first].axis;
            loop {
                // Two bends can meet with no leg between them.
                let straight = leg(part, at, dir, (r, groove), tol);
                let reach = straight.unwrap_or(0.0);
                let least = if straight.is_some() { tol } else { -2.0 * tol };
                // A leg's cylinder may run a little into the next bend, where the two touch
                // within the tolerance: the bend's end on the leg's line, not the cylinder's
                // end, is where the leg stops.
                let next = (0..rings.len())
                    .filter(|&k| rings[k].groove == groove && (rings[k].minor - r).abs() <= 2.0 * tol)
                    .flat_map(|k| (0..2).map(move |e| (k, e)))
                    // Round to the other end of the first bend, the path is closed.
                    .filter(|&(k, e)| !used[k] || k == first && e != end && !pieces.is_empty())
                    .filter_map(|(k, e)| {
                        let (p, away) = rings[k].ends()[e];
                        let t = geom::dot(geom::sub(p, at), dir);
                        (off_line(p, at, dir) <= 2.0 * tol && t > least && t <= reach + 5.0 * tol && geom::dot(away, dir) <= -(1.0 - 1e-3)).then_some((k, e, t))
                    })
                    .min_by(|a, b| a.2.total_cmp(&b.2));
                // Else a bend the face model left in pieces, between this leg and the next.
                let next = next.or_else(|| {
                    straight?;
                    let (g, entry) = planes_through(part, dir, normal, r, tol).into_iter().find_map(|n| corner(part, at, dir, reach, (r, groove), n, geom::dot(at, n), tol))?;
                    let t = geom::dot(geom::sub(g.ends()[entry].0, at), dir);
                    rings.push(g);
                    used.push(false);
                    Some((rings.len() - 1, entry, t))
                });
                let Some((k, entry, len)) = next else {
                    pieces.extend(straight.map(|len| Piece::Leg { from: at, dir, len }));
                    break;
                };
                if straight.is_some() {
                    pieces.push(Piece::Leg { from: at, dir, len });
                }
                pieces.push(Piece::Bend { ring: k, entry });
                if used[k] {
                    closed = true;
                    break;
                }
                used[k] = true;
                (at, dir) = rings[k].ends()[1 - entry];
                normal = rings[k].axis;
            }
            sides.push(pieces);
            if closed {
                break;
            }
        }
        if sides.iter().all(Vec::is_empty) {
            continue;
        }
        if closed {
            // All the way round from the seed, and through it last.
            out.extend(candidate(part, &rings, &sides[0], tol, true));
            continue;
        }
        // The path from the free end of side 0, back through the seed, out along side 1.
        let mut path = backwards(&sides[0]);
        path.push(Piece::Bend { ring: first, entry: 0 });
        path.extend(sides[1].iter().copied());
        if let Some(c) = candidate(part, &rings, &path, tol, false) {
            out.extend(standing(part, &c, tol));
            out.push(c);
        }
    }
    out
}

/// The normals of the planes a bend from the leg along `dir` can lie in: `normal` first, then those of
/// the other legs of radius `r`.
fn planes_through(part: &Part, dir: V3, normal: V3, r: f64, tol: f64) -> Vec<V3> {
    let mut out = vec![normal];
    for f in 0..part.model.faces.len() as u32 {
        if let Some(Surface::Cylinder { axis, radius, .. }) = part.surface(f)
            && (radius - r).abs() <= 2.0 * tol
            && geom::dot(*axis, dir).abs() < 0.9998
            && let Some(n) = geom::unit(geom::cross(dir, *axis))
            && out.iter().all(|m| geom::dot(*m, n).abs() < 1.0 - 1e-4)
        {
            out.push(n);
        }
    }
    out
}

/// The solid rod `c` as an arm on the part (decision 235-p14.1): one of its ends is on a flat face
/// square to it that goes on round it, a hook's plate. It needs that face.
fn standing(part: &Part, c: &Candidate, tol: f64) -> Option<Candidate> {
    let Shape::Sweep(s) = &c.shape else { return None };
    let [r] = s.radii.as_slice() else { return None };
    if s.cuts {
        return None;
    }
    let flats = s.flats();
    let end = flats.last()?;
    let last = end.path.last()?;
    // Each end, with the way out of the rod there.
    let ends = [(s.start, geom::scale(s.dir, -1.0)), (end.world(last.end()), end.along(last.tangents()?.1))];
    let under = |(p, out): (V3, V3)| {
        (0..part.model.faces.len() as u32).filter(|&f| part.sharp.kept(f) && !c.faces.contains(&f)).find(|&f| {
            // It looks back along the rod, at the rod's end, and reaches past the rod on every side.
            part.cap_side(f, out) == Some(-1.0) && (part.level(f, out) - geom::dot(p, out)).abs() <= 3.0 * tol && {
                let (u, v) = geom::frame(out);
                [u, v, geom::scale(u, -1.0), geom::scale(v, -1.0)].iter().all(|w| part.span(f, *w).1 - geom::dot(p, *w) > r + tol)
            }
        })
    };
    let on: Vec<u32> = ends.into_iter().filter_map(under).collect();
    (!on.is_empty()).then(|| Candidate { needs: on, ..c.clone() })
}

/// Bends for the planes where the face model left every bend in pieces, one a plane, so that the
/// chain has somewhere to start (decision 129-p8b.1): each between two legs, whole cylinders of
/// one radius seen from outside, or a groove's, whose lines meet. The rest of the chain follows from it.
fn between_legs(part: &Part, rings: &mut Vec<Ring>, tol: f64) {
    let legs = whole_legs(part);
    for (i, &(f, o, a, r, groove)) in legs.iter().enumerate() {
        for &(_, p, b, q, _) in legs[i + 1..].iter().filter(|l| l.4 == groove) {
            let Some(normal) = geom::unit(geom::cross(a, b)) else { continue };
            let level = geom::dot(o, normal);
            if (r - q).abs() > 2.0 * tol || geom::dot(a, b).abs() > 0.9998 || (geom::dot(p, normal) - level).abs() > 2.0 * tol {
                continue;
            }
            if rings.iter().any(|g| g.groove == groove && geom::dot(g.axis, normal).abs() >= 1.0 - 1e-4 && geom::dot(geom::sub(g.centre, o), normal).abs() <= 2.0 * tol && (g.minor - r).abs() <= 2.0 * tol) {
                continue;
            }
            // From the first leg's far end towards where the two lines meet.
            let meet = geom::dot(geom::cross(geom::sub(p, o), b), normal) / geom::dot(geom::cross(a, b), normal);
            let (lo, hi) = part.verts[f as usize].iter().map(|v| geom::dot(geom::sub(*v, o), a)).fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), t| (l.min(t), h.max(t)));
            let (at, dir) = if meet > 0.5 * (lo + hi) { (geom::add(o, geom::scale(a, lo)), a) } else { (geom::add(o, geom::scale(a, hi)), geom::scale(a, -1.0)) };
            if let Some((g, _)) = corner(part, at, dir, hi - lo, (r, groove), normal, level, tol) {
                rings.push(g);
            }
        }
    }
}

/// A bend that the face model left in pieces (scraps and freeform faces, not one torus): the
/// round of radius `r` between the leg from `at` along `dir` (whose cylinder reaches `reach`)
/// and the next leg, a cylinder of radius `r` on a line in the same plane that meets this leg's
/// line ahead (decision 9-p8b3.1). Its major radius is the one that puts the pieces' vertices
/// on the torus; with the end the leg enters it at.
#[allow(clippy::too_many_arguments)]
fn corner(part: &Part, at: V3, dir: V3, reach: f64, (r, groove): (f64, bool), normal: V3, level: f64, tol: f64) -> Option<(Ring, usize)> {
    // The section's circles: a tube's bore is in pieces too, or a whole torus of its own.
    let mut radii = vec![r];
    for f in 0..part.model.faces.len() as u32 {
        if let Some(Surface::Cylinder { origin, axis, radius }) = part.surface(f)
            && geom::dot(*axis, dir).abs() >= 1.0 - 1e-4
            && !groove
            && off_line(at, *origin, *axis) <= 2.0 * tol
            && radii.iter().all(|q| (q - radius).abs() > 2.0 * tol)
            && *radius < r
        {
            radii.push(*radius);
        }
    }
    let same_leg = |f: u32, d: V3| matches!(part.surface(f), Some(Surface::Cylinder { axis, radius, .. }) if radii.iter().any(|q| (radius - q).abs() <= 2.0 * tol) && geom::dot(*axis, d).abs() >= 1.0 - 1e-4);
    let mut best: Option<(f64, (Ring, usize))> = None;
    for f in 0..part.model.faces.len() as u32 {
        let Some(Surface::Cylinder { origin, axis, radius }) = part.surface(f) else { continue };
        if (radius - r).abs() > 2.0 * tol || geom::dot(*axis, normal).abs() > 1e-3 || (geom::dot(*origin, normal) - level).abs() > 2.0 * tol || geom::dot(*axis, dir).abs() > 0.9998 {
            continue;
        }
        // Where the two lines meet, ahead of this leg.
        let s = geom::dot(geom::cross(geom::sub(*origin, at), *axis), normal) / geom::dot(geom::cross(dir, *axis), normal);
        if s <= tol {
            continue;
        }
        let x = geom::add(at, geom::scale(dir, s));
        let mean = part.verts[f as usize].iter().fold([0.0; 3], |m, p| geom::add(m, geom::sub(*p, x)));
        let d2 = if geom::dot(mean, *axis) >= 0.0 { *axis } else { geom::scale(*axis, -1.0) };
        let far = part.verts[f as usize].iter().map(|p| geom::dot(geom::sub(*p, x), d2)).fold(f64::NEG_INFINITY, f64::max);
        let turn = geom::dot(dir, d2).clamp(-1.0, 1.0).acos();
        let (Some(bis), true) = (geom::unit(geom::sub(d2, dir)), far > tol && turn < std::f64::consts::PI - 1e-3) else { continue };
        let k = (0.5 * turn).tan();
        let (lo, hi) = (r + tol, s.min(far) / k);
        if hi <= lo {
            continue;
        }
        // The pieces: the faces between the two legs, in the plane's band, that are neither leg.
        let side = geom::cross(normal, dir);
        let toward = geom::dot(d2, side).signum();
        let pts: Vec<V3> = (0..part.model.faces.len() as u32)
            .filter(|&g| !same_leg(g, dir) && !same_leg(g, d2) && !matches!(part.surface(g), Some(Surface::Plane { .. })))
            .filter(|&g| {
                part.verts[g as usize].iter().all(|p| {
                    let w = geom::sub(*p, x);
                    (geom::dot(*p, normal) - level).abs() <= r + tol && geom::dot(w, dir) >= -s - tol && geom::dot(w, dir) <= r + tol + (hi * (1.0 - k)).max(0.0) && geom::dot(w, d2) <= far + tol && geom::dot(geom::sub(*p, at), side) * toward >= -r - tol
                })
            })
            .flat_map(|g| part.verts[g as usize].iter().copied())
            .collect();
        if pts.len() < 12 {
            continue;
        }
        let ring_of = |major: f64| {
            let centre = geom::add(x, geom::scale(bis, major / (0.5 * turn).cos()));
            let t1 = geom::sub(x, geom::scale(dir, major * k));
            let t2 = geom::add(x, geom::scale(d2, major * k));
            let (ex, _) = geom::frame(normal);
            let ey = geom::cross(normal, ex);
            let ang = |p: V3| {
                let w = geom::sub(p, centre);
                geom::dot(w, ey).atan2(geom::dot(w, ex))
            };
            // The ring runs counter-clockwise about the normal from its end 0: the leg comes in
            // at end 0 when the path turns that way, else at end 1.
            let ccw = geom::dot(geom::cross(dir, d2), normal) > 0.0;
            let a0 = if ccw { ang(t1) } else { ang(t2) };
            (Ring { centre, axis: normal, ex, ey, major, minor: r, a0, span: turn, groove }, usize::from(!ccw))
        };
        let worst = |major: f64| {
            let c = geom::add(x, geom::scale(bis, major / (0.5 * turn).cos()));
            let tori = radii.iter().map(|&minor| Surface::Torus { centre: c, axis: normal, major, minor }).collect::<Vec<_>>();
            let mut d: Vec<f64> = pts.iter().map(|p| tori.iter().map(|t| t.distance(*p)).fold(f64::INFINITY, f64::min)).collect();
            d.sort_by(f64::total_cmp);
            // A few vertices shared with other faces may stray; the 95th percentile.
            d[(d.len() * 95 / 100).min(d.len() - 1)]
        };
        // A scan, then a golden-section search round the best step.
        let n = 64;
        let step = (hi - lo) / n as f64;
        let k0 = (0..=n).min_by(|&a, &b| worst(lo + a as f64 * step).total_cmp(&worst(lo + b as f64 * step))).unwrap_or(0);
        let (mut a, mut b) = ((lo + (k0 as f64 - 1.0) * step).max(lo), (lo + (k0 as f64 + 1.0) * step).min(hi));
        let g = 0.5 * (5f64.sqrt() - 1.0);
        for _ in 0..40 {
            let (c, d) = (b - g * (b - a), a + g * (b - a));
            if worst(c) < worst(d) {
                b = d;
            } else {
                a = c;
            }
        }
        let major = crate::profile::snap(0.5 * (a + b), (0.2 * part.tol).min(0.01));
        let miss = worst(major);
        // The leg's cylinder reaches the bend, a little into it at most.
        let fits = miss <= 2.0 * tol && s - major * k <= reach + 5.0 * tol && s - major * k >= reach - (major * k).min(5.0 * r);
        if fits && best.as_ref().is_none_or(|(m, _)| miss < *m) {
            best = Some((miss, ring_of(major)));
        }
    }
    best.map(|(_, g)| g)
}

/// A side of the path from its free end back.
pub(super) fn backwards(side: &[Piece]) -> Vec<Piece> {
    let back = |p: &Piece| match *p {
        Piece::Leg { from, dir, len } => Piece::Leg { from: geom::add(from, geom::scale(dir, len)), dir: geom::scale(dir, -1.0), len },
        Piece::Bend { ring, entry } => Piece::Bend { ring, entry: 1 - entry },
    };
    side.iter().rev().map(back).collect()
}

/// The path with typed sizes, one stretch for each plane.
pub(super) fn flats(part: &Part, rings: &[Ring], path: &[Piece], tol: f64, closed: bool) -> Option<Vec<Flat>> {
    let snap_tol = (0.2 * part.tol).min(0.01);
    let first = path.iter().find_map(|p| if let Piece::Bend { ring, .. } = p { Some(&rings[*ring]) } else { None })?;
    let (start, dir) = match path[0] {
        Piece::Leg { from, dir, .. } => (from, dir),
        Piece::Bend { ring, entry } => {
            let (p, d) = rings[ring].ends()[entry];
            (p, geom::scale(d, -1.0))
        }
    };
    // Placed as a designer places it: the start at typed coordinates, the planes on world axes
    // when within the cap angle of one (else SolidCraft measures 49.999999672 for 50).
    let world = |v: V3| [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].into_iter().find(|w| geom::dot(*w, v).abs() >= super::CAP_COS).map_or(v, |w| geom::scale(w, geom::dot(w, v).signum()));
    let mut flats = vec![Flat { start: start.map(|c| crate::profile::snap(c, snap_tol)), dir: world(dir), normal: world(first.axis), path: Vec::new() }];
    let (mut pos, mut head) = ([0.0, 0.0], [1.0, 0.0]);
    let (bends, longer) = equal_bends(rings, path, part.tol, snap_tol);
    for (k, p) in path.iter().enumerate() {
        let flat = flats.last_mut()?;
        match *p {
            Piece::Leg { len, .. } => {
                let len = crate::profile::snap(len + longer[k], snap_tol);
                let end = [pos[0] + head[0] * len, pos[1] + head[1] * len];
                flat.path.push(Curve::Line([pos, end]));
                pos = end;
            }
            Piece::Bend { ring, entry } => {
                let g = &rings[ring];
                if geom::dot(g.axis, flat.normal).abs() < 1.0 - 1e-4 {
                    // It turns out of the plane: the path goes on in the bend's own.
                    let (at, dir) = (flat.world(pos), world(flat.along(head)));
                    let normal = world(g.axis);
                    let normal = geom::unit(geom::sub(normal, geom::scale(dir, geom::dot(normal, dir))))?;
                    flats.push(Flat { start: at, dir, normal, path: Vec::new() });
                    (pos, head) = ([0.0, 0.0], [1.0, 0.0]);
                }
                let flat = flats.last_mut()?;
                let (p0, d0) = g.ends()[entry];
                // Which way it turns about the normal, seen from the path's way in.
                let toward = geom::sub(g.centre, p0);
                let turn = geom::dot(geom::cross(geom::scale(d0, -1.0), toward), flat.normal).signum();
                let r = bends[k];
                let angle = crate::profile::snap(g.span.to_degrees(), 0.01).to_radians() * turn;
                let left = [-head[1] * turn, head[0] * turn];
                let centre = [pos[0] + left[0] * r, pos[1] + left[1] * r];
                let (c, s) = (angle.cos(), angle.sin());
                let rot = |v: [f64; 2]| [v[0] * c - v[1] * s, v[0] * s + v[1] * c];
                let v = rot([pos[0] - centre[0], pos[1] - centre[1]]);
                let end = [centre[0] + v[0], centre[1] + v[1]];
                flat.path.push(Curve::Arc { center: centre, radius: r, start: pos, end, ccw: turn > 0.0 });
                pos = end;
                head = rot(head);
            }
        }
    }
    if closed {
        // One that closes in several planes is nobody's groove.
        let [flat] = flats.as_mut_slice() else { return None };
        close(&mut flat.path, head, 5.0 * tol)?;
    }
    Some(flats)
}

/// The sweep along `path`: its curves typed as a designer types them (lengths and radii snapped,
/// angles to 0.01 degrees), its section's circles, and the faces it makes.
fn candidate(part: &Part, rings: &[Ring], path: &[Piece], tol: f64, closed: bool) -> Option<Candidate> {
    let snap_tol = (0.2 * part.tol).min(0.01);
    let first = path.iter().find_map(|p| if let Piece::Bend { ring, .. } = p { Some(&rings[*ring]) } else { None })?;
    let (outer, groove) = (first.minor, first.groove);
    let flats = flats(part, rings, path, tol, closed)?;
    // A tube's bore: the largest smaller cylinder along a leg.
    let legs = path.iter().filter_map(|p| if let Piece::Leg { from, dir, .. } = *p { Some((from, dir)) } else { None });
    let along = |from: V3, d: V3, f: u32| match part.surface(f) {
        Some(Surface::Cylinder { origin, axis, radius }) if geom::dot(*axis, d).abs() >= 1.0 - 1e-4 && off_line(from, *origin, *axis) <= 2.0 * tol => Some(*radius),
        _ => None,
    };
    let on_legs = legs.flat_map(|(from, d)| (0..part.model.faces.len() as u32).filter_map(move |f| Some((from, d, f, along(from, d, f)?))));
    let bore = if groove { None } else { on_legs.clone().map(|l| l.3).filter(|r| *r < outer - 2.0 * tol).reduce(f64::max) };
    let radii: Vec<f64> = std::iter::once(outer).chain(bore).map(|r| crate::profile::snap(r, snap_tol)).collect();
    let mut flats = flats.into_iter();
    let Flat { start, dir: to, normal, path } = flats.next()?;
    let shape = SweepShape { start, dir: to, normal, path, then: flats.collect(), radii, section: Vec::new(), cuts: groove };
    let solid = if groove {
        // Empty up to the wall of a leg, and material behind it.
        on_legs.clone().any(|(from, d, f, r)| {
            let Some(c) = part.model.faces[f as usize].triangles.iter().find_map(|&t| part.mesh.corners(t as usize)) else { return false };
            let w = geom::sub(geom::scale(geom::add(c[0], geom::add(c[1], c[2])), 1.0 / 3.0), from);
            let (on, out) = (geom::scale(d, geom::dot(w, d)), geom::unit(geom::sub(w, geom::scale(d, geom::dot(w, d)))));
            let at = |k: f64| out.map(|o| geom::add(from, geom::add(on, geom::scale(o, k * r))));
            (r - outer).abs() <= 2.0 * tol && at(0.9).is_some_and(|q| !part.mesh.contains(q)) && at(1.1).is_some_and(|q| part.mesh.contains(q))
        })
    } else {
        // Material between the circles, at the start.
        let mid = if shape.radii.len() > 1 { 0.5 * (shape.radii[0] + shape.radii[1]) } else { 0.5 * shape.radii[0] };
        part.mesh.contains(geom::add(geom::add(start, geom::scale(to, tol.max(0.01) * 10.0)), geom::scale(first.axis, mid)))
    };
    if !solid {
        return None;
    }
    let faces = made(part, &shape, tol, closed);
    let kind = if groove { Kind::Channel } else { Kind::Sweep };
    Some(Candidate { kind, shape: Shape::Sweep(shape), faces, walls: Vec::new(), needs: Vec::new(), short: Vec::new(), confidence: 0.85 })
}

/// The typed radius of each bend of `path`, and how much longer each leg gets for it: bends within a
/// tolerance or so of each other are one size, and the legs beside them make up the difference.
fn equal_bends(rings: &[Ring], path: &[Piece], tol: f64, snap_tol: f64) -> (Vec<f64>, Vec<f64>) {
    let bend = |k: usize| if let Some(Piece::Bend { ring, .. }) = path.get(k) { Some(&rings[*ring]) } else { None };
    let leg = |k: usize| matches!(path.get(k), Some(Piece::Leg { .. }));
    let mut radii: Vec<f64> = (0..path.len()).map(|k| bend(k).map_or(0.0, |g| crate::profile::snap(g.major, snap_tol))).collect();
    let mut longer = vec![0.0; path.len()];
    // Only between two legs is there something to make it up.
    let free: Vec<usize> = (0..path.len()).filter(|&k| k > 0 && bend(k).is_some() && leg(k - 1) && leg(k + 1)).collect();
    for &k in &free {
        let Some(own) = bend(k) else { continue };
        let near: Vec<f64> = free.iter().filter_map(|&j| bend(j)).map(|g| g.major).filter(|r| (r - own.major).abs() <= 1.5 * tol).collect();
        let (lo, hi) = near.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), r| (l.min(*r), h.max(*r)));
        if radii[k] == crate::profile::snap(lo, snap_tol) && radii[k] == crate::profile::snap(hi, snap_tol) || hi - lo > 1.5 * tol {
            continue;
        }
        let one = crate::profile::snap(0.5 * (lo + hi), 0.5 * (hi - lo) + snap_tol);
        let by = (own.major - one) * (0.5 * own.span).tan();
        radii[k] = one;
        longer[k - 1] += by;
        longer[k + 1] += by;
    }
    (radii, longer)
}

/// Makes the closed `path`, whose last curve leaves along `head`, end exactly where it starts: what
/// the typed sizes leave open, `most` at most, goes into two legs that aren't parallel.
fn close(path: &mut [Curve], head: [f64; 2], most: f64) -> Option<()> {
    let end = path.last()?.end();
    let gap = [path[0].start()[0] - end[0], path[0].start()[1] - end[1]];
    if head[0] < 1.0 - 1e-9 || gap[0].hypot(gap[1]) > most {
        return None;
    }
    let legs: Vec<(usize, [f64; 2])> = path.iter().enumerate().filter(|(_, c)| matches!(c, Curve::Line(_))).filter_map(|(i, c)| Some((i, c.tangents()?.0))).collect();
    let mut by = vec![0.0; path.len()];
    if gap[0].hypot(gap[1]) > 1e-9 {
        let (i, a) = *legs.last()?;
        let (j, b, det) = legs.iter().map(|(j, b)| (*j, *b, a[0] * b[1] - a[1] * b[0])).max_by(|x, y| x.2.abs().total_cmp(&y.2.abs()))?;
        if det.abs() < 0.1 {
            return None;
        }
        by[i] = (gap[0] * b[1] - gap[1] * b[0]) / det;
        by[j] = (a[0] * gap[1] - a[1] * gap[0]) / det;
    }
    let mut shift = [0.0, 0.0];
    let first = path[0].start();
    let last = path.len() - 1;
    for (k, c) in path.iter_mut().enumerate() {
        let t = c.tangents()?.0;
        let go = |p: &mut [f64; 2], s: [f64; 2]| *p = [p[0] + s[0], p[1] + s[1]];
        let on = [shift[0] + t[0] * by[k], shift[1] + t[1] * by[k]];
        match c {
            Curve::Line([a, b]) => {
                go(a, shift);
                go(b, on);
                shift = on;
                if k == last {
                    *b = first;
                }
            }
            Curve::Arc { center, start, end, .. } => {
                [center, start].into_iter().for_each(|p| go(p, shift));
                go(end, shift);
                if k == last {
                    *end = first;
                }
            }
            Curve::Circle { .. } => return None,
        }
    }
    Some(())
}

/// The faces the sweep makes: every facet on one of its circles carried along the path, or on a cap
/// at either end of an open one. A facet from the circle to the cap is on neither: a chamfer round the
/// mouth, which on a coarse mesh has no points but those on its two edges (golden elbow-90-bayonet).
fn made(part: &Part, s: &SweepShape, tol: f64, closed: bool) -> Vec<u32> {
    let flats = s.flats();
    // Each piece: its distance from a point to the path, where the point lies beside it.
    let beside = |p: V3| -> f64 {
        let mut best = f64::INFINITY;
        for (flat, c) in flats.iter().flat_map(|f| f.path.iter().map(move |c| (f, c))) {
            match c {
                Curve::Line([a, b]) => {
                    let (a, b) = (flat.world(*a), flat.world(*b));
                    let d = geom::sub(b, a);
                    let len = geom::norm(d);
                    let t = geom::dot(geom::sub(p, a), d) / len.max(1e-12);
                    if (-tol..=len + tol).contains(&t) {
                        best = best.min(geom::norm(geom::sub(geom::sub(p, a), geom::scale(d, t / len.max(1e-12)))));
                    }
                }
                Curve::Arc { center, radius, start, end, ccw } => {
                    let c = flat.world(*center);
                    let v = geom::sub(p, c);
                    let h = geom::dot(v, flat.normal);
                    let level = geom::sub(v, geom::scale(flat.normal, h));
                    let y = geom::cross(flat.normal, flat.dir);
                    let ang = |q: V3| geom::dot(q, y).atan2(geom::dot(q, flat.dir));
                    let (a0, a1, a) = (ang(geom::sub(flat.world(*start), c)), ang(geom::sub(flat.world(*end), c)), ang(level));
                    let (from, sweep) = if *ccw { (a0, (a1 - a0).rem_euclid(std::f64::consts::TAU)) } else { (a1, (a0 - a1).rem_euclid(std::f64::consts::TAU)) };
                    if (a - from).rem_euclid(std::f64::consts::TAU) <= sweep + 1e-3 {
                        best = best.min((geom::norm(level) - radius).hypot(h));
                    }
                }
                Curve::Circle { .. } => {}
            }
        }
        best
    };
    let end = flats.last().and_then(|f| f.path.last().map(|c| (f.world(c.end()), c.tangents().map_or(f.dir, |(_, t)| f.along(t)))));
    let caps: Vec<(V3, V3)> = if closed { Vec::new() } else { std::iter::once((s.start, s.dir)).chain(end).collect() };
    let band = 3.0 * tol;
    (0..part.model.faces.len() as u32)
        .filter(|&f| {
            let on_circle = |r: f64, p: &V3| (beside(*p) - r).abs() <= band;
            let on_cap = |(c, n): (V3, V3), p: &V3| geom::dot(geom::sub(*p, c), n).abs() <= band && geom::norm(geom::sub(*p, c)) <= s.radii[0] + band;
            let on_one = |t: u32| {
                part.mesh.corners(t as usize).is_none_or(|q| s.radii.iter().any(|&r| q.iter().all(|p| on_circle(r, p))) || caps.iter().any(|&c| q.iter().all(|p| on_cap(c, p))))
            };
            !part.verts[f as usize].is_empty() && part.model.faces[f as usize].triangles.iter().all(|&t| on_one(t))
        })
        .collect()
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::stl::Soup;

    /// A round section (the outside, then a bore if any) swept from the origin up +Z along legs
    /// (`Some(length)`) and quarter bends on `bend` (`None`, or `Some(-radius)`), each turning right
    /// in (x, z).
    fn swept(path: &[Option<f64>], bend: f64, radii: &[f64]) -> crate::mesh::Mesh {
        // Stations: centre and unit direction in (x, z), about 2 mm apart (long thin strips beside
        // short ones read as planes).
        let mut st = vec![([0.0f64, 0.0], [0.0f64, 1.0])];
        for p in path {
            let ([x, z], [hx, hz]) = st[st.len() - 1];
            match *p {
                Some(len) if len > 0.0 => {
                    let n = (len / 2.0).ceil();
                    st.extend((1..=n as usize).map(|k| ([x + hx * len * k as f64 / n, z + hz * len * k as f64 / n], [hx, hz])));
                }
                _ => {
                    let bend = p.map_or(bend, |r| -r);
                    let (cx, cz) = (x + hz * bend, z - hx * bend);
                    st.extend((1..=24).map(|k| {
                        let (s, c) = (-std::f64::consts::FRAC_PI_2 * k as f64 / 24.0).sin_cos();
                        ([cx + (x - cx) * c - (z - cz) * s, cz + (x - cx) * s + (z - cz) * c], [hx * c - hz * s, hx * s + hz * c])
                    }));
                }
            }
        }
        let (m, n, last) = (48, [0.0, 1.0, 0.0], st.len() - 1);
        let ring = |k: usize, j: usize, r: f64| {
            let (([x, z], [hx, hz]), th) = (st[k], std::f64::consts::TAU * (j % m) as f64 / m as f64);
            geom::add([x, 0.0, z], geom::add(geom::scale(n, r * th.cos()), geom::scale(geom::cross([hx, 0.0, hz], n), r * th.sin())))
        };
        let mut soup = Soup::default();
        for j in 0..m {
            for (i, &r) in radii.iter().enumerate() {
                for k in 0..last {
                    let (a, b, c, d) = (ring(k, j, r), ring(k, j + 1, r), ring(k + 1, j + 1, r), ring(k + 1, j, r));
                    // The outside faces out; a bore faces in.
                    soup.triangles.extend(if i == 0 { [[a, b, c], [a, c, d]] } else { [[a, c, b], [a, d, c]] });
                }
            }
            for (k, end) in [(0, false), (last, true)] {
                let (o0, o1) = (ring(k, j, radii[0]), ring(k, j + 1, radii[0]));
                let tris = match radii.get(1) {
                    Some(&ri) => vec![[o0, ring(k, j, ri), o1], [o1, ring(k, j, ri), ring(k, j + 1, ri)]],
                    None => vec![[[st[k].0[0], 0.0, st[k].0[1]], o1, o0]],
                };
                soup.triangles.extend(tris.into_iter().map(|[a, b, c]| if end { [a, c, b] } else { [a, b, c] }));
            }
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    /// The sweeps found: each with its path's pieces, and whether it explains every face.
    fn found(mesh: &crate::mesh::Mesh) -> Vec<(SweepShape, Vec<String>, bool)> {
        found_with(mesh, |_| {})
    }

    /// [`found`], with the face model changed by `change` first.
    fn found_with(mesh: &crate::mesh::Mesh, change: impl Fn(&mut crate::faces::FaceModel)) -> Vec<(SweepShape, Vec<String>, bool)> {
        let (_, mut model, _) = crate::assemble::tree_and_candidates(mesh, 0.05, u64::MAX, "Tube");
        change(&mut model);
        let blends = crate::blends::blends(mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let part = Part::new(mesh, &model, &sharp, &blends, 0.05);
        let piece = |c: &Curve| match c {
            Curve::Line([a, b]) => format!("line {:.2}", (b[0] - a[0]).hypot(b[1] - a[1])),
            Curve::Arc { radius, .. } => format!("arc {radius:.2}"),
            Curve::Circle { .. } => "circle".into(),
        };
        sweeps(&part)
            .into_iter()
            .map(|c| {
                let Shape::Sweep(s) = c.shape else { panic!() };
                let pieces = s.path.iter().map(piece).collect();
                (s, pieces, c.faces.len() == model.faces.len())
            })
            .collect()
    }

    #[test]
    fn a_bent_tube_is_one_sweep_of_its_two_circles() {
        // (On 30 mm this even mesh's bend breaks into scraps; golden bent-tube's on 30 reads whole.)
        let all = found(&swept(&[Some(30.0), None, Some(50.0)], 20.0, &[8.0, 6.0]));
        assert_eq!(all.len(), 1, "{:?}", all.iter().map(|a| &a.1).collect::<Vec<_>>());
        let (s, mut pieces, every) = all[0].clone();
        assert_eq!(s.radii, vec![8.0, 6.0]);
        // Either end may start the path.
        if pieces[0] != "line 30.00" {
            pieces.reverse();
        }
        assert_eq!(pieces, ["line 30.00", "arc 20.00", "line 50.00"]);
        assert!(every, "every face is the sweep's");
    }

    #[test]
    fn a_mouths_chamfer_is_not_the_sweeps() {
        // Golden elbow-90-bayonet on a coarse mesh: the only points of the chamfer round
        // the bore's mouth are those on the bore and on the end.
        let mut mesh = swept(&[Some(30.0), None, Some(50.0)], 20.0, &[8.0, 5.0]);
        for p in mesh.vertices.iter_mut().filter(|p| p[0] > 70.0 - 1e-6 && p[1].hypot(p[2] - 50.0) < 7.0) {
            *p = [p[0], p[1] * 6.0 / 5.0, 50.0 + (p[2] - 50.0) * 6.0 / 5.0];
        }
        let all = found(&mesh);
        assert_eq!(all.len(), 1, "{:?}", all.iter().map(|a| &a.1).collect::<Vec<_>>());
        assert!(!all[0].2, "the chamfer is left to be read as one");
    }

    /// Leaves every bend with no surface, as the face model leaves one it can't read.
    fn no_tori(model: &mut crate::faces::FaceModel) {
        model.faces.iter_mut().filter(|f| matches!(f.surface, Some(Surface::Torus { .. }))).for_each(|f| f.surface = None);
    }

    #[test]
    fn a_tube_with_no_bend_read_is_one_sweep_from_its_two_legs() {
        let all = found_with(&swept(&[Some(30.0), None, Some(50.0)], 30.0, &[8.0, 6.0]), no_tori);
        assert_eq!(all.len(), 1, "{:?}", all.iter().map(|a| &a.1).collect::<Vec<_>>());
        let (s, mut pieces, every) = all[0].clone();
        assert_eq!(s.radii, vec![8.0, 6.0]);
        // Either end may start the path.
        if pieces[0] != "line 30.00" {
            pieces.reverse();
        }
        assert_eq!(pieces, ["line 30.00", "arc 30.00", "line 50.00"]);
        assert!(every, "every face is the sweep's");
    }

    #[test]
    fn a_u_handle_with_no_bend_read_is_one_sweep() {
        let all = found_with(&swept(&[Some(30.0), None, Some(60.0), None, Some(30.0)], 20.0, &[5.0]), no_tori);
        assert_eq!(all.len(), 1, "{:?}", all.iter().map(|a| &a.1).collect::<Vec<_>>());
        assert_eq!(all[0].1, ["line 30.00", "arc 20.00", "line 60.00", "arc 20.00", "line 30.00"]);
        assert!(all[0].2);
    }

    #[test]
    fn a_thin_tube_names_its_wall_and_a_thick_one_its_bore() {
        let names = |bore: f64| {
            let (tree, _, _) = crate::assemble::tree_and_candidates(&swept(&[Some(30.0), None, Some(50.0)], 20.0, &[8.0, bore]), 0.05, u64::MAX, "Tube");
            let p = tree.program;
            assert_eq!(p.check(), Ok(()));
            let crate::program::Op::Sweep(sw) = &p.features[0].op else { panic!("{:?}", p.features[0].op) };
            let dims: Vec<String> = sw.sketch.dimensions.iter().map(|d| d.name.clone()).collect();
            (dims, p.parameters.iter().map(|q| (q.name.clone(), q.value)).collect::<Vec<_>>())
        };
        // A 1 mm wall on a 16 mm tube: its 14 mm bore 10% larger is nearly the outside.
        let (dims, params) = names(7.0);
        assert_eq!(dims, ["base_diameter", "base_diameter - 2 * base_wall"]);
        assert!(params.contains(&("base_wall".into(), 1.0)) && params.iter().all(|q| q.0 != "base_bore_diameter"), "{params:?}");
        // A 2 mm wall is a quarter of the radius.
        assert_eq!(names(6.0).0, ["base_diameter", "base_bore_diameter"]);
    }

    #[test]
    fn a_tubes_size_a_later_cut_is_drawn_from_is_no_parameter() {
        // A cut with a circle of radius `r` about the first leg's line (the tube starts at the
        // origin, up Z): the sizes left named, and the section's dimensions.
        let left = |r: f64, x: f64| {
            let (tree, _, _) = crate::assemble::tree_and_candidates(&swept(&[Some(30.0), None, Some(50.0)], 20.0, &[8.0, 7.0]), 0.05, u64::MAX, "Tube");
            let mut p = tree.program;
            let cut = format!(r#"{{"id": "Cut", "kind": "extrude", "operation": "cut", "extent": {{"distance": 2, "direction": "positive"}},
              "sketch": {{"plane": {{"world": "XY", "offset": 0}}, "loops": [[{{"circle": {{"center": [{x}, 0], "radius": {r}}}}}]]}}}}"#);
            p.features.push(serde_json::from_str(&cut).unwrap());
            crate::assemble::cut_from(&mut p);
            assert_eq!(p.check(), Ok(()));
            let crate::program::Op::Sweep(sw) = &p.features[0].op else { panic!("{:?}", p.features[0].op) };
            (p.parameters.iter().filter(|q| q.role == "sweep.diameter" || q.role == "sweep.wall").map(|q| q.name.clone()).collect::<Vec<_>>(), sw.sketch.dimensions.len())
        };
        // Drawn on the bore: the wall goes, and the outside stays.
        assert_eq!(left(7.0, 0.0), (vec!["base_diameter".to_string()], 1));
        // On the outside: both go.
        assert_eq!(left(8.0, 0.0), (vec![], 0));
        // On neither, or beside the leg: nothing goes.
        assert_eq!(left(5.0, 0.0).1, 2);
        assert_eq!(left(7.0, 3.0).1, 2);
    }

    #[test]
    fn a_u_handle_is_one_sweep_of_a_rod() {
        let all = found(&swept(&[Some(30.0), None, Some(60.0), None, Some(30.0)], 20.0, &[5.0]));
        assert_eq!(all.len(), 1, "{:?}", all.iter().map(|a| &a.1).collect::<Vec<_>>());
        assert_eq!(all[0].0.radii, vec![5.0]);
        assert_eq!(all[0].1, ["line 30.00", "arc 20.00", "line 60.00", "arc 20.00", "line 30.00"]);
        assert!(all[0].2);
    }

    /// The section `q` (its corners in order, across and up) carried from the origin, first along +X
    /// with +Y across to its left and +Z up. Each step of the path is a leg, or a quarter turn about
    /// the way up (`true`: to the left) or about the way across (`false`: down), of the radius given.
    pub fn carried(path: &[(f64, Option<bool>)], q: &[[f64; 2]], closed: bool) -> crate::mesh::Mesh {
        let mut st: Vec<[V3; 4]> = vec![[[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]];
        for &(size, turn) in path {
            let [p, t, a, u] = st[st.len() - 1];
            let Some(left) = turn else {
                let n = (size / 2.0).ceil();
                st.extend((1..=n as usize).map(|k| [geom::add(p, geom::scale(t, size * k as f64 / n)), t, a, u]));
                continue;
            };
            let (axis, centre) = if left { (u, geom::add(p, geom::scale(a, size))) } else { (a, geom::sub(p, geom::scale(u, size))) };
            st.extend((1..=24).map(|k| {
                let angle = std::f64::consts::FRAC_PI_2 * k as f64 / 24.0;
                let turned = |v: V3| crate::evaluate::rotate(v, [0.0; 3], axis, angle);
                [crate::evaluate::rotate(p, centre, axis, angle), turned(t), turned(a), turned(u)]
            }));
        }
        let at = |k: usize, j: usize| {
            let ([p, _, a, u], [x, y]) = (st[k], q[j % q.len()]);
            geom::add(p, geom::add(geom::scale(a, x), geom::scale(u, y)))
        };
        let mut soup = Soup::default();
        for j in 0..q.len() {
            for k in 0..st.len() - 1 {
                let (a, b, c, d) = (at(k, j), at(k, j + 1), at(k + 1, j + 1), at(k + 1, j));
                soup.triangles.extend([[a, b, c], [a, c, d]]);
            }
            for (k, end) in [(0, false), (st.len() - 1, true)].into_iter().filter(|_| !closed) {
                let (m, a, b) = (st[k][0], at(k, j), at(k, j + 1));
                soup.triangles.push(if end { [m, a, b] } else { [m, b, a] });
            }
        }
        crate::mesh::Mesh::weld(&soup, 1e-6)
    }

    pub fn circle(r: f64, from: f64, to: f64, n: usize) -> Vec<[f64; 2]> {
        (0..n).map(|k| (from + (to - from) * k as f64 / n as f64).to_radians()).map(|a| [r * a.cos(), r * a.sin()]).collect()
    }

    #[test]
    fn a_rod_bent_in_two_planes_is_one_sweep() {
        let path = [(30.0, None), (12.0, Some(true)), (40.0, None), (15.0, Some(false)), (25.0, None)];
        let mesh = carried(&path, &circle(4.0, 0.0, 360.0, 48), false);
        for all in [found(&mesh), found_with(&mesh, no_tori)] {
            assert_eq!(all.len(), 1, "{:?}", all.iter().map(|a| &a.1).collect::<Vec<_>>());
            let (s, _, every) = &all[0];
            assert!(*every && s.then.len() == 1 && !s.cuts, "{s:?}");
            assert!(geom::dot(s.normal, s.then[0].normal).abs() < 1e-9);
        }
        let (tree, _, _) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Rod");
        let p = tree.program;
        assert_eq!((p.features.len(), p.check()), (1, Ok(())));
        // The legs and the bend in the last plane have names; the first plane's don't, since the last
        // one's sketch wouldn't go along.
        let crate::program::Op::Sweep(sw) = &p.features[0].op else { panic!() };
        let sizes = |k: usize| sw.paths().nth(k).unwrap().dimensions.iter().map(|d| d.name.as_str()).collect::<Vec<_>>();
        assert!(sizes(0).is_empty() && sizes(1).len() >= 2 && sizes(1).contains(&"base_bend_radius"), "{:?} {:?}", sizes(0), sizes(1));
        // A leg by a name nobody gave, or a bend's length, is refused.
        let refused = |change: fn(&mut crate::program::Dimension)| {
            let mut q = p.clone();
            let crate::program::Op::Sweep(sw) = &mut q.features[0].op else { panic!() };
            change(&mut sw.then[0].dimensions[0]);
            q.check().is_err()
        };
        assert!(refused(|d| d.name = "nobody".into()) && refused(|d| d.kind = crate::program::DimensionKind::Angle));
    }

    #[test]
    fn equal_bends_share_one_radius() {
        let named = |second: f64| {
            let mesh = carried(&[(30.0, None), (20.0, Some(true)), (60.0, None), (second, Some(true)), (35.0, None)], &circle(5.0, 0.0, 360.0, 48), false);
            let (tree, _, _) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Rod");
            let mut names: Vec<(String, f64)> = tree.program.parameters.iter().map(|p| (p.name.clone(), p.value)).collect();
            names.sort_by(|a, b| a.0.cmp(&b.0));
            names
        };
        let names: Vec<String> = named(20.0).into_iter().map(|n| n.0).collect();
        assert_eq!(names, ["base_bend_radius", "base_diameter", "base_leg_1", "base_leg_2", "base_leg_3"]);
        assert!(named(25.0).iter().any(|n| n.0 == "base_bend_2_radius"));
        // A few hundredths apart, they are one size too, and the legs beside them make it up.
        let near = named(20.05);
        assert_eq!(near.iter().map(|n| n.0.clone()).collect::<Vec<_>>(), names);
        assert!(near[0].1 >= 20.0 && near[0].1 <= 20.05 && (near[3].1 - 60.0).abs() <= 0.05, "{near:?}");
    }

    #[test]
    fn two_bends_that_touch_are_one_sweep() {
        let mesh = carried(&[(30.0, None), (15.0, Some(true)), (15.0, Some(false)), (30.0, None)], &circle(4.0, 0.0, 360.0, 48), false);
        let all = found(&mesh);
        assert_eq!(all.len(), 1, "{:?}", all.iter().map(|a| &a.1).collect::<Vec<_>>());
        assert!(all[0].2 && all[0].0.then.len() == 1, "{:?}", all[0].0);
        // The same with the tenth of a bend that is next to the other one read as nothing.
        let mesh = carried(&[(30.0, None), (15.0, Some(true)), (25.0, Some(true)), (30.0, None)], &circle(4.0, 0.0, 360.0, 48), false);
        let (_, mut model, _) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Rod");
        for f in model.faces.iter_mut().filter(|f| matches!(f.surface, Some(Surface::Torus { .. }))) {
            f.triangles.retain(|&t| mesh.corners(t as usize).is_none_or(|c| c.iter().all(|p| p[1] < 13.0 || p[1] > 18.0)));
        }
        let (blends, sharp) = (crate::blends::blends(&mesh, &model), crate::sharp::sharp(&model, &crate::blends::blends(&mesh, &model), 0.05));
        let all = sweeps(&Part::new(&mesh, &model, &sharp, &blends, 0.05));
        assert_eq!(all.len(), 1);
        let Shape::Sweep(s) = &all[0].shape else { panic!() };
        let turned: Vec<f64> = s.path.iter().filter(|c| matches!(c, Curve::Arc { .. })).map(|c| c.tangents().unwrap()).map(|(a, b)| (a[0] * b[0] + a[1] * b[1]).acos().to_degrees()).collect();
        assert!(turned.len() == 2 && turned.iter().all(|a| (a - 90.0).abs() < 0.1), "{turned:?}");
    }

    #[test]
    fn a_round_bottomed_groove_round_a_frame_is_one_closed_cut() {
        // A frame 16 wide and 6 high round 60 x 40, with a groove R2 along the middle of its top.
        let mut section = vec![[-8.0, 6.0], [-8.0, 0.0], [8.0, 0.0], [8.0, 6.0]];
        section.extend(circle(2.0, 0.0, -180.0, 24).into_iter().map(|q| [q[0], q[1] + 6.0]));
        section.push([-2.0, 6.0]);
        let path: Vec<_> = [30.0, 10.0].iter().cycle().take(4).flat_map(|&l| [(l, None), (14.0, Some(true))]).collect();
        let mesh = carried(&path, &section, true);
        for all in [found(&mesh), found_with(&mesh, no_tori)] {
            assert_eq!(all.len(), 1, "{:?}", all.iter().map(|a| &a.1).collect::<Vec<_>>());
            let (s, pieces, _) = &all[0];
            assert!(s.cuts && s.radii == [2.0] && s.then.is_empty(), "{s:?}");
            assert_eq!((pieces.len(), pieces.iter().filter(|p| *p == "arc 14.00").count()), (8, 4), "{pieces:?}");
            assert_eq!(s.path[7].end(), s.path[0].start());
        }
        let (tree, _, _) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Frame");
        let p = tree.program;
        assert_eq!(p.check(), Ok(()));
        let groove = p.features.iter().find_map(|f| if let crate::program::Op::Sweep(sw) = &f.op { Some(sw) } else { None }).expect("a groove");
        assert_eq!(groove.operation, crate::program::Operation::Cut);
        // It goes up and down with the frame's top.
        assert_eq!(groove.path.plane, Plane::World { world: WorldPlane::XY, offset: "base_height".into() });
    }

    #[test]
    fn a_closed_path_ends_where_it_starts() {
        let mut p = vec![Curve::Line([[0.0, 0.0], [10.0, 0.0]]), Curve::Line([[10.0, 0.0], [10.0, 5.0]]), Curve::Line([[10.0, 5.0], [0.01, 5.0]]), Curve::Line([[0.01, 5.0], [0.01, 0.02]])];
        close(&mut p, [1.0, 0.0], 0.1).unwrap();
        assert_eq!(p[3].end(), [0.0, 0.0]);
        assert!(p.windows(2).all(|w| w[0].end() == w[1].start()) && p[3].start()[0].abs() < 1e-12, "{p:?}");
        assert!(close(&mut p, [0.0, 1.0], 0.1).is_none(), "one that meets its start at a corner");
    }

    #[test]
    fn a_mitred_corner_is_no_bend() {
        // A 10 mm rod 40 up Z, then 50 along X, the two cut off at 45 degrees where they meet: two
        // legs whose lines meet, with nothing between them.
        let (m, r) = (48, 5.0);
        let at = |j: usize| (std::f64::consts::TAU * (j % m) as f64 / m as f64).sin_cos();
        let (low, mid, far) = (|j| [r * at(j).1, r * at(j).0, 0.0], |j| [r * at(j).1, r * at(j).0, 40.0 - r * at(j).1], |j| [50.0, r * at(j).0, 40.0 - r * at(j).1]);
        let mut soup = Soup::default();
        for j in 0..m {
            let k = j + 1;
            for (a, b, c, d) in [(low(j), low(k), mid(k), mid(j)), (mid(j), mid(k), far(k), far(j))] {
                soup.triangles.extend([[a, b, c], [a, c, d]]);
            }
            soup.triangles.extend([[[0.0; 3], low(k), low(j)], [[50.0, 0.0, 40.0], far(j), far(k)]]);
        }
        let mesh = crate::mesh::Mesh::weld(&soup, 1e-9);
        let (_, model, _) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Rod");
        let legs = model.faces.iter().filter(|f| matches!(f.surface, Some(Surface::Cylinder { radius, .. }) if (radius - r).abs() < 1e-3)).count();
        assert_eq!(legs, 2, "both legs are read, so only the empty corner refuses the bend");
        assert!(found(&mesh).is_empty());
    }

    #[test]
    fn a_straight_tube_is_no_sweep() {
        assert!(found(&swept(&[Some(40.0)], 20.0, &[8.0, 6.0])).is_empty());
    }

    #[test]
    fn a_bend_is_fitted_between_its_legs_from_its_faces() {
        // The U handle's second bend, found from the grip and the far leg alone (as when the face
        // model leaves it in pieces), with its faces' vertices.
        let mesh = swept(&[Some(30.0), None, Some(60.0), None, Some(30.0)], 20.0, &[5.0]);
        let (_, model, _) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Tube");
        let blends = crate::blends::blends(&mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let part = Part::new(&mesh, &model, &sharp, &blends, 0.05);
        // Along the grip from the first bend's end, at (20, 0, 50).
        let (at, dir) = ([20.0, 0.0, 50.0], [1.0, 0.0, 0.0]);
        let reach = leg(&part, at, dir, (5.0, false), 0.05).expect("the grip");
        let (g, entry) = corner(&part, at, dir, reach, (5.0, false), [0.0, 1.0, 0.0], 0.0, 0.05).expect("the bend");
        assert!((g.major - 20.0).abs() < 1e-9 && (g.span - std::f64::consts::FRAC_PI_2).abs() < 1e-6, "{} {}", g.major, g.span);
        let (start, _) = g.ends()[entry];
        assert!(geom::norm(geom::sub(start, [80.0, 0.0, 50.0])) < 1e-6, "{start:?}");
    }
    #[test]
    fn a_swept_arm_on_a_plate_joins_it() {
        // A rod 10 across, 30 up from a plate 60 square and 5 thick, round a bend and 25 on.
        let arm = swept(&[Some(30.0), None, Some(25.0)], 15.0, &[5.0]);
        let mut soup = Soup::default();
        for t in 0..arm.triangles.len() {
            let q = arm.corners(t).expect("a triangle");
            if q.iter().any(|p| p[2].abs() > 1e-9) {
                soup.triangles.push(q);
            }
        }
        let at = |j: usize, z: f64, square: bool| -> V3 {
            let th = std::f64::consts::TAU * (j % 48) as f64 / 48.0;
            let (x, y) = (-th.sin(), th.cos());
            let k = if square { 30.0 / x.abs().max(y.abs()) } else { 5.0 };
            [k * x, k * y, z]
        };
        for j in 0..48 {
            let (a, b, c, d) = (at(j, 0.0, false), at(j + 1, 0.0, false), at(j + 1, 0.0, true), at(j, 0.0, true));
            let (e, f) = (at(j, -5.0, true), at(j + 1, -5.0, true));
            soup.triangles.extend([[a, d, c], [a, c, b], [d, e, f], [d, f, c], [e, [0.0, 0.0, -5.0], f]]);
        }
        let mesh = crate::mesh::Mesh::weld(&soup, 1e-6);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (t, off, _) = crate::assemble::search::search_tree(&mesh, 0.05, u64::MAX, crate::assemble::search::WORK, "Hook");
        assert!(off < 0.01 && t.gaps.is_empty(), "{off} {:?} {:?}", t.gaps, t.kinds);
        assert_eq!(t.kinds.iter().map(|k| k.1).collect::<Vec<_>>(), ["extrude", "sweep"]);
    }
}
