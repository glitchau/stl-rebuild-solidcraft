//! Threads (T6 part 5, decision 9-p5.1): a helical surface read from the mesh by its periodic shape
//! along an axis, then matched to an ISO metric size.
//!
//! On a thread, a point's distance from the axis depends only on its helical phase: its height
//! less the lead times its turn, modulo the pitch. So each candidate pitch and hand is scored by
//! how much of the spread of the flank vertices' radii the phase explains: the true ones explain
//! nearly all of it. ISO metric pitches are tried first, then a scan for any other.

mod shank;
pub(crate) mod start;
pub(crate) mod tapered;
mod trapezoid;

use crate::fit::circle_fit;
use crate::geom::{self, V3};
use crate::mesh::Mesh;
use crate::profile::P2;

/// A thread found in a mesh.
#[derive(Debug, Clone, PartialEq)]
pub struct Thread {
    /// A point on the axis, and the axis's unit direction.
    pub origin: V3,
    pub dir: V3,
    /// The axial distance between turns (mm), of whichever groove.
    pub pitch: f64,
    /// How many grooves run side by side: each climbs this many pitches a turn.
    pub starts: u32,
    /// Its flanks lean 15 degrees, as a lead screw's do, not 30.
    pub trapezoidal: bool,
    /// Right hand: the helix climbs along `dir` turning anticlockwise seen from its tip.
    pub right_hand: bool,
    /// The material is outside the thread (a tapped hole), not inside (a screw).
    pub internal: bool,
    /// The largest and smallest diameters the flanks reach (mm).
    pub major: f64,
    pub minor: f64,
    /// Where the thread starts and ends along `dir`, measured from `origin` (mm).
    pub start: f64,
    pub end: f64,
    /// Where SolidCraft cuts it from and to: it starts at an end of the shaft or hole, so a thread
    /// that stops short of a head is cut from its other end ([`cut`]).
    pub cut: [f64; 2],
    /// The standard size it matches, as `M24x1.5`, `3/8-24 UNF` or `G1/4`, when one does.
    pub designation: Option<String>,
    /// How far its whole profile stands away from the material past its size's, for a loose fit in
    /// print (mm): 0 for a thread of its size (decision 422-p6.1).
    pub clearance: f64,
    /// A tapered pipe thread's: how much its radii shrink with each mm along `dir`, and its crest's
    /// radius level with `origin` (decision 422-p3.2).
    pub taper: Option<(f64, f64)>,
    /// Its nominal diameter: the ISO size's, else the major diameter read (mm).
    pub diameter: f64,
    /// The share of the radii's spread the helical phase leaves unexplained: near 0 for a thread.
    pub residual: f64,
    /// The triangles of its flanks.
    pub triangles: Vec<u32>,
    /// Its groove, where that is wider or narrower than its size's (decision 9-p20.1).
    pub groove: Option<Groove>,
    /// The way out from the axis to its groove's middle at `cut`'s first height, where that shows.
    pub out: Option<V3>,
    /// How far SolidCraft keeps the groove's middle clear of what each end of `cut` stops at: a
    /// shoulder or a blind hole's floor. 0 at an open end or within the wall. Measured on
    /// SolidCraft 0.77.0: 0.433 of a pitch for a V, 0.457 for a Whitworth thread.
    pub clear: [f64; 2],
}

/// A thread's groove as it was read, for one that SolidCraft's thread of its size doesn't fit: a
/// nut printed with wide grooves, for a loose fit. A trapezoid with its wide side at the mouth.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Groove {
    /// The radii of its floor and of the plain wall it is cut into, and its width along the axis
    /// at each (mm).
    pub root: f64,
    pub mouth: f64,
    pub root_width: f64,
    pub mouth_width: f64,
    /// The heights along `dir` from `origin` of its middle, where it starts and where it ends. Past
    /// the part at an open end.
    pub first: f64,
    pub last: f64,
    /// The way out from the axis to its middle at `first`.
    pub out: V3,
}

/// ISO 261 metric sizes: the nominal diameter and its pitches, coarse first.
const ISO: &[(f64, &[f64])] = &[
    (1.0, &[0.25, 0.2]), (1.2, &[0.25, 0.2]), (1.6, &[0.35, 0.2]), (2.0, &[0.4, 0.25]),
    (2.5, &[0.45, 0.35]), (3.0, &[0.5, 0.35]), (4.0, &[0.7, 0.5]), (5.0, &[0.8, 0.5]),
    (6.0, &[1.0, 0.75]), (8.0, &[1.25, 1.0, 0.75]), (10.0, &[1.5, 1.25, 1.0, 0.75]), (12.0, &[1.75, 1.5, 1.25, 1.0]),
    (14.0, &[2.0, 1.5, 1.25, 1.0]), (16.0, &[2.0, 1.5, 1.0]), (18.0, &[2.5, 2.0, 1.5, 1.0]), (20.0, &[2.5, 2.0, 1.5, 1.0]),
    (22.0, &[2.5, 2.0, 1.5, 1.0]), (24.0, &[3.0, 2.0, 1.5, 1.0]), (27.0, &[3.0, 2.0, 1.5, 1.0]), (30.0, &[3.5, 3.0, 2.0, 1.5, 1.0]),
    (33.0, &[3.5, 3.0, 2.0, 1.5]), (36.0, &[4.0, 3.0, 2.0, 1.5]), (39.0, &[4.0, 3.0, 2.0, 1.5]), (42.0, &[4.5, 4.0, 3.0, 2.0, 1.5]),
    (48.0, &[5.0, 4.0, 3.0, 2.0, 1.5]), (56.0, &[5.5, 4.0, 3.0, 2.0, 1.5]), (64.0, &[6.0, 4.0, 3.0, 2.0, 1.5]),
];

/// Unified inch sizes (ASME B1.1): the name, the diameter in inches and the coarse and the fine
/// series' threads per inch, 0 where a series lacks the size.
const UNIFIED: &[(&str, f64, u32, u32)] = &[
    ("#0", 0.060, 0, 80), ("#1", 0.073, 64, 72), ("#2", 0.086, 56, 64), ("#3", 0.099, 48, 56), ("#4", 0.112, 40, 48),
    ("#5", 0.125, 40, 44), ("#6", 0.138, 32, 40), ("#8", 0.164, 32, 36), ("#10", 0.190, 24, 32), ("#12", 0.216, 24, 28),
    ("1/4", 0.25, 20, 28), ("5/16", 0.3125, 18, 24), ("3/8", 0.375, 16, 24), ("7/16", 0.4375, 14, 20), ("1/2", 0.5, 13, 20),
    ("9/16", 0.5625, 12, 18), ("5/8", 0.625, 11, 18), ("3/4", 0.75, 10, 16), ("7/8", 0.875, 9, 14), ("1", 1.0, 8, 12),
    ("1 1/8", 1.125, 7, 12), ("1 1/4", 1.25, 7, 12), ("1 3/8", 1.375, 6, 12), ("1 1/2", 1.5, 6, 12),
];

/// Parallel pipe threads (ISO 228-1): the name, the major diameter in mm and the threads per inch.
const PIPE: &[(&str, f64, u32)] = &[
    ("G1/16", 7.723, 28), ("G1/8", 9.728, 28), ("G1/4", 13.157, 19), ("G3/8", 16.662, 19), ("G1/2", 20.955, 14),
    ("G5/8", 22.911, 14), ("G3/4", 26.441, 14), ("G7/8", 30.201, 14), ("G1", 33.249, 11), ("G1 1/8", 37.897, 11),
    ("G1 1/4", 41.910, 11), ("G1 1/2", 47.803, 11), ("G1 3/4", 53.746, 11), ("G2", 59.614, 11),
];

/// The standard sizes that a thread of one start can have besides the metric ones: each its nominal
/// diameter and pitch in mm, and its name.
fn inch_sizes() -> impl Iterator<Item = (f64, f64, String)> {
    let unified = UNIFIED.iter().flat_map(|&(name, d, coarse, fine)| {
        [(coarse, "UNC"), (fine, "UNF")].into_iter().filter(|s| s.0 > 0).map(move |(tpi, series)| (25.4 * d, 25.4 / f64::from(tpi), format!("{name}-{tpi} {series}")))
    });
    unified.chain(PIPE.iter().map(|&(name, d, tpi)| (d, 25.4 / f64::from(tpi), name.to_string())))
}

/// Phase bins per pitch.
const BINS: usize = 32;
/// A reading whose phase leaves more than this share of the radii's spread is not a thread.
const MAX_RESIDUAL: f64 = 0.1;
/// Fewest flank vertices, and fewest turns, for a thread.
const MIN_POINTS: usize = 200;
/// Most grooves side by side that are looked for: of more, each has too few of the phase bins.
const MAX_STARTS: u32 = 3;
const MIN_TURNS: f64 = 3.0;
/// The most clearance a loose thread is given (mm).
const MAX_CLEARANCE: f64 = 0.3;
/// Most vertices the fine pitch scan reads.
const SCAN_POINTS: usize = 2000;
/// Most flank pieces read per direction.
const PIECES: usize = 6;
/// Candidate directions tried: the normals carrying the most area (a thread's ends, a nut's
/// faces), not the directions of the face model, which a thread's hundreds of faces slow.
const DIRECTIONS: usize = 8;

/// A flank vertex round an axis: height, angle and radius.
#[derive(Clone, Copy)]
struct Polar {
    z: f64,
    theta: f64,
    r: f64,
}

