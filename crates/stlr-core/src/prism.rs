//! 2.5D analysis: is the part a stack of prisms along one direction, and at which heights does its
//! cross-section change?
//!
//! In an STL exported from CAD, a part extruded along `d` has only two kinds of triangle: walls,
//! whose normal is square to `d` (planar walls and the facets of cylinders whose axis is `d`), and
//! caps, whose normal is `±d`. The cap heights along `d` are the levels; between two levels the
//! cross-section is constant, so one sketch of it and one extrude rebuild that slab exactly.

use crate::geom::{self, V3};
use crate::mesh::Mesh;
use crate::segment::Patches;

/// How far from square or parallel a triangle's normal may be and still count (sine of the angle).
/// Float32 STL coordinates put about 1e-6 of noise on a facet's normal; 1e-3 is about 0.06°.
pub const ANGLE_TOL: f64 = 1e-3;

#[derive(Debug, Clone, PartialEq)]
pub struct Direction {
    /// Unit direction, pointing along its largest world component's positive sense.
    pub d: V3,
    /// Share of the surface area that is wall or cap for this direction: 1 for a 2.5D part.
    pub fit: f64,
    /// Area of the caps (normal ±d).
    pub cap_area: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Slab {
    /// Heights along `d` (`p · d`) of the slab's bottom and top.
    pub from: f64,
    pub to: f64,
}

impl Slab {
    pub fn mid(&self) -> f64 {
        0.5 * (self.from + self.to)
    }
    pub fn thickness(&self) -> f64 {
        self.to - self.from
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Prism {
    pub direction: Direction,
    /// Distinct cap heights, lowest first.
    pub levels: Vec<f64>,
    pub slabs: Vec<Slab>,
    /// The sketch frame for every slab: `x × y = d`.
    pub x_dir: V3,
    pub y_dir: V3,
}

/// Point `d` along the positive sense of its largest component, so a part and its mirror image
/// get the same direction.
fn canonical(d: V3) -> V3 {
    let k = (0..3).fold(0, |best, k| if d[k].abs() > d[best].abs() { k } else { best });
    // Float noise off: a component within 1e-12 of 0 or 1 is that (so a world axis is exactly
    // one), and `+ 0.0` turns a -0.0 into 0.0, so replies never show `-0`.
    let d = if d[k] < 0.0 { geom::scale(d, -1.0) } else { d };
    d.map(|v| {
        if v.abs() < 1e-12 {
            0.0
        } else if (v.abs() - 1.0).abs() < 1e-12 {
            v.signum()
        } else {
            v + 0.0
        }
    })
}

/// The world axis `d` lies on, if any (within ANGLE_TOL).
fn world_axis(d: V3) -> Option<usize> {
    (0..3).find(|&k| d[k].abs() > 1.0 - ANGLE_TOL * ANGLE_TOL)
}

/// The sketch frame for direction `d`: the world's own axes when `d` is a world axis, so the
/// sketches read like ones a person draws on XY, XZ or YZ.
pub fn sketch_frame(d: V3) -> (V3, V3) {
    match world_axis(d) {
        // d = +Z: sketch x, y = world X, Y.
        Some(2) => ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        // d = +Y: x = Z, y = X, so x × y = +Y.
        Some(1) => ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
        // d = +X: x = Y, y = Z, so x × y = +X.
        Some(_) => ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
        None => geom::frame(d),
    }
}

/// Candidate directions: the normals carrying the most area, grouped up to sign.
pub(crate) fn candidates(mesh: &Mesh, max: usize) -> Vec<V3> {
    // Each group: the normal it was started with, its area, and the distinct normals in it with
    // their areas. A group is named by the normal with the most area, not the one met first: a
    // fillet's facet 4.6 degrees off a face's normal can start the group the face joins (golden
    // l-bracket), and a direction that far off lines up with nothing.
    struct Group {
        seed: V3,
        area: f64,
        normals: Vec<(V3, f64)>,
    }
    let mut groups: Vec<Group> = Vec::new();
    for t in 0..mesh.triangles.len() {
        let Some((n, area)) = mesh.normal_area(t) else { continue };
        let n = canonical(n);
        let g = match groups.iter().position(|g| geom::dot(g.seed, n) > 1.0 - 0.5 * ANGLE_TOL * ANGLE_TOL) {
            Some(i) => i,
            None => {
                groups.push(Group { seed: n, area: 0.0, normals: Vec::new() });
                groups.len() - 1
            }
        };
        if let Some(g) = groups.get_mut(g) {
            g.area += area;
            if let Some(m) = g.normals.iter_mut().find(|(m, _)| geom::dot(*m, n) > 1.0 - 1e-12) {
                m.1 += area;
            } else if g.normals.len() < 64 {
                g.normals.push((n, area));
            }
        }
        // A curved part can have thousands of facet normals; the big flat faces come early in
        // area order anyway, so stop growing the list once it is long.
        if groups.len() > 4096 {
            groups.sort_by(|a, b| b.area.total_cmp(&a.area));
            groups.truncate(512);
        }
    }
    groups.sort_by(|a, b| b.area.total_cmp(&a.area));
    groups
        .into_iter()
        .take(max)
        .map(|g| g.normals.iter().max_by(|a, b| a.1.total_cmp(&b.1)).map_or(g.seed, |m| m.0))
        .collect()
}

/// What every direction question starts from, worked out once per mesh: the sums of each patch
/// at the usual angle, and the candidate directions.
#[derive(Debug, Clone)]
pub(crate) struct Shared {
    sums: Vec<PatchSums>,
    candidates: Vec<V3>,
}

/// The mesh's [`Shared`], computed on first use.
fn shared(mesh: &Mesh) -> &Shared {
    mesh.directions_cache.get_or_init(|| {
        let sums = patch_sums(mesh, mesh.sharp_patches());
        let mut candidates = candidates(mesh, CANDIDATE_COUNT);
        for axis in cylinder_axes(mesh, &sums) {
            if candidates.iter().all(|c| geom::dot(*c, axis).abs() < 1.0 - ANGLE_TOL) {
                candidates.push(axis);
            }
        }
        Shared { sums, candidates }
    })
}

/// The unit eigenvector of the least eigenvalue of a symmetric 3 × 3 matrix (row major).
fn least_eigenvector(m: &[f64; 9]) -> Option<V3> {
    let (a, b, c, d, e, f) = (m[0], m[4], m[8], m[1], m[5], m[2]);
    // Eigenvalues by the trigonometric method for symmetric matrices.
    let q = (a + b + c) / 3.0;
    let p1 = d * d + e * e + f * f;
    let p2 = (a - q).powi(2) + (b - q).powi(2) + (c - q).powi(2) + 2.0 * p1;
    let p = (p2 / 6.0).sqrt();
    if p < 1e-15 {
        return None;
    }
    let bm = [(a - q) / p, d / p, f / p, d / p, (b - q) / p, e / p, f / p, e / p, (c - q) / p];
    let det = bm[0] * (bm[4] * bm[8] - bm[5] * bm[7]) - bm[1] * (bm[3] * bm[8] - bm[5] * bm[6]) + bm[2] * (bm[3] * bm[7] - bm[4] * bm[6]);
    let phi = (det / 2.0).clamp(-1.0, 1.0).acos() / 3.0;
    let least = q + 2.0 * p * (phi + 2.0 * std::f64::consts::PI / 3.0).cos();
    // The eigenvector: the largest cross product of two rows of (M - λI).
    let r = [[a - least, d, f], [d, b - least, e], [f, e, c - least]];
    let v = [geom::cross(r[0], r[1]), geom::cross(r[1], r[2]), geom::cross(r[0], r[2])]
        .into_iter()
        .max_by(|x, y| geom::norm(*x).total_cmp(&geom::norm(*y)))?;
    let len = geom::norm(v);
    (len > 1e-12).then(|| geom::scale(v, 1.0 / len))
}

/// The axes of the part's larger cylinders, as directions to try. A hole drilled across a round
/// bar has no flat face facing along it, so the facet normals never offer its direction (golden
/// cross-drilled). At most four, the largest first; snapped onto a world axis within 1e-3.
fn cylinder_axes(mesh: &Mesh, sums: &[PatchSums]) -> Vec<V3> {
    let total: f64 = sums.iter().map(|p| p.area).sum();
    let members = mesh.sharp_patches().members();
    let mut found: Vec<(f64, V3)> = Vec::new();
    for (p, tris) in sums.iter().zip(&members) {
        if p.flat || p.area < 0.005 * total {
            continue;
        }
        // The axis is the direction the normals leave out: the least eigenvector of Σ a·n nᵀ.
        let Some(mut axis) = least_eigenvector(&p.nn) else { continue };
        // A cylinder: on average its normals are square to that axis (a facet's stagger leans
        // a little, both ways).
        let lean: f64 = tris
            .iter()
            .filter_map(|&t| mesh.normal_area(t as usize))
            .map(|(n, a)| a * geom::dot(n, axis).abs())
            .sum::<f64>()
            / p.area;
        if lean > 0.02 {
            continue;
        }
        for e in [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]] {
            if geom::dot(axis, e).abs() > 1.0 - 1e-6 {
                axis = e;
            }
        }
        let axis = canonical(axis);
        match found.iter_mut().find(|(_, a)| geom::dot(*a, axis).abs() > 1.0 - ANGLE_TOL) {
            Some(f) => f.0 += p.area,
            None => found.push((p.area, axis)),
        }
    }
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    found.into_iter().take(4).map(|(_, a)| a).collect()
}

/// How many candidate directions are scored.
const CANDIDATE_COUNT: usize = 8;

/// Per patch, what it holds: area, and the area-weighted mean of `n` and of `n nᵀ`.
#[derive(Debug, Clone)]
struct PatchSums {
    area: f64,
    /// Σ a·n
    n: V3,
    /// Σ a·n nᵀ, row major.
    nn: [f64; 9],
    /// Every triangle of the patch has the same normal (within ANGLE_TOL): a flat patch.
    flat: bool,
    first: Option<V3>,
}

fn patch_sums(mesh: &Mesh, patches: &Patches) -> Vec<PatchSums> {
    let mut out: Vec<PatchSums> = (0..patches.count)
        .map(|_| PatchSums { area: 0.0, n: [0.0; 3], nn: [0.0; 9], flat: true, first: None })
        .collect();
    for (t, &p) in patches.of.iter().enumerate() {
        let (Some((n, a)), Some(sum)) = (mesh.normal_area(t), out.get_mut(p as usize)) else { continue };
        sum.area += a;
        sum.n = geom::add(sum.n, geom::scale(n, a));
        for i in 0..3 {
            for j in 0..3 {
                sum.nn[3 * i + j] += a * n[i] * n[j];
            }
        }
        match sum.first {
            None => sum.first = Some(n),
            Some(f) => sum.flat &= geom::dot(f, n) > 1.0 - 0.5 * ANGLE_TOL * ANGLE_TOL,
        }
    }
    out
}

/// A wall patch's normals may lean off square to `d` by the tessellation's stagger (a facet
/// joining two columns of a cylinder at different heights leans by up to a few degrees), but
/// the leans alternate and cancel: the mean of n·d stays near 0, while a drafted wall's does not.
const WALL_MEAN: f64 = 2e-3;
/// And the mean of (n·d)² stays small: about 6° of lean at most.
const WALL_SQUARE: f64 = 1e-2;

/// What patch `p` is for direction `d`: a cap (flat, facing along it), a wall (square to it), or
/// neither.
fn kind(p: &PatchSums, d: V3) -> Option<bool> {
    if p.area <= 0.0 {
        return None;
    }
    let mean = geom::dot(p.n, d) / p.area;
    let nn = &p.nn;
    let square = (0..3).map(|i| (0..3).map(|j| d[i] * nn[3 * i + j] * d[j]).sum::<f64>()).sum::<f64>() / p.area;
    if p.flat && mean.abs() > 1.0 - ANGLE_TOL * ANGLE_TOL {
        Some(true)
    } else if mean.abs() < WALL_MEAN && square < WALL_SQUARE {
        Some(false)
    } else {
        None
    }
}

fn score(sums: &[PatchSums], d: V3) -> Direction {
    let (mut total, mut good, mut caps) = (0.0, 0.0, 0.0);
    for p in sums.iter().filter(|p| p.area > 0.0) {
        total += p.area;
        match kind(p, d) {
            Some(true) => {
                good += p.area;
                caps += p.area;
            }
            Some(false) => good += p.area,
            None => {}
        }
    }
    Direction { d, fit: if total > 0.0 { good / total } else { 0.0 }, cap_area: caps }
}

/// A part machined from several sides: up to `max` directions that between them explain the
/// surface (each patch a wall or cap for one of them), most explained first, and the share they
/// explain. Directions that explain nothing new are left out.
pub fn cover(mesh: &Mesh, max: usize) -> (Vec<Direction>, f64) {
    let Shared { sums, candidates: cands } = shared(mesh);
    let total: f64 = sums.iter().map(|p| p.area).sum();
    let mut done = vec![false; sums.len()];
    let mut chosen: Vec<Direction> = Vec::new();
    for _ in 0..max {
        let gain = |d: V3| -> f64 { sums.iter().zip(&done).filter(|(p, done)| !**done && kind(p, d).is_some()).map(|(p, _)| p.area).sum() };
        let open: Vec<V3> = cands.iter().copied().filter(|d| chosen.iter().all(|c| geom::dot(c.d, *d).abs() < 1.0 - ANGLE_TOL)).collect();
        let most = open.iter().map(|d| gain(*d)).fold(0.0, f64::max);
        // Among the directions that explain (nearly) as much of what is left, the one that
        // explains most of the whole part: the true axis of a hole, not a direction a few
        // degrees off it that its walls also pass for (golden l-bracket).
        let Some(d) = open
            .iter()
            .copied()
            .filter(|d| gain(*d) >= 0.99 * most)
            .max_by(|a, b| score(sums, *a).fit.total_cmp(&score(sums, *b).fit))
        else {
            break;
        };
        if gain(d) <= 1e-9 * total.max(1.0) {
            break;
        }
        for (p, done) in sums.iter().zip(done.iter_mut()) {
            if kind(p, d).is_some() {
                *done = true;
            }
        }
        chosen.push(score(sums, d));
    }
    let explained: f64 = sums.iter().zip(&done).filter(|(_, d)| **d).map(|(p, _)| p.area).sum();
    (chosen, if total > 0.0 { explained / total } else { 0.0 })
}

/// Directions worth trying, best first.
pub fn directions(mesh: &Mesh) -> Vec<Direction> {
    let Shared { sums, candidates } = shared(mesh);
    let mut out: Vec<Direction> = candidates.iter().map(|d| score(sums, *d)).collect();
    // Prefer the better fit; between equal fits, the direction with more cap area (a plate is
    // extruded through its thickness, not along its length).
    out.sort_by(|a, b| b.fit.total_cmp(&a.fit).then(b.cap_area.total_cmp(&a.cap_area)));
    out
}

/// The levels and slabs of the mesh along `d`. `merge` is the height difference below which two
/// cap heights are one level.
pub fn slabs(mesh: &Mesh, direction: Direction, merge: f64) -> Prism {
    let d = direction.d;
    let mut heights: Vec<f64> = Vec::new();
    for t in 0..mesh.triangles.len() {
        let (Some((n, _)), Some(c)) = (mesh.normal_area(t), mesh.corners(t)) else { continue };
        if geom::dot(n, d).abs() > 1.0 - ANGLE_TOL * ANGLE_TOL {
            heights.extend(c.iter().map(|p| geom::dot(*p, d)));
        }
    }
    heights.sort_by(f64::total_cmp);
    // Group runs of heights closer than `merge`; each level is its group's mean.
    let mut levels: Vec<f64> = Vec::new();
    let mut group: Vec<f64> = Vec::new();
    for h in heights {
        if group.last().is_some_and(|last| h - last > merge) {
            levels.push(group.iter().sum::<f64>() / group.len() as f64);
            group.clear();
        }
        group.push(h);
    }
    if !group.is_empty() {
        levels.push(group.iter().sum::<f64>() / group.len() as f64);
    }
    // Along a world axis, levels snap to round values as sketch values do (an STL's float32
    // heights read 9.99998 for 10): faces built from different sides then meet exactly, where
    // microns apart they make booleans fail. Typed, as the sketches are: a side's
    // outline is drawn over the main side's levels, and has to land on the same numbers.
    if world_axis(d).is_some() {
        let tol = merge.max(1e-4);
        levels = levels.into_iter().map(|h| crate::profile::typed(h, tol)).collect();
        levels.dedup();
    }
    let slabs = levels.windows(2).map(|w| Slab { from: w[0], to: w[1] }).collect();
    let (x_dir, y_dir) = sketch_frame(d);
    Prism { direction, levels, slabs, x_dir, y_dir }
}

/// The 2.5D reading of the mesh that needs the fewest slabs: among the directions whose fit is at
/// least `min_fit`, the one with the fewest levels, then the most cap area. `None` when no
/// direction fits well enough.
pub fn best(mesh: &Mesh, merge: f64, min_fit: f64) -> Option<Prism> {
    directions(mesh)
        .into_iter()
        .filter(|d| d.fit >= min_fit)
        .map(|d| slabs(mesh, d, merge))
        .filter(|p| !p.slabs.is_empty())
        .min_by(|a, b| {
            a.slabs
                .len()
                .cmp(&b.slabs.len())
                .then(b.direction.cap_area.total_cmp(&a.direction.cap_area))
        })
}

/// The least of `u·nn·u` over unit vectors `u` square to `d`: for a patch's sum of `a n nᵀ`, its
/// area-weighted normals' least spread across `d` (a tube's axis, if any).
fn least_across(nn: &[f64; 9], d: V3) -> f64 {
    let (u, v) = crate::prism::sketch_frame(d);
    let q = |a: V3, b: V3| (0..3).map(|i| (0..3).map(|j| a[i] * nn[3 * i + j] * b[j]).sum::<f64>()).sum::<f64>();
    let (a, c, b2) = (q(u, u), q(v, v), q(u, v));
    0.5 * (a + c) - (0.25 * (a - c) * (a - c) + b2 * b2).sqrt()
}

/// Whether `tris` surround `d`: seen along it from their centre, each of 12 sectors of 30° holds
/// some of them.
fn all_round(mesh: &Mesh, tris: &[u32], d: V3) -> bool {
    let (u, v) = crate::prism::sketch_frame(d);
    let centres: Vec<V3> = tris.iter().filter_map(|&t| mesh.corners(t as usize)).map(|c| geom::scale(geom::add(geom::add(c[0], c[1]), c[2]), 1.0 / 3.0)).collect();
    if centres.is_empty() {
        return false;
    }
    let mid = geom::scale(centres.iter().fold([0.0; 3], |s, c| geom::add(s, *c)), 1.0 / centres.len() as f64);
    let mut sectors = [false; 12];
    for c in &centres {
        let w = geom::sub(*c, mid);
        let a = geom::dot(w, v).atan2(geom::dot(w, u)).rem_euclid(std::f64::consts::TAU);
        if let Some(s) = sectors.get_mut(((a / std::f64::consts::TAU * 12.0) as usize).min(11)) {
            *s = true;
        }
    }
    sectors.iter().all(|s| *s)
}

/// The share of the surface a 2.5D reading of `prism` explains when rounded edges along its caps
/// are allowed: patches that are walls or caps, and patches that lie in a band beside a cap level
/// (within less than half the slab there; a coarse round's facets can be flat strips that don't
/// touch the cap themselves). Those
/// rounds are left out of the sketches and put back as fillets on the cap edges.
pub fn fit_with_rounds(mesh: &Mesh, prism: &Prism) -> f64 {
    let d = prism.direction.d;
    let patches = mesh.sharp_patches();
    let sums = &shared(mesh).sums;
    let members = patches.members();
    let neighbours = mesh.neighbours();
    // A level is typed, so the STL's own cap can be half a typed step from it.
    let eps = 0.5 * crate::profile::TYPED + 1e-4 * (1.0 + prism.levels.iter().fold(0.0f64, |m, l| m.max(l.abs())));
    let in_band = |tris: &[u32]| -> bool {
        let heights = tris.iter().filter_map(|&t| mesh.corners(t as usize)).flatten().map(|v| geom::dot(v, d));
        let (lo, hi) = heights.fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), h| (lo.min(h), hi.max(h)));
        (0..prism.levels.len()).any(|k| {
            [true, false].into_iter().any(|below| {
                let Some(&l) = prism.levels.get(k) else { return false };
                let other = if below { k.checked_sub(1).and_then(|j| prism.levels.get(j)) } else { prism.levels.get(k + 1) };
                let Some(&o) = other else { return false };
                let room = 0.45 * (l - o).abs();
                if below { hi <= l + eps && lo >= l - room } else { lo >= l - eps && hi <= l + room }
            })
        })
    };
    let (mut total, mut good) = (0.0, 0.0);
    for (p, tris) in sums.iter().zip(&members) {
        if p.area <= 0.0 {
            continue;
        }
        total += p.area;
        if kind(p, d).is_some() {
            good += p.area;
            continue;
        }
        // A surface that turns all the way round (its normals cancel out) is a hole or a boss
        // lying across the direction, not a rounded cap edge, however near a cap it lies: a
        // round turns a quarter or at most a half (mean normal 0.9 or 0.64 of its area; a full
        // tube 0). Golden l-bracket: the upright's holes were read as rounds and never drilled.
        // ...but only one lying across the direction, whose normals swing through ±d (mean
        // (n·d)² about 0.5). An upright cylinder joined smoothly to the rounds at its ends is a
        // full ring too, with normals mostly square to d: that is a wall with rounds (golden
        // filleted-boss and round-puck, refused by the first version of this rule).
        // ...and only a tube, which has an axis across d that none of its normals have a part
        // along: rounds all round a part (golden block-all-round: twelve rounds and eight
        // corner spheres, one patch whose normals also cancel) face every way across d.
        let square = (0..3).map(|i| (0..3).map(|j| d[i] * p.nn[3 * i + j] * d[j]).sum::<f64>()).sum::<f64>() / p.area;
        // The rounds must also go all the way round d (golden arch-rack's arches, posts and a
        // rail of one radius joined smoothly where they touch, spread across d too but leave
        // their underside open).
        if geom::norm(p.n) < 0.3 * p.area && square > 0.25 && !(least_across(&p.nn, d) / p.area >= 0.1 && all_round(mesh, tris, d)) {
            continue;
        }
        if in_band(tris) {
            good += p.area;
            continue;
        }
        // A curved patch can run from a wall (a rounded vertical corner) over a round onto a cap
        // edge: split it into its nearly upright triangles, judged as walls together, and the
        // rest, which must lie in cap bands, each connected piece on its own.
        let upright = |t: u32| mesh.normal_area(t as usize).is_some_and(|(n, _)| geom::dot(n, d).abs() < 0.1);
        let mut piece = vec![u32::MAX; mesh.triangles.len()];
        let mut pieces: Vec<Vec<u32>> = Vec::new();
        for &seed in tris {
            if piece.get(seed as usize).copied() != Some(u32::MAX) {
                continue;
            }
            let class = upright(seed);
            let id = pieces.len() as u32;
            let mut list = vec![seed];
            if let Some(slot) = piece.get_mut(seed as usize) {
                *slot = id;
            }
            let mut k = 0;
            while let Some(&t) = list.get(k) {
                k += 1;
                for &u in neighbours.get(t as usize).map(|n| n.as_slice()).unwrap_or(&[]).iter().flatten() {
                    let same_patch = patches.of.get(u as usize) == patches.of.get(t as usize);
                    if same_patch && piece.get(u as usize).copied() == Some(u32::MAX) && upright(u) == class {
                        if let Some(slot) = piece.get_mut(u as usize) {
                            *slot = id;
                        }
                        list.push(u);
                    }
                }
            }
            pieces.push(list);
        }
        let mixed = pieces.iter().any(|list| list.first().is_some_and(|&t| !upright(t)));
        let explained = pieces.iter().all(|list| {
            if list.first().is_some_and(|&t| upright(t)) {
                let mut sub = PatchSums { area: 0.0, n: [0.0; 3], nn: [0.0; 9], flat: false, first: None };
                for &t in list {
                    if let Some((n, a)) = mesh.normal_area(t as usize) {
                        sub.area += a;
                        sub.n = geom::add(sub.n, geom::scale(n, a));
                        for r in 0..3 {
                            for c in 0..3 {
                                sub.nn[3 * r + c] += a * n[r] * n[c];
                            }
                        }
                    }
                }
                // Beside rounds, the upright piece takes in the rounds' steepest facets, so its
                // lean is judged more loosely (about 1 degree on average).
                let lean = if sub.area > 0.0 { (geom::dot(sub.n, d) / sub.area).abs() } else { 1.0 };
                kind(&sub, d) == Some(false) || (mixed && lean < 0.02) || in_band(list)
            } else {
                in_band(list)
            }
        });
        if explained {
            good += p.area;
        }
    }
    if total > 0.0 { good / total } else { 0.0 }
}

