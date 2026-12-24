//! Threads (T6 part 5, decision 9-p5.1): a helical surface read from the mesh by its periodic shape
//! along an axis, then matched to an ISO metric size.
//!
//! On a thread, a point's distance from the axis depends only on its helical phase: its height
//! less the lead times its turn, modulo the pitch. So each candidate pitch and hand is scored by
//! how much of the spread of the flank vertices' radii the phase explains: the true ones explain
//! nearly all of it. ISO metric pitches are tried first, then a scan for any other.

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
    /// The axial distance between turns (mm).
    pub pitch: f64,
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
    /// The ISO metric size it matches, as `M24x1.5`, when one does.
    pub designation: Option<String>,
    /// Its nominal diameter: the ISO size's, else the major diameter read (mm).
    pub diameter: f64,
    /// The share of the radii's spread the helical phase leaves unexplained: near 0 for a thread.
    pub residual: f64,
    /// The triangles of its flanks.
    pub triangles: Vec<u32>,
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

/// Phase bins per pitch.
const BINS: usize = 32;
/// A reading whose phase leaves more than this share of the radii's spread is not a thread.
const MAX_RESIDUAL: f64 = 0.1;
/// Fewest flank vertices, and fewest turns, for a thread.
const MIN_POINTS: usize = 200;
const MIN_TURNS: f64 = 3.0;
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
    let mut flank: Vec<u32> = Vec::new();
    for t in 0..mesh.triangles.len() {
        let Some((n, _)) = mesh.normal_area(t) else { continue };
        if (0.78..0.96).contains(&geom::dot(n, d).abs()) {
            flank.push(t as u32);
        }
    }
    // Other faces can lean the same way (a nut's 30-degree corner chamfers), so each connected
    // piece of flank is read on its own, and the thread is the piece that reads best with the
    // pieces that follow its helix.
    let pieces = pieces(mesh, &flank);
    let mut used = vec![false; pieces.len()];
    let mut out = Vec::new();
    while let Some(t) = read(mesh, (x, y, d), tol, &pieces, &mut used) {
        out.push(t);
    }
    out
}

/// The best thread among the unused `pieces` about axes along `frame.2`, and the pieces it takes.
fn read(mesh: &Mesh, (x, y, d): (V3, V3, V3), tol: f64, pieces: &[(Vec<u32>, Vec<u32>)], used: &mut [bool]) -> Option<Thread> {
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
    for &i in &taken {
        if let Some(u) = used.get_mut(i) {
            *u = true;
        }
    }
    // The profile: the mean radius per phase bin, and the vertices on it.
    let means = Bins::of(&polar, pitch, right_hand).means();
    let near = tol.max(0.05 * pitch);
    let on: Vec<&Polar> = polar.iter().filter(|p| means.get(bin(p, pitch, right_hand)).is_some_and(|m| (p.r - m).abs() <= near)).collect();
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
    let ends = ends_at(mesh.vertices.iter().map(|v| polar_at(*v, origin, (x, y, d))), (start, end), (0.5 * minor - near, 0.5 * major + near), pitch, tol);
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
    let iso = designation(major, minor, pitch);
    Some(Thread {
        origin,
        dir: d,
        pitch,
        right_hand,
        internal,
        major,
        minor,
        start,
        end,
        designation: iso.as_ref().map(|i| i.1.clone()),
        diameter: iso.map_or(major, |i| i.0),
        residual,
        triangles: flank,
    })
}

