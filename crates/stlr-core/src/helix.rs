//! Helical surfaces of any lead and section (decision 440-p1.1): the screw motion that carries a set
//! of facets along themselves, and the tracks cut along one.
//!
//! A surface that a turn about an axis with a run along it leaves where it is has every normal
//! square to that motion. The motion is the null direction of a small matrix summed over the facets,
//! so it is found without knowing the axis, the lead or the section. A plane, a cylinder or a sphere
//! has several such motions, a turned surface one without a run, and a helical one just one with it.

use crate::fit::circle_fit;
use crate::geom::{self, V3};
use crate::mesh::Mesh;
use crate::profile::P2;
use std::collections::HashMap;
use std::f64::consts::TAU;

/// A turn about an axis with a run along it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Motion {
    /// A point on the axis, and the axis's unit direction.
    pub origin: V3,
    pub dir: V3,
    /// How far a whole turn runs along `dir`: positive for a right hand.
    pub lead: f64,
}

/// A facet: its middle, its unit normal and its area.
pub type Facet = (V3, V3, f64);

/// The motion that leaves the surface of `facets` where it is, when there is only one.
pub fn motion(facets: &[Facet]) -> Option<Motion> {
    let total: f64 = facets.iter().map(|f| f.2).sum();
    let c = facets.iter().fold([0.0; 3], |c, f| geom::add(c, geom::scale(f.0, f.2 / total)));
    // The speed of a point p is a + d × (p - c); with m = (p - c) × n, its part along n is
    // n·a + m·d. The least sum of its squares over unit d, with a taken out.
    let (mut nn, mut nm, mut mm) = ([[0.0; 3]; 3], [[0.0; 3]; 3], [[0.0; 3]; 3]);
    for (p, n, area) in facets {
        let m = geom::cross(geom::sub(*p, c), *n);
        for i in 0..3 {
            for j in 0..3 {
                nn[i][j] += area * n[i] * n[j];
                nm[i][j] += area * n[i] * m[j];
                mm[i][j] += area * m[i] * m[j];
            }
        }
    }
    let (vals, vecs) = crate::fit3d::sym_eigen(nn);
    // Without normals every way round, it slides along itself: a plane or a prism.
    if vals[0].is_nan() || vals[0] <= 1e-6 * vals[2] {
        return None;
    }
    let solve = |b: V3| (0..3).fold([0.0; 3], |s, k| geom::add(s, geom::scale(vecs[k], geom::dot(vecs[k], b) / vals[k])));
    let cols: [V3; 3] = std::array::from_fn(|j| solve([nm[0][j], nm[1][j], nm[2][j]]));
    let mut rest = mm;
    for (i, row) in rest.iter_mut().enumerate() {
        for (j, v) in row.iter_mut().enumerate() {
            *v -= (0..3).map(|r| nm[r][i] * cols[j][r]).sum::<f64>();
        }
    }
    let (left, axes) = crate::fit3d::sym_eigen(rest);
    if left[1].is_nan() || left[0].max(0.0) >= 0.05 * left[1] {
        return None;
    }
    let d = axes[0];
    let a = geom::scale((0..3).fold([0.0; 3], |s, j| geom::add(s, geom::scale(cols[j], d[j]))), -1.0);
    let run = geom::dot(a, d);
    let on = geom::add(c, geom::cross(d, geom::sub(a, geom::scale(d, run))));
    Some(Motion { origin: geom::sub(on, geom::scale(d, geom::dot(on, d))), dir: d, lead: TAU * run })
}

/// [`motion`] about an axis along `dir`: where it stands, and its lead.
pub fn motion_along(facets: &[Facet], dir: V3) -> Option<Motion> {
    let (x, y) = geom::frame(dir);
    // n·(h d + d × (p - o)) = 0 for h and the two coordinates of o, by least squares.
    let (mut m, mut b) = ([[0.0; 3]; 3], [0.0; 3]);
    for (p, n, area) in facets {
        let row = [geom::dot(*n, dir), -geom::dot(*n, geom::cross(dir, x)), -geom::dot(*n, geom::cross(dir, y))];
        let rhs = -geom::dot(*n, geom::cross(dir, *p));
        for i in 0..3 {
            b[i] += area * row[i] * rhs;
            for j in 0..3 {
                m[i][j] += area * row[i] * row[j];
            }
        }
    }
    let (vals, vecs) = crate::fit3d::sym_eigen(m);
    if vals[0].is_nan() || vals[0] <= 1e-9 * vals[2] {
        return None;
    }
    let s = (0..3).fold([0.0; 3], |s, k| geom::add(s, geom::scale(vecs[k], geom::dot(vecs[k], b) / vals[k])));
    Some(Motion { origin: geom::add(geom::scale(x, s[1]), geom::scale(y, s[2])), dir, lead: TAU * s[0] })
}

impl Motion {
    /// How far a facet leans out of the motion there: the sine of the angle.
    pub fn off(&self, (p, n, _): &Facet) -> f64 {
        let v = geom::add(geom::scale(self.dir, self.lead / TAU), geom::cross(self.dir, geom::sub(*p, self.origin)));
        geom::dot(*n, v).abs() / geom::norm(v).max(1e-12)
    }

    /// The share of the area of `facets` that leans out by more than `most`.
    fn share_off(&self, facets: &[Facet], most: f64) -> f64 {
        let (off, all) = facets.iter().fold((0.0, 0.0), |(o, a), f| (if self.off(f) > most { o + f.2 } else { o }, a + f.2));
        off / f64::max(all, 1e-300)
    }
}

/// A groove of one section wound round an axis: a cam's track, an oil groove, a ball screw's.
#[derive(Debug, Clone, PartialEq)]
pub struct Track {
    pub motion: Motion,
    /// It is cut into a hole's wall, not into a round outside.
    pub internal: bool,
    /// The radius of the wall it is cut into.
    pub mouth: f64,
    /// Its section in a plane through the axis, from lip to lip: the distance from the axis, and the
    /// height from the track's middle.
    pub section: Vec<P2>,
    /// The middle's height along the axis from `motion.origin` where it starts, the way out from the
    /// axis there, and its turns. Past the part at an open end.
    pub first: f64,
    pub out: V3,
    pub turns: f64,
    /// Which ends run out of the part: the first and the last.
    pub open: [bool; 2],
    /// The vertices below its mouth.
    pub vertices: Vec<u32>,
}