/// The threads in `mesh`, one per axis, the best fitting first.
pub fn threads(mesh: &Mesh, tol: f64) -> Vec<Thread> {
    let mut out: Vec<Thread> = Vec::new();
    for d in crate::prism::candidates(mesh, DIRECTIONS) {
        for t in along(mesh, d, tol) {
            if !out.iter().any(|o| geom::dot(o.dir, t.dir).abs() > 0.999 && geom::norm(geom::cross(geom::sub(t.origin, o.origin), o.dir)) < tol.max(0.1)) {
                out.push(t);
            }
        }
    }
    out.sort_by(|a, b| a.residual.total_cmp(&b.residual));
    out
}

/// The threads whose axes run along `d`.
pub fn along(mesh: &Mesh, d: V3, tol: f64) -> Vec<Thread> {
    let Some(d) = geom::unit(d) else { return Vec::new() };
    let (x, y) = geom::frame(d);
    // The frame turns anticlockwise about d: x × y = d.
    let y = if geom::dot(geom::cross(x, y), d) < 0.0 { geom::scale(y, -1.0) } else { y };
    // Flank triangles: a 60-degree thread's flanks lean 30 degrees off square to the axis, so
    // their normals lean 30 degrees off it (|n·d| = 0.87): not a cap (1), a wall (0) or a
    // 45-degree chamfer (0.71).
    let mut v_shaped = flanked(mesh, (x, y, d), tol, false);
    // A cone's thread fits one round a cylinder badly, sometimes as two of them.
    while let Some(t) = v_shaped.iter().filter(|t| t.taper.is_none() && t.residual > tapered::DOUBTFUL).find_map(|t| tapered::read(mesh, (x, y, d), tol, t)) {
        let apart = |u: &Thread| geom::norm(geom::sub(u.origin, t.origin)) > 0.25 * t.major || u.start > t.end || u.end < t.start;
        v_shaped.retain(|u| u.taper.is_some() || apart(u));
        v_shaped.push(t);
    }
    if v_shaped.is_empty() { flanked(mesh, (x, y, d), tol, true) } else { v_shaped }
}

/// The threads along `frame.2` with flanks of 30 degrees, or of a trapezoid's 15.
fn flanked(mesh: &Mesh, (x, y, d): (V3, V3, V3), tol: f64, trapezoidal: bool) -> Vec<Thread> {
    let leans = if trapezoidal { trapezoid::FLANK } else { 0.78..0.96 };
    let mut flank: Vec<u32> = Vec::new();
    for t in 0..mesh.triangles.len() {
        let Some((n, _)) = mesh.normal_area(t) else { continue };
        if leans.contains(&geom::dot(n, d).abs()) {
            flank.push(t as u32);
        }
    }
    // Other faces can lean the same way (a nut's 30-degree corner chamfers), so each connected
    // piece of flank is read on its own, and the thread is the piece that reads best with the
    // pieces that follow its helix.
    let pieces = pieces(mesh, &flank);
    let mut used = vec![false; pieces.len()];
    let mut out = Vec::new();
    while let Some(t) = read(mesh, (x, y, d), tol, trapezoidal, &pieces, &mut used) {
        out.push(t);
    }
    out
}

/// The best thread among the unused `pieces` about axes along `frame.2`, and the pieces it takes.
fn read(mesh: &Mesh, (x, y, d): (V3, V3, V3), tol: f64, trapezoidal: bool, pieces: &[(Vec<u32>, Vec<u32>)], used: &mut [bool]) -> Option<Thread> {
    let polar_of = |verts: &[u32], origin: V3| -> Vec<Polar> {
        verts
            .iter()
            .filter_map(|&v| mesh.vertices.get(v as usize))
            .map(|p| {
                let q = geom::sub(*p, origin);
                let (u, v) = (geom::dot(q, x), geom::dot(q, y));
                Polar { z: geom::dot(q, d), theta: v.atan2(u), r: u.hypot(v) }
            })
            .collect()
    };
    let open = |i: usize| !used.get(i).copied().unwrap_or(true);
    let mut found: Option<(usize, V3, f64, bool, f64)> = None;
    for (i, (_, verts)) in pieces.iter().enumerate().filter(|p| open(p.0) && p.1.1.len() >= MIN_POINTS).take(PIECES) {
        // The axis: the centre of the piece's vertices seen along d. A flank fills a ring between
        // the thread's minor and major diameters, whose centre a circle fit finds.
        let flat: Vec<P2> = verts.iter().filter_map(|&v| mesh.vertices.get(v as usize)).map(|p| [geom::dot(*p, x), geom::dot(*p, y)]).collect();
        let Some((c, _)) = circle_fit(&flat) else { continue };
        let origin = geom::add(geom::scale(x, c[0]), geom::scale(y, c[1]));
        let polar = polar_of(verts, origin);
        if let Some((pitch, right, res)) = helix(&polar)
            && found.is_none_or(|f| res < f.4)
        {
            found = Some((i, origin, pitch, right, res));
        }
    }
    let (first, mut origin, pitch, right_hand, mut residual) = found?;
    let mut taken: Vec<usize> = Vec::new();
    let mut polar: Vec<Polar> = Vec::new();
    let mut flank: Vec<u32> = Vec::new();
    // The centre once more, from the helix: off by (a, b), a vertex's radius reads short by
    // a cos θ + b sin θ against the radius its phase gives.
    for _ in 0..3 {
        polar.clear();
        flank.clear();
        // The best piece, then each other piece that keeps the whole on one helix: the thread's
        // other flank and the pieces a crest splits it into, not a chamfer at another radius.
        let mut bins: Option<Bins> = None;
        taken.clear();
        for (i, (tris, verts)) in std::iter::once(first).chain((0..pieces.len()).filter(|&i| i != first && open(i))).filter_map(|i| pieces.get(i).map(|p| (i, p))) {
            let p = polar_of(verts, origin);
            let b = Bins::of(&p, pitch, right_hand);
            let joined = bins.map_or(b, |all| all.plus(&b));
            // Most of a piece's vertices lie on the profile read so far, or within its radii
            // where it has none yet (the other flank): a small piece elsewhere could join without
            // raising the whole's residual much.
            let (lo, hi) = polar.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), q| (lo.min(q.r), hi.max(q.r)));
            let on = |all: &Bins| {
                let (means, near) = (all.means(), tol.max(0.05 * pitch));
                let fits = |q: &&Polar| means.get(bin(q, pitch, right_hand)).is_some_and(|m| if m.is_nan() { q.r > lo - near && q.r < hi + near } else { (q.r - m).abs() <= near });
                p.iter().filter(fits).count() as f64 >= 0.8 * p.len() as f64
            };
            if i == first || (joined.residual() < MAX_RESIDUAL && bins.is_some_and(|all| on(&all))) {
                bins = Some(joined);
                taken.push(i);
                polar.extend(p);
                flank.extend_from_slice(tris);
            }
        }
        let means = Bins::of(&polar, pitch, right_hand).means();
        let (mut cc, mut cs, mut ss, mut rc, mut rs) = (0.0, 0.0, 0.0, 0.0, 0.0);
        for q in &polar {
            let Some(m) = means.get(bin(q, pitch, right_hand)) else { continue };
            let (c, s) = (q.theta.cos(), q.theta.sin());
            let e = m - q.r;
            cc += c * c;
            cs += c * s;
            ss += s * s;
            rc += e * c;
            rs += e * s;
        }
        let det = cc * ss - cs * cs;
        if det.abs() < 1e-12 {
            break;
        }
        let (a, b) = ((rc * ss - rs * cs) / det, (cc * rs - cs * rc) / det);
        origin = geom::sub(origin, geom::add(geom::scale(x, a), geom::scale(y, b)));
        if a.hypot(b) < 1e-5 {
            break;
        }
    }
    residual = residual.min(self::residual(&polar, pitch, right_hand));
    // Read as one groove, two side by side have twice the pitch, and a profile that repeats itself
    // half a pitch on (decision 422-p1.1).
    let lead = pitch;
    let starts = starts(&polar, lead, right_hand, if trapezoidal { trapezoid::MAX_STARTS } else { MAX_STARTS });
    let pitch = lead / f64::from(starts);
    for &i in &taken {
        if let Some(u) = used.get_mut(i) {
            *u = true;
        }
    }
    // The profile: the mean radius per phase bin, and the vertices on it.
    let means = Bins::of(&polar, lead, right_hand).means();
    // A thread's groove takes most of its pitch: a narrower one is a track wound round a shaft.
    if Bins::of_starts(&polar, lead, right_hand, starts).widest_gap() > BINS / 2 {
        return None;
    }
    let near = tol.max(0.05 * lead);
    let on: Vec<&Polar> = polar.iter().filter(|p| means.get(bin(p, lead, right_hand)).is_some_and(|m| (p.r - m).abs() <= near)).collect();
    let mut radii: Vec<f64> = on.iter().map(|p| p.r).collect();
    radii.sort_by(f64::total_cmp);
    let at = |q: f64| radii.get(((radii.len() - 1) as f64 * q).round() as usize).copied();
    let (minor, major) = (2.0 * at(0.01)?, 2.0 * at(0.99)?);
    // A real thread's crest stands well clear of its root.
    if major - minor < 0.3 * pitch {
        return None;
    }
    // Its extent: the flank vertices on the profile, which a chamfer at either end is not.
    let (start, end) = on.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(s, e), p| (s.min(p.z), e.max(p.z)));
    let ends = ends_at(mesh.vertices.iter().map(|v| polar_at(*v, origin, (x, y, d))), (start, end), (0.5 * minor - near, 0.5 * major + near), if trapezoidal { 0.4 } else { 0.25 } * pitch, tol);
    let (start, end) = (ends.0.unwrap_or(start), ends.1.unwrap_or(end));
    // Internal when the flanks face the axis: the material is round them.
    let mut facing = 0.0;
    for &t in &flank {
        let (Some((n, a)), Some([p0, p1, p2])) = (mesh.normal_area(t as usize), mesh.corners(t as usize)) else { continue };
        let m = geom::scale(geom::add(geom::add(p0, p1), p2), 1.0 / 3.0);
        let q = geom::sub(m, origin);
        let radial = geom::sub(q, geom::scale(d, geom::dot(q, d)));
        facing += a * geom::dot(n, radial).signum();
    }
    let internal = facing < 0.0;
    let drawn = groove(&on, (pitch, lead, right_hand, internal), (major, minor), tol);
    // A steep helix leans a trapezoid's flanks as far off square as a shallow one leans a V's.
    let trapezoidal = drawn.map_or(trapezoidal, |g| 0.5 * (g.mouth_width - g.root_width) < trapezoid::STEEPEST * (g.mouth - g.root).abs());
    let iso = if trapezoidal { trapezoid::designation(major, pitch, starts, internal) } else { designation(major, minor, pitch, starts) };
    let loose = loose(major, minor, pitch, starts, (trapezoidal, internal), tol);
    let clearance = loose.as_ref().map_or(0.0, |l| l.1);
    let iso = loose.map(|l| l.0).or(iso);
    let diameter = iso.as_ref().map_or(major, |i| i.0);
    let open = |from: f64, by: f64| {
        // Past an open end the wall the groove is cut into is gone.
        let r = 0.25 * (major + minor);
        let walled = (0..16).filter(|k| {
            let (sin, cos) = (std::f64::consts::TAU * f64::from(*k) / 16.0).sin_cos();
            let out = geom::add(geom::scale(x, r * cos), geom::scale(y, r * sin));
            mesh.contains(geom::add(origin, geom::add(out, geom::scale(d, from + by))))
        });
        walled.count() < 8
    };
    let groove = drawn.filter(|g| {
        if starts > 1 {
            return false;
        }
        // Its flanks are off the size's by more than the tolerance: at the pitch diameter a
        // standard groove is half a pitch wide.
        let (down, square) = if trapezoidal { (0.5, 0.966) } else { (0.75 * 0.866_025_403_784_438_6, 0.866_025_403_784_438_6) };
        let at = 0.5 * (diameter - down * pitch) + if internal { clearance } else { -clearance };
        let width = g.root_width + (g.mouth_width - g.root_width) * (at - g.root) / (g.mouth - g.root);
        0.5 * (width - 0.5 * pitch).abs() * square > tol
    });
    let groove = groove.map(|mut g| {
        let phase = g.first;
        g.first = if open(start, -0.3 * pitch) { start - 0.6 * pitch } else { start + 0.5 * g.mouth_width };
        g.last = if open(end, 0.3 * pitch) { end + 0.6 * pitch } else { end - 0.5 * g.mouth_width };
        let turn = std::f64::consts::TAU * (g.first - phase) / pitch;
        let (sin, cos) = (if right_hand { turn } else { -turn }).sin_cos();
        g.out = geom::add(geom::scale(x, cos), geom::scale(y, sin));
        g
    });
    let cut = if groove.is_some() { [start, end] } else { cut([open(start, -0.3 * pitch), open(end, 0.3 * pitch)], (0..mesh.triangles.len()).filter_map(|k| Some(mesh.corners(k)?.map(|v| polar_at(v, origin, (x, y, d))))), (start, end), 0.5 * if internal { minor } else { major }, (pitch, if trapezoidal { 0.5 * trapezoid::MOUTH } else { STOPS }), near) };
    let climb = |p: &Polar| if right_hand { lead * p.theta / std::f64::consts::TAU } else { -lead * p.theta / std::f64::consts::TAU };
    let (root, mouth) = if internal { (0.5 * major, 0.5 * minor) } else { (0.5 * minor, 0.5 * major) };
    let middle = start::middle(&on.iter().map(|p| (p.r, p.z - climb(p))).collect::<Vec<_>>(), pitch, (root, mouth), tol);
    // SolidCraft's own, whichever side the material is on: not what the STL's groove leaves.
    let clear = match &iso {
        Some(i) if i.1.starts_with('G') || i.1.contains("BS") => 0.457,
        _ if trapezoidal => middle.map_or(0.0, |m| m.1) / pitch,
        _ => 0.433,
    };
    let out = middle.map(|(at, _)| {
        let turn = std::f64::consts::TAU * (cut[0] - at) / lead;
        let (sin, cos) = (if right_hand { turn } else { -turn }).sin_cos();
        geom::add(geom::scale(x, cos), geom::scale(y, sin))
    });
    Some(Thread {
        origin,
        dir: d,
        pitch,
        starts,
        trapezoidal,
        right_hand,
        internal,
        major,
        minor,
        start,
        end,
        cut,
        designation: iso.as_ref().map(|i| i.1.clone()),
        clearance: if groove.is_some() { 0.0 } else { clearance },
        taper: None,
        diameter,
        residual,
        triangles: flank,
        groove,
        out,
        clear: cut.map(|h| {
            let blocked = (h == start && !open(start, -0.3 * pitch)) || (h == end && !open(end, 0.3 * pitch));
            if blocked { clear * pitch } else { 0.0 }
        }),
    })
}

