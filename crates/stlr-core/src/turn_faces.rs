//! A turned part's half profile from its faces (E4, WP2.3): each face that turns all the way
//! round the axis is one exact segment in (radius, height). A coaxial cylinder is a line at
//! constant radius, a plane square to the axis a line at constant height, a coaxial cone a
//! slanted line, a coaxial torus or a sphere centred on the axis an arc. The segments are chained
//! through the face graph, and their ends are where the faces meet: on a CAD STL the vertices of
//! that edge lie on both surfaces, so the corner is exact. Faces that don't turn all the way
//! round (holes, lugs, flats, keyways) take no part.

use std::collections::{HashMap, HashSet};

use crate::faces::FaceModel;
use crate::geom::{self, V3};
use crate::mesh::Mesh;
use crate::profile::{Loop, P2, Seg};
use crate::surface::Surface;

/// How many angular bins round the axis a face's facets must reach (of [`BINS`]) to turn all
/// the way round: holes and slots through it leave gaps, lugs and flats cover a part only.
const BINS: usize = 36;
const FULL_BINS: usize = 24;

/// The middles of a triangle's 16 sub-triangles (4 to a side), as (u, v) along its two sides
/// from the first corner.
const SUBS: [(f64, f64); 16] = {
    let mut out = [(0.0, 0.0); 16];
    let mut k = 0;
    let mut i = 0;
    while i < 4 {
        let mut j = 0;
        while i + j < 4 {
            // The upright sub-triangle at (i, j), then the inverted one beside it.
            out[k] = ((3 * i + 1) as f64 / 12.0, (3 * j + 1) as f64 / 12.0);
            k += 1;
            if i + j < 3 {
                out[k] = ((3 * i + 2) as f64 / 12.0, (3 * j + 2) as f64 / 12.0);
                k += 1;
            }
            j += 1;
        }
        i += 1;
    }
    out
};

/// A profile curve: where a face lies in (radius, height).
#[derive(Debug, Clone, Copy)]
enum Curve {
    /// Constant height (a plane square to the axis).
    Height(f64),
    /// Constant radius (a coaxial cylinder).
    Radius(f64),
    /// A slanted line through the axis at height `h` along the unit direction `u` (a cone):
    /// `u[1]`'s sign is whichever nappe the face is on, set from its vertices.
    Slant { h: f64, u: P2 },
    /// A circle about `c` (a torus, or a sphere centred on the axis).
    Round { c: P2, r: f64 },
}

impl Curve {
    fn distance(&self, p: P2) -> f64 {
        match *self {
            Curve::Height(h) => (p[1] - h).abs(),
            Curve::Radius(r) => (p[0] - r).abs(),
            Curve::Slant { h, u } => (p[0] * u[1] - (p[1] - h) * u[0]).abs(),
            Curve::Round { c, r } => ((p[0] - c[0]).hypot(p[1] - c[1]) - r).abs(),
        }
    }

    /// Where `p` is along the curve: radius, height, distance from the axis, or the angle about
    /// the circle's centre measured from `mid` (so an arc never wraps round).
    fn param(&self, p: P2, mid: P2) -> f64 {
        match *self {
            Curve::Height(_) => p[0],
            Curve::Radius(_) => p[1],
            Curve::Slant { h, u } => p[0] * u[0] + (p[1] - h) * u[1],
            Curve::Round { c, .. } => {
                let (v, m) = ([p[0] - c[0], p[1] - c[1]], [mid[0] - c[0], mid[1] - c[1]]);
                (m[0] * v[1] - m[1] * v[0]).atan2(m[0] * v[0] + m[1] * v[1])
            }
        }
    }

    fn same(&self, other: &Curve, tol: f64) -> bool {
        match (*self, *other) {
            (Curve::Height(a), Curve::Height(b)) | (Curve::Radius(a), Curve::Radius(b)) => (a - b).abs() <= tol,
            (Curve::Slant { h: a, u: ua }, Curve::Slant { h: b, u: ub }) => (a - b).abs() <= tol && (ua[0] * ub[1] - ua[1] * ub[0]).abs() <= 1e-4,
            (Curve::Round { c: a, r: ra }, Curve::Round { c: b, r: rb }) => (a[0] - b[0]).hypot(a[1] - b[1]) <= tol && (ra - rb).abs() <= tol,
            _ => false,
        }
    }

    /// Where a wall (a cylinder or a cone) is at height `h`, if it reaches it off the axis.
    fn at_height(&self, h: f64) -> Option<P2> {
        match *self {
            Curve::Radius(r) => Some([r, h]),
            Curve::Slant { h: h0, u } if u[1].abs() > 1e-9 => {
                let r = (h - h0) * u[0] / u[1];
                (r > 0.0).then_some([r, h])
            }
            _ => None,
        }
    }

    /// Where the curve meets the axis nearest `near`, if it does.
    fn on_axis(&self, near: P2) -> Option<P2> {
        match *self {
            Curve::Height(h) => Some([0.0, h]),
            Curve::Slant { h, .. } => Some([0.0, h]),
            Curve::Round { c, r } if c[0].abs() < r => {
                let dh = (r * r - c[0] * c[0]).sqrt();
                let (lo, hi) = ([0.0, c[1] - dh], [0.0, c[1] + dh]);
                Some(if (near[1] - lo[1]).abs() < (near[1] - hi[1]).abs() { lo } else { hi })
            }
            _ => None,
        }
    }
}

/// The curve a surface traces in (radius, height) about the axis through `origin` along `d`,
/// when it turns about that axis (within `tol`).
fn curve(s: &Surface, origin: V3, d: V3, tol: f64) -> Option<Curve> {
    let parallel = |a: V3| geom::norm(geom::cross(a, d)) <= 1e-3;
    let rh = |p: V3| -> P2 {
        let w = geom::sub(p, origin);
        let h = geom::dot(w, d);
        [geom::norm(geom::sub(w, geom::scale(d, h))), h]
    };
    match *s {
        Surface::Plane { point, normal } => parallel(normal).then(|| Curve::Height(rh(point)[1])),
        Surface::Cylinder { origin: o, axis, radius } => (parallel(axis) && rh(o)[0] <= tol).then_some(Curve::Radius(radius)),
        Surface::Cone { apex, axis, half_angle } => {
            if !parallel(axis) || rh(apex)[0] > tol {
                return None;
            }
            // Which nappe (up or down from the apex) is set from the face's vertices.
            Some(Curve::Slant { h: rh(apex)[1], u: [half_angle.sin(), half_angle.cos()] })
        }
        Surface::Torus { centre, axis, major, minor } => {
            (parallel(axis) && rh(centre)[0] <= tol).then(|| Curve::Round { c: [major, rh(centre)[1]], r: minor })
        }
        Surface::Sphere { centre, radius } => (rh(centre)[0] <= tol).then(|| Curve::Round { c: [0.0, rh(centre)[1]], r: radius }),
    }
}

/// Where two groups (by index) meet: their shared edges' points in (radius, height).
type Meets = HashMap<(usize, usize), Vec<P2>>;

fn rh_of(p: V3, origin: V3, d: V3) -> P2 {
    let w = geom::sub(p, origin);
    let h = geom::dot(w, d);
    [geom::norm(geom::sub(w, geom::scale(d, h))), h]
}