/// A body that is one section wound round an axis (decision 440-p3.1): a spring.
#[derive(Debug, Clone, PartialEq)]
pub struct Spring {
    pub motion: Motion,
    /// Its section in a plane through the axis, round and closed: the distance from the axis, and the
    /// height from its middle.
    pub section: Vec<P2>,
    /// The middle's height along the axis from `motion.origin` where it starts, the way out from the
    /// axis there, and its turns.
    pub first: f64,
    pub out: V3,
    pub turns: f64,
}

/// Most a facet of a helical wall leans out of its motion, as a sine: its chords are flat.
const LEAN: f64 = 0.05;
/// The share of a wall's area that may lean out further.
const ODD: f64 = 0.1;
/// Fewest facets in a wall, and the least of a turn a track makes.
const MIN_FACETS: usize = 12;
const MIN_TURNS: f64 = 0.2;
/// Most pieces read along one direction.
const PIECES: usize = 8;

/// The tracks in `mesh`, the largest first.
pub fn tracks(mesh: &Mesh, tol: f64) -> Vec<Track> {
    let mut found: Vec<Track> = Vec::new();
    let mut near: Option<Vec<[Option<u32>; 3]>> = None;
    for dir in crate::prism::candidates(mesh, 8) {
        // A track's walls lean a little off the flats square to its axis.
        let leaning: Vec<u32> = (0..mesh.triangles.len() as u32).filter(|t| mesh.normal_area(*t as usize).is_some_and(|(n, _)| geom::dot(n, dir).abs() >= 0.05) && !square(mesh, *t, dir, tol)).collect();
        for (tris, _) in crate::thread::pieces(mesh, &leaning).into_iter().filter(|p| p.0.len() >= MIN_FACETS).take(PIECES) {
            let own: Vec<Facet> = tris.iter().filter_map(|t| facet(mesh, *t)).collect();
            // Free of `dir` too, roughly: one narrow wall of coarse facets says little.
            let Some(free) = motion(&own).filter(|m| geom::dot(m.dir, dir).abs() > 0.99 && m.lead.abs() > 0.2) else { continue };
            let Some(m) = motion_along(&own, dir).filter(|m| m.share_off(&own, LEAN) < ODD) else { continue };
            if (m.lead.abs() - free.lead.abs()).abs() > 0.3 * free.lead.abs() || found.iter().any(|f| tris.iter().any(|t| mesh.triangles[*t as usize].iter().any(|v| f.vertices.binary_search(v).is_ok()))) {
                continue;
            }
            let near = near.get_or_insert_with(|| mesh.neighbours());
            found.extend([false, true].into_iter().find_map(|internal| {
                // Again from the lips, whose points lie on the wall itself and not on its chords: the
                // first time some are missed, where the facets are coarse.
                let rough = track(mesh, near, &tris, m, internal, tol)?;
                let closer = track(mesh, near, &tris, rough.1?, internal, tol)?;
                track(mesh, near, &tris, closer.1?, internal, tol).map(|t| t.0)
            }));
        }
    }
    found
}

/// `mesh` as a [`Spring`], when all of it but its two ends follows one screw motion.
pub fn spring(mesh: &Mesh, tol: f64) -> Option<Spring> {
    let all: Vec<Facet> = (0..mesh.triangles.len() as u32).filter_map(|t| facet(mesh, t)).collect();
    let total: f64 = all.iter().map(|f| f.2).sum();
    let mut m = motion(&all)?;
    // Its ends don't follow: left out, a few at a time.
    for most in [0.5, 0.2, LEAN, LEAN] {
        let on: Vec<Facet> = all.iter().filter(|f| m.off(f) <= most).copied().collect();
        if on.iter().map(|f| f.2).sum::<f64>() < 0.7 * total {
            return None;
        }
        m = motion(&on)?;
    }
    if m.lead.abs() < 0.2 || m.share_off(&all, LEAN) > 0.2 {
        return None;
    }
    // Up a world axis where it runs along one.
    let k = (0..3).max_by(|a, b| m.dir[*a].abs().total_cmp(&m.dir[*b].abs()))?;
    let dir = if m.dir[k].abs() > 0.999_99 { std::array::from_fn(|i| if i == k { 1.0 } else { 0.0 }) } else { geom::scale(m.dir, m.dir[k].signum()) };
    let on: Vec<Facet> = all.iter().filter(|f| m.off(f) <= LEAN).copied().collect();
    let mut m = motion_along(&on, dir)?;
    // The turn of each corner, counted on from its neighbour's over the walls.
    let (x, y) = geom::frame(dir);
    let polar = |v: u32, m: &Motion| {
        let q = geom::sub(mesh.vertices[v as usize], m.origin);
        let (u, w) = (geom::dot(q, x), geom::dot(q, y));
        (u.hypot(w), geom::dot(q, dir), w.atan2(u) / TAU)
    };
    let near = mesh.neighbours();
    let wall: Vec<bool> = (0..mesh.triangles.len() as u32).map(|t| facet(mesh, t).is_some_and(|f| m.off(&f) <= 0.3)).collect();
    let start = wall.iter().position(|w| *w)? as u32;
    let mut turn: Vec<f64> = vec![f64::NAN; mesh.vertices.len()];
    let mut seen = vec![false; mesh.triangles.len()];
    let first = mesh.triangles[start as usize][0];
    turn[first as usize] = polar(first, &m).2;
    seen[start as usize] = true;
    let mut stack = vec![start];
    while let Some(t) = stack.pop() {
        let c = mesh.triangles[t as usize];
        let known = c.iter().map(|v| turn[*v as usize]).find(|t| !t.is_nan())?;
        for v in c {
            if turn[v as usize].is_nan() {
                let own = polar(v, &m).2;
                turn[v as usize] = own + (known - own).round();
            }
        }
        stack.extend(near[t as usize].iter().flatten().copied().filter(|u| wall[*u as usize] && !std::mem::replace(&mut seen[*u as usize], true)));
    }
    let on: Vec<u32> = (0..mesh.vertices.len() as u32).filter(|v| !turn[*v as usize].is_nan()).collect();
    if seen.iter().zip(&wall).any(|(s, w)| *w && !s) {
        return None;
    }
    // Roughly by its middle line first, which no corner has to be told from the next for.
    let line = on.iter().fold([0.0; 5], |s, v| {
        let (t, z) = (turn[*v as usize], polar(*v, &m).1);
        [s[0] + 1.0, s[1] + t, s[2] + z, s[3] + t * t, s[4] + t * z]
    });
    let [n, t, z, tt, tz] = line;
    if tt - t * t / n > 0.0 {
        m.lead = (tz - t * z / n) / (tt - t * t / n);
    }
    // Exactly: a point of the section keeps its height turn after turn, so what the lead is off by
    // shows as a drift of the heights round each corner of the section over the turns.
    for wide in [6.0 * tol, 2.0 * tol] {
        let place = |v: u32| [polar(v, &m).0, polar(v, &m).1 - m.lead * turn[v as usize]];
        let corners = spots(on.iter().map(|v| place(*v)), wide);
        let mut sums = vec![[0.0; 5]; corners.len()];
        // And its distance from the axis: what the axis is off by shows as a swing of it each turn.
        let (mut swing, mut to) = ([[0.0; 2]; 2], [0.0; 2]);
        for v in &on {
            let (q, t) = (place(*v), turn[*v as usize]);
            let off = |c: &P2| (c[0] - q[0]).hypot(c[1] - q[1]);
            let Some(k) = (0..corners.len()).min_by(|a, b| off(&corners[*a]).total_cmp(&off(&corners[*b]))).filter(|k| off(&corners[*k]) <= wide) else { continue };
            for (a, b) in sums[k].iter_mut().zip([1.0, t, q[1], t * t, t * q[1]]) {
                *a += b;
            }
            let (sin, cos) = (TAU * t).sin_cos();
            let far = q[0] - corners[k][0];
            for (i, a) in [cos, sin].into_iter().enumerate() {
                to[i] += a * far;
                for (j, b) in [cos, sin].into_iter().enumerate() {
                    swing[i][j] += a * b;
                }
            }
        }
        let det = swing[0][0] * swing[1][1] - swing[0][1] * swing[1][0];
        if det > 1e-9 {
            let by = [(to[0] * swing[1][1] - to[1] * swing[0][1]) / det, (to[1] * swing[0][0] - to[0] * swing[1][0]) / det];
            m.origin = geom::add(m.origin, geom::add(geom::scale(x, by[0]), geom::scale(y, by[1])));
        }
        let (up, down) = sums.iter().filter(|s| s[0] > 2.0).fold((0.0, 0.0), |(u, d), [n, t, h, tt, th]| (u + th - t * h / n, d + tt - t * t / n));
        if down > 0.0 {
            m.lead += up / down;
        }
    }
    let (lo, hi) = on.iter().map(|v| turn[*v as usize]).fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), t| (l.min(t), h.max(t)));
    let heights = |v: u32| polar(v, &m).1 - m.lead * turn[v as usize];
    let (low, high) = on.iter().map(|v| heights(*v)).fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), z| (l.min(z), h.max(z)));
    let middle = 0.5 * (low + high);
    if hi - lo < 0.5 || (hi - lo > 1.0 && high - low >= m.lead.abs()) {
        return None;
    }
    let mut points: Vec<P2> = spots(on.iter().map(|v| [polar(*v, &m).0, heights(*v) - middle]), tol);
    let n = points.len().max(1) as f64;
    let c = points.iter().fold([0.0; 2], |c, q| [c[0] + q[0] / n, c[1] + q[1] / n]);
    let angle = |q: &P2| (q[1] - c[1]).atan2(q[0] - c[0]);
    points.sort_by(|a, b| angle(a).total_cmp(&angle(b)));
    if !(3..=400).contains(&points.len()) {
        return None;
    }
    let (sin, cos) = (TAU * lo).sin_cos();
    Some(Spring { motion: m, section: points, first: middle + m.lead * lo, out: geom::add(geom::scale(x, cos), geom::scale(y, sin)), turns: hi - lo })
}