/// The groove whose edges the flank vertices `on` lie on, its `first` the height of its middle at
/// angle 0; `None` where they lie on no trapezoid (a rounded or a buttress thread).
fn groove(on: &[&Polar], (pitch, lead, right, internal): (f64, f64, bool, bool), (major, minor): (f64, f64), tol: f64) -> Option<Groove> {
    let (root, mouth) = if internal { (0.5 * major, 0.5 * minor) } else { (0.5 * minor, 0.5 * major) };
    let phase = |p: &Polar| {
        let climb = lead * p.theta / std::f64::consts::TAU;
        if right { p.z - climb } else { p.z + climb }
    };
    let near = |r: f64| on.iter().filter(move |p| (p.r - r).abs() <= 0.1 * (major - minor)).map(|p| phase(p)).collect::<Vec<f64>>();
    let (floor, lips) = (near(root), near(mouth));
    // The middle: the mean of the floor's edges round the pitch.
    let turn = std::f64::consts::TAU / pitch;
    let (s, c) = floor.iter().fold((0.0, 0.0), |(s, c), h| (s + (h * turn).sin(), c + (h * turn).cos()));
    let middle = s.atan2(c) / turn;
    let from = |h: f64| (h - middle + 0.5 * pitch).rem_euclid(pitch) - 0.5 * pitch;
    // The two edges at one radius: the middle ones of the vertices on either side.
    let edges = |hs: &[f64]| {
        let side = |up: bool| {
            let mut v: Vec<f64> = hs.iter().map(|h| from(*h)).filter(|h| (*h > 0.0) == up).collect();
            v.sort_by(f64::total_cmp);
            v.get(v.len() / 2).copied()
        };
        Some((side(false)?, side(true)?))
    };
    let ((a0, a1), (b0, b1)) = (edges(&floor)?, edges(&lips)?);
    // Its flanks lean alike.
    let off = 0.5 * (a0 + a1);
    if (0.5 * (b0 + b1) - off).abs() > 0.5 * tol {
        return None;
    }
    let g = Groove { root, mouth, root_width: a1 - a0, mouth_width: b1 - b0, first: middle + off, last: 0.0, out: [0.0; 3] };
    let leans = |p: &&&Polar| {
        let half = 0.5 * (g.root_width + (g.mouth_width - g.root_width) * (p.r - root) / (mouth - root));
        ((from(phase(p)) - off).abs() - half).abs() <= tol
    };
    // Its sizes as a person would type them.
    let typed = |v: f64| crate::profile::snap(v, (0.2 * tol).min(0.01));
    (g.root_width > tol && g.mouth_width > g.root_width && on.iter().filter(leans).count() as f64 >= 0.9 * on.len() as f64).then(|| Groove { root: typed(root), mouth: typed(mouth), root_width: typed(g.root_width), mouth_width: typed(g.mouth_width), ..g })
}

/// Where a thread from `start` to `end` runs on to, before and after: the one level of the points
/// a little past it, within its radii. Its crest is flat over part of the pitch (`flat`: a quarter at most, or a trapezoid's third), and
/// no flank shows where that flat runs into the floor of a hole or a shoulder: the thread read
/// from its flanks stops that much short of the face it is cut down to.
fn ends_at(points: impl Iterator<Item = (f64, f64)>, (start, end): (f64, f64), (inner, outer): (f64, f64), flat: f64, tol: f64) -> (Option<f64>, Option<f64>) {
    let (mut before, mut after) = ((f64::INFINITY, f64::NEG_INFINITY), (f64::INFINITY, f64::NEG_INFINITY));
    for (z, _) in points.filter(|p| p.1 > inner && p.1 < outer) {
        if z < start - 1e-6 && z >= start - flat {
            before = (before.0.min(z), before.1.max(z));
        } else if z > end + 1e-6 && z <= end + flat {
            after = (after.0.min(z), after.1.max(z));
        }
    }
    let one = |(lo, hi): (f64, f64)| (hi - lo <= tol && hi >= lo).then_some(0.5 * (lo + hi));
    (one(before), one(after))
}