/// A group of faces on one profile curve, which together turn all the way round.
struct Turn {
    curve: Curve,
    faces: Vec<usize>,
    /// Their vertices in (radius, height).
    points: Vec<P2>,
    /// Their triangles: the corners in (radius, height), or on a flat face as they lie round the
    /// axis, and the area.
    triangles: Vec<([P2; 3], f64)>,
    /// The mean of `points`.
    mid: P2,
    lo: P2,
    hi: P2,
}

impl Turn {
    /// The area of its faces from `lo` to `hi` along its curve. Each triangle is cut there: in most
    /// programs' meshes one runs on past a corner of the profile (decision 129-p6.1).
    fn between(&self, lo: f64, hi: f64) -> f64 {
        let share = |(t, area): &([P2; 3], f64)| match self.curve {
            Curve::Height(_) => (0..3).map(|k| (t[k], t[(k + 1) % 3])).map(|(a, b)| within(a, b, hi) - within(a, b, lo)).sum::<f64>().abs(),
            _ => {
                let mut at = t.map(|p| self.curve.param(p, self.mid));
                let spread = at.iter().fold(f64::MIN, |m, x| m.max(*x)) - at.iter().fold(f64::MAX, |m, x| m.min(*x));
                // Round a circle, a triangle across the seam opposite `mid` goes on past it.
                if matches!(self.curve, Curve::Round { .. }) && spread > std::f64::consts::PI {
                    at = at.map(|x| if x < 0.0 { x + std::f64::consts::TAU } else { x });
                }
                area * (below(at, hi) - below(at, lo))
            }
        };
        self.triangles.iter().map(share).sum()
    }
}

/// The share of a triangle below `x`, its corners at `at` along a direction it runs evenly in.
fn below(mut at: [f64; 3], x: f64) -> f64 {
    at.sort_by(f64::total_cmp);
    let [a, b, c] = at;
    if x <= a {
        0.0
    } else if x >= c {
        1.0
    } else if x < b {
        (x - a) * (x - a) / ((b - a) * (c - a))
    } else {
        1.0 - (c - x) * (c - x) / ((c - b) * (c - a))
    }
}

/// The area of the triangle from the axis to `a` and `b` that is within `r` of the axis, signed as
/// the turn from `a` to `b`: a triangle's three sides add up to its own area there.
fn within(a: P2, b: P2, r: f64) -> f64 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let (dd, ad, aa) = (d[0] * d[0] + d[1] * d[1], a[0] * d[0] + a[1] * d[1], a[0] * a[0] + a[1] * a[1]);
    // Where the side crosses the circle, if it does.
    let root = (ad * ad - dd * (aa - r * r)).max(0.0).sqrt();
    let cut = |t: f64| if dd > 0.0 { (t / dd).clamp(0.0, 1.0) } else { 0.0 };
    let at = |t: f64| [a[0] + t * d[0], a[1] + t * d[1]];
    [0.0, cut(-ad - root), cut(root - ad), 1.0].windows(2).map(|w| {
        let (p, q, m) = (at(w[0]), at(w[1]), at(0.5 * (w[0] + w[1])));
        let cross = p[0] * q[1] - p[1] * q[0];
        if m[0].hypot(m[1]) <= r { 0.5 * cross } else { 0.5 * r * r * cross.atan2(p[0] * q[0] + p[1] * q[1]) }
    }).sum()
}

fn groups(mesh: &Mesh, model: &FaceModel, origin: V3, d: V3, close: f64) -> (Vec<Turn>, Meets) {
    let (ex, ey) = crate::prism::sketch_frame(d);
    let rh = |p: V3| rh_of(p, origin, d);
    let round = |p: V3| {
        let w = geom::sub(p, origin);
        [geom::dot(w, ex), geom::dot(w, ey)]
    };
    let bin = |a: f64| ((a.rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU * BINS as f64) as usize).min(BINS - 1);

    // The faces on a curve about the axis, grouped by curve where their extents meet.
    let mut turns: Vec<Turn> = Vec::new();
    let mut bins: Vec<[bool; BINS]> = Vec::new();
    for (i, f) in model.faces.iter().enumerate() {
        let Some(mut c) = f.surface.as_ref().and_then(|s| curve(s, origin, d, close)) else { continue };
        let mut seen = HashSet::new();
        let mut points = Vec::new();
        let mut triangles = Vec::new();
        let mut hit = [false; BINS];
        for t in &f.triangles {
            let Some(tri) = mesh.triangles.get(*t as usize) else { continue };
            if let (Some(c), Some((_, area))) = (mesh.corners(*t as usize), mesh.normal_area(*t as usize)) {
                let p = c.map(round);
                triangles.push((if matches!(f.surface, Some(Surface::Plane { .. })) { p } else { c.map(rh) }, area));
                // A facet's edge along a circle covers the angle between its ends, however few the
                // facets: steps the face model takes for a smooth wall.
                for (a, b) in [(p[0], p[1]), (p[1], p[2]), (p[2], p[0])] {
                    let step = (a[0] * b[1] - a[1] * b[0]).atan2(a[0] * b[0] + a[1] * b[1]);
                    if (a[0].hypot(a[1]) - b[0].hypot(b[1])).abs() <= close && step.abs() <= crate::segment::SHARP_DEG.to_radians() {
                        let n = (step.abs() / std::f64::consts::TAU * BINS as f64).ceil() as usize;
                        for k in 0..=n {
                            hit[bin(a[1].atan2(a[0]) + step * k as f64 / n.max(1) as f64)] = true;
                        }
                    }
                }
            }
            for v in tri {
                if !seen.insert(*v) {
                    continue;
                }
                let Some(p) = mesh.vertices.get(*v as usize) else { continue };
                let [x, y] = round(*p);
                hit[bin(y.atan2(x))] = true;
                points.push(rh(*p));
            }
        }
        if let Curve::Slant { h, u } = c {
            let below = points.iter().map(|p| p[1] - h).sum::<f64>() < 0.0;
            c = Curve::Slant { h, u: [u[0], if below { -u[1] } else { u[1] }] };
        }
        let lo = points.iter().fold([f64::INFINITY; 2], |m, p| [m[0].min(p[0]), m[1].min(p[1])]);
        let hi = points.iter().fold([f64::NEG_INFINITY; 2], |m, p| [m[0].max(p[0]), m[1].max(p[1])]);
        let overlaps = |t: &Turn| lo[0] <= t.hi[0] + close && t.lo[0] <= hi[0] + close && lo[1] <= t.hi[1] + close && t.lo[1] <= hi[1] + close;
        match turns.iter().position(|t| t.curve.same(&c, close) && overlaps(t)) {
            Some(k) => {
                if let (Some(t), Some(b)) = (turns.get_mut(k), bins.get_mut(k)) {
                    t.faces.push(i);
                    t.points.extend(points);
                    t.triangles.extend(triangles);
                    t.lo = [t.lo[0].min(lo[0]), t.lo[1].min(lo[1])];
                    t.hi = [t.hi[0].max(hi[0]), t.hi[1].max(hi[1])];
                    for (x, y) in b.iter_mut().zip(hit) {
                        *x |= y;
                    }
                }
            }
            None => {
                turns.push(Turn { curve: c, faces: vec![i], points, triangles, mid: [0.0; 2], lo, hi });
                bins.push(hit);
            }
        }
    }
    // Only the groups that turn all the way round.
    let mut full: Vec<Turn> = turns.into_iter().zip(bins).filter(|(_, b)| b.iter().filter(|x| **x).count() >= FULL_BINS).map(|(t, _)| t).collect();
    for t in &mut full {
        let n = t.points.len().max(1) as f64;
        t.mid = t.points.iter().fold([0.0, 0.0], |s, p| [s[0] + p[0] / n, s[1] + p[1] / n]);
    }
    let group: HashMap<usize, usize> = full.iter().enumerate().flat_map(|(g, t)| t.faces.iter().map(move |f| (*f, g))).collect();

    // Where two groups meet: their shared edges' points.
    let mut meet: Meets = HashMap::new();
    for e in &model.edges {
        let (Some(&a), Some(&b)) = (group.get(&(e.faces[0] as usize)), group.get(&(e.faces[1] as usize))) else { continue };
        if a == b {
            continue;
        }
        meet.entry((a.min(b), a.max(b))).or_default().extend(e.polyline.iter().map(|p| rh(*p)));
    }
    (full, meet)
}