/// An outline drawn on one flat end of a body and turned evenly up to the other (decision 440-p4.1):
/// a helical gear's teeth, a twisted bar.
#[derive(Debug, Clone, PartialEq)]
pub struct Twist {
    pub motion: Motion,
    /// The heights along the axis from `motion.origin` that it starts and ends to turn at.
    pub from: f64,
    pub to: f64,
    /// How far it turns in all, in degrees: positive as a common screw does.
    pub angle: f64,
    /// Which triangles are its walls.
    pub walls: Vec<bool>,
}

/// Steepest wall of a twisted body, as the sine of its lean from upright: a thread's flank or a
/// track's wall leans further.
const STEEP: f64 = 0.8;

/// `mesh` as a [`Twist`].
pub fn twist(mesh: &Mesh, tol: f64) -> Option<Twist> {
    crate::prism::candidates(mesh, 4).into_iter().find_map(|dir| {
        // Everything but the flats at its ends.
        let sides: Vec<Facet> = (0..mesh.triangles.len() as u32).filter(|t| !square(mesh, *t, dir, tol)).filter_map(|t| facet(mesh, t)).collect();
        let area = |f: &[Facet]| f.iter().map(|f| f.2).sum::<f64>();
        let mut m = motion_along(&sides, dir)?;
        for most in [0.5, 0.2, LEAN, LEAN] {
            let on: Vec<Facet> = sides.iter().filter(|f| m.off(f) <= most).copied().collect();
            if area(&on) < 0.6 * area(&sides) {
                return None;
            }
            m = motion_along(&on, dir)?;
        }
        // Turned walls slide along a plain turn too: what doesn't is the twisted outline.
        let plain = Motion { lead: 0.0, ..m };
        let wound: Vec<u32> = (0..mesh.triangles.len() as u32).filter(|t| facet(mesh, *t).is_some_and(|f| geom::dot(f.1, dir).abs() < STEEP && m.off(&f) <= LEAN && plain.off(&f) > LEAN)).collect();
        let own: Vec<Facet> = wound.iter().filter_map(|t| facet(mesh, *t)).collect();
        if m.lead.abs() < 1.0 || area(&own) < 0.15 * area(&sides) {
            return None;
        }
        let z = |v: &u32| geom::dot(geom::sub(mesh.vertices[*v as usize], m.origin), dir);
        let (from, to) = wound.iter().flat_map(|t| &mesh.triangles[*t as usize]).map(z).fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), z| (l.min(z), h.max(z)));
        // It turns far enough to tell from noise, and goes from one flat to another.
        let far = own.iter().map(|f| geom::norm(geom::cross(dir, geom::sub(f.0, m.origin)))).fold(0.0, f64::max);
        let turn = TAU * (to - from) / m.lead.abs();
        let flat = |h: f64| {
            let near = (0..mesh.triangles.len() as u32).filter(|t| square(mesh, *t, dir, tol)).filter_map(|t| facet(mesh, t)).map(|f| (geom::dot(geom::sub(f.0, m.origin), dir), f.2)).filter(|f| (f.0 - h).abs() < 0.3 * tol);
            let (sum, area) = near.fold((0.0, 0.0), |(s, a), f| (s + f.0 * f.1, a + f.1));
            (area > 0.0).then(|| crate::profile::snap(sum / area, 0.1 * tol))
        };
        // SolidCraft turns an outline four times at most.
        if turn * far <= 10.0 * tol || turn > 4.0 * TAU {
            return None;
        }
        let (from, to) = (flat(from)?, flat(to)?);
        let m = exactly(mesh, &wound, m, (from, to), tol)?;
        // All of the outline: its tips and roots, which can be round about the axis, hang together
        // with its twisted walls between the two flats.
        let near = mesh.neighbours();
        let side = |t: u32| facet(mesh, t).is_none_or(|f| geom::dot(f.1, dir).abs() < STEEP && m.off(&f) <= 2.0 * LEAN);
        let mut walls = vec![false; mesh.triangles.len()];
        let mut seen = walls.clone();
        for t in wound {
            if std::mem::replace(&mut seen[t as usize], true) {
                continue;
            }
            let (mut piece, mut k) = (vec![t], 0);
            while let Some(&t) = piece.get(k) {
                k += 1;
                piece.extend(near[t as usize].iter().flatten().copied().filter(|u| side(*u) && !std::mem::replace(&mut seen[*u as usize], true)));
            }
            // A straight keyway near the axis slides along the motion as well as most chords do.
            if turns(mesh, &piece, &m, (from, to), tol) {
                piece.iter().for_each(|t| walls[*t as usize] = true);
            }
        }
        if !walls.contains(&true) {
            return None;
        }
        Some(Twist { motion: m, from, to, angle: 360.0 * (to - from) / m.lead, walls })
    })
}