/// How much further along its shaft or hole a groove that stops there reaches than the length
/// SolidCraft gives a thread, in pitches: half its mouth, which is all but an eighth of the pitch.
const STOPS: f64 = 0.4375;

/// Where a thread read from `start` to `end` is cut from and to: from the end where its plain wall
/// (of radius `wall`) doesn't go on, to the middle of the groove where it stops within that wall
/// (decision 422-p8.1). `triangles`: each corner's height and distance from the axis. `open`: whether there is
/// nothing past its start and past its end, as there is at a head or a blind hole's floor.
fn cut(open: [bool; 2], triangles: impl Iterator<Item = [(f64, f64); 3]>, (start, end): (f64, f64), wall: f64, (pitch, stops): (f64, f64), near: f64) -> [f64; 2] {
    let (mut below, mut above) = (false, false);
    // Where the wall itself ends: before a chamfer, which the thread runs off through.
    let (mut first, mut last) = (end, start);
    // A head's flat face can have corners as far from the axis: the wall runs along it.
    for t in triangles.filter(|t| t.iter().all(|p| (p.1 - wall).abs() <= near)) {
        let (lo, hi) = t.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(p.0), hi.max(p.0)));
        if hi - lo <= 1e-6 {
            continue;
        }
        below |= lo < start - 0.25 * pitch;
        above |= hi > end + 0.25 * pitch;
        if t.iter().all(|p| (p.1 - wall).abs() <= 0.2 * near) {
            (first, last) = (first.min(lo), last.max(hi));
        }
    }
    match (below, above) {
        (false, true) => [first, end - stops * pitch],
        (true, false) => [last, start + stops * pitch],
        (false, false) if open == [false, true] => [last, start],
        _ => [start, end],
    }
}

/// `p`'s height and distance from the axis through `origin`.
fn polar_at(p: V3, origin: V3, (x, y, d): (V3, V3, V3)) -> (f64, f64) {
    let q = geom::sub(p, origin);
    (geom::dot(q, d), geom::dot(q, x).hypot(geom::dot(q, y)))
}

/// The pitch and hand that explain the radii of `polar` best, and the share they leave: ISO
/// pitches first, then a fine scan; `None` when none leaves less than [`MAX_RESIDUAL`].
fn helix(polar: &[Polar]) -> Option<(f64, bool, f64)> {
    let (lo, hi) = polar.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(p.z), hi.max(p.z)));
    let length = hi - lo;
    // No groove is deeper than its pitch: a mesh of even rows repeats itself over far shorter ones,
    // which would fit as well.
    let depth = depth(polar);
    // The best of `pitches` read on `pts`, both hands.
    let best = |pts: &[Polar], pitches: &mut dyn Iterator<Item = f64>, found: &mut Option<(f64, bool, f64)>| {
        for p in pitches.filter(|p| *p >= depth && length >= MIN_TURNS * p) {
            for right in [true, false] {
                let s = residual(pts, p, right);
                if found.is_none_or(|b| s < b.2) {
                    *found = Some((p, right, s));
                }
            }
        }
    };
    let mut iso = None;
    best(polar, &mut ISO.iter().flat_map(|(_, ps)| ps.iter().copied()).chain(trapezoid::LEADS), &mut iso);
    // An inch pitch can lie within a hundredth or two of a metric one, which a short thread then
    // fits nearly as well: the inch one is taken where it leaves half as much or less.
    let mut tpi: Vec<f64> = inch_sizes().map(|s| s.1).collect();
    tpi.sort_by(f64::total_cmp);
    tpi.dedup();
    let mut inch = None;
    best(polar, &mut tpi.into_iter(), &mut inch);
    let metric = iso.map_or(f64::INFINITY, |b| b.2);
    if let Some(b) = inch.filter(|b| b.2 < 0.5 * metric).or(iso).filter(|b| b.2 < MAX_RESIDUAL) {
        return Some(b);
    }
    // A scan of the other pitches from 0.2 to 8 mm, on an even sample of at most SCAN_POINTS
    // vertices: coarse steps that let the phase drift an eighth of a turn over the thread's
    // length, then fine ones round the best, and the pitch found read again on all the vertices.
    let sample: Vec<Polar> = polar.iter().step_by(polar.len().div_ceil(SCAN_POINTS).max(1)).copied().collect();
    let mut scan = None;
    let coarse = std::iter::successors(Some(0.2f64), |p| Some(p * (1.0 + p / (8.0 * length)))).take_while(|p| *p <= 8.0);
    best(&sample, &mut coarse.into_iter(), &mut scan);
    let (c, _, _) = scan?;
    best(&sample, &mut (-40..=40).map(|k| c * (1.0 + c / (8.0 * length) * f64::from(k) / 20.0)), &mut scan);
    let (p, right, _) = scan?;
    Some((p, right, residual(polar, p, right))).filter(|b| b.2 < MAX_RESIDUAL)
}

/// The connected pieces of `tris` (sharing a vertex), each its triangles and vertices, the
/// most vertices first.
pub(crate) fn pieces(mesh: &Mesh, tris: &[u32]) -> Vec<(Vec<u32>, Vec<u32>)> {
    let mut parent: Vec<u32> = (0..mesh.vertices.len() as u32).collect();
    fn root(parent: &mut [u32], mut v: u32) -> u32 {
        while let Some(&p) = parent.get(v as usize)
            && p != v
        {
            // Path halving.
            let g = parent.get(p as usize).copied().unwrap_or(p);
            if let Some(slot) = parent.get_mut(v as usize) {
                *slot = g;
            }
            v = g;
        }
        v
    }
    for &t in tris {
        let Some(&[a, b, c]) = mesh.triangles.get(t as usize) else { continue };
        let ra = root(&mut parent, a);
        for v in [b, c] {
            let rv = root(&mut parent, v);
            if let Some(slot) = parent.get_mut(rv as usize) {
                *slot = ra;
            }
        }
    }
    let mut groups: std::collections::BTreeMap<u32, (Vec<u32>, Vec<u32>)> = std::collections::BTreeMap::new();
    for &t in tris {
        let Some(&[a, b, c]) = mesh.triangles.get(t as usize) else { continue };
        let g = groups.entry(root(&mut parent, a)).or_default();
        g.0.push(t);
        g.1.extend_from_slice(&[a, b, c]);
    }
    let mut out: Vec<(Vec<u32>, Vec<u32>)> = groups.into_values().collect();
    for g in &mut out {
        g.1.sort_unstable();
        g.1.dedup();
    }
    out.sort_by_key(|g| std::cmp::Reverse(g.1.len()));
    out
}

impl Thread {
    /// The size as SolidCraft's thread service reads it: the standard's name, else a custom
    /// 60-degree thread of the diameter and pitch read.
    /// No custom size has several starts. SolidCraft builds a metric one of any diameter.
    pub fn spec(&self) -> String {
        self.designation.clone().unwrap_or_else(|| match self.starts {
            n if self.trapezoidal => format!("{}Tr{}x{}", if n == 1 { "Custom " } else { "" }, trim(self.diameter), trapezoid::turns(self.pitch, n)),
            1 => format!("Custom {}x{}x60", trim(self.diameter), trim(self.pitch)),
            n => format!("M{}x{}", trim(self.diameter), turns(self.pitch, n)),
        })
    }

    /// The diameter of the plain shaft or hole it is cut into: SolidCraft's thread sets its face to
    /// the size's, and a groove of its own is cut from the wall as it stands.
    pub fn plain(&self) -> f64 {
        self.groove.map_or(self.diameter + 2.0 * if self.internal { self.clearance } else { -self.clearance }, |g| 2.0 * g.mouth)
    }

    /// Height along `dir` and distance from the axis of `p`.
    fn polar(&self, p: V3) -> (f64, f64) {
        let q = geom::sub(p, self.origin);
        let z = geom::dot(q, self.dir);
        (z, geom::norm(geom::sub(q, geom::scale(self.dir, z))))
    }

    /// Whether `p` lies where the thread's teeth or grooves may be: from its root to its crest
    /// and a little past (`near`), over its length and a pitch past either end, where a runout
    /// may end it.
    pub fn holds(&self, p: V3, near: f64) -> bool {
        let (z, r) = self.polar(p);
        let depth = 0.7 * self.pitch;
        z > self.start - self.pitch && z < self.end + self.pitch && r > 0.5 * self.minor.min(self.diameter - 2.0 * depth) - near && r < 0.5 * self.major.max(self.diameter) + near
    }
}