/// Points within `close` of each other, as clusters' means.
fn clusters(pts: &[P2], close: f64) -> Vec<P2> {
    let mut out: Vec<(P2, P2, f64)> = Vec::new();
    for p in pts {
        match out.iter_mut().find(|c| (c.0[0] - p[0]).hypot(c.0[1] - p[1]) <= close) {
            Some(c) => {
                c.1 = [c.1[0] + p[0], c.1[1] + p[1]];
                c.2 += 1.0;
            }
            None => out.push((*p, *p, 1.0)),
        }
    }
    out.into_iter().map(|(_, s, n)| [s[0] / n, s[1] / n]).collect()
}

/// For debugging: each group that turns all the way round (its curve, faces and extent) and
/// where the groups meet.
pub fn explain(mesh: &Mesh, model: &FaceModel, origin: V3, d: V3, tol: f64) -> Vec<String> {
    let close = tol.max(1e-3);
    let (full, meet) = groups(mesh, model, origin, d, close);
    let mut out: Vec<String> = full.iter().enumerate().map(|(i, t)| format!("group {i}: {:?} faces {:?} from {:?} to {:?}", t.curve, t.faces, t.lo, t.hi)).collect();
    let mut m: Vec<_> = meet.iter().collect();
    m.sort_by_key(|x| *x.0);
    for ((a, b), pts) in m {
        let cs: Vec<String> = clusters(pts, close).iter().map(|c| format!("({:.4}, {:.4})", c[0], c[1])).collect();
        out.push(format!("meet {a}-{b}: {} points at {}", pts.len(), cs.join(" ")));
    }
    out
}

/// The faces that turn all the way round the axis through `origin` along `d` (each on a curve of
/// the profile): what a revolve about it makes.
pub fn full_turn_faces(mesh: &Mesh, model: &FaceModel, origin: V3, d: V3, tol: f64) -> Vec<u32> {
    let (full, _) = groups(mesh, model, origin, d, tol.max(1e-3));
    let mut out: Vec<u32> = full.iter().flat_map(|t| t.faces.iter().map(|&f| f as u32)).collect();
    out.sort_unstable();
    out
}

/// A segment of the profile: from node `a` to node `b` (corners, or ends on the axis).
struct Piece {
    a: usize,
    b: usize,
    /// Its group.
    g: usize,
    seg: Seg,
    /// How much of the surface the segment turns into its faces cover, by area.
    covered: f64,
}

/// The least a piece's faces must cover of the surface it turns into to be part of the profile
/// at first: less is a hole's or a lug's wall, or a band of spokes.
const COVERED: f64 = 0.2;

/// The least a piece's faces must cover to be a path the profile leaves out ([`Alternative`]):
/// a bayonet's slot floor covers what its three slots span, 18% of the turn on the user's
/// HYDRO_4.
const MINOR: f64 = 0.02;

/// The half profile of `mesh` about the axis through `origin` along `d`: closed loops in
/// (radius, height), closed along the axis where they reach it. An error says why there is none
/// (a face model that doesn't close into a profile is left to the section reader).
pub fn half_profile(mesh: &Mesh, model: &FaceModel, origin: V3, d: V3, tol: f64) -> Result<Vec<Loop>, String> {
    profile(mesh, model, origin, d, tol, None, false).map(|(loops, _)| loops)
}

/// A path the profile left out at corners where three pieces met (decision 6-p8.1): a bayonet's
/// slot floor beside the lug's tooth the profile kept, or a lug's face beside the wall. Where
/// its faces stand round the axis, the part follows it instead of the profile.
#[derive(Debug, Clone)]
pub struct Alternative {
    /// The region between it and the profile, in (radius, height).
    pub region: Loop,
    /// The faces on it.
    pub faces: Vec<u32>,
    /// Where they stand round the axis: each triangle's middle on the path (an angle in radians
    /// from [`crate::prism::sketch_frame`]'s first axis) with its face, and the angles of its
    /// corners within the path's heights (the ends of a slot's floor are exact there).
    pub middles: Vec<(f64, u32)>,
    pub corners: Vec<f64>,
}

/// [`half_profile`], with the paths it left out ([`Alternative`]).
pub fn half_profile_and_alternatives(mesh: &Mesh, model: &FaceModel, origin: V3, d: V3, tol: f64) -> Result<(Vec<Loop>, Vec<Alternative>), String> {
    profile(mesh, model, origin, d, tol, None, false)
}

/// A branch's half profile about its own axis (T3 part 4d, decision 236): as [`half_profile`],
/// but a wall that runs down to where the branch stands on the part, and meets nothing there,
/// ends at height `root` along the axis. The ends at the root are joined by a line across it.
pub fn branch_profile(mesh: &Mesh, model: &FaceModel, origin: V3, d: V3, tol: f64, root: f64) -> Result<Vec<Loop>, String> {
    profile(mesh, model, origin, d, tol, Some(root), false).map(|(loops, _)| loops)
}

/// The half profile of what stands on a flat face at height `root` along the axis, beyond it
/// (decision 9-p2c.1): as [`branch_profile`], from the faces that reach past `root` alone. What is
/// below it can turn or not: a hose barb stands on a hex flange.
pub fn standing_profile(mesh: &Mesh, model: &FaceModel, origin: V3, d: V3, tol: f64, root: f64) -> Result<Vec<Loop>, String> {
    profile(mesh, model, origin, d, tol, Some(root), true).map(|(loops, _)| loops)
}