/// Whether the walls `piece` have their points at the one height turned by the motion `m` at the
/// other, rather than straight above.
fn turns(mesh: &Mesh, piece: &[u32], m: &Motion, (from, to): (f64, f64), tol: f64) -> bool {
    let mut own: Vec<u32> = piece.iter().flat_map(|t| mesh.triangles[*t as usize]).collect();
    own.sort_unstable();
    own.dedup();
    let at = |h: f64| -> Vec<V3> { own.iter().map(|v| mesh.vertices[*v as usize]).filter(|p| (geom::dot(geom::sub(*p, m.origin), m.dir) - h).abs() < 0.3 * tol).collect() };
    let (low, high) = (at(from), at(to));
    let met = |angle: f64| {
        let up = geom::scale(m.dir, to - from);
        low.iter().map(|p| geom::add(crate::evaluate::rotate(*p, m.origin, m.dir, angle), up)).filter(|p| high.iter().any(|q| geom::norm(geom::sub(*p, *q)) <= tol)).count()
    };
    // A gear turned by a whole tooth has them straight above too, but its walls lean.
    let leans = piece.iter().filter_map(|t| facet(mesh, *t)).any(|f| geom::dot(f.1, m.dir).abs() > 0.01);
    leans && met(TAU * (to - from) / m.lead) >= met(0.0)
}

/// The motion `m` of a twisted outline read from the points `walls` have on its two flats, which lie
/// on the outline itself: the axis from its farthest points, and the lead from how far its points on
/// one flat are turned on the other.
fn exactly(mesh: &Mesh, walls: &[u32], m: Motion, (from, to): (f64, f64), tol: f64) -> Option<Motion> {
    let (x, y) = geom::frame(m.dir);
    let mut on: Vec<u32> = walls.iter().flat_map(|t| mesh.triangles[*t as usize]).collect();
    on.sort_unstable();
    on.dedup();
    let flat = |v: &u32, o: V3| {
        let q = geom::sub(mesh.vertices[*v as usize], o);
        ([geom::dot(q, x), geom::dot(q, y)], geom::dot(q, m.dir))
    };
    let far = on.iter().map(|v| flat(v, m.origin).0).map(|q| q[0].hypot(q[1])).fold(0.0, f64::max);
    let tips: Vec<P2> = on.iter().map(|v| flat(v, m.origin).0).filter(|q| q[0].hypot(q[1]) > far - 0.2 * tol).collect();
    let c = circle_fit(&tips)?.0;
    let origin = [0, 1, 2].map(|k| crate::profile::snap(m.origin[k] + c[0] * x[k] + c[1] * y[k], 0.1 * tol));
    let ends = [from, to].map(|h| on.iter().map(|v| flat(v, origin)).filter(|q| (q.1 - h).abs() < 0.3 * tol).map(|q| (q.0[0].hypot(q.0[1]), q.0[1].atan2(q.0[0]))).collect::<Vec<_>>());
    let mut turn = TAU * (to - from) / m.lead;
    for near in [0.5, 0.1, 0.02] {
        let (mut sum, mut n) = (0.0, 0.0);
        for (r, a) in &ends[0] {
            let off = |q: &(f64, f64)| {
                let d = q.1 - a - turn;
                d - TAU * (d / TAU).round()
            };
            let best = ends[1].iter().filter(|q| (q.0 - r).abs() <= 0.2 * tol).map(off).min_by(|p, q| p.abs().total_cmp(&q.abs()));
            if let Some(d) = best.filter(|d| d.abs() * r <= near * far * turn.abs().min(0.5)) {
                sum += r * d;
                n += r;
            }
        }
        if n > 0.0 {
            turn += sum / n;
        }
    }
    // A round angle, where the tips move by less than shows.
    let slack = (0.2 * tol / far).to_degrees();
    let turn = crate::profile::snap_steps(turn.to_degrees(), slack, &[5.0, 1.0, 0.5, 0.1, 0.05, 0.01]).to_radians();
    Some(Motion { origin, dir: m.dir, lead: TAU * (to - from) / turn })
}

impl Twist {
    /// Which faces of `model`, read from the straight mesh, are the outline's walls.
    pub fn faces(&self, model: &crate::faces::FaceModel) -> Vec<bool> {
        model.faces.iter().map(|f| f.triangles.iter().any(|t| self.walls.get(*t as usize).copied().unwrap_or(false))).collect()
    }