/// `mesh` with each thread's teeth and grooves pressed onto its nominal cylinder: every vertex
/// in the thread's band moved straight out from (or in to) the axis to the nominal radius, so
/// the face model sees the plain shaft or hole a thread is cut into. A thread's surface has one
/// radius over each height and angle, so the triangles keep their order on the cylinder.
/// With the triangle of `mesh` that each of its triangles is (a piece of), empty where none was cut.
pub fn nominal(mesh: &Mesh, threads: &[Thread], tol: f64) -> (Mesh, Vec<u32>) {
    let near = |t: &Thread| tol.max(0.05 * t.pitch);
    let cones: Vec<[Option<(f64, f64, f64)>; 2]> = threads.iter().map(|t| [(t.start, 1.0), (t.end, -1.0)].map(|(at, way)| if t.internal { countersink(mesh, t, at, way, tol) } else { tip(mesh, t, at, way, tol) })).collect();
    // The chamfer's inner edge, which no vertex marks where the groove runs through it.
    let mut split: Option<Mesh> = None;
    let mut of: Vec<u32> = Vec::new();
    for (t, ends) in threads.iter().zip(&cones) {
        for ((at, rim, slope), way) in ends.iter().zip([1.0, -1.0]).filter_map(|(c, way)| c.map(|c| (c, way))) {
            let level = at + way * (rim - 0.5 * t.plain()).abs() / slope;
            let (cut, from) = split_at(split.as_ref().unwrap_or(mesh), t, level, near(t), 0.2 * tol);
            of = if split.is_none() { from } else { from.iter().filter_map(|&k| of.get(k as usize).copied()).collect() };
            split = Some(cut);
        }
    }
    let mesh = split.as_ref().unwrap_or(mesh);
    let mut vertices = mesh.vertices.clone();
    for (t, cones) in threads.iter().zip(&cones) {
        let near = near(t);
        for v in &mut vertices {
            let (z, r) = t.polar(*v);
            if r > 1e-9 && z > t.start - near && z < t.end + near && r > 0.5 * t.minor - near && r < 0.5 * t.major + near {
                let foot = geom::add(t.origin, geom::scale(t.dir, z));
                let cones = cones.iter().flatten();
                let plain = if t.internal {
                    cones.map(|(at, rim, slope)| rim - (z - at).abs() * slope).fold(0.5 * t.plain(), f64::max)
                } else {
                    cones.map(|(at, rim, slope)| rim + (z - at).abs() * slope).fold(0.5 * t.plain(), f64::min)
                };
                *v = geom::add(foot, geom::scale(geom::sub(*v, foot), plain / r));
            }
        }
    }
    (mesh.moved(vertices), of)
}

/// The mesh with the thread's triangles that cross `level` along its axis cut there, and
/// which of its triangles each one is a piece of. A vertex within `eps` of it is on it.
fn split_at(mesh: &Mesh, t: &Thread, level: f64, near: f64, eps: f64) -> (Mesh, Vec<u32>) {
    let mut soup = crate::stl::Soup::default();
    let mut of: Vec<u32> = Vec::new();
    let side = |p: V3| {
        let h = t.polar(p).0 - level;
        if h.abs() <= eps { 0.0 } else { h }
    };
    let ours = |p: V3| {
        let (z, r) = t.polar(p);
        z > t.start - near && z < t.end + near && r > 0.5 * t.minor - near && r < 0.5 * t.major + near
    };
    for k in 0..mesh.triangles.len() {
        let Some(c) = mesh.corners(k) else { continue };
        // A corner on the level is put exactly there, so nothing leans across the edge.
        let c = c.map(|p| if side(p) == 0.0 && ours(p) { geom::add(p, geom::scale(t.dir, level - t.polar(p).0)) } else { p });
        // Each edge crossing the level, cut at the same point from both its triangles.
        let mut ring: Vec<(V3, f64)> = Vec::new();
        for i in 0..3 {
            let (a, b) = (c[i], c[(i + 1) % 3]);
            let (ha, hb) = (side(a), side(b));
            ring.push((a, ha));
            if ha * hb < 0.0 && ours(a) && ours(b) {
                let (p, q, hp, hq) = if a < b { (a, b, ha, hb) } else { (b, a, hb, ha) };
                ring.push((geom::add(p, geom::scale(geom::sub(q, p), hp / (hp - hq))), 0.0));
            }
        }
        if ring.len() == 3 {
            soup.triangles.push(c);
        } else if let [Some(i), Some(j)] = {
            let mut on = ring.iter().enumerate().filter(|(_, r)| r.1 == 0.0).map(|(i, _)| i);
            [on.next(), on.next()]
        } {
            // The part on each side of the cut, as a fan.
            for piece in [ring[i..=j].to_vec(), ring[j..].iter().chain(&ring[..=i]).copied().collect::<Vec<_>>()] {
                (1..piece.len().saturating_sub(1)).for_each(|m| soup.triangles.push([piece[0].0, piece[m].0, piece[m + 1].0]));
            }
        } else {
            // Cut on one edge only (the thread's rim): from the cut to the corner across.
            let i = ring.iter().position(|r| r.1 == 0.0).unwrap_or(0);
            (1..ring.len() - 1).for_each(|m| soup.triangles.push([ring[i].0, ring[(i + m) % ring.len()].0, ring[(i + m + 1) % ring.len()].0]));
        }
        of.resize(soup.triangles.len(), k as u32);
    }
    let mut kept = Vec::with_capacity(of.len());
    let mesh = Mesh::weld_with(&soup, 1e-9, &mut |k| kept.extend(of.get(k)));
    (mesh, kept)
}

/// The chamfer a hole with a groove of its own opens with at height `at`, `way` into the hole: that
/// height, the chamfer's radius there and how much narrower it gets with each mm. The groove cuts
/// through it, and a hole pressed plain to its mouth would lose it.
fn countersink(mesh: &Mesh, t: &Thread, at: f64, way: f64, tol: f64) -> Option<(f64, f64, f64)> {
    let g = t.groove.filter(|_| t.internal)?;
    let polar: Vec<(f64, f64)> = mesh.vertices.iter().map(|v| t.polar(*v)).collect();
    let mut rim: Vec<f64> = polar.iter().filter(|p| (p.0 - at).abs() <= 0.2 * tol && p.1 < g.root + tol).map(|p| p.1).collect();
    rim.sort_by(f64::total_cmp);
    // A plain hole's edge is at the mouth's radius wherever the groove doesn't cut it.
    if rim.first().is_none_or(|r| *r < g.mouth + tol) {
        return None;
    }
    // The innermost ring: the groove's flank and floor can hold more of the end's vertices than a
    // small chamfer's edge does.
    let middle = rim.windows(12).find(|w| w[11] - w[0] <= 0.2 * tol).map(|w| w[6])?;
    slope(mesh, t, (at, middle), way, tol).map(|s| (at, middle, s))
}

/// The chamfer on a shaft's end past its thread's flanks, which end near `at`: the end's height, the
/// chamfer's radius there and how much wider it gets with each mm `way` into the shaft. The groove
/// cuts through it, and a shaft pressed plain to its end would lose it (decision 422-p8.2).
fn tip(mesh: &Mesh, t: &Thread, at: f64, way: f64, tol: f64) -> Option<(f64, f64, f64)> {
    let near = |p: &(f64, f64)| p.1 <= 0.5 * t.plain() + tol;
    let polar: Vec<(f64, f64)> = mesh.vertices.iter().map(|v| t.polar(*v)).filter(near).collect();
    // The shaft's own end: nothing of it lies further out.
    let end = polar.iter().map(|p| -way * p.0).fold(f64::NEG_INFINITY, f64::max) * -way;
    if (end - at).abs() > t.pitch {
        return None;
    }
    let mut rim: Vec<f64> = polar.iter().filter(|p| (p.0 - end).abs() <= 0.2 * tol).map(|p| p.1).collect();
    rim.sort_by(|a, b| b.total_cmp(a));
    let widest = rim.windows(12).next().filter(|w| w[0] - w[11] <= 0.2 * tol).map(|w| w[6])?;
    if widest > t.taper.map_or(0.5 * t.plain(), |(k, crest)| crest - k * end) - tol {
        return None;
    }
    slope(mesh, t, (end, widest), way, tol).map(|s| (end, widest, s))
}

/// How much the radius of the cone that meets the ring `(at, radius)` changes with each mm along the axis.
fn slope(mesh: &Mesh, t: &Thread, (at, radius): (f64, f64), way: f64, tol: f64) -> Option<f64> {
    let on = |v: &u32| mesh.vertices.get(*v as usize).map(|v| t.polar(*v)).is_some_and(|p| (p.0 - at).abs() <= 0.2 * tol && (p.1 - radius).abs() <= 0.2 * tol);
    let mut slopes: Vec<(f64, f64)> = Vec::new();
    for (k, tri) in mesh.triangles.iter().enumerate() {
        if tri.iter().any(on)
            && let Some((n, area)) = mesh.normal_area(k)
        {
            let along = geom::dot(n, t.dir) * -way;
            if (0.2..0.98).contains(&along) {
                slopes.push((along / (1.0 - along * along).sqrt(), area));
            }
        }
    }
    slopes.sort_by(|a, b| a.0.total_cmp(&b.0));
    slopes.get(slopes.len() / 2).map(|s| s.0)
}

/// How far a vertex is past the groove's own height at its angle, in pitches from 0 to 1.
fn phase(p: &Polar, pitch: f64, right: bool) -> f64 {
    let turn = p.theta / std::f64::consts::TAU;
    let lead = if right { pitch * turn } else { -pitch * turn };
    ((p.z - lead) / pitch).rem_euclid(1.0)
}

/// Where a vertex's phase falls, as a bin.
fn bin(p: &Polar, pitch: f64, right: bool) -> usize {
    ((phase(p, pitch, right) * BINS as f64) as usize).min(BINS - 1)
}

/// Each phase bin's radius sums: count, sum and sum of squares.
#[derive(Clone, Copy)]
struct Bins {
    n: [f64; BINS],
    sum: [f64; BINS],
    sq: [f64; BINS],
}