fn profile(mesh: &Mesh, model: &FaceModel, origin: V3, d: V3, tol: f64, root: Option<f64>, beyond: bool) -> Result<(Vec<Loop>, Vec<Alternative>), String> {
    let close = tol.max(1e-3);
    let (full, mut meet) = groups(mesh, model, origin, d, close);
    if full.is_empty() {
        return Err("no face turns all the way round the axis".into());
    }
    bridge_broken_corners(&full, &mut meet, close);
    // Beyond the root alone: the faces that reach past it, and the corners there.
    let past = |h: f64| !beyond || root.is_none_or(|r| h > r + close);
    // The corners: where two groups meet, on both their curves.
    let mut nodes: Vec<P2> = Vec::new();
    let mut on: Vec<Vec<usize>> = vec![Vec::new(); full.len()];
    let mut pairs: Vec<_> = meet.iter().collect();
    pairs.sort_by_key(|x| *x.0);
    for ((a, b), pts) in pairs {
        let (Some(ta), Some(tb)) = (full.get(*a), full.get(*b)) else { continue };
        if !past(ta.hi[1]) || !past(tb.hi[1]) {
            continue;
        }
        for m in clusters(pts, close).into_iter().filter(|m| past(m[1])) {
            if ta.curve.distance(m) > close || tb.curve.distance(m) > close {
                return Err(format!("a corner at ({:.4}, {:.4}) is off its faces' surfaces", m[0], m[1]));
            }
            let id = nodes.len();
            nodes.push(m);
            for g in [*a, *b] {
                if let Some(v) = on.get_mut(g) {
                    v.push(id);
                }
            }
        }
    }
    let corners = nodes.len();
    // Each group's pieces: between consecutive corners along its curve (and the axis, where the
    // curve reaches it), where its faces cover the surface that piece turns into.
    let mut pieces: Vec<Piece> = Vec::new();
    let mut minor: Vec<Piece> = Vec::new();
    for (g, t) in full.iter().enumerate().filter(|(_, t)| past(t.hi[1])) {
        let mut ids = on.get(g).cloned().unwrap_or_default();
        if ids.len() % 2 == 1 {
            let near = ids.first().and_then(|i| nodes.get(*i)).copied().unwrap_or(t.mid);
            // A ball runs to the pole its own points are nearer: the corner of a half ball is as near
            // to one pole as to the other (decision 155-p3.1).
            // A cone whose faces run down to the root ends there, not at its tip on the axis (a
            // spigot that flares to its tube, decision 9-p8e.2).
            let foot = root.filter(|h| (t.lo[1] - h).abs() <= close && near[1] - h > close).and_then(|h| t.curve.at_height(h));
            if let Some(p) = foot.or_else(|| t.curve.on_axis(t.mid)).or_else(|| root.and_then(|h| t.curve.at_height(h))) {
                ids.push(nodes.len());
                nodes.push(p);
            }
        }
        let param = |i: &usize| nodes.get(*i).map_or(0.0, |p| t.curve.param(*p, t.mid));
        ids.sort_by(|x, y| param(x).total_cmp(&param(y)));
        for w in ids.windows(2) {
            let [x, y] = w else { continue };
            let (Some(a), Some(b)) = (nodes.get(*x).copied(), nodes.get(*y).copied()) else { continue };
            let seg = segment(t, a, b);
            let (lo, hi) = (param(x), param(y));
            let area = t.between(lo, hi);
            let whole = turned_area(&seg);
            let covered = if whole > 0.0 { area / whole } else { 0.0 };
            if covered >= COVERED {
                pieces.push(Piece { a: *x, b: *y, g, seg, covered });
            } else if covered >= MINOR {
                minor.push(Piece { a: *x, b: *y, g, seg, covered });
            }
        }
    }
    // Every corner joins two pieces, every end on the axis one. Where lugs or slots leave a
    // corner joining three, the least covered piece goes (the profile is what most of the turn
    // has), and then whatever that leaves hanging.
    let mut kept = vec![true; pieces.len()];
    loop {
        let mut at: Vec<Vec<usize>> = vec![Vec::new(); nodes.len()];
        for (k, p) in pieces.iter().enumerate().filter(|(k, _)| kept.get(*k).copied().unwrap_or(false)) {
            for n in [p.a, p.b] {
                if let Some(v) = at.get_mut(n) {
                    v.push(k);
                }
            }
        }
        // At a junction, the way out whose path (on to the next junction) is least covered at its
        // weakest piece: a lug's walls are partial all along, a ring's wall only where the lugs
        // stand on it (the user's HYDRO_6_1: 0.30 against 0.40, where the single least covered
        // piece at the junction was the ring's).
        let path = |j: usize, k: usize| -> f64 {
            let cov = |k: usize| pieces.get(k).map_or(0.0, |p| p.covered);
            let mut score = cov(k);
            let (mut node, mut piece) = (j, k);
            for _ in 0..pieces.len() {
                let Some(p) = pieces.get(piece) else { break };
                node = if p.a == node { p.b } else { p.a };
                let Some(v) = at.get(node) else { break };
                if node == j || v.len() != 2 {
                    break;
                }
                let Some(&next) = v.iter().find(|x| **x != piece) else { break };
                piece = next;
                score = score.min(cov(piece));
            }
            score
        };
        let over = at.iter().enumerate().find(|(_, v)| v.len() > 2).and_then(|(j, v)| v.iter().copied().min_by(|a, b| path(j, *a).total_cmp(&path(j, *b))));
        let hanging = || at.iter().enumerate().find(|(n, v)| *n < corners && v.len() == 1).and_then(|(_, v)| v.first().copied());
        match hanging().or(over) {
            Some(k) => {
                if let Some(x) = kept.get_mut(k) {
                    *x = false;
                }
            }
            None => break,
        }
    }
    let mut left: Vec<Piece> = Vec::new();
    let mut profile_pieces: Vec<Piece> = Vec::new();
    for (p, k) in pieces.into_iter().zip(kept) {
        if k { profile_pieces.push(p) } else { left.push(p) }
    }
    let pieces = profile_pieces;
    left.extend(minor);
    let mut at: Vec<Vec<usize>> = vec![Vec::new(); nodes.len()];
    for (k, p) in pieces.iter().enumerate() {
        for n in [p.a, p.b] {
            if let Some(v) = at.get_mut(n) {
                v.push(k);
            }
        }
    }
    if pieces.is_empty() {
        return Err("no piece of the profile is left".into());
    }
    // Walk them: open chains from one end on the axis to another (closed along the axis), then
    // closed loops.
    let mut used = vec![false; pieces.len()];
    let mut loops = Vec::new();
    let starts: Vec<usize> = (corners..nodes.len()).chain(0..corners).collect();
    for s in starts {
        let Some(&first) = at.get(s).and_then(|v| v.iter().find(|k| !used.get(**k).copied().unwrap_or(true))) else { continue };
        let mut segs = Vec::new();
        let mut before = None;
        let (mut node, mut k) = (s, first);
        while let Some(p) = pieces.get(k) {
            if let Some(u) = used.get_mut(k) {
                *u = true;
            }
            let (seg, to) = if p.a == node { (p.seg.clone(), p.b) } else { (p.seg.reversed(), p.a) };
            push_on(&mut segs, seg, before == Some(p.g));
            before = Some(p.g);
            node = to;
            match at.get(node).and_then(|v| v.iter().find(|k| !used.get(**k).copied().unwrap_or(true))) {
                Some(&n) => k = n,
                None => break,
            }
        }
        if node != s {
            if node < corners || s < corners {
                return Err("the profile doesn't close".into());
            }
            let (Some(a), Some(b)) = (nodes.get(node).copied(), nodes.get(s).copied()) else { return Err("no end".into()) };
            // Along the axis, or across the root; from one to the other, round the corner where they
            // meet (a solid piece, with no bore to come down).
            let on_axis = |p: P2| p[0].abs() <= close;
            if let Some(r) = root.filter(|r| on_axis(a) != on_axis(b) && (a[1] - r).abs().max((b[1] - r).abs()) > close) {
                let corner = [0.0, r];
                segs.push(Seg::Line { a, b: corner });
                segs.push(Seg::Line { a: corner, b });
            } else if (a[0] - b[0]).hypot(a[1] - b[1]) > close {
                segs.push(Seg::Line { a, b });
            }
        }
        let lp = Loop { segs };
        if lp.area() <= close * close {
            return Err("a profile loop has no area".into());
        }
        let lp = crate::profile::on_circles(lp);
        loops.push(if lp.signed_area() < 0.0 { lp.reversed() } else { lp });
    }
    let alternatives = alternatives(mesh, model, origin, d, close, &full, &nodes, &pieces, &left);
    Ok((loops, alternatives))
}

