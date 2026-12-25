//! Sweeps (issue #9 part 8b, decision 9-p8b2.1): a round section carried along a path of straight
//! legs and bends, as a bent tube or rod is drawn. A bend alone is a partial revolve (`revolve`);
//! a bend with a leg is a sweep.
//!
//! The bends are rings of torus faces that share a centre, an axis and a major radius. A leg is
//! a cylinder of the bend's minor radius whose axis runs on from a bend's end, along the bend's
//! direction there. Legs and bends chain end to end in one plane; the path starts at a free end.

use crate::geom::{self, V3};
use crate::program::{Curve, Plane};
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
    /// The section's circles, largest first: a tube's outside and its bore, or a rod's outside.
    pub radii: Vec<f64>,
}

impl SweepShape {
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
struct Ring {
    centre: V3,
    axis: V3,
    ex: V3,
    ey: V3,
    major: f64,
    minor: f64,
    a0: f64,
    span: f64,
}

impl Ring {
    /// Its two ends, each with the direction leading away from the bend there.
    fn ends(&self) -> [(V3, V3); 2] {
        let at = |a: f64| geom::add(self.centre, geom::add(geom::scale(self.ex, self.major * a.cos()), geom::scale(self.ey, self.major * a.sin())));
        let out = |a: f64| geom::add(geom::scale(self.ex, -a.sin()), geom::scale(self.ey, a.cos()));
        let a1 = self.a0 + self.span;
        [(at(self.a0), geom::scale(out(self.a0), -1.0)), (at(a1), out(a1))]
    }
}

/// A piece of the path in the world.
#[derive(Debug, Clone, Copy)]
enum Piece {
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
        // A bend goes all round its section; a round along an edge (a blend) a quarter at most.
        if span < 1e-2 || gap < 1e-2 || widest_gap(&round).1 > std::f64::consts::FRAC_PI_2 {
            continue;
        }
        let ring = Ring { centre, axis, ex, ey, major, minor, a0: angles[(widest + 1) % angles.len()], span };
        // A tube's bore is a smaller ring on the same centre: the outside's is the bend.
        match out.iter_mut().find(|r| geom::norm(geom::sub(r.centre, centre)) <= 2.0 * tol && geom::dot(r.axis, axis).abs() >= 1.0 - 1e-4 && (r.major - major).abs() <= 2.0 * tol) {
            Some(r) if r.minor < minor => *r = ring,
            Some(_) => {}
            None => out.push(ring),
        }
    }
    out
}