/// Where a thread from `start` to `end` runs on to, before and after: the one level of the points
/// a little past it, within its radii. Its crest is flat over a quarter of the pitch at most, and
/// no flank shows where that flat runs into the floor of a hole or a shoulder: the thread read
/// from its flanks stops that much short of the face it is cut down to.
fn ends_at(points: impl Iterator<Item = (f64, f64)>, (start, end): (f64, f64), (inner, outer): (f64, f64), pitch: f64, tol: f64) -> (Option<f64>, Option<f64>) {
    let (mut before, mut after) = ((f64::INFINITY, f64::NEG_INFINITY), (f64::INFINITY, f64::NEG_INFINITY));
    for (z, _) in points.filter(|p| p.1 > inner && p.1 < outer) {
        if z < start - 1e-6 && z >= start - 0.25 * pitch {
            before = (before.0.min(z), before.1.max(z));
        } else if z > end + 1e-6 && z <= end + 0.25 * pitch {
            after = (after.0.min(z), after.1.max(z));
        }
    }
    let one = |(lo, hi): (f64, f64)| (hi - lo <= tol && hi >= lo).then_some(0.5 * (lo + hi));
    (one(before), one(after))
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
    // The best of `pitches` read on `pts`, both hands.
    let best = |pts: &[Polar], pitches: &mut dyn Iterator<Item = f64>, found: &mut Option<(f64, bool, f64)>| {
        for p in pitches.filter(|p| length >= MIN_TURNS * p) {
            for right in [true, false] {
                let s = residual(pts, p, right);
                if found.is_none_or(|b| s < b.2) {
                    *found = Some((p, right, s));
                }
            }
        }
    };
    let mut iso = None;
    best(polar, &mut ISO.iter().flat_map(|(_, ps)| ps.iter().copied()), &mut iso);
    if let Some(b) = iso.filter(|b| b.2 < MAX_RESIDUAL) {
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
    /// The size as SolidCraft's thread service reads it: the ISO designation, else a custom
    /// 60-degree thread of the diameter and pitch read.
    pub fn spec(&self) -> String {
        self.designation.clone().unwrap_or_else(|| format!("Custom {}x{}x60", trim(self.diameter), trim(self.pitch)))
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
pub fn nominal(mesh: &Mesh, threads: &[Thread], tol: f64) -> Mesh {
    let mut vertices = mesh.vertices.clone();
    for t in threads {
        let near = tol.max(0.05 * t.pitch);
        for v in &mut vertices {
            let (z, r) = t.polar(*v);
            if r > 1e-9 && z > t.start - near && z < t.end + near && r > 0.5 * t.minor - near && r < 0.5 * t.major + near {
                let foot = geom::add(t.origin, geom::scale(t.dir, z));
                *v = geom::add(foot, geom::scale(geom::sub(*v, foot), 0.5 * t.diameter / r));
            }
        }
    }
    mesh.moved(vertices)
}

/// Where a vertex's phase falls, as a bin.
fn bin(p: &Polar, pitch: f64, right: bool) -> usize {
    let turn = p.theta / std::f64::consts::TAU;
    let lead = if right { pitch * turn } else { -pitch * turn };
    let phase = ((p.z - lead) / pitch).rem_euclid(1.0);
    ((phase * BINS as f64) as usize).min(BINS - 1)
}

/// Each phase bin's radius sums: count, sum and sum of squares.
#[derive(Clone, Copy)]
struct Bins {
    n: [f64; BINS],
    sum: [f64; BINS],
    sq: [f64; BINS],
}

impl Bins {
    fn of(polar: &[Polar], pitch: f64, right: bool) -> Bins {
        let mut b = Bins { n: [0.0; BINS], sum: [0.0; BINS], sq: [0.0; BINS] };
        for p in polar {
            let k = bin(p, pitch, right);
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

/// The ISO metric size whose nominal diameter lies between the thread's minor and major
/// diameters (a little past the major, where a crest is cut short) and nearest its major, with
/// this pitch.
fn designation(major: f64, minor: f64, pitch: f64) -> Option<(f64, String)> {
    ISO.iter()
        .filter(|(_, ps)| ps.iter().any(|p| (p - pitch).abs() < 1e-3 * pitch))
        .filter(|(dn, _)| *dn > minor && *dn < major + 0.25 * pitch)
        .min_by(|a, b| (a.0 - major).abs().total_cmp(&(b.0 - major).abs()))
        .map(|(dn, _)| (*dn, format!("M{}x{}", trim(*dn), trim(pitch))))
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
            let lead = if ring { 0.0 } else if right { turn } else { -turn };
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
    fn a_thread_runs_on_to_the_one_level_a_little_past_it() {
        // Flanks from 0.2 to 15.3, pitch 3: the floor of the hole at 15.5, its rim on the crest,
        // and the hole's mouth at 0, wider than the thread.
        let at = |points: &[(f64, f64)]| ends_at(points.iter().copied(), (0.2, 15.3), (13.2, 15.2), 3.0, 0.05);
        assert_eq!(at(&[(15.5, 13.4), (15.5, 13.4), (7.0, 14.0), (0.0, 16.0)]), (None, Some(15.5)));
        // Points at more than one level are no end, and one further on is another feature's.
        assert_eq!(at(&[(15.5, 13.4), (15.8, 13.4), (18.0, 14.0), (-1.0, 14.0)]), (None, None));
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
        let plain = nominal(&mesh, &found, 0.05);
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