/// How many grooves side by side make the thread `polar`, which climbs `lead` a turn: the most whose
/// pitch, no less than their depth, explains the radii as well as the lead does. A mesh with few
/// vertices a turn can fit a shorter one too, but ten times worse or more.
fn starts(polar: &[Polar], lead: f64, right: bool, most: u32) -> u32 {
    let deep = depth(polar);
    let whole = Bins::of_starts(polar, lead, right, 1);
    let fits = |&n: &u32| lead / f64::from(n) >= deep && Bins::of_starts(polar, lead, right, n).residual() <= 2.0 * whole.residual() + 1e-3;
    // Counted round one lead where that shows them. Narrow flanks can pass each other by at three grooves
    // to a lead that has two, or one.
    match whole.grooves() {
        1 => 1,
        n if n <= most && fits(&n) => n,
        _ => (2..=most).rev().find(fits).unwrap_or(1),
    }
}

/// How deep the grooves are: the spread of the radii, but for the highest and the lowest tenth.
fn depth(polar: &[Polar]) -> f64 {
    let mut radii: Vec<f64> = polar.iter().map(|p| p.r).collect();
    radii.sort_by(f64::total_cmp);
    let tenth = radii.len() / 10;
    radii.iter().rev().nth(tenth).zip(radii.get(tenth)).map_or(0.0, |(hi, lo)| hi - lo)
}

impl Bins {
    fn of(polar: &[Polar], pitch: f64, right: bool) -> Bins {
        Bins::of_starts(polar, pitch, right, 1)
    }

    /// Of a thread that climbs `lead` a turn with `starts` grooves side by side.
    fn of_starts(polar: &[Polar], lead: f64, right: bool, starts: u32) -> Bins {
        let mut b = Bins { n: [0.0; BINS], sum: [0.0; BINS], sq: [0.0; BINS] };
        for p in polar {
            let k = ((phase(p, lead, right) * f64::from(starts)).rem_euclid(1.0) * BINS as f64) as usize;
            if let (Some(n), Some(s), Some(q)) = (b.n.get_mut(k), b.sum.get_mut(k), b.sq.get_mut(k)) {
                *n += 1.0;
                *s += p.r;
                *q += p.r * p.r;
            }
        }
        b
    }

    fn plus(mut self, o: &Bins) -> Bins {
        for k in 0..BINS {
            self.n[k] += o.n[k];
            self.sum[k] += o.sum[k];
            self.sq[k] += o.sq[k];
        }
        self
    }

    /// Each bin's mean radius (NaN where empty).
    fn means(&self) -> [f64; BINS] {
        std::array::from_fn(|k| self.sum[k] / self.n[k])
    }

    /// The most empty bins side by side.
    fn widest_gap(&self) -> usize {
        let (mut run, mut most) = (0, 0);
        for k in 0..2 * BINS {
            run = if self.n[k % BINS] > 0.0 { 0 } else { run + 1 };
            most = most.max(run);
        }
        most.min(BINS)
    }

    /// How many times the radii rise and fall round the bins.
    fn grooves(&self) -> u32 {
        let means: Vec<f64> = self.means().into_iter().filter(|m| !m.is_nan()).collect();
        let (lo, hi) = means.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), m| (lo.min(*m), hi.max(*m)));
        let high = |m: &f64| *m > 0.5 * (lo + hi);
        means.iter().zip(means.iter().cycle().skip(1)).filter(|(a, b)| high(a) && !high(b)).count() as u32
    }

    /// The share of the radii's spread the bins leave unexplained.
    fn residual(&self) -> f64 {
        let total: f64 = self.n.iter().sum();
        let (all, all_sq): (f64, f64) = (self.sum.iter().sum(), self.sq.iter().sum());
        let spread = all_sq - all * all / total;
        if total <= 0.0 || spread <= 1e-12 {
            return 1.0;
        }
        let within: f64 = (0..BINS).filter(|&k| self.n[k] > 0.0).map(|k| self.sq[k] - self.sum[k] * self.sum[k] / self.n[k]).sum();
        within / spread
    }
}

/// The share of the radii's spread that the phase for `pitch` and hand leaves unexplained.
fn residual(polar: &[Polar], pitch: f64, right: bool) -> f64 {
    Bins::of(polar, pitch, right).residual()
}

/// The ISO metric, unified inch or pipe size whose nominal diameter lies between the thread's minor and major
/// diameters (a little past the major, where a crest is cut short) and nearest its major, with
/// this pitch.
fn designation(major: f64, minor: f64, pitch: f64, starts: u32) -> Option<(f64, String)> {
    let metric = ISO.iter().filter(|(_, ps)| ps.iter().any(|p| (p - pitch).abs() < 1e-3 * pitch)).map(|(dn, _)| (*dn, format!("M{}x{}", trim(*dn), turns(pitch, starts))));
    // So many inch sizes stand close together that one is named only where its diameter is the major.
    let inch = inch_sizes().filter(|s| starts == 1 && (s.1 - pitch).abs() < 1e-3 * pitch && (s.0 - major).abs() < 0.25 * pitch).map(|(dn, _, name)| (dn, name));
    metric.chain(inch).filter(|(dn, _)| *dn > minor && *dn < major + 0.25 * pitch).min_by(|a, b| (a.0 - major).abs().total_cmp(&(b.0 - major).abs()))
}

/// The size, and the clearance, of a thread whose crest and root both stand the same distance away
/// from the material past a standard size's. Its flanks are held against that later, with the groove's.
fn loose(major: f64, minor: f64, pitch: f64, starts: u32, (trapezoidal, internal): (bool, bool), tol: f64) -> Option<((f64, String), f64)> {
    let way = if internal { 0.5 } else { -0.5 };
    let near = |p: f64| (p - pitch).abs() < 1e-3 * pitch;
    let sizes: Vec<(f64, String)> = if trapezoidal {
        trapezoid::sizes(pitch, starts)
    } else {
        let metric = ISO.iter().filter(|(_, ps)| ps.iter().any(|p| near(*p))).map(|(dn, _)| (*dn, format!("M{}x{}", trim(*dn), turns(pitch, starts))));
        metric.chain(inch_sizes().filter(|s| starts == 1 && near(s.1)).map(|(dn, _, name)| (dn, name))).collect()
    };
    let fit = |(dn, name): (f64, String)| {
        let (crest, root) = if trapezoidal { trapezoid::diameters(dn, pitch, internal) } else { (dn, dn - 1.25 * 0.866_025_403_784_438_6 * pitch) };
        let (a, b) = (way * (major - crest), way * (minor - root));
        let c = 0.5 * (a + b);
        ((a - b).abs() <= 0.5 * tol && (-0.6 * tol..=MAX_CLEARANCE).contains(&c)).then(|| ((dn, name), (100.0 * c).round() / 100.0))
    };
    // One of its size, or as good as, is no loose one of the next.
    sizes.into_iter().filter_map(fit).min_by(|a, b| a.1.total_cmp(&b.1)).filter(|l| l.1 > 0.6 * tol)
}

/// The pitch in a metric size's name: with several starts the lead too, as ISO 965 writes them.
fn turns(pitch: f64, starts: u32) -> String {
    if starts > 1 { format!("Ph{}P{}", trim(pitch * f64::from(starts)), trim(pitch)) } else { trim(pitch) }
}