/// The widest gap between sorted angles in `[0, 2π)`: the angle it follows, and its size.
fn widest_gap(a: &[f64]) -> (usize, f64) {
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
fn off_line(p: V3, origin: V3, axis: V3) -> f64 {
    let w = geom::sub(p, origin);
    geom::norm(geom::sub(w, geom::scale(axis, geom::dot(w, axis))))
}

/// The cylinders of radius `r` whose axis runs through `at` along `dir`: how far past `at` they
/// reach along `dir`, if they do.
fn leg(part: &Part, at: V3, dir: V3, r: f64, tol: f64) -> Option<f64> {
    let mut reach: Option<f64> = None;
    for f in 0..part.model.faces.len() as u32 {
        let Some(Surface::Cylinder { origin, axis, radius }) = part.surface(f) else { continue };
        if (radius - r).abs() > 2.0 * tol || geom::dot(*axis, dir).abs() < 1.0 - 1e-4 {
            continue;
        }
        if off_line(at, *origin, *axis) > 2.0 * tol {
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
    between_legs(part, &mut rings, tol);
    let mut used = vec![false; rings.len()];
    let mut out = Vec::new();
    let mut seed = 0;
    while seed < rings.len() {
        if used[seed] {
            seed += 1;
            continue;
        }
        let normal = rings[seed].axis;
        let level = geom::dot(rings[seed].centre, normal);
        used[seed] = true;
        let r = rings[seed].minor;
        let first = seed;
        seed += 1;
        // From each end of the seed outwards: a leg, then a bend that starts on its line, and on.
        let mut sides: Vec<Vec<Piece>> = Vec::new();
        for end in 0..2 {
            let mut pieces = Vec::new();
            let (mut at, mut dir) = rings[first].ends()[end];
            while let Some(reach) = leg(part, at, dir, r, tol) {
                // A leg's cylinder may run a little into the next bend, where the two touch
                // within the tolerance: the bend's end on the leg's line, not the cylinder's
                // end, is where the leg stops.
                let flat = |g: &Ring| geom::dot(g.axis, normal).abs() >= 1.0 - 1e-4 && (geom::dot(g.centre, normal) - level).abs() <= 2.0 * tol && (g.minor - r).abs() <= 2.0 * tol;
                let next = (0..rings.len())
                    .filter(|&k| !used[k] && flat(&rings[k]))
                    .flat_map(|k| (0..2).map(move |e| (k, e)))
                    .filter_map(|(k, e)| {
                        let (p, away) = rings[k].ends()[e];
                        let t = geom::dot(geom::sub(p, at), dir);
                        (off_line(p, at, dir) <= 2.0 * tol && t > tol && t <= reach + 5.0 * tol && geom::dot(away, dir) <= -(1.0 - 1e-3)).then_some((k, e, t))
                    })
                    .min_by(|a, b| a.2.total_cmp(&b.2));
                // Else a bend the face model left in pieces, between this leg and the next.
                let next = next.or_else(|| {
                    let (g, entry) = corner(part, at, dir, reach, r, normal, level, tol)?;
                    let t = geom::dot(geom::sub(g.ends()[entry].0, at), dir);
                    rings.push(g);
                    used.push(false);
                    Some((rings.len() - 1, entry, t))
                });
                let Some((k, entry, len)) = next else {
                    pieces.push(Piece::Leg { from: at, dir, len: reach });
                    break;
                };
                pieces.push(Piece::Leg { from: at, dir, len });
                used[k] = true;
                pieces.push(Piece::Bend { ring: k, entry });
                (at, dir) = rings[k].ends()[1 - entry];
            }
            sides.push(pieces);
        }
        if sides.iter().all(Vec::is_empty) {
            continue;
        }
        // The path from the free end of side 0, back through the seed, out along side 1.
        let mut path: Vec<Piece> = Vec::new();
        for p in sides[0].iter().rev() {
            path.push(match *p {
                Piece::Leg { from, dir, len } => Piece::Leg { from: geom::add(from, geom::scale(dir, len)), dir: geom::scale(dir, -1.0), len },
                Piece::Bend { ring, entry } => Piece::Bend { ring, entry: 1 - entry },
            });
        }
        path.push(Piece::Bend { ring: first, entry: 0 });
        path.extend(sides[1].iter().copied());
        if let Some(c) = candidate(part, &rings, &path, normal, tol) {
            out.extend(standing(part, &c, tol));
            out.push(c);
        }
    }
    out
}

/// The solid rod `c` as an arm on the part (decision 235-p14.1): one of its ends is on a flat face
/// square to it that goes on round it, a hook's plate. It needs that face.
fn standing(part: &Part, c: &Candidate, tol: f64) -> Option<Candidate> {
    let Shape::Sweep(s) = &c.shape else { return None };
    let [r] = s.radii.as_slice() else { return None };
    let y = geom::cross(s.normal, s.dir);
    let turned = |q: [f64; 2]| geom::add(geom::scale(s.dir, q[0]), geom::scale(y, q[1]));
    let last = s.path.last()?;
    // Each end, with the way out of the rod there.
    let ends = [(s.start, geom::scale(s.dir, -1.0)), (geom::add(s.start, turned(last.end())), turned(last.tangents()?.1))];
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
/// one radius seen from outside, whose lines meet. The rest of the chain follows from it.
fn between_legs(part: &Part, rings: &mut Vec<Ring>, tol: f64) {
    let legs: Vec<(u32, V3, V3, f64)> = (0..part.model.faces.len() as u32)
        .filter_map(|f| {
            let Some(Surface::Cylinder { origin, axis, radius }) = part.surface(f) else { return None };
            let t = *part.model.faces[f as usize].triangles.first()? as usize;
            let (normal, _) = part.mesh.normal_area(t)?;
            let from = geom::sub(part.mesh.corners(t)?[0], *origin);
            let outside = geom::dot(normal, geom::sub(from, geom::scale(*axis, geom::dot(from, *axis)))) > 0.0;
            (outside && turn(&part.verts[f as usize], *origin, *axis) >= 1.5 * std::f64::consts::PI).then_some((f, *origin, *axis, *radius))
        })
        .collect();
    for (i, &(f, o, a, r)) in legs.iter().enumerate() {
        for &(_, p, b, q) in &legs[i + 1..] {
            let Some(normal) = geom::unit(geom::cross(a, b)) else { continue };
            let level = geom::dot(o, normal);
            if (r - q).abs() > 2.0 * tol || geom::dot(a, b).abs() > 0.9998 || (geom::dot(p, normal) - level).abs() > 2.0 * tol {
                continue;
            }
            if rings.iter().any(|g| geom::dot(g.axis, normal).abs() >= 1.0 - 1e-4 && geom::dot(geom::sub(g.centre, o), normal).abs() <= 2.0 * tol && (g.minor - r).abs() <= 2.0 * tol) {
                continue;
            }
            // From the first leg's far end towards where the two lines meet.
            let meet = geom::dot(geom::cross(geom::sub(p, o), b), normal) / geom::dot(geom::cross(a, b), normal);
            let (lo, hi) = part.verts[f as usize].iter().map(|v| geom::dot(geom::sub(*v, o), a)).fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), t| (l.min(t), h.max(t)));
            let (at, dir) = if meet > 0.5 * (lo + hi) { (geom::add(o, geom::scale(a, lo)), a) } else { (geom::add(o, geom::scale(a, hi)), geom::scale(a, -1.0)) };
            if let Some((g, _)) = corner(part, at, dir, hi - lo, r, normal, level, tol) {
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
fn corner(part: &Part, at: V3, dir: V3, reach: f64, r: f64, normal: V3, level: f64, tol: f64) -> Option<(Ring, usize)> {
    // The section's circles: a tube's bore is in pieces too, or a whole torus of its own.
    let mut radii = vec![r];
    for f in 0..part.model.faces.len() as u32 {
        if let Some(Surface::Cylinder { origin, axis, radius }) = part.surface(f)
            && geom::dot(*axis, dir).abs() >= 1.0 - 1e-4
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
            (Ring { centre, axis: normal, ex, ey, major, minor: r, a0, span: turn }, usize::from(!ccw))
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

/// The sweep along `path`: its curves typed as a designer types them (lengths and radii snapped,
/// angles to 0.01 degrees), its section's circles, and the faces it makes.
fn candidate(part: &Part, rings: &[Ring], path: &[Piece], normal: V3, tol: f64) -> Option<Candidate> {
    let snap_tol = (0.2 * part.tol).min(0.01);
    let (start, dir) = match path[0] {
        Piece::Leg { from, dir, .. } => (from, dir),
        Piece::Bend { ring, entry } => {
            let (p, d) = rings[ring].ends()[entry];
            (p, geom::scale(d, -1.0))
        }
    };
    let mut curves = Vec::new();
    let (mut pos, mut head) = ([0.0, 0.0], [1.0, 0.0]);
    for p in path {
        match *p {
            Piece::Leg { len, .. } => {
                let len = crate::profile::snap(len, snap_tol);
                let end = [pos[0] + head[0] * len, pos[1] + head[1] * len];
                curves.push(Curve::Line([pos, end]));
                pos = end;
            }
            Piece::Bend { ring, entry } => {
                let g = &rings[ring];
                let (p0, d0) = g.ends()[entry];
                // Which way it turns about the normal, seen from the path's way in.
                let toward = geom::sub(g.centre, p0);
                let turn = geom::dot(geom::cross(geom::scale(d0, -1.0), toward), normal).signum();
                let r = crate::profile::snap(g.major, snap_tol);
                let angle = crate::profile::snap(g.span.to_degrees(), 0.01).to_radians() * turn;
                let left = [-head[1] * turn, head[0] * turn];
                let centre = [pos[0] + left[0] * r, pos[1] + left[1] * r];
                let (c, s) = (angle.cos(), angle.sin());
                let rot = |v: [f64; 2]| [v[0] * c - v[1] * s, v[0] * s + v[1] * c];
                let v = rot([pos[0] - centre[0], pos[1] - centre[1]]);
                let end = [centre[0] + v[0], centre[1] + v[1]];
                curves.push(Curve::Arc { center: centre, radius: r, start: pos, end, ccw: turn > 0.0 });
                pos = end;
                head = rot(head);
            }
        }
    }
    let outer = path.iter().find_map(|p| if let Piece::Bend { ring, .. } = p { Some(rings[*ring].minor) } else { None })?;
    // A tube's bore: the largest smaller cylinder along a leg.
    let legs = path.iter().filter_map(|p| if let Piece::Leg { from, dir, .. } = *p { Some((from, dir)) } else { None });
    let bore = legs
        .flat_map(|(from, d)| (0..part.model.faces.len() as u32).map(move |f| (from, d, f)))
        .filter_map(|(from, d, f)| match part.surface(f) {
            Some(Surface::Cylinder { origin, axis, radius }) if *radius < outer - 2.0 * tol && geom::dot(*axis, d).abs() >= 1.0 - 1e-4 && off_line(from, *origin, *axis) <= 2.0 * tol => Some(*radius),
            _ => None,
        })
        .reduce(f64::max);
    let radii: Vec<f64> = std::iter::once(outer).chain(bore).map(|r| crate::profile::snap(r, snap_tol)).collect();
    // Placed as a designer places it: the start at typed coordinates, the planes on world axes
    // when within the cap angle of one (else SolidCraft measures 49.999999672 for 50).
    let world = |v: V3| [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].into_iter().find(|w| geom::dot(*w, v).abs() >= super::CAP_COS).map_or(v, |w| geom::scale(w, geom::dot(w, v).signum()));
    let start = start.map(|c| crate::profile::snap(c, snap_tol));
    let shape = SweepShape { start, dir: world(dir), normal: world(normal), path: curves, radii };
    // Material between the circles, at the start.
    let mid = if shape.radii.len() > 1 { 0.5 * (shape.radii[0] + shape.radii[1]) } else { 0.5 * shape.radii[0] };
    let q = geom::add(geom::add(start, geom::scale(dir, tol.max(0.01) * 10.0)), geom::scale(normal, mid));
    if !part.mesh.contains(q) {
        return None;
    }
    let faces = made(part, &shape, tol);
    Some(Candidate { kind: Kind::Sweep, shape: Shape::Sweep(shape), faces, walls: Vec::new(), needs: Vec::new(), short: Vec::new(), confidence: 0.85 })
}

/// The faces the sweep makes: every facet on one of its circles carried along the path, or on a cap
/// at either end. A facet from the circle to the cap is on neither: a chamfer round the
/// mouth, which on a coarse mesh has no points but those on its two edges (golden elbow-90-bayonet).
fn made(part: &Part, s: &SweepShape, tol: f64) -> Vec<u32> {
    let x = s.dir;
    let y = geom::cross(s.normal, s.dir);
    let w = |q: [f64; 2]| geom::add(s.start, geom::add(geom::scale(x, q[0]), geom::scale(y, q[1])));
    // Each piece: its distance from a point to the path, where the point lies beside it.
    let beside = |p: V3| -> f64 {
        let mut best = f64::INFINITY;
        for c in &s.path {
            match c {
                Curve::Line([a, b]) => {
                    let (a, b) = (w(*a), w(*b));
                    let d = geom::sub(b, a);
                    let len = geom::norm(d);
                    let t = geom::dot(geom::sub(p, a), d) / len.max(1e-12);
                    if (-tol..=len + tol).contains(&t) {
                        best = best.min(geom::norm(geom::sub(geom::sub(p, a), geom::scale(d, t / len.max(1e-12)))));
                    }
                }
                Curve::Arc { center, radius, start, end, ccw } => {
                    let c = w(*center);
                    let v = geom::sub(p, c);
                    let h = geom::dot(v, s.normal);
                    let flat = geom::sub(v, geom::scale(s.normal, h));
                    let ang = |q: V3| geom::dot(q, y).atan2(geom::dot(q, x));
                    let (a0, a1, a) = (ang(geom::sub(w(*start), c)), ang(geom::sub(w(*end), c)), ang(flat));
                    let (from, sweep) = if *ccw { (a0, (a1 - a0).rem_euclid(std::f64::consts::TAU)) } else { (a1, (a0 - a1).rem_euclid(std::f64::consts::TAU)) };
                    if (a - from).rem_euclid(std::f64::consts::TAU) <= sweep + 1e-3 {
                        best = best.min((geom::norm(flat) - radius).hypot(h));
                    }
                }
                Curve::Circle { .. } => {}
            }
        }
        best
    };
    let last = s.path.last().map(|c| c.end()).unwrap_or([0.0, 0.0]);
    let last_dir = s.path.last().and_then(Curve::tangents).map_or(x, |(_, t)| geom::add(geom::scale(x, t[0]), geom::scale(y, t[1])));
    let caps = [(s.start, x), (w(last), last_dir)];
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
mod tests {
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
            (p.parameters.iter().map(|q| q.name.clone()).collect::<Vec<_>>(), sw.sketch.dimensions.len())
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
        let reach = leg(&part, at, dir, 5.0, 0.05).expect("the grip");
        let (g, entry) = corner(&part, at, dir, reach, 5.0, [0.0, 1.0, 0.0], 0.0, 0.05).expect("the bend");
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