/// `seg` after `segs`, as one line with the last of them where both are straight and `same`, of one
/// face: a corner that no piece turns off at, as where slots end in a wall (decision 556-p27.1).
fn push_on(segs: &mut Vec<Seg>, seg: Seg, same: bool) {
    match (segs.last_mut(), &seg) {
        (Some(Seg::Line { b: end, .. }), Seg::Line { b, .. }) if same => *end = *b,
        _ => segs.push(seg),
    }
}

/// From node `from` along `first`, on through nodes where exactly one other piece of `set`
/// goes on, to a node `stop` accepts: the segments in order, the pieces, and that node.
fn walk(set: &[&Piece], from: usize, first: usize, stop: &dyn Fn(usize) -> bool) -> Option<(Vec<Seg>, Vec<usize>, usize)> {
    let (mut node, mut k, mut segs, mut used) = (from, first, Vec::new(), Vec::new());
    for _ in 0..set.len() {
        let p = set.get(k)?;
        let (seg, to) = if p.a == node { (p.seg.clone(), p.b) } else { (p.seg.reversed(), p.a) };
        segs.push(seg);
        used.push(k);
        if stop(to) {
            return Some((segs, used, to));
        }
        let mut next = (0..set.len()).filter(|&j| j != k && (set[j].a == to || set[j].b == to));
        let (Some(j), None) = (next.next(), next.next()) else { return None };
        (node, k) = (to, j);
    }
    None
}

/// The paths of pieces left out between two corners of the profile ([`Alternative`]), each with
/// the region between it and the profile's own path between those corners (the shorter way).
#[allow(clippy::too_many_arguments)]
fn alternatives(mesh: &Mesh, model: &FaceModel, origin: V3, d: V3, close: f64, full: &[Turn], nodes: &[P2], kept: &[Piece], left: &[Piece]) -> Vec<Alternative> {
    let kept: Vec<&Piece> = kept.iter().collect();
    let left: Vec<&Piece> = left.iter().collect();
    let on_profile = |n: usize| kept.iter().any(|p| p.a == n || p.b == n);
    let (ex, ey) = crate::prism::sketch_frame(d);
    let mut done = vec![false; left.len()];
    let mut out = Vec::new();
    for (k, p) in left.iter().enumerate() {
        let Some(from) = [p.a, p.b].into_iter().find(|&n| on_profile(n)) else { continue };
        if done[k] {
            continue;
        }
        let Some((path, used, to)) = walk(&left, from, k, &on_profile) else { continue };
        for &j in &used {
            done[j] = true;
        }
        if to == from {
            continue;
        }
        // The profile's own way between the two corners: the one closing the smaller region.
        // Somewhere it must be partial too, about as much as the path is not: a lug's tooth beside
        // a slot's floor. The rest of it can turn all the way, as a cone does that a lug reaches
        // with a narrow tooth alone (decision 129-p10.1). A way whole all along (the floor of
        // spokes across a bore) is no such pair.
        let least = used.iter().map(|&j| left[j].covered).fold(1.0, f64::min);
        let region = kept
            .iter()
            .enumerate()
            .filter(|(_, q)| q.a == from || q.b == from)
            .filter_map(|(j, _)| walk(&kept, from, j, &|n| n == to))
            .filter(|(_, way, _)| way.iter().any(|&j| kept[j].covered <= 1.0 - 0.5 * least))
            .map(|(back, _, _)| Loop { segs: path.iter().cloned().chain(back.iter().rev().map(Seg::reversed)).collect() })
            .filter(|lp| lp.area() > close * close)
            .min_by(|a, b| a.area().total_cmp(&b.area()));
        let Some(region) = region else { continue };
        let region = if region.signed_area() < 0.0 { region.reversed() } else { region };
        // Where the path's faces stand round the axis.
        let (mut faces, mut middles, mut corners) = (Vec::new(), Vec::new(), Vec::new());
        let angle = |p: V3| {
            let w = geom::sub(p, origin);
            geom::dot(w, ey).atan2(geom::dot(w, ex))
        };
        for &j in &used {
            let piece = left[j];
            let Some(t) = full.get(piece.g) else { continue };
            let (Some(a), Some(b)) = (nodes.get(piece.a), nodes.get(piece.b)) else { continue };
            let (lo, hi) = {
                let (x, y) = (t.curve.param(*a, t.mid), t.curve.param(*b, t.mid));
                (x.min(y), x.max(y))
            };
            let on = |q: P2, slack: f64| t.curve.distance(q) <= close && (lo - slack..=hi + slack).contains(&t.curve.param(q, t.mid));
            for &f in &t.faces {
                let Some(face) = model.faces.get(f) else { continue };
                let mut any = false;
                for &tri in &face.triangles {
                    let Some(c) = mesh.corners(tri as usize) else { continue };
                    // The middle of its part on the path: it can run on past it.
                    let part: Vec<V3> = SUBS.iter().map(|&(u, v)| geom::add(c[0], geom::add(geom::scale(geom::sub(c[1], c[0]), u), geom::scale(geom::sub(c[2], c[0]), v)))).filter(|m| on(rh_of(*m, origin, d), -close)).collect();
                    if part.is_empty() {
                        continue;
                    }
                    let m = geom::scale(part.iter().fold([0.0; 3], |s, p| geom::add(s, *p)), 1.0 / part.len() as f64);
                    any = true;
                    middles.push((angle(m), f as u32));
                    corners.extend(c.iter().filter(|q| on(rh_of(**q, origin, d), close)).map(|q| angle(*q)));
                }
                if any {
                    faces.push(f as u32);
                }
            }
        }
        if !middles.is_empty() {
            out.push(Alternative { region, faces, middles, corners });
        }
    }
    out
}

/// Corners whose blend doesn't turn all the way round (a chamfer broken by flats or a port: golden
/// sensor-lid's head, decision 225): two straight groups with an end that meets nothing, whose
/// lines cross a little past both ends, meet at that crossing, the sharp corner. "A little" is
/// 5% of the profile's size, as wide as a chamfer or round a designer puts on such a corner.
fn bridge_broken_corners(full: &[Turn], meet: &mut Meets, close: f64) {
    let line = |c: &Curve| -> Option<(P2, P2)> {
        match *c {
            Curve::Height(h) => Some(([0.0, h], [1.0, 0.0])),
            Curve::Radius(r) => Some(([r, 0.0], [0.0, 1.0])),
            Curve::Slant { h, u } => Some(([0.0, h], u)),
            Curve::Round { .. } => None,
        }
    };
    let dist = |a: P2, b: P2| (a[0] - b[0]).hypot(a[1] - b[1]);
    // The profile's extent: the box round every group's ends.
    let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    for t in full {
        for p in [t.lo, t.hi] {
            lo = [lo[0].min(p[0]), lo[1].min(p[1])];
            hi = [hi[0].max(p[0]), hi[1].max(p[1])];
        }
    }
    let size = dist(lo, hi);
    let reach = 0.05 * size;
    // Each group's ends that meet no other group.
    let met: Vec<P2> = meet.values().flatten().copied().collect();
    let hanging = |t: &Turn| -> Vec<P2> { [t.lo, t.hi].into_iter().filter(|e| !met.iter().any(|m| dist(*m, *e) <= 2.0 * close)).collect() };
    let mut add: Vec<((usize, usize), P2)> = Vec::new();
    for a in 0..full.len() {
        for b in a + 1..full.len() {
            if meet.contains_key(&(a, b)) || meet.contains_key(&(b, a)) {
                continue;
            }
            let (Some((pa, ua)), Some((pb, ub))) = (line(&full[a].curve), line(&full[b].curve)) else { continue };
            let det = ua[0] * ub[1] - ua[1] * ub[0];
            if det.abs() < 1e-6 {
                continue;
            }
            let t = ((pb[0] - pa[0]) * ub[1] - (pb[1] - pa[1]) * ub[0]) / det;
            let x = [pa[0] + t * ua[0], pa[1] + t * ua[1]];
            if x[0] < -close {
                continue;
            }
            let (ea, eb) = (hanging(&full[a]), hanging(&full[b]));
            let near = |ends: &[P2]| ends.iter().any(|e| dist(*e, x) <= reach && dist(*e, x) > close);
            // Past the end, not inside the group's own extent.
            let outside = |g: &Turn| {
                let (lo, hi) = (g.curve.param(g.lo, g.mid), g.curve.param(g.hi, g.mid));
                let px = g.curve.param(x, g.mid);
                px <= lo.min(hi) + close || px >= lo.max(hi) - close
            };
            if near(&ea) && near(&eb) && outside(&full[a]) && outside(&full[b]) {
                add.push(((a, b), x));
            }
        }
    }
    for (k, x) in add {
        meet.entry(k).or_default().push(x);
    }
}