/// Like [`best`], also taking a direction whose only misfits are rounded cap edges; the flag says
/// whether rounds were needed.
pub fn best_with_rounds(mesh: &Mesh, merge: f64, min_fit: f64) -> Option<(Prism, bool)> {
    if let Some(p) = best(mesh, merge, min_fit) {
        return Some((p, false));
    }
    directions(mesh)
        .into_iter()
        .take(4)
        .map(|d| slabs(mesh, d, merge))
        .filter(|p| !p.slabs.is_empty() && fit_with_rounds(mesh, p) >= min_fit)
        .min_by(|a, b| a.slabs.len().cmp(&b.slabs.len()).then(b.direction.cap_area.total_cmp(&a.direction.cap_area)))
        .map(|p| (p, true))
}

/// A point on a cap face at height `level` along `d`, facing along `d` (`up`) or against it: the
/// centroid of the largest STL triangle there, so the point sits well inside a face. `None` when
/// the STL has no cap there facing that way.
pub fn cap_point(mesh: &Mesh, d: V3, level: f64, up: bool, tol: f64) -> Option<V3> {
    let mut best: Option<(f64, V3)> = None;
    for t in 0..mesh.triangles.len() {
        let (Some((n, area)), Some([a, b, c])) = (mesh.normal_area(t), mesh.corners(t)) else { continue };
        let along = geom::dot(n, d);
        let facing = if up { along > 1.0 - ANGLE_TOL * ANGLE_TOL } else { along < -1.0 + ANGLE_TOL * ANGLE_TOL };
        let centroid = geom::scale(geom::add(geom::add(a, b), c), 1.0 / 3.0);
        if facing && (geom::dot(centroid, d) - level).abs() <= tol && best.is_none_or(|(ba, _)| area > ba) {
            best = Some((area, centroid));
        }
    }
    best.map(|(_, p)| p)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::box_soup;
    use crate::stl::Soup;

    fn stacked() -> Mesh {
        // A 20 × 10 × 2 plate with a 4 × 4 × 3 block on top: levels 0, 2, 5 along Z.
        let mut soup = box_soup([0.0, 0.0, 0.0], [20.0, 10.0, 2.0]);
        soup.triangles.extend(box_soup([8.0, 3.0, 2.0], [12.0, 7.0, 5.0]).triangles);
        Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn plate_is_extruded_through_its_thickness() {
        let mesh = stacked();
        let best = directions(&mesh).into_iter().next().unwrap();
        assert_eq!(best.d, [0.0, 0.0, 1.0]);
        assert!((best.fit - 1.0).abs() < 1e-12);
        let prism = slabs(&mesh, best, 1e-6);
        assert_eq!(prism.levels, vec![0.0, 2.0, 5.0]);
        assert_eq!(prism.slabs.len(), 2);
        assert_eq!((prism.slabs[1].mid(), prism.slabs[1].thickness()), (3.5, 3.0));
    }

    #[test]
    fn frames_are_right_handed() {
        for d in [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.6, 0.8, 0.0], [0.0, 0.6, 0.8]] {
            let (x, y) = sketch_frame(d);
            let n = geom::cross(x, y);
            assert!(geom::dot(n, d) > 1.0 - 1e-12, "{d:?}");
            assert!(geom::dot(x, y).abs() < 1e-12);
        }
    }

    #[test]
    fn a_tilted_box_finds_its_axis_and_a_wedge_is_not_2_5d() {
        // Turn a box 30° about X: its thickness direction is (0, -sin, cos).
        let (s, c) = (30f64.to_radians().sin(), 30f64.to_radians().cos());
        let turn = |p: V3| [p[0], c * p[1] - s * p[2], s * p[1] + c * p[2]];
        let soup = box_soup([0.0; 3], [10.0, 8.0, 1.0]);
        let tilted = Soup { triangles: soup.triangles.iter().map(|t| t.map(turn)).collect(), ascii: false };
        let best = directions(&Mesh::weld(&tilted, 1e-9)).into_iter().next().unwrap();
        assert!(best.fit > 1.0 - 1e-9);
        // A wedge's sloped face is neither wall nor cap for any direction its faces give.
        let wedge = Soup {
            triangles: vec![
                [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]],
                [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
                [[0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]],
                [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            ],
            ascii: false,
        };
        let best = directions(&Mesh::weld(&wedge, 1e-9)).into_iter().next().unwrap();
        assert!(best.fit < 0.9, "{best:?}");
    }
}