    /// `mesh` with the outline straight, and what else it has left as it is: its walls are drawn anew
    /// from the points it has on the flat it starts from, and the flat at its other end is cut into
    /// triangles anew. With it, the triangle of `mesh` that each of its triangles stands for, and `self`
    /// for it. `None` where the walls don't run from the one flat to the other.
    pub fn straight(&self, mesh: &Mesh, tol: f64) -> Option<(Mesh, Vec<u32>, Twist)> {
        let m = &self.motion;
        let near = mesh.neighbours();
        let wall = |t: u32| self.walls[t as usize];
        let level = |v: u32, h: f64| (geom::dot(geom::sub(mesh.vertices[v as usize], m.origin), m.dir) - h).abs() < 0.3 * tol;
        let (mut vertices, mut triangles) = (mesh.vertices.clone(), mesh.triangles.clone());
        // The points at the far end of each wall, and the loop that takes their place.
        let mut lifted: Vec<Vec<u32>> = Vec::new();
        let mut of: HashMap<u32, usize> = HashMap::new();
        let mut seen = vec![false; triangles.len()];
        for t in (0..triangles.len() as u32).filter(|t| wall(*t)) {
            if seen[t as usize] {
                continue;
            }
            let piece = connected(&near, t, &mut seen, wall);
            let [a, b] = <[Vec<u32>; 2]>::try_from(border(mesh, &near, &piece)?).ok()?;
            let all = |l: &[u32], h: f64| l.iter().all(|v| level(*v, h));
            let (foot, far) = if all(&a, self.from) && all(&b, self.to) { (a, b) } else if all(&b, self.from) && all(&a, self.to) { (b, a) } else { return None };
            if 2 * foot.len() > piece.len() {
                return None;
            }
            let first = vertices.len() as u32;
            for v in &foot {
                let p = mesh.vertices[*v as usize];
                let h = geom::dot(geom::sub(p, m.origin), m.dir);
                vertices.push(geom::add(p, geom::scale(m.dir, self.to - h)));
            }
            let n = foot.len();
            let quads = (0..n).flat_map(|i| {
                let j = (i + 1) % n;
                let (a, b, up, over) = (foot[i], foot[j], first + i as u32, first + j as u32);
                [[a, b, over], [a, over, up]]
            });
            fill(&mut triangles, &piece, quads.collect(), foot[0]);
            far.iter().for_each(|v| {
                of.insert(*v, lifted.len());
            });
            lifted.push((first..first + n as u32).collect());
        }
        // The flats at the far end, each a connected piece.
        let (x, y) = geom::frame(m.dir);
        let flat = |t: u32| !wall(t) && mesh.triangles[t as usize].iter().all(|v| level(*v, self.to));
        for t in 0..mesh.triangles.len() as u32 {
            if seen[t as usize] || !flat(t) {
                continue;
            }
            let piece = connected(&near, t, &mut seen, flat);
            if !piece.iter().any(|t| mesh.triangles[*t as usize].iter().any(|v| of.contains_key(v))) {
                continue;
            }
            let side = piece.iter().filter_map(|t| facet(mesh, *t)).map(|f| f.2 * geom::dot(f.1, m.dir)).sum::<f64>().signum();
            let mut loops: Vec<Vec<(u32, P2)>> = Vec::new();
            for l in border(mesh, &near, &piece)? {
                let k = of.get(&l[0]);
                if l.iter().any(|v| of.get(v) != k) {
                    return None;
                }
                let l = k.map_or(l, |k| lifted[*k].clone());
                loops.push(l.into_iter().map(|v| (v, [geom::dot(vertices[v as usize], x), side * geom::dot(vertices[v as usize], y)])).collect());
            }
            let area = |l: &[(u32, P2)]| (0..l.len()).map(|i| l[i].1[0] * l[(i + 1) % l.len()].1[1] - l[(i + 1) % l.len()].1[0] * l[i].1[1]).sum::<f64>();
            let k = (0..loops.len()).max_by(|a, b| area(&loops[*a]).total_cmp(&area(&loops[*b])))?;
            let outer = loops.swap_remove(k);
            let cut = crate::polygon::triangles(&outer, &loops)?;
            if cut.len() > piece.len() {
                return None;
            }
            fill(&mut triangles, &piece, cut, outer[0].0);
        }
        let of: Vec<u32> = (0..triangles.len() as u32).filter(|t| triangles[*t as usize][0] != triangles[*t as usize][1]).collect();
        let walls = of.iter().map(|t| wall(*t)).collect();
        let kept = of.iter().map(|t| triangles[*t as usize]).collect();
        Some((mesh.moved(vertices).with(kept), of, Twist { walls, ..self.clone() }))
    }
}

/// The triangles that hang together with `t` and are `like` it, marked in `seen`.
fn connected(near: &[[Option<u32>; 3]], t: u32, seen: &mut [bool], like: impl Fn(u32) -> bool) -> Vec<u32> {
    let (mut piece, mut k) = (vec![t], 0);
    seen[t as usize] = true;
    while let Some(&t) = piece.get(k) {
        k += 1;
        piece.extend(near[t as usize].iter().flatten().copied().filter(|u| like(*u) && !std::mem::replace(&mut seen[*u as usize], true)));
    }
    piece
}

/// The border of `piece` as loops of points, each the way its triangles go round. `None` where two
/// loops touch.
fn border(mesh: &Mesh, near: &[[Option<u32>; 3]], piece: &[u32]) -> Option<Vec<Vec<u32>>> {
    let inside: std::collections::HashSet<u32> = piece.iter().copied().collect();
    let mut next: std::collections::BTreeMap<u32, u32> = std::collections::BTreeMap::new();
    for t in piece {
        let c = mesh.triangles[*t as usize];
        for e in 0..3 {
            if near[*t as usize][e].is_none_or(|u| !inside.contains(&u)) && next.insert(c[e], c[(e + 1) % 3]).is_some() {
                return None;
            }
        }
    }
    let mut loops = Vec::new();
    while let Some((&first, _)) = next.first_key_value() {
        let (mut l, mut v) = (Vec::new(), first);
        while let Some(n) = next.remove(&v) {
            l.push(v);
            v = n;
        }
        if v != first {
            return None;
        }
        loops.push(l);
    }
    Some(loops)
}

/// Puts `made` in the places of `piece`; what is left over becomes triangles without an area.
fn fill(triangles: &mut [[u32; 3]], piece: &[u32], made: Vec<[u32; 3]>, spare: u32) {
    for (i, t) in piece.iter().enumerate() {
        triangles[*t as usize] = made.get(i).copied().unwrap_or([spare; 3]);
    }
}

/// The places that many of `points` share, each the mean of those within `tol` of it.
fn spots(points: impl Iterator<Item = P2>, tol: f64) -> Vec<P2> {
    let mut spots: Vec<(P2, usize)> = Vec::new();
    for q in points {
        match spots.iter_mut().find(|s| (s.0[0] - q[0]).hypot(s.0[1] - q[1]) <= tol) {
            Some((s, n)) => {
                *n += 1;
                let w = 1.0 / *n as f64;
                *s = [s[0] + w * (q[0] - s[0]), s[1] + w * (q[1] - s[1])];
            }
            None => spots.push((q, 1)),
        }
    }
    let most = spots.iter().map(|s| s.1).max().unwrap_or(0);
    spots.retain(|s| s.1 * 4 >= most);
    spots.into_iter().map(|s| s.0).collect()
}