/// The area a segment sweeps turning once about the axis (Pappus: 2π times the integral of the
/// radius along it).
pub(crate) fn turned_area(seg: &Seg) -> f64 {
    const N: usize = 32;
    let pts: Vec<P2> = (0..=N).map(|i| point_on(seg, i as f64 / N as f64)).collect();
    pts.windows(2).map(|w| if let [p, q] = w { std::f64::consts::PI * (p[0] + q[0]) * (p[0] - q[0]).hypot(p[1] - q[1]) } else { 0.0 }).sum()
}

/// The point a fraction `f` along a line or arc.
fn point_on(seg: &Seg, f: f64) -> P2 {
    match seg {
        Seg::Arc { c, r, a, b, ccw } => {
            let ta = (a[1] - c[1]).atan2(a[0] - c[0]);
            let t = ta + f * sweep(*c, *a, *b, *ccw);
            [c[0] + r * t.cos(), c[1] + r * t.sin()]
        }
        _ => {
            let (a, b) = (seg.start(), seg.end());
            [a[0] + f * (b[0] - a[0]), a[1] + f * (b[1] - a[1])]
        }
    }
}

/// The signed angle an arc from `a` to `b` about `c` turns through, counter-clockwise or not.
fn sweep(c: P2, a: P2, b: P2, ccw: bool) -> f64 {
    let tau = std::f64::consts::TAU;
    let s = (b[1] - c[1]).atan2(b[0] - c[0]) - (a[1] - c[1]).atan2(a[0] - c[0]);
    if ccw { s.rem_euclid(tau) } else { -(-s).rem_euclid(tau) }
}