fn trim(v: f64) -> String {
    let s = format!("{v:.3}");
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stl::Soup;

    /// A thread's surface round an axis through (cx, cy) along Z, 0 to `length` high, capped at
    /// both ends: an ISO profile (crest p/8 wide, root p/4, flanks at 30 degrees) of `major`
    /// diameter. `ring` turns it into grooves with no lead, `outward` sets the side the
    /// material is on.
    #[allow(clippy::too_many_arguments)]
    fn threaded(cx: f64, cy: f64, major: f64, pitch: f64, length: f64, right: bool, outward: bool, ring: bool) -> Soup {
        wound((cx, cy), major, pitch, length, right, outward, if ring { 0.0 } else { 1.0 })
    }

    /// [`threaded`], with so many grooves side by side.
    fn wound((cx, cy): (f64, f64), major: f64, pitch: f64, length: f64, right: bool, outward: bool, starts: f64) -> Soup {
        let depth = 0.625 * 0.866_025_403_784_438_6 * pitch;
        let (m, rows) = (72usize, (16.0 * length / pitch).round() as usize);
        let rise = |f: f64| -> f64 {
            let f = f.rem_euclid(1.0);
            if f < 0.125 {
                0.0
            } else if f < 0.4375 {
                (f - 0.125) / 0.3125
            } else if f < 0.5625 {
                1.0
            } else if f < 0.875 {
                (0.875 - f) / 0.3125
            } else {
                0.0
            }
        };
        let v = |i: usize, j: usize| -> V3 {
            let turn = (i % m) as f64 / m as f64;
            let z = length * j as f64 / rows as f64;
            let lead = starts * if right { turn } else { -turn };
            let r = 0.5 * major - depth + depth * rise(z / pitch - lead);
            let t = std::f64::consts::TAU * turn;
            [cx + r * t.cos(), cy + r * t.sin(), z]
        };
        let mut soup = Soup::default();
        let mut tri = |a: V3, b: V3, c: V3| soup.triangles.push(if outward { [a, b, c] } else { [a, c, b] });
        for i in 0..m {
            for j in 0..rows {
                tri(v(i, j), v(i + 1, j), v(i + 1, j + 1));
                tri(v(i, j), v(i + 1, j + 1), v(i, j + 1));
            }
            tri([cx, cy, 0.0], v(i + 1, 0), v(i, 0));
            tri([cx, cy, length], v(i, rows), v(i + 1, rows));
        }
        soup
    }

    fn mesh(soup: &Soup) -> Mesh {
        Mesh::weld(soup, 1e-9)
    }

    #[test]
    fn a_screws_thread_is_read_as_its_iso_size() {
        let mesh = mesh(&threaded(3.0, -2.0, 10.0, 1.5, 20.0, true, true, false));
        let found = threads(&mesh, 0.05);
        let t = found.first().expect("a thread");
        assert_eq!(found.len(), 1);
        assert_eq!(t.designation.as_deref(), Some("M10x1.5"));
        assert!(t.right_hand && !t.internal);
        assert!(geom::dot(t.dir, [0.0, 0.0, 1.0]).abs() > 0.9999);
        assert!((t.origin[0] - 3.0).abs() < 0.01 && (t.origin[1] + 2.0).abs() < 0.01, "{:?}", t.origin);
        assert!((t.major - 10.0).abs() < 0.05 && (t.minor - (10.0 - 1.25 * 0.866 * 1.5)).abs() < 0.1, "{} {}", t.major, t.minor);
        let (s, e) = if t.dir[2] > 0.0 { (t.start, t.end) } else { (-t.end, -t.start) };
        assert!(s.abs() < 0.1 && (e - 20.0).abs() < 0.1, "{s} {e}");
    }

    #[test]
    fn inch_and_pipe_threads_have_their_standards_name() {
        for (size, major, pitch) in inch_sizes().filter(|s| s.1 > 0.6).map(|(d, p, name)| (name, d, p)).step_by(5) {
            let found = threads(&mesh(&threaded(0.0, 0.0, major, pitch, 8.0 * pitch, true, true, false)), 0.05);
            assert_eq!(found.first().and_then(|t| t.designation.as_deref()), Some(size.as_str()), "{major} x {pitch}");
        }
        // Metric sizes with a pitch near an inch one, and short.
        for (major, pitch, size) in [(8.0, 1.25, "M8x1.25"), (24.0, 3.0, "M24x3"), (12.0, 1.5, "M12x1.5"), (6.0, 1.0, "M6x1")] {
            let found = threads(&mesh(&threaded(0.0, 0.0, major, pitch, 4.0 * pitch, true, true, false)), 0.05);
            assert_eq!(found.first().and_then(|t| t.designation.as_deref()), Some(size));
        }
        // SolidCraft's names, and no size twice.
        let sizes: Vec<_> = inch_sizes().collect();
        assert_eq!(sizes.len(), 2 * UNIFIED.len() - 1 + PIPE.len());
        assert!(sizes.iter().any(|s| s.2 == "#10-24 UNC" && (s.0 - 4.826).abs() < 1e-9) && sizes.iter().any(|s| s.2 == "1 1/8-7 UNC"));
    }

    #[test]
    fn the_grooves_side_by_side_are_counted() {
        for (starts, size) in [(1.0, "M10x1.5"), (2.0, "M10xPh3P1.5"), (3.0, "M10xPh4.5P1.5")] {
            let found = threads(&mesh(&wound((0.0, 0.0), 10.0, 1.5, 25.0, starts != 3.0, true, starts)), 0.05);
            let t = found.first().unwrap_or_else(|| panic!("no thread of {starts} starts"));
            assert!(t.starts == starts as u32 && (t.pitch - 1.5).abs() < 1e-3 && t.spec() == size, "{} starts of {}: {}", t.starts, t.pitch, t.spec());
            assert!(t.groove.is_none() && t.right_hand == (starts != 3.0), "{:?}", t.groove);
        }
        // Of no size of the list: a custom thread has one start, a metric one any number.
        let found = threads(&mesh(&wound((0.0, 0.0), 11.3, 1.3, 25.0, true, true, 2.0)), 0.05);
        assert_eq!(found[0].spec(), "M11.3xPh2.6P1.3");
    }

    #[test]
    fn a_thread_with_few_vertices_a_turn_has_one_start() {
        // Vertices at the corners of the profile alone, with SolidCraft's small scatter: folded to a
        // half or a third of the lead they still tell crest from root.
        let points = |grooves: usize, deep: f64| -> Vec<Polar> {
            (0..40 * 24).flat_map(|k| [(0.125, 0.0), (0.4375, 1.0), (0.5625, 1.0), (0.875, 0.0)].map(|(f, r)| (k, f, r))).map(|(k, f, r)| {
                let (turn, wide) = ((k % 24) as f64 / 24.0, 1.0 / grooves as f64);
                let off = 0.001 * (k % 7) as f64;
                Polar { z: 1.5 * ((k / 24) as f64 * wide + turn + f * wide), theta: std::f64::consts::TAU * turn, r: 5.0 + deep * (r + off) }
            }).collect()
        };
        // Each as deep as a metric thread of its pitch is.
        assert_eq!([1, 2, 3].map(|n| starts(&points(n, 0.613 * 1.5 / n as f64), 1.5, true, MAX_STARTS)), [1, 2, 3]);
        // Grooves deeper than a half of the lead can't be two.
        assert_eq!(starts(&points(2, 0.8), 1.5, true, MAX_STARTS), 1);
    }

    #[test]
    fn no_groove_is_deeper_than_its_pitch() {
        // Four turns whose mesh rows repeat over the list's smallest pitch as well.
        let found = threads(&mesh(&threaded(0.0, 0.0, 24.0, 3.0, 12.0, true, true, false)), 0.05);
        assert_eq!(found.first().and_then(|t| t.designation.as_deref()), Some("M24x3"));
    }

    #[test]
    fn a_wide_groove_is_read_with_its_widths() {
        // An M14x2 nut's groove, 1/3 mm wider: 7/24 of a pitch across its floor, 11/12 at its mouth.
        let (root, mouth) = (7.0, 5.9175);
        for (right, corner) in [(true, 0.3), (false, 1.1)] {
            let at = |r: f64, off: f64, k: usize| {
                let turn = 0.05 * k as f64;
                let lead = if right { 2.0 * turn } else { -2.0 * turn };
                Polar { z: corner + lead + off, theta: (std::f64::consts::TAU * turn + 3.0).rem_euclid(std::f64::consts::TAU) - 3.0, r }
            };
            let points: Vec<Polar> = (0..100).flat_map(|k| [at(root, -0.29, k), at(root, 0.29, k), at(mouth, -0.915, k), at(mouth, 0.915, k)]).collect();
            let on: Vec<&Polar> = points.iter().collect();
            let g = groove(&on, (2.0, 2.0, right, true), (14.0, 11.835), 0.05).expect("a groove");
            assert!((g.root_width - 0.58).abs() < 1e-6 && (g.mouth_width - 1.83).abs() < 1e-6, "{g:?}");
            assert_eq!((g.root, g.mouth), (7.0, 5.9175));
            assert!(((g.first - corner + 1.0).rem_euclid(2.0) - 1.0).abs() < 1e-6, "{g:?}");
            // One flank steeper than the other, as a buttress thread's, is no such groove.
            let skew: Vec<Polar> = points.iter().map(|p| if p.r < 6.0 { Polar { z: p.z + 0.1, ..*p } } else { *p }).collect();
            assert_eq!(groove(&skew.iter().collect::<Vec<_>>(), (2.0, 2.0, right, true), (14.0, 11.835), 0.05), None);
        }
    }

    #[test]
    fn a_small_chamfer_is_seen_beside_the_groove_that_cuts_it() {
        // The lower mouth of an M14x2 nut with a wide groove: 0.5 mm of chamfer round half of it, and
        // round the other half the groove's floor and flank, with twice as many vertices.
        let mut soup = Soup::default();
        let at = |r: f64, k: usize, of: usize, z: f64| {
            let a = std::f64::consts::PI * k as f64 / of as f64;
            [r * a.cos(), r * a.sin(), z]
        };
        for k in 0..20 {
            soup.triangles.extend([[at(6.42, k + 1, 20, 0.0), at(6.42, k, 20, 0.0), at(5.92, k, 20, 0.5)], [at(5.92, k + 1, 20, 0.5), at(6.42, k + 1, 20, 0.0), at(5.92, k, 20, 0.5)]]);
        }
        for k in 40..80 {
            let r = |k: usize| (6.44 + 0.05 * (k - 40) as f64).min(7.0);
            soup.triangles.push([at(9.0, k, 40, 0.0), at(r(k), k, 40, 0.0), at(r(k + 1), k + 1, 40, 0.0)]);
        }
        let groove = Groove { root: 7.0, mouth: 5.9175, root_width: 0.583, mouth_width: 1.9, first: 0.0, last: 10.0, out: [1.0, 0.0, 0.0] };
        let t = Thread { groove: Some(groove), ..threads(&mesh(&threaded(0.0, 0.0, 14.0, 2.0, 10.0, true, false, false)), 0.05)[0].clone() };
        let t = Thread { origin: [0.0; 3], dir: [0.0, 0.0, 1.0], ..t };
        let (level, rim, slope) = countersink(&mesh(&soup), &t, 0.0, 1.0, 0.05).expect("the chamfer");
        assert!(level == 0.0 && (rim - 6.42).abs() < 1e-6 && (slope - 1.0).abs() < 0.02, "{rim} {slope}");
        // Cut half way up, each piece knows its triangle: the pieces of one have its way and its area.
        let mesh = mesh(&soup);
        let (cut, of) = split_at(&mesh, &t, 0.25, 0.2, 0.01);
        assert_eq!(of.len(), cut.triangles.len());
        assert!(cut.triangles.len() >= mesh.triangles.len() + 40, "{}", cut.triangles.len());
        let mut left: Vec<f64> = (0..mesh.triangles.len()).map(|k| mesh.normal_area(k).map_or(0.0, |n| n.1)).collect();
        for (k, &whole) in of.iter().enumerate() {
            let ((n, area), (m, _)) = cut.normal_area(k).zip(mesh.normal_area(whole as usize)).expect("two normals");
            assert!(geom::dot(n, m) > 1.0 - 1e-9);
            left[whole as usize] -= area;
        }
        assert!(left.iter().all(|a| a.abs() < 1e-6), "{left:?}");
    }

    #[test]
    fn a_thread_of_its_size_has_no_groove_of_its_own() {
        let found = threads(&mesh(&threaded(0.0, 0.0, 10.0, 1.5, 20.0, true, true, false)), 0.05);
        assert!(found.iter().all(|t| t.groove.is_none()) && !found.is_empty());
    }

    #[test]
    fn a_thread_runs_on_to_the_one_level_a_little_past_it() {
        // Flanks from 0.2 to 15.3, pitch 3: the floor of the hole at 15.5, its rim on the crest,
        // and the hole's mouth at 0, wider than the thread.
        let at = |points: &[(f64, f64)]| ends_at(points.iter().copied(), (0.2, 15.3), (13.2, 15.2), 0.75, 0.05);
        assert_eq!(at(&[(15.5, 13.4), (15.5, 13.4), (7.0, 14.0), (0.0, 16.0)]), (None, Some(15.5)));
        // Points at more than one level are no end, and one further on is another feature's.
        assert_eq!(at(&[(15.5, 13.4), (15.8, 13.4), (18.0, 14.0), (-1.0, 14.0)]), (None, None));
    }

    #[test]
    fn a_loose_thread_has_its_size_and_a_clearance() {
        // As SolidCraft makes an M10 bolt with 0.2 mm, its nut with 0.2 mm, and a Tr12x3 with 0.2 mm.
        let named = |major, minor, pitch, kind| loose(major, minor, pitch, 1, kind, 0.05).map(|((_, name), c)| (name, c));
        assert_eq!(named(9.6, 7.976, 1.5, (false, false)), Some(("M10x1.5".to_string(), 0.2)));
        assert_eq!(named(10.4, 8.776, 1.5, (false, true)), Some(("M10x1.5".to_string(), 0.2)));
        assert_eq!(named(11.6, 8.1, 3.0, (true, false)), Some(("Tr12x3".to_string(), 0.2)));
        // One of its size, and one whose crest alone is cut short.
        assert_eq!(named(10.0, 8.376, 1.5, (false, false)), None);
        assert_eq!(named(9.6, 8.376, 1.5, (false, false)), None);
    }

    #[test]
    fn a_thread_is_cut_from_the_end_where_its_wall_stops() {
        // Read from 9.6 to 29.2 on a shank from 4 to 29.2; its groove stops half a mouth early.
        let strip = |lo: f64, hi: f64| [(lo, 3.0), (hi, 3.0), (lo, 3.0)];
        let near = |a: [f64; 2], b: [f64; 2]| assert!((0..2).all(|k| (a[k] - b[k]).abs() < 1e-9), "{a:?} {b:?}");
        near(cut([true; 2], [strip(4.0, 9.6), strip(9.6, 29.2)].into_iter(), (9.6, 29.2), 3.0, (1.0, STOPS), 0.05), [29.2, 10.0375]);
        // The other way up, and a thread over the whole of its shaft.
        near(cut([true; 2], [strip(-9.6, -4.0), strip(-29.2, -9.6)].into_iter(), (-29.2, -9.6), 3.0, (1.0, STOPS), 0.05), [-29.2, -10.0375]);
        near(cut([true; 2], [strip(4.0, 29.2)].into_iter(), (4.0, 29.2), 3.0, (1.0, STOPS), 0.05), [4.0, 29.2]);
        // Up to a head, whose far face has corners as far from the axis: from the free end.
        near(cut([false, true], [strip(4.0, 29.2), [(0.0, 3.0); 3]].into_iter(), (4.0, 29.2), 3.0, (1.0, STOPS), 0.05), [29.2, 4.0]);
        // A chamfered end: the flanks run on through it, and the wall stops before it.
        near(cut([true; 2], [strip(4.0, 28.5), [(28.5, 3.0), (28.53, 2.97), (28.5, 3.0)]].into_iter(), (9.6, 29.2), 3.0, (1.0, STOPS), 0.05), [28.5, 10.0375]);
    }

    #[test]
    fn a_left_hand_tapped_thread_is_internal_and_left() {
        let mesh = mesh(&threaded(0.0, 0.0, 8.0, 1.25, 12.0, false, false, false));
        let found = along(&mesh, [0.0, 0.0, 1.0], 0.05);
        let t = found.first().expect("a thread");
        assert_eq!(t.designation.as_deref(), Some("M8x1.25"));
        assert!(!t.right_hand && t.internal);
    }

    #[test]
    fn a_pitch_no_iso_size_has_is_found_by_the_scan() {
        // 20 threads an inch on a 12 mm rod.
        let mesh = mesh(&threaded(0.0, 0.0, 12.0, 1.27, 20.0, true, true, false));
        let found = along(&mesh, [0.0, 0.0, 1.0], 0.05);
        let t = found.first().expect("a thread");
        assert!((t.pitch - 1.27).abs() < 1e-3 * 1.27, "{}", t.pitch);
        assert_eq!(t.designation, None);
    }

    #[test]
    fn grooves_with_no_lead_are_no_thread() {
        let mesh = mesh(&threaded(0.0, 0.0, 10.0, 1.5, 20.0, true, true, true));
        assert!(along(&mesh, [0.0, 0.0, 1.0], 0.05).is_empty());
        assert!(threads(&mesh, 0.05).is_empty());
    }

    #[test]
    fn two_tapped_holes_side_by_side_are_two_threads() {
        let mut soup = threaded(0.0, 0.0, 6.0, 1.0, 10.0, true, false, false);
        soup.triangles.extend(threaded(20.0, 0.0, 8.0, 1.25, 10.0, true, false, false).triangles);
        let mut sizes: Vec<String> = along(&mesh(&soup), [0.0, 0.0, 1.0], 0.05).into_iter().filter_map(|t| t.designation).collect();
        sizes.sort();
        assert_eq!(sizes, ["M6x1", "M8x1.25"]);
    }

    #[test]
    fn a_thread_pressed_to_its_nominal_cylinder_leaves_a_plain_shaft() {
        let mesh = mesh(&threaded(0.0, 0.0, 10.0, 1.5, 20.0, true, true, false));
        let found = threads(&mesh, 0.05);
        let plain = nominal(&mesh, &found, 0.05).0;
        let off = plain.vertices.iter().filter(|v| v[0].hypot(v[1]) > 1e-9).map(|v| (v[0].hypot(v[1]) - 5.0).abs()).fold(0.0, f64::max);
        // Within the axis's own fit (a few ten-thousandths of a millimetre).
        assert!(off < 1e-3, "{off}");
        assert!(threads(&plain, 0.05).is_empty());
    }

    #[test]
    fn a_threaded_rod_is_a_cylinder_and_a_thread() {
        let (tree, _, _) = crate::assemble::tree(&mesh(&threaded(0.0, 0.0, 10.0, 1.5, 20.0, true, true, false)), 0.05, u64::MAX, "Rod");
        let kinds: Vec<&str> = tree.kinds.iter().map(|k| k.1).collect();
        assert_eq!(kinds.last(), Some(&"thread"));
        let Some(crate::program::Op::Thread(t)) = tree.program.features.last().map(|f| &f.op) else { panic!("{:?}", tree.program.features) };
        assert_eq!(t.size, "M10x1.5");
        assert!((t.length - 20.0).abs() < 0.1 && !t.left, "{t:?}");
        assert!(tree.program.check().is_ok(), "{:?}", tree.program.check());
        // The shaft first (a 72-sided test mesh reads as a prism with a chamfer or two).
        assert_eq!(kinds.first(), Some(&"extrude"), "{kinds:?}");
    }

    #[test]
    fn the_search_reads_a_threaded_rod_from_its_pressed_shaft() {
        // The search starts from the part `assemble` reads (decision 7-p2c.1): the thread pressed
        // to its cylinder first, then added as a feature, not its helix fitted as faces.
        let (tree, off, _) = crate::assemble::search::search_tree(&mesh(&threaded(0.0, 0.0, 10.0, 1.5, 20.0, true, true, false)), 0.05, u64::MAX, crate::assemble::search::WORK, "Rod");
        let kinds: Vec<&str> = tree.kinds.iter().map(|k| k.1).collect();
        assert_eq!(kinds.last(), Some(&"thread"), "{kinds:?}");
        assert_eq!(kinds.iter().filter(|k| **k == "thread").count(), 1, "{kinds:?}");
        assert!(off.is_finite(), "{off}");
        assert!(tree.program.check().is_ok(), "{:?}", tree.program.check());
    }
}