/// Whether triangle `t` lies in a flat square to `dir`, also where its points are a little off it.
fn square(mesh: &Mesh, t: u32, dir: V3, tol: f64) -> bool {
    let (Some((n, _)), Some(c)) = (mesh.normal_area(t as usize), mesh.corners(t as usize)) else { return true };
    let (lo, hi) = c.iter().map(|p| geom::dot(*p, dir)).fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), z| (l.min(z), h.max(z)));
    let lean = geom::dot(n, dir).abs();
    lean > 1.0 - 1e-6 || lean > 0.9 && hi - lo <= 0.3 * tol
}

fn facet(mesh: &Mesh, t: u32) -> Option<Facet> {
    let ((n, area), c) = (mesh.normal_area(t as usize)?, mesh.corners(t as usize)?);
    Some((geom::scale(geom::add(c[0], geom::add(c[1], c[2])), 1.0 / 3.0), n, area))
}

/// The track that the wall `wall` is part of, cut into a round outside or a hole's wall, and its
/// motion read from its lips.
fn track(mesh: &Mesh, near: &[[Option<u32>; 3]], wall: &[u32], m: Motion, internal: bool, tol: f64) -> Option<(Track, Option<Motion>)> {
    let (x, y) = geom::frame(m.dir);
    let sign = if internal { -1.0 } else { 1.0 };
    // Radius, height and angle.
    let polar = |p: V3| {
        let q = geom::sub(p, m.origin);
        let (u, v) = (geom::dot(q, x), geom::dot(q, y));
        (u.hypot(v), geom::dot(q, m.dir), v.atan2(u))
    };
    let at: Vec<(f64, f64, f64)> = mesh.vertices.iter().map(|v| polar(*v)).collect();
    let deep = |v: u32| sign * at[v as usize].0;
    let corners = |t: u32| mesh.triangles[t as usize];
    let (low, mouth) = wall.iter().flat_map(|t| corners(*t)).map(deep).fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), r| (l.min(r), h.max(r)));
    let depth = mouth - low;
    if depth < 4.0 * tol {
        return None;
    }
    // Everything below the mouth that hangs together with the wall, but the flats at the part's ends.
    // Each corner's turn is counted on from its neighbour's.
    let mut turn: HashMap<u32, f64> = HashMap::new();
    let mut seen = vec![false; mesh.triangles.len()];
    let first = *wall.first()?;
    turn.insert(corners(first)[0], at[corners(first)[0] as usize].2 / TAU);
    seen[first as usize] = true;
    let (mut stack, mut region) = (vec![first], Vec::new());
    while let Some(t) = stack.pop() {
        let c = corners(t);
        let known = c.iter().find_map(|v| turn.get(v).copied())?;
        for v in c {
            let own = at[v as usize].2 / TAU;
            turn.entry(v).or_insert(own + (known - own).round());
        }
        if c.iter().any(|v| deep(*v) > mouth + tol) {
            return None;
        }
        region.push(t);
        for u in near[t as usize].iter().flatten().copied() {
            let below = corners(u).iter().map(|v| deep(*v)).sum::<f64>() / 3.0 < mouth - 0.02 * depth;
            let flat = square(mesh, u, m.dir, tol);
            if below && !flat && !std::mem::replace(&mut seen[u as usize], true) {
                stack.push(u);
            }
        }
    }
    // Its walls and floor follow the motion; what doesn't closes its ends, square to it.
    let facets: Vec<(u32, Facet)> = region.iter().filter_map(|t| Some((*t, facet(mesh, *t)?))).collect();
    type Named = Vec<(u32, Facet)>;
    let (along, across): (Named, Named) = facets.iter().partition(|f| m.off(&f.1) <= 0.3);
    let own: Vec<Facet> = along.iter().map(|f| f.1).collect();
    if m.share_off(&own, LEAN) > ODD || across.iter().map(|f| f.1.2).sum::<f64>() > 0.2 * own.iter().map(|f| f.2).sum::<f64>() {
        return None;
    }
    // The floor faces the mouth: out of a shaft, and into a hole.
    let facing: f64 = own.iter().map(|(p, n, a)| a * geom::dot(*n, geom::sub(geom::sub(*p, m.origin), geom::scale(m.dir, geom::dot(geom::sub(*p, m.origin), m.dir)))) / mouth.abs()).sum();
    if sign * facing <= 0.0 {
        return None;
    }
    let lead = m.lead;
    let height = |v: u32| at[v as usize].1 - lead * turn[&v];
    let mut on: Vec<u32> = along.iter().flat_map(|f| corners(f.0)).collect();
    on.sort_unstable();
    on.dedup();
    let (lo, hi) = on.iter().map(|v| height(*v)).fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), z| (l.min(z), h.max(z)));
    let (width, middle) = (hi - lo, 0.5 * (lo + hi));
    let (start, end) = on.iter().map(|v| turn[v]).fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), t| (l.min(t), h.max(t)));
    if width >= lead.abs() && end - start > 1.0 || end - start < MIN_TURNS {
        return None;
    }
    // The section's corners: the places many vertices share.
    let mut section: Vec<P2> = spots(on.iter().map(|v| [at[*v as usize].0, height(*v) - middle]), tol);
    let mouth = sign * mouth;
    // Round from lip to lip, seen from the middle of the mouth.
    let angle = |q: &P2| q[1].atan2(sign * (mouth - q[0]) + 0.05 * depth);
    section.sort_by(|a, b| angle(a).total_cmp(&angle(b)));
    let ends = (section.first()?, section.last()?);
    if section.len() < 3 || section.len() > 40 || (ends.0[0] - mouth).abs() > tol || (ends.1[0] - mouth).abs() > tol {
        return None;
    }
    let lips: Vec<u32> = on.iter().copied().filter(|v| (deep(*v) - sign * mouth).abs() <= tol).collect();
    let section = corners_of(&section, 0.2 * tol);
    // An end that no wall across closes runs out of the part.
    let capped = |t: f64| across.iter().any(|f| corners(f.0).iter().any(|v| (turn[v] - t).abs() < 0.02));
    let open = [!capped(start), !capped(end)];
    // Past an open end by more than the section is wide.
    let past = (0.6 * width / lead.abs()).min(0.24) + 0.01;
    let (a, b) = (if open[0] { start - past } else { start }, if open[1] { end + past } else { end });
    let (sin, cos) = (TAU * a).sin_cos();
    let mut vertices: Vec<u32> = region.iter().flat_map(|t| corners(*t)).collect();
    vertices.sort_unstable();
    vertices.dedup();
    let track = Track {
        motion: m,
        internal,
        mouth,
        section,
        first: middle + lead * a,
        out: geom::add(geom::scale(x, cos), geom::scale(y, sin)),
        turns: b - a,
        open,
        vertices,
    };
    Some((track, from_lips(mesh, &lips, &turn, m, middle)))
}