/// The group's segment from `a` to `b`: a line, or the arc about its circle's centre (either
/// way round) whose middle is nearer the group's vertices.
fn segment(t: &Turn, a: P2, b: P2) -> Seg {
    match t.curve {
        Curve::Round { c, r } => {
            let gap = |ccw: bool| {
                let m = point_on(&Seg::Arc { c, r, a, b, ccw }, 0.5);
                t.points.iter().map(|p| (p[0] - m[0]).hypot(p[1] - m[1])).fold(f64::INFINITY, f64::min)
            };
            let ccw = gap(true) <= gap(false);
            Seg::Arc { c, r, a, b, ccw }
        }
        _ => Seg::Line { a, b },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Golden net-cup at two decimals: its slots end in the wall at 50, 0.0005 mm off the line.
    #[test]
    fn pieces_of_one_straight_wall_are_one_line() {
        let (foot, slot, top) = ([21.9984, 0.0], [28.89795, 50.0], [30.0025, 58.0]);
        let wall = || vec![Seg::Line { a: foot, b: slot }];
        let mut one = wall();
        push_on(&mut one, Seg::Line { a: slot, b: top }, true);
        assert!(matches!(one[..], [Seg::Line { a, b }] if a == foot && b == top), "{one:?}");
        // Another face's line, and an arc of the same face, go on as they are.
        let mut two = wall();
        push_on(&mut two, Seg::Line { a: slot, b: top }, false);
        push_on(&mut two, Seg::Arc { c: [0.0, 58.0], r: top[0], a: top, b: [0.0, 88.0025], ccw: true }, true);
        assert_eq!(two.len(), 3);
    }
    use crate::stl::Soup;

    /// A tube (radii `r0` < `r1`, height `h`, `n` facets round) with flat annular ends, about Z;
    /// with no bottom end unless `foot`, as a branch whose foot the part it stands on cuts away.
    fn tube(r0: f64, r1: f64, h: f64, n: usize, foot: bool) -> Soup {
        let mut soup = Soup::default();
        let at = |r: f64, i: usize, z: f64| {
            let t = std::f64::consts::TAU * i as f64 / n as f64;
            [r * t.cos(), r * t.sin(), z]
        };
        for i in 0..n {
            let j = (i + 1) % n;
            soup.triangles.push([at(r1, i, 0.0), at(r1, j, 0.0), at(r1, j, h)]);
            soup.triangles.push([at(r1, i, 0.0), at(r1, j, h), at(r1, i, h)]);
            soup.triangles.push([at(r0, j, 0.0), at(r0, i, 0.0), at(r0, j, h)]);
            soup.triangles.push([at(r0, j, h), at(r0, i, 0.0), at(r0, i, h)]);
            if foot {
                soup.triangles.push([at(r0, i, 0.0), at(r1, j, 0.0), at(r1, i, 0.0)]);
                soup.triangles.push([at(r0, i, 0.0), at(r0, j, 0.0), at(r1, j, 0.0)]);
            }
            soup.triangles.push([at(r0, i, h), at(r1, i, h), at(r1, j, h)]);
            soup.triangles.push([at(r0, i, h), at(r1, j, h), at(r0, j, h)]);
        }
        soup
    }

    /// A round pin with a half ball at its foot. Its last ring is as near to the ball's top as to its
    /// foot, so a hair either way decided which of them the profile ran to, and it was lost or not.
    #[test]
    fn a_half_ball_runs_to_its_own_pole() {
        for hair in [-1e-7, 0.0, 1e-7] {
            const N: usize = 48;
            let mut profile: Vec<P2> = (0..=12).map(|k| (std::f64::consts::FRAC_PI_2 * k as f64 / 12.0).sin_cos()).map(|(s, c)| [5.0 * s, 5.0 - 5.0 * c]).collect();
            profile[12][1] += hair;
            profile.extend([[5.0, 30.0], [0.0, 30.0]]);
            let at = |i: usize, p: P2| {
                let t = std::f64::consts::TAU * (i % N) as f64 / N as f64;
                [p[0] * t.cos(), p[0] * t.sin(), p[1]]
            };
            let mut soup = Soup::default();
            for w in profile.windows(2) {
                for i in 0..N {
                    if w[1][0] > 0.0 {
                        soup.triangles.push([at(i, w[0]), at(i + 1, w[1]), at(i, w[1])]);
                    }
                    if w[0][0] > 0.0 {
                        soup.triangles.push([at(i, w[0]), at(i + 1, w[0]), at(i + 1, w[1])]);
                    }
                }
            }
            let mesh = Mesh::weld(&soup, 1e-9);
            let model = crate::faces::faces(&mesh);
            let loops = half_profile(&mesh, &model, [0.0; 3], [0.0, 0.0, 1.0], 0.01).unwrap_or_else(|e| panic!("{hair}: {e}"));
            let lo = loops[0].segs.iter().flat_map(|s| [s.start()[1], s.end()[1]]).fold(f64::INFINITY, f64::min);
            assert!(loops.len() == 1 && lo.abs() < 1e-6, "{hair}: {loops:?}");
        }
    }

    #[test]
    fn a_tube_is_its_rectangle_exactly() {
        let mesh = Mesh::weld(&tube(3.0, 5.0, 12.0, 48, true), 1e-9);
        let model = crate::faces::faces(&mesh);
        let loops = half_profile(&mesh, &model, [0.0; 3], [0.0, 0.0, 1.0], 0.01).expect("a profile");
        assert_eq!(loops.len(), 1);
        let lp = &loops[0];
        assert_eq!(lp.segs.len(), 4, "{lp:?}");
        assert!((lp.area() - 24.0).abs() < 1e-6, "{}", lp.area());
        for s in &lp.segs {
            let p = s.start();
            assert!([3.0, 5.0].iter().any(|r| (p[0] - r).abs() < 1e-6) && [0.0, 12.0].iter().any(|h| (p[1] - h).abs() < 1e-6), "{p:?}");
        }
    }

    /// A tube flaring to a wider head at 45 degrees, with three lugs on its wall 90 degrees wide,
    /// each of its own height. A tooth 9 degrees wide on each goes on up to the flare.
    fn toothed_lugs() -> Mesh {
        const N: usize = 120;
        const Z: [f64; 5] = [0.0, 3.0, 3.5, 4.0, 6.0];
        let at = |i: usize, [r, z]: P2| {
            let t = std::f64::consts::TAU * (i % N) as f64 / N as f64;
            [r * t.cos(), r * t.sin(), z]
        };
        // The bands beside the wall that a step's lug fills, from the foot up; the fifth is the
        // corner under the flare.
        let filled = |i: usize| match i % 40 {
            0..3 => 5,
            3..30 => i % N / 40 + 1,
            _ => 0,
        };
        let band = |k: usize| if k < 4 { vec![[10.0, Z[k]], [13.0, Z[k]], [13.0, Z[k + 1]], [10.0, Z[k + 1]]] } else { vec![[10.0, 6.0], [13.0, 6.0], [13.0, 9.0]] };
        let mut soup = Soup::default();
        for i in 0..N {
            let n = filled(i);
            let mut way = vec![([8.0, 0.0], [10.0, 0.0]), ([13.0, 9.0], [16.0, 12.0]), ([16.0, 12.0], [16.0, 20.0]), ([16.0, 20.0], [8.0, 20.0]), ([8.0, 20.0], [8.0, 0.0])];
            way.extend((0..5).filter(|&k| k >= n).map(|k| if k < 4 { ([10.0, Z[k]], [10.0, Z[k + 1]]) } else { ([10.0, 6.0], [13.0, 9.0]) }));
            way.extend((0..n).map(|k| (band(k)[1], band(k)[2])));
            if n > 0 {
                way.push(([10.0, 0.0], [13.0, 0.0]));
            }
            if (1..5).contains(&n) {
                way.push(([13.0, Z[n]], [10.0, Z[n]]));
            }
            for (a, b) in way {
                soup.triangles.extend([[at(i, a), at(i + 1, a), at(i + 1, b)], [at(i, a), at(i + 1, b), at(i, b)]]);
            }
            // The lug's side where this step has more of it than the one before, or less.
            let m = filled(i + N - 1);
            for k in m.min(n)..m.max(n) {
                let c: Vec<V3> = band(k).into_iter().map(|q| at(i, q)).collect();
                soup.triangles.extend((1..c.len() - 1).map(|j| if n > m { [c[0], c[j], c[j + 1]] } else { [c[0], c[j + 1], c[j]] }));
            }
        }
        Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_lug_that_reaches_a_whole_cone_with_a_tooth_is_a_path_beside_the_profile() {
        let mesh = toothed_lugs();
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (loops, others) = half_profile_and_alternatives(&mesh, &crate::faces::faces(&mesh), [0.0; 3], [0.0, 0.0, 1.0], 0.01).expect("a profile");
        // The profile is the tube's and the head's; the lugs' path goes round what they fill of it.
        assert!(loops.len() == 1 && (loops[0].area() - 106.0).abs() < 1e-3, "{loops:?}");
        assert_eq!(others.len(), 1, "{others:?}");
        assert!((others[0].region.area() - 22.5).abs() < 1e-3, "{:?}", others[0].region);
    }

    #[test]
    fn a_tube_of_16_facets_turns_all_the_way_round() {
        // Only 16 of the 36 bins have a corner in them.
        let mesh = Mesh::weld(&tube(3.0, 5.0, 12.0, 16, true), 1e-9);
        let loops = half_profile(&mesh, &crate::faces::faces(&mesh), [0.0; 3], [0.0, 0.0, 1.0], 0.01).expect("a profile");
        assert_eq!(loops.len(), 1);
        assert!(loops[0].segs.len() == 4 && (loops[0].area() - 24.0).abs() < 1e-6, "{loops:?}");
    }

    #[test]
    fn a_triangle_counts_for_what_it_covers() {
        // A third of the way up from the side at 0, and from the corner at 0.
        assert!((below([0.0, 0.0, 3.0], 1.0) - 5.0 / 9.0).abs() < 1e-12 && (below([3.0, 0.0, 3.0], 1.0) - 1.0 / 9.0).abs() < 1e-12);
        assert!(below([1.0, 2.0, 3.0], 1.0) == 0.0 && below([1.0, 2.0, 3.0], 3.0) == 1.0);
        // The ring between radii 2 and 5 of a flat square 20 wide, in two triangles.
        let c = [[-10.0, -10.0], [10.0, -10.0], [10.0, 10.0], [-10.0, 10.0]];
        let mut flat = turn(Curve::Height(0.0), [0.0; 2], [10.0, 0.0]);
        flat.triangles = vec![([c[0], c[1], c[2]], 200.0), ([c[0], c[2], c[3]], 200.0)];
        assert!((flat.between(2.0, 5.0) - 21.0 * std::f64::consts::PI).abs() < 1e-9 && (flat.between(0.0, 20.0) - 400.0).abs() < 1e-9);
    }

    /// A turned ring about Z with a groove round it, and three stops 3° wide that fill the groove
    /// out to its lower rim (radius 13.8). The groove's upper side slopes on to radius 16, and its
    /// triangles run all the way, past where the stops end.
    fn stopped_groove() -> Mesh {
        const N: usize = 120;
        let at = |i: usize, [r, z]: P2| {
            let t = std::f64::consts::TAU * (i % N) as f64 / N as f64;
            [r * t.cos(), r * t.sin(), z]
        };
        let stop = |i: usize| i.is_multiple_of(40);
        let (rim, low, high, end, top) = ([13.8, 3.0], [12.0, 4.8], [12.0, 8.0], [13.8, 9.8], [16.0, 12.0]);
        let mut soup = Soup::default();
        for i in 0..N {
            let mut quad = |a: P2, b: P2| soup.triangles.extend([[at(i, a), at(i + 1, a), at(i + 1, b)], [at(i, a), at(i + 1, b), at(i, b)]]);
            for (a, b) in [([10.0, 0.0], [13.8, 0.0]), ([13.8, 0.0], rim), (top, [16.0, 20.0]), ([16.0, 20.0], [10.0, 20.0]), ([10.0, 20.0], [10.0, 0.0])] {
                quad(a, b);
            }
            if stop(i) {
                quad(rim, end);
                quad(end, top);
                let side = |k: usize| [rim, low, high, end].map(|q| at(k, q));
                let ([a, b, c, d], [e, f, g, h]) = (side(i), side(i + 1));
                soup.triangles.extend([[a, c, b], [a, d, c], [e, f, g], [e, g, h]]);
                continue;
            }
            quad(rim, low);
            quad(low, high);
            // Beside a stop the slope has the stop's corner on its side: three triangles from it.
            let (p, q, r, s) = (at(i, high), at(i + 1, high), at(i + 1, top), at(i, top));
            if stop(i + N - 1) {
                let m = at(i, end);
                soup.triangles.extend([[m, p, q], [m, q, r], [m, r, s]]);
            } else if stop(i + 1) {
                let m = at(i + 1, end);
                soup.triangles.extend([[m, r, s], [m, s, p], [m, p, q]]);
            } else {
                soup.triangles.extend([[p, q, r], [p, r, s]]);
            }
        }
        Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn stops_in_a_groove_are_a_path_beside_the_profile() {
        let mesh = stopped_groove();
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (loops, others) = half_profile_and_alternatives(&mesh, &crate::faces::faces(&mesh), [0.0; 3], [0.0, 0.0, 1.0], 0.05).expect("a profile");
        // The profile is the ring's, groove and all; the stops fill the groove's 9 mm2.
        assert!(loops.len() == 1 && (loops[0].area() - 87.02).abs() < 1e-3, "{loops:?}");
        assert_eq!(others.len(), 1, "{others:?}");
        assert!((others[0].region.area() - 9.0).abs() < 1e-3, "{:?}", others[0].region);
        // They stand at 0, 120 and 240 degrees, 3 degrees wide each.
        let mut at: Vec<i64> = others[0].corners.iter().map(|a| a.to_degrees().rem_euclid(360.0).round() as i64 % 360).collect();
        at.sort_unstable();
        at.dedup();
        assert_eq!(at, [0, 3, 120, 123, 240, 243]);
    }

    #[test]
    fn a_branch_without_its_foot_closes_at_the_root() {
        let mesh = Mesh::weld(&tube(3.0, 5.0, 12.0, 48, false), 1e-9);
        let model = crate::faces::faces(&mesh);
        // The walls end where they meet nothing: no profile closes without a root.
        assert!(half_profile(&mesh, &model, [0.0; 3], [0.0, 0.0, 1.0], 0.01).is_err());
        let loops = branch_profile(&mesh, &model, [0.0; 3], [0.0, 0.0, 1.0], 0.01, -5.0).expect("a profile");
        assert_eq!(loops.len(), 1);
        let lp = &loops[0];
        assert_eq!(lp.segs.len(), 4, "{lp:?}");
        // Both walls run down to the root, and a line joins them across it.
        assert!((lp.area() - 2.0 * 17.0).abs() < 1e-6, "{}", lp.area());
        assert!(lp.segs.iter().any(|s| (s.start()[1] + 5.0).abs() < 1e-9 && (s.end()[1] + 5.0).abs() < 1e-9), "{lp:?}");
    }

    #[test]
    fn a_cone_that_runs_down_to_the_root_ends_there() {
        // A spigot with a bore of radius 3, 5 outside, flaring to 7 where it meets its tube at 0.
        let rh = [[7.0, 0.0], [5.0, 2.0], [5.0, 12.0], [3.0, 12.0], [3.0, 0.0]];
        let at = |p: [f64; 2], i: usize| {
            let t = std::f64::consts::TAU * (i % 48) as f64 / 48.0;
            [p[0] * t.cos(), p[0] * t.sin(), p[1]]
        };
        let mut soup = Soup::default();
        for (w, i) in rh.windows(2).flat_map(|w| (0..48).map(move |i| (w, i))) {
            soup.triangles.extend([[at(w[0], i), at(w[0], i + 1), at(w[1], i + 1)], [at(w[0], i), at(w[1], i + 1), at(w[1], i)]]);
        }
        let mesh = Mesh::weld(&soup, 1e-9);
        let model = crate::faces::faces(&mesh);
        let loops = standing_profile(&mesh, &model, [0.0; 3], [0.0, 0.0, 1.0], 0.01, 0.0).expect("a profile");
        assert_eq!(loops.len(), 1);
        assert_eq!(loops[0].segs.len(), 5, "{loops:?}");
        assert!((loops[0].area() - 26.0).abs() < 1e-4, "{}", loops[0].area());
    }

    #[test]
    fn a_cone_reaches_a_height_off_the_axis_only() {
        // Through the axis at height 10, widening downwards at 45 degrees.
        let cone = Curve::Slant { h: 10.0, u: [0.5f64.sqrt(), -(0.5f64.sqrt())] };
        let p = cone.at_height(4.0).expect("off the axis");
        assert!((p[0] - 6.0).abs() < 1e-9 && (p[1] - 4.0).abs() < 1e-9, "{p:?}");
        assert!(cone.at_height(12.0).is_none());
        assert!(Curve::Height(3.0).at_height(3.0).is_none());
    }

    fn turn(curve: Curve, lo: P2, hi: P2) -> Turn {
        Turn { curve, faces: Vec::new(), points: vec![lo, hi], triangles: Vec::new(), mid: [0.5 * (lo[0] + hi[0]), 0.5 * (lo[1] + hi[1])], lo, hi }
    }

    #[test]
    fn a_corner_whose_chamfer_is_broken_is_bridged() {
        // A head: its side at radius 32 up to 38.5, its top at height 40 out to 30.5; the 1.5 mm
        // chamfer between them doesn't turn all the way round, so they never meet.
        let side = turn(Curve::Radius(32.0), [32.0, 14.0], [32.0, 38.5]);
        let top = turn(Curve::Height(40.0), [12.0, 40.0], [30.5, 40.0]);
        let base = turn(Curve::Height(14.0), [27.3, 14.0], [32.0, 14.0]);
        let mut meet: Meets = HashMap::new();
        meet.insert((0, 2), vec![[32.0, 14.0]]);
        bridge_broken_corners(&[side, top, base], &mut meet, 0.01);
        let at = meet.get(&(0, 1)).expect("the side and the top meet");
        assert!((at[0][0] - 32.0).abs() < 1e-9 && (at[0][1] - 40.0).abs() < 1e-9, "{at:?}");
        // The side and the base already meet: nothing more is added between them.
        assert_eq!(meet.get(&(0, 2)).map(Vec::len), Some(1));
    }

    #[test]
    fn far_apart_ends_are_not_bridged() {
        let side = turn(Curve::Radius(32.0), [32.0, 14.0], [32.0, 30.0]);
        let top = turn(Curve::Height(40.0), [12.0, 40.0], [20.0, 40.0]);
        let mut meet: Meets = HashMap::new();
        bridge_broken_corners(&[side, top], &mut meet, 0.01);
        assert!(meet.is_empty());
    }
}