/// The motion `m` moved to the points `lips` on the edges of a track, each by its turn.
fn from_lips(mesh: &Mesh, lips: &[u32], turn: &HashMap<u32, f64>, m: Motion, middle: f64) -> Option<Motion> {
    let (x, y) = geom::frame(m.dir);
    let points: Vec<P2> = lips.iter().map(|v| mesh.vertices[*v as usize]).map(|p| [geom::dot(p, x), geom::dot(p, y)]).collect();
    let (c, _) = circle_fit(&points)?;
    // The lead: the slope of the height over the turn, along both lips at once.
    let (mut sums, mut lines) = ([0.0; 2], [[0.0; 5]; 2]);
    for v in lips {
        let (t, z) = (turn[v], geom::dot(mesh.vertices[*v as usize], m.dir));
        let l = &mut lines[usize::from(z - geom::dot(m.origin, m.dir) - m.lead * t > middle)];
        for (s, q) in l.iter_mut().zip([1.0, t, z, t * t, t * z]) {
            *s += q;
        }
    }
    for [n, t, z, tt, tz] in lines.into_iter().filter(|l| l[0] > 2.0) {
        sums[0] += tz - t * z / n;
        sums[1] += tt - t * t / n;
    }
    (sums[1] > 0.0).then(|| Motion { origin: geom::add(geom::scale(x, c[0]), geom::scale(y, c[1])), dir: m.dir, lead: sums[0] / sums[1] })
}

/// `line` without the points that lie on the straight between those kept beside them.
pub(crate) fn corners_of(line: &[P2], tol: f64) -> Vec<P2> {
    let (Some(a), Some(b)) = (line.first(), line.last()) else { return Vec::new() };
    let u = [b[0] - a[0], b[1] - a[1]];
    let off = |q: &P2| (u[0] * (q[1] - a[1]) - u[1] * (q[0] - a[0])).abs() / u[0].hypot(u[1]).max(1e-12);
    match line.iter().enumerate().max_by(|p, q| off(p.1).total_cmp(&off(q.1))) {
        Some((k, q)) if off(q) > tol && k > 0 && k + 1 < line.len() => {
            let mut out = corners_of(&line[..=k], tol);
            out.pop();
            let rest = corners_of(&line[k..], tol);
            // The farthest point can lie on a side, not at its end.
            if let (Some(p), Some(q), r) = (out.last(), rest.get(1), rest[0]) {
                let u = [q[0] - p[0], q[1] - p[1]];
                if (u[0] * (r[1] - p[1]) - u[1] * (r[0] - p[0])).abs() / u[0].hypot(u[1]).max(1e-12) <= tol {
                    out.extend_from_slice(&rest[1..]);
                    return out;
                }
            }
            out.extend(rest);
            out
        }
        _ => vec![*a, *b],
    }
}

/// `mesh` with each track filled: its vertices moved straight out (or in) to the wall it is cut into.
pub fn filled(mesh: &Mesh, tracks: &[Track]) -> Mesh {
    let mut vertices = mesh.vertices.clone();
    for t in tracks {
        for &v in &t.vertices {
            let Some(p) = vertices.get_mut(v as usize) else { continue };
            let q = geom::sub(*p, t.motion.origin);
            let foot = geom::add(t.motion.origin, geom::scale(t.motion.dir, geom::dot(q, t.motion.dir)));
            let out = geom::sub(*p, foot);
            *p = geom::add(foot, geom::scale(out, t.mouth / geom::norm(out).max(1e-9)));
        }
    }
    mesh.moved(vertices)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program::Op;

    fn round(q: P2, z: f64) -> V3 {
        [q[0] * (TAU * q[1]).cos(), q[0] * (TAU * q[1]).sin(), z]
    }

    fn quads(rings: &[Vec<V3>], closed: bool, out: &mut Vec<[V3; 3]>) {
        for w in rings.windows(2) {
            let n = w[0].len();
            for i in 0..if closed { n } else { n - 1 } {
                let j = (i + 1) % n;
                out.push([w[0][i], w[1][i], w[1][j]]);
                out.push([w[0][i], w[1][j], w[0][j]]);
            }
        }
    }

    fn meshed(triangles: Vec<[V3; 3]>) -> Mesh {
        let mesh = Mesh::weld(&crate::stl::Soup { triangles, ..Default::default() }, 1e-9);
        assert!(mesh.neighbours().iter().flatten().all(Option::is_some));
        mesh
    }

    /// A shaft of radius 15, 40 high, with a square groove 4 wide and 3 deep wound up it by `lead` a
    /// turn over `turns`, from the height 10.
    fn cam(lead: f64, turns: f64) -> Mesh {
        let steps = 72;
        let column = |a: f64, cut: bool, t: f64| {
            let (c, r) = (10.0 + lead.abs() * t, if cut { 12.0 } else { 15.0 });
            [(15.0, 0.0), (15.0, c - 2.0), (r, c - 2.0), (r, c + 2.0), (15.0, c + 2.0), (15.0, 40.0)].map(|(r, z)| round([r, a * lead.signum()], z)).to_vec()
        };
        let mut rings: Vec<Vec<V3>> = (0..=steps).map(|k| turns * f64::from(k) / f64::from(steps)).map(|t| column(t, true, t)).collect();
        rings.insert(0, column(0.0, false, 0.0));
        rings.push(column(turns, false, turns));
        rings.extend((1..=12).map(|k| f64::from(k) / 12.0).map(|s| column(turns + s * (1.0 - turns), false, turns * (1.0 - s))));
        let mut out = Vec::new();
        quads(&rings, false, &mut out);
        for w in rings.windows(2) {
            out.push([[0.0; 3], w[1][0], w[0][0]]);
            out.push([[0.0, 0.0, 40.0], w[0][5], w[1][5]]);
        }
        if lead < 0.0 {
            out.iter_mut().for_each(|t| t.swap(1, 2));
        }
        meshed(out)
    }

    fn sizes(mesh: &Mesh) -> (Vec<(String, f64)>, crate::program::Program, f64) {
        let (tree, _, _) = crate::assemble::tree(mesh, 0.05, u64::MAX, "Part");
        let mut names: Vec<(String, f64)> = tree.program.parameters.iter().map(|p| (p.name.clone(), p.value)).collect();
        names.sort_by(|a, b| a.0.cmp(&b.0));
        assert_eq!(tree.program.check(), Ok(()));
        let score = crate::evaluate::score(&tree.program, mesh, 0.05).unwrap().0;
        (names, tree.program, score.surface_share.max(score.volume_share))
    }

    fn near(got: &[(String, f64)], want: &[(&str, f64)]) {
        assert_eq!(got.iter().map(|g| g.0.as_str()).collect::<Vec<_>>(), want.iter().map(|w| w.0).collect::<Vec<_>>());
        assert!(got.iter().zip(want).all(|(g, w)| (g.1 - w.1).abs() < 1e-3), "{got:?}");
    }

    #[test]
    fn a_track_round_a_shaft_is_one_cut_with_named_sizes() {
        for lead in [20.0, -20.0] {
            let mesh = cam(lead, 0.75);
            let found = tracks(&mesh, 0.05);
            assert_eq!(found.len(), 1);
            assert!((found[0].motion.lead - lead).abs() < 1e-3 && !found[0].internal && found[0].open == [false; 2], "{:?}", found[0].motion);
            let (names, program, off) = sizes(&mesh);
            near(&names, &[("base_diameter", 30.0), ("base_height", 40.0), ("track_depth", 3.0), ("track_height", 15.0), ("track_pitch", 20.0), ("track_width", 4.0)]);
            assert!(program.features.iter().any(|f| matches!(&f.op, Op::Coil(c) if c.left == (lead < 0.0))) && off < 0.01, "{off}");
        }
    }

    #[test]
    fn a_plain_shaft_has_no_track() {
        let mesh = cam(20.0, 0.01);
        assert!(tracks(&mesh, 0.05).is_empty());
    }

    /// A wire with the section `wire` (its distance from the axis and its height) wound `turns` times.
    fn wound(wire: &[P2], lead: f64, turns: f64) -> Mesh {
        let steps = (48.0 * turns) as usize;
        let rings: Vec<Vec<V3>> = (0..=steps).map(|k| turns * k as f64 / steps as f64).map(|t| wire.iter().map(|q| round([q[0], t], q[1] + lead * t)).collect()).collect();
        let mut out = Vec::new();
        quads(&rings, true, &mut out);
        for i in 1..wire.len() - 1 {
            let (a, b) = (&rings[0], &rings[steps]);
            out.push([a[0], a[i], a[i + 1]]);
            out.push([b[0], b[i + 1], b[i]]);
        }
        meshed(out)
    }

    #[test]
    fn a_spring_is_one_wound_wire() {
        let wire: Vec<P2> = (0..24).map(|k| TAU * f64::from(k) / 24.0).map(|a| [10.0 + 1.5 * a.cos(), 1.5 * a.sin()]).collect();
        let mesh = wound(&wire, 5.0, 4.0);
        let (names, program, off) = sizes(&mesh);
        near(&names, &[("coil_diameter", 20.0), ("coil_height", 20.0), ("coil_pitch", 5.0), ("wire_diameter", 3.0)]);
        assert!(program.features.len() == 1 && off < 0.02, "{off}");
        // Its points a little off, it has the same pitch.
        let mut n = 0.0_f64;
        let mut some = || {
            n += 1.0;
            0.005 * (n * 12.9898).sin()
        };
        let rough = mesh.moved(mesh.vertices.iter().map(|p| p.map(|v| v + some())).collect());
        let (names, _, _) = sizes(&rough);
        assert!(names.iter().any(|n| n.0 == "coil_pitch" && (n.1 - 5.0).abs() < 0.011), "{names:?}");
    }

    #[test]
    fn a_ring_is_no_spring() {
        let wire: Vec<P2> = (0..24).map(|k| TAU * f64::from(k) / 24.0).map(|a| [10.0 + 1.5 * a.cos(), 1.5 * a.sin()]).collect();
        assert!(spring(&wound(&wire, 0.0, 0.8), 0.05).is_none());
    }

    /// `outline` (distances and turns) drawn from the height 0 and turned by `turn` up to 10, with a
    /// square hole that isn't.
    fn turned(outline: &[P2], turn: f64) -> Mesh {
        let mut out = Vec::new();
        let layers = 10;
        let rings: Vec<Vec<V3>> = (0..=layers).map(|k| f64::from(k) / f64::from(layers)).map(|s| outline.iter().map(|q| round([q[0], q[1] + turn * s], 10.0 * s)).collect()).collect();
        quads(&rings, true, &mut out);
        let hole = |z: f64| [[2.0, 2.0, z], [2.0, -2.0, z], [-2.0, -2.0, z], [-2.0, 2.0, z]].to_vec();
        quads(&[hole(0.0), hole(10.0)], true, &mut out);
        for (ring, hole, up) in [(&rings[0], hole(0.0), false), (&rings[layers as usize], hole(10.0), true)] {
            let points: Vec<V3> = ring.iter().chain(&hole).copied().collect();
            let place = |k: usize| (k as u32, [points[k][0], points[k][1]]);
            let cut = crate::polygon::triangles(&(0..ring.len()).map(place).collect::<Vec<_>>(), &[(ring.len()..points.len()).map(place).collect()]).unwrap();
            out.extend(cut.into_iter().map(|t| t.map(|v| points[v as usize])).map(|t| if up { [t[0], t[2], t[1]] } else { t }));
        }
        out.iter_mut().for_each(|t| t.swap(1, 2));
        meshed(out)
    }

    #[test]
    fn a_twisted_gear_is_its_outline_with_a_twist() {
        let teeth = |n: u32| -> Vec<P2> { (0..4 * n).map(|k| [if k % 4 < 2 { 20.0 } else { 16.0 }, f64::from(k) / f64::from(4 * n)]).collect() };
        for turn in [30.0, -30.0] {
            let mesh = turned(&teeth(12), turn / 360.0);
            let t = twist(&mesh, 0.05).unwrap();
            assert!((t.angle - turn).abs() < 1e-6 && t.from.abs() < 1e-6 && (t.to - 10.0).abs() < 1e-6, "{t:?}");
            let (names, program, off) = sizes(&mesh);
            near(&names.iter().filter(|n| ["base_height", "twist_angle"].contains(&n.0.as_str())).cloned().collect::<Vec<_>>(), &[("base_height", 10.0), ("twist_angle", 30.0)]);
            // The hole keeps its own straight walls, and no root of a tooth is a chamfer.
            let twisted: Vec<bool> = program.features.iter().map(|f| matches!(&f.op, Op::Extrude { extent, .. } if extent.twist.is_some())).collect();
            assert_eq!(twisted, [true, false]);
            assert!(off < 0.02, "{off}");
        }
        assert!(twist(&turned(&teeth(12), 0.0), 0.05).is_none());
    }
}
