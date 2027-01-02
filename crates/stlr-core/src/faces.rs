//! The STL as faces (E1, WP1.1): each face a connected set of triangles on one analytic surface
//! (plane, cylinder, cone, sphere or torus), or freeform. The mesh is split at sharp edges into
//! smooth patches (runs of faces meeting tangentially); each is split into faces by growing them
//! from seeds while every vertex stays within ε of a fitted surface, the simplest that fits.

pub mod rounds;
mod drafts;
mod rough;
mod slopes;

use std::collections::{HashMap, HashSet, VecDeque};

use crate::fit3d::{self, Chord, Facet, Sample};
use crate::geom::{self, V3};
use crate::mesh::Mesh;
use crate::surface::Surface;

#[derive(Debug, Clone)]
pub struct Face {
    /// `None`: freeform (no analytic surface fits).
    pub surface: Option<Surface>,
    pub triangles: Vec<u32>,
    pub area: f64,
}

impl Face {
    pub fn kind(&self) -> &'static str {
        match self.surface {
            None => "freeform",
            Some(Surface::Plane { .. }) => "plane",
            Some(Surface::Cylinder { .. }) => "cylinder",
            Some(Surface::Cone { .. }) => "cone",
            Some(Surface::Sphere { .. }) => "sphere",
            Some(Surface::Torus { .. }) => "torus",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeKind {
    /// The faces meet within 2° of tangent.
    Tangent,
    /// Material on the inside of the bend (an outside corner).
    Convex,
    /// Material on the outside of the bend (an inside corner).
    Concave,
}

/// Where two faces meet: one chain of mesh edges between them.
#[derive(Debug, Clone)]
pub struct Edge {
    pub faces: [u32; 2],
    /// The chain's points, in order (closed when the first and last are the same).
    pub polyline: Vec<V3>,
    pub kind: EdgeKind,
    /// The mean angle between the faces' facet normals across the chain.
    pub angle_deg: f64,
}

/// The exact curve of a boundary run, where its two faces' surfaces meet (DESIGN.md §4.1).
#[derive(Debug, Clone, PartialEq)]
pub enum EdgeCurve {
    /// A straight run: its ends, on the line where the two surfaces meet.
    Line { a: V3, b: V3 },
    /// A run on a circle (a plane square to a cylinder's, cone's or sphere's axis).
    Circle { centre: V3, axis: V3, radius: f64 },
    /// No closed form: the run's own points are its curve.
    Fitted,
}

/// One run of a face's boundary along one neighbouring face, in the loop's order.
#[derive(Debug, Clone)]
pub struct BoundaryEdge {
    /// The face on the other side (`u32::MAX`: an open edge of the mesh).
    pub other: u32,
    /// Its points in order (a run that is the whole loop repeats its first point last).
    pub points: Vec<V3>,
    pub kind: EdgeKind,
    pub curve: EdgeCurve,
}

/// A closed boundary of a face: its runs in order, anticlockwise round the face seen from
/// outside the part (a loop round a hole in the face goes clockwise).
#[derive(Debug, Clone)]
pub struct BoundaryLoop {
    pub edges: Vec<BoundaryEdge>,
    /// The face's outer boundary (for a plane, its largest loop with material inside); else a
    /// loop round a hole in the face.
    pub outer: bool,
}

/// A point where three or more faces meet.
#[derive(Debug, Clone)]
pub struct Corner {
    pub point: V3,
    pub faces: Vec<u32>,
}

#[derive(Debug, Clone, Default)]
pub struct FaceModel {
    pub faces: Vec<Face>,
    /// The face of each triangle.
    pub of: Vec<u32>,
    pub edges: Vec<Edge>,
    pub corners: Vec<Corner>,
    /// Each face's boundary loops (M1a), the outer one first.
    pub loops: Vec<Vec<BoundaryLoop>>,
    /// False when the work budget ran out ([`faces_within`]): some curved patches are left whole
    /// as freeform faces.
    pub complete: bool,
    /// The rounds only their rolling ball shows: faces without a surface (decision 9-p17.6).
    pub rounds: Vec<rounds::Round>,
}

impl FaceModel {
    /// How many faces of each kind, sorted by kind.
    pub fn counts(&self) -> Vec<(&'static str, usize)> {
        let mut m: HashMap<&'static str, usize> = HashMap::new();
        for f in &self.faces {
            *m.entry(f.kind()).or_default() += 1;
        }
        let mut v: Vec<_> = m.into_iter().collect();
        v.sort();
        v
    }
}

/// How far a vertex may be from its face's surface: float32 noise passes, a real change of
/// surface does not.
pub fn eps(mesh: &Mesh) -> f64 {
    let s = mesh.stats();
    (2e-5 * geom::norm(geom::sub(s.bbox_max, s.bbox_min))).max(1e-4).max(mesh.off)
}

/// The vertices fitted at most: a big face's fit uses an even sample of them (every vertex is
/// still checked against the result).
const FIT_POINTS: usize = 1500;
/// The vertices a seed's neighbourhood gathers before the first fit.
const SEED_POINTS: usize = 24;

/// Some triangles' vertices, and an even sample of them, of the facets and of the facets' edges for
/// fitting.
struct Taken {
    pts: Vec<V3>,
    points: Vec<V3>,
    facets: Vec<Facet>,
    chords: Vec<Chord>,
}

impl Taken {
    fn sample(&self) -> Sample<'_> {
        Sample { points: &self.points, facets: &self.facets, chords: &self.chords }
    }

    /// Whether `s` goes through every vertex.
    fn through(&self, s: &Surface, eps: f64) -> bool {
        fit3d::max_residual(s, &self.pts) <= eps
    }
}

struct Ctx<'a> {
    mesh: &'a Mesh,
    /// The axes of the surfaces of revolution found so far (a point on each and its direction).
    axes: std::cell::RefCell<Vec<(V3, V3)>>,
    neighbours: Vec<[Option<u32>; 3]>,
    facets: Vec<Option<Facet>>,
    eps: f64,
    /// Pairs of faces `merge` found not to be one surface, each a fingerprint of both faces as
    /// they were: a later `merge` meets those left unchanged again (#11).
    apart: std::cell::RefCell<HashSet<u64>>,
}

impl<'a> Ctx<'a> {
    fn new(mesh: &'a Mesh) -> Self {
        Ctx {
            mesh,
            axes: std::cell::RefCell::new(Vec::new()),
            neighbours: mesh.neighbours(),
            facets: (0..mesh.triangles.len())
                .map(|t| {
                    let (n, a) = mesh.normal_area(t)?;
                    let c = mesh.corners(t)?;
                    Some((geom::scale(geom::add(geom::add(c[0], c[1]), c[2]), 1.0 / 3.0), n, a))
                })
                .collect(),
            eps: eps(mesh),
            apart: std::cell::RefCell::new(HashSet::new()),
        }
    }

    fn vertices(&self, tris: &[u32]) -> Vec<V3> {
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for &t in tris {
            for &v in self.mesh.triangles.get(t as usize).map(|t| t.as_slice()).unwrap_or(&[]) {
                if seen.insert(v)
                    && let Some(p) = self.mesh.vertices.get(v as usize)
                {
                    out.push(*p);
                }
            }
        }
        out
    }

    /// The vertices of `tris`, and what of them is fitted.
    fn take(&self, tris: &[u32]) -> Taken {
        let pts = self.vertices(tris);
        let step = pts.len().div_ceil(FIT_POINTS).max(1);
        let points: Vec<V3> = pts.iter().step_by(step).copied().collect();
        let tstep = tris.len().div_ceil(FIT_POINTS).max(1);
        let some = || tris.iter().step_by(tstep).map(|&t| t as usize);
        let facets: Vec<Facet> = some().filter_map(|t| self.facets.get(t).copied().flatten()).collect();
        let chords: Vec<Chord> = some().filter_map(|t| self.mesh.corners(t)).flat_map(|c| [fit3d::chord(c[0], c[1]), fit3d::chord(c[1], c[2]), fit3d::chord(c[2], c[0])]).collect();
        Taken { pts, points, facets, chords }
    }

    /// Surfaces of revolution about the axes found so far, through every vertex of `tris`.
    fn about_axes(&self, tris: &[u32]) -> Vec<Surface> {
        let taken = self.take(tris);
        let s = taken.sample();
        // Only axes the facets' normal lines pass near (every normal line of a surface of
        // revolution crosses its axis): the rest are not this face's, and each try refines a fit.
        let (lo, hi) = geom::bounds(s.points.iter().copied()).unwrap_or(([0.0; 3], [0.0; 3]));
        let reach = 0.5 * geom::norm(geom::sub(hi, lo)) + 10.0 * self.eps;
        // The median over facets whose normals are not nearly parallel to the axis (those lie
        // the radius away from it, as on the flat top of a torus or a shallow cone, and in a mean
        // they dropped the right axis: the user's HYDRO_5 split into 397 faces; decision 132).
        let near = |p: V3, a: V3| {
            let mut d: Vec<f64> = s.facets.iter().filter(|(_, nn, _)| geom::dot(*nn, a).abs() < 0.95).map(|(c, nn, _)| lines_apart(*c, *nn, p, a)).collect();
            if d.is_empty() {
                return true;
            }
            d.sort_by(f64::total_cmp);
            d[d.len() / 2] <= reach
        };
        // Near copies of one axis (each fitted on a few facets of the same face) refine to the
        // same surface: only the first is tried, of those parallel within 0.6° and within 10 ε
        // of each other beside these facets (#11).
        let mid = geom::scale(geom::add(lo, hi), 0.5);
        let beside = |p: V3, a: V3| geom::add(p, geom::scale(a, geom::dot(geom::sub(mid, p), a)));
        let mut axes: Vec<(V3, V3)> = Vec::new();
        for (p, a) in self.axes.borrow().iter().copied().filter(|(p, a)| near(*p, *a)) {
            let copy = |(q, b): &(V3, V3)| geom::dot(a, *b).abs() > COPY_DOT && geom::norm(geom::sub(beside(p, a), beside(*q, *b))) <= COPY_EPS * self.eps;
            if !axes.iter().any(copy) {
                axes.push((p, a));
            }
        }
        axes.iter()
            .flat_map(|(p, a)| fit3d::about_axis(&s, *p, *a, self.eps))
            .map(|(s, _)| s)
            .filter(|s| taken.through(s, self.eps))
            .collect()
    }

    /// Remembers `s`'s axis when it has one not known yet.
    fn note_axis(&self, s: &Surface) {
        let axis = match s {
            Surface::Cylinder { origin, axis, .. } => (*origin, *axis),
            Surface::Cone { apex, axis, .. } => (*apex, *axis),
            Surface::Torus { centre, axis, .. } => (*centre, *axis),
            Surface::Sphere { .. } | Surface::Plane { .. } => return,
        };
        let mut axes = self.axes.borrow_mut();
        let same = |(p, a): &(V3, V3)| {
            let d = geom::sub(axis.0, *p);
            geom::dot(*a, axis.1).abs() > 1.0 - 1e-9 && geom::norm(geom::sub(d, geom::scale(*a, geom::dot(d, *a)))) <= self.eps
        };
        if !axes.iter().any(same) && axes.len() < 64 {
            axes.push(axis);
        }
    }

    /// The simplest surface through every vertex of `tris`.
    fn fit(&self, tris: &[u32]) -> Option<Surface> {
        self.candidates(tris).into_iter().next()
    }

    /// Every kind of surface through every vertex of `tris`, simplest first.
    fn candidates(&self, tris: &[u32]) -> Vec<Surface> {
        let taken = self.take(tris);
        fit3d::candidates(&taken.sample(), self.eps).into_iter().map(|(s, _)| s).filter(|s| taken.through(s, self.eps)).collect()
    }

    /// `like`'s kind refitted through every vertex of `tris`: first polished from `like` itself,
    /// and only if that misses, fitted from scratch.
    fn refit(&self, like: &Surface, tris: &[u32]) -> Option<Surface> {
        let taken = self.take(tris);
        let s = taken.sample();
        let polished = fit3d::polish(like, s.points);
        if taken.through(&polished, self.eps) && s.judge(&polished, self.eps).is_some() {
            return Some(polished);
        }
        let (again, _) = fit3d::refit(like, &s, self.eps)?;
        taken.through(&again, self.eps).then_some(again)
    }

    /// Whether facet `t` is on `s`: its corners are, and it runs along it.
    fn on(&self, s: &Surface, t: u32) -> bool {
        self.mesh.corners(t as usize).is_some_and(|c| c.iter().all(|p| s.distance(*p) <= self.eps)) && self.along(s, t)
    }

    /// How far facet `t`'s flat lies from `s`, at most: at its middle and at its edges' middles. Its
    /// middle alone depends on how a wall's strip is cut into triangles, not only on how wide it is
    /// (decision 129-p14.1).
    fn depth(&self, s: &Surface, t: u32) -> f64 {
        let Some([a, b, c]) = self.mesh.corners(t as usize) else { return 0.0 };
        let mean = |ps: &[V3]| geom::scale(ps.iter().fold([0.0; 3], |m, p| geom::add(m, *p)), 1.0 / ps.len() as f64);
        [mean(&[a, b, c]), mean(&[a, b]), mean(&[b, c]), mean(&[c, a])].iter().map(|p| s.distance(*p)).fold(0.0, f64::max)
    }

    /// Whether each edge of facet `t` is a short chord of `s` ([`fit3d::CHORD_SAG`]).
    fn along(&self, s: &Surface, t: u32) -> bool {
        self.mesh.corners(t as usize).is_some_and(|c| {
            let chords = [fit3d::chord(c[0], c[1]), fit3d::chord(c[1], c[2]), fit3d::chord(c[2], c[0])];
            Sample { points: &[], facets: &[], chords: &chords }.judge(s, self.eps).is_some()
        })
    }
}

/// How far apart two lines are (each a point and a unit direction).
fn lines_apart(p: V3, u: V3, q: V3, v: V3) -> f64 {
    let w = geom::sub(q, p);
    let n = geom::cross(u, v);
    let nn = geom::norm(n);
    if nn < 1e-9 {
        // Parallel: the distance from q to the first line.
        return geom::norm(geom::sub(w, geom::scale(u, geom::dot(w, u))));
    }
    geom::dot(w, n).abs() / nn
}

/// The faces of `mesh`.
pub fn faces(mesh: &Mesh) -> FaceModel {
    faces_within(mesh, u64::MAX)
}

/// The fitting work between two looks at the time, in residuals: under a second.
const ASK_EVERY: u64 = 1_000_000;

/// [`faces`] with a work budget, in residual evaluations of the fits ([`fit3d::work`]): once it is
/// spent, the curved patches not yet split are left as freeform faces and `FaceModel::complete`
/// is false. A plugin has a fixed fuel allowance, and a run that spends it fails outright. The same
/// happens when the caller's time is up ([`crate::time_up`]).
pub fn faces_within(mesh: &Mesh, budget: u64) -> FaceModel {
    let start = fit3d::work();
    let (asked, late) = (std::cell::Cell::new(None), std::cell::Cell::new(false));
    let spent = || {
        let work = fit3d::work();
        if !late.get() && asked.get().is_none_or(|a| work.saturating_sub(a) >= ASK_EVERY) {
            asked.set(Some(work));
            late.set(crate::time_up::is_up(crate::time_up::Stage::Faces));
        }
        late.get() || work.saturating_sub(start) > budget
    };
    let ctx = Ctx::new(mesh);
    let mut model = FaceModel { of: vec![u32::MAX; mesh.triangles.len()], complete: true, ..FaceModel::default() };
    // Largest first: their axes are then known when the small patches round them are fitted
    // (golden pocket-floor-and-rim's rim chamfer turns round the pocket's R5 corners on cones about
    // the corners' axes; fitted first, its 12-facet pieces took tilted cylinders).
    let mut patches = smooth_patches(&ctx);
    patches.sort_by_key(|p| std::cmp::Reverse(p.len()));
    for members in patches {
        if members.is_empty() {
            continue;
        }
        if spent() {
            model.complete = false;
            push(&mut model, &ctx, None, members);
            continue;
        }
        match one_surface(&ctx, &members) {
            Some(s) => push(&mut model, &ctx, Some(s), members),
            None => match slopes::divided(&ctx, &members) {
                Some(faces) => faces.into_iter().for_each(|(s, tris)| push(&mut model, &ctx, Some(s), tris)),
                None => grow_patch(&ctx, &members, &mut model, &spent),
            },
        }
    }
    if spent() {
        // The tidying passes refit too: skipped, with what was found so far reported as is.
        model.complete = false;
        edges_and_corners(&ctx, &mut model);
        boundary_loops(&ctx, &mut model);
        return model;
    }
    merge(&ctx, &mut model);
    let loose = true_rounds(&ctx, &mut model);
    absorb(&ctx, &mut model);
    // What no neighbour took of them is a face of its own.
    for t in loose {
        let f = &mut model.faces[model.of[t as usize] as usize];
        if f.surface.is_none() {
            f.surface = ctx.fit(&f.triangles);
        }
    }
    // Again while any goes: one can lie among others that go first (decision 129-p17.1).
    for _ in 0..4 {
        if !swallow(&ctx, &mut model) {
            break;
        }
    }
    merge(&ctx, &mut model);
    // Once each torus is whole: its wide facets start as flat faces, and `swallow` hands them over.
    give_back(&ctx, &mut model);
    two_rows(&ctx, &mut model);
    merge(&ctx, &mut model);
    simplify(&ctx, &mut model);
    merge(&ctx, &mut model);
    if alike_pieces(&ctx, &mut model) {
        swallow(&ctx, &mut model);
    }
    drafts::drafted(&ctx, &mut model);
    model.rounds = rounds::rolling(&ctx, &mut model);
    edges_and_corners(&ctx, &mut model);
    if rough::join(&ctx, &mut model) {
        model.edges.clear();
        edges_and_corners(&ctx, &mut model);
    }
    boundary_loops(&ctx, &mut model);
    model
}

/// The model of a mesh whose faces are known: for tests of what is read from the faces.
#[cfg(test)]
pub(crate) fn known_faces(mesh: &Mesh, faces: Vec<(Surface, Vec<u32>)>) -> FaceModel {
    let ctx = Ctx::new(mesh);
    let mut model = FaceModel { of: vec![u32::MAX; mesh.triangles.len()], complete: true, ..FaceModel::default() };
    for (surface, triangles) in faces {
        push(&mut model, &ctx, Some(surface), triangles);
    }
    edges_and_corners(&ctx, &mut model);
    boundary_loops(&ctx, &mut model);
    model
}

/// The angle between two faces' own surfaces along the mesh edge from `p` to `q`: at its middle, or
/// the mean of its two ends', whichever is less. A point off a face's surface reads as a bend where
/// there is none: the middle lies inside a curve the edge is a chord of, by more the coarser the
/// mesh, and the ends can stray where a face's boundary does (decision 129-p12.1). A face with no
/// surface has its `facets` normal.
fn angle_between(mesh: &Mesh, model: &FaceModel, (p, q): (u32, u32), faces: (u32, u32), facets: (V3, V3)) -> f64 {
    let (Some(&p), Some(&q)) = (mesh.vertices.get(p as usize), mesh.vertices.get(q as usize)) else { return 90.0 };
    let at = |point: V3| {
        let normal = |f: u32, facet: V3| model.faces.get(f as usize).and_then(|f| f.surface.as_ref()).and_then(|s| s.normal(point)).unwrap_or(facet);
        geom::dot(normal(faces.0, facets.0), normal(faces.1, facets.1)).abs().clamp(-1.0, 1.0).acos().to_degrees()
    };
    at(geom::scale(geom::add(p, q), 0.5)).min(0.5 * (at(p) + at(q)))
}

/// The angle across the mesh edge `k` of triangle `t` (to its neighbour `u`) between the faces'
/// own surfaces, and whether the bend is convex (read as `edges_and_corners` reads it).
fn bend(ctx: &Ctx, model: &FaceModel, t: usize, k: usize, u: u32) -> Option<(f64, bool)> {
    let mesh = ctx.mesh;
    let ids = mesh.triangles.get(t)?;
    let (p, q) = (ids[k], ids[(k + 1) % 3]);
    let nt = ctx.facets.get(t).copied().flatten()?;
    let nu = ctx.facets.get(u as usize).copied().flatten()?;
    let (a, b) = (*model.of.get(t)?, *model.of.get(u as usize)?);
    let angle = angle_between(mesh, model, (p, q), (a, b), (nt.1, nu.1));
    let angle = if geom::dot(nt.1, nu.1) < 0.0 { 180.0 - angle } else { angle };
    let far = mesh.triangles.get(u as usize).and_then(|w| w.iter().copied().find(|v| *v != p && *v != q));
    let convex = match (far.and_then(|v| mesh.vertices.get(v as usize)), mesh.vertices.get(p as usize)) {
        (Some(w), Some(pp)) => geom::dot(geom::sub(*w, *pp), nt.1) < 0.0,
        _ => true,
    };
    Some((angle, convex))
}

/// A boundary half-edge of a face: from, to, the face on the other side, angle, convex.
type Half = (u32, u32, u32, f64, bool);

/// Each face's boundary loops (M1a, DESIGN.md §4.1): the mesh edges between the face and
/// another (or none), directed as the face's triangles run, chained into closed loops and split
/// into runs, one per neighbouring face, each with its kind and exact curve.
fn boundary_loops(ctx: &Ctx, model: &mut FaceModel) {
    let mesh = ctx.mesh;
    let mut halves: Vec<Vec<Half>> = vec![Vec::new(); model.faces.len()];
    for (t, ids) in mesh.triangles.iter().enumerate() {
        let Some(&f) = model.of.get(t) else { continue };
        if f == u32::MAX {
            continue;
        }
        for k in 0..3 {
            let u = ctx.neighbours.get(t).and_then(|n| n[k]);
            let other = u.and_then(|u| model.of.get(u as usize).copied()).unwrap_or(u32::MAX);
            if other == f {
                continue;
            }
            let (angle, convex) = u.and_then(|u| bend(ctx, model, t, k, u)).unwrap_or((90.0, true));
            if let Some(list) = halves.get_mut(f as usize) {
                list.push((ids[k], ids[(k + 1) % 3], other, angle, convex));
            }
        }
    }
    let point = |v: u32| mesh.vertices.get(v as usize).copied().unwrap_or([0.0; 3]);
    let mut all = Vec::with_capacity(model.faces.len());
    for (f, list) in halves.iter().enumerate() {
        let mut from: HashMap<u32, Vec<usize>> = HashMap::new();
        for (i, h) in list.iter().enumerate() {
            from.entry(h.0).or_default().push(i);
        }
        let mut used = vec![false; list.len()];
        let mut loops: Vec<BoundaryLoop> = Vec::new();
        for start in 0..list.len() {
            if used[start] {
                continue;
            }
            // Follow the half-edges round to where the loop started.
            let mut chain = vec![start];
            used[start] = true;
            let mut at = list[start].1;
            while at != list[start].0 {
                let Some(&next) = from.get(&at).and_then(|v| v.iter().find(|&&i| !used[i])) else { break };
                used[next] = true;
                chain.push(next);
                at = list[next].1;
            }
            // Runs, one per neighbouring face, starting where the neighbour changes.
            let n = chain.len();
            let shift = (0..n).find(|&i| list[chain[i]].2 != list[chain[(i + n - 1) % n]].2).unwrap_or(0);
            chain.rotate_left(shift);
            let mut edges: Vec<BoundaryEdge> = Vec::new();
            let mut i = 0;
            while i < n {
                let other = list[chain[i]].2;
                let mut j = i;
                let (mut angle, mut convex, mut count) = (0.0, 0usize, 0usize);
                let mut points = vec![point(list[chain[i]].0)];
                while j < n && list[chain[j]].2 == other {
                    let h = list[chain[j]];
                    points.push(point(h.1));
                    angle += h.3;
                    convex += usize::from(h.4);
                    count += 1;
                    j += 1;
                }
                let angle = angle / count.max(1) as f64;
                let kind = if angle < 2.0 {
                    EdgeKind::Tangent
                } else if 2 * convex >= count {
                    EdgeKind::Convex
                } else {
                    EdgeKind::Concave
                };
                let surfaces = (model.faces.get(f).and_then(|x| x.surface.as_ref()), model.faces.get(other as usize).and_then(|x| x.surface.as_ref()));
                let curve = match surfaces {
                    (Some(a), Some(b)) => edge_curve(a, b, &points),
                    _ => EdgeCurve::Fitted,
                };
                edges.push(BoundaryEdge { other, points, kind, curve });
                i = j;
            }
            // Outer or inner, from the area the loop turns round the face's outward normal.
            let normal = model.faces.get(f).map(|x| outward(ctx, &x.triangles)).unwrap_or([0.0; 3]);
            let pts: Vec<V3> = edges.iter().flat_map(|e| e.points[..e.points.len().saturating_sub(1)].iter().copied()).collect();
            let mut area = [0.0; 3];
            for k in 0..pts.len() {
                area = geom::add(area, geom::cross(pts[k], pts[(k + 1) % pts.len()]));
            }
            loops.push(BoundaryLoop { edges, outer: geom::dot(area, normal) > 0.0 });
        }
        // Of a plane's loops, only the largest that turns the outer way is outer.
        let size = |l: &BoundaryLoop| geom::bounds(l.edges.iter().flat_map(|e| e.points.iter().copied())).map_or(0.0, |(lo, hi)| geom::norm(geom::sub(hi, lo)));
        if matches!(model.faces.get(f).and_then(|x| x.surface.as_ref()), Some(Surface::Plane { .. })) {
            let biggest = (0..loops.len()).filter(|&i| loops[i].outer).max_by(|&a, &b| size(&loops[a]).total_cmp(&size(&loops[b])));
            for (i, l) in loops.iter_mut().enumerate() {
                l.outer = Some(i) == biggest;
            }
        }
        loops.sort_by_key(|l| !l.outer);
        all.push(loops);
    }
    model.loops = all;
}

/// The facets' area-weighted mean normal: which way a face faces out of the part.
fn outward(ctx: &Ctx, tris: &[u32]) -> V3 {
    let sum = tris.iter().filter_map(|&t| ctx.facets.get(t as usize).copied().flatten()).fold([0.0; 3], |acc, (_, n, a)| geom::add(acc, geom::scale(n, a)));
    geom::unit(sum).unwrap_or([0.0; 3])
}

/// The point on both surfaces nearest `p`, projecting onto each in turn.
fn on_both(a: &Surface, b: &Surface, p: V3) -> V3 {
    let mut q = p;
    for _ in 0..200 {
        let next = a.project(b.project(q));
        let moved = geom::norm(geom::sub(next, q));
        q = next;
        if moved < 1e-12 {
            break;
        }
    }
    q
}

/// Where surfaces `a` and `b` meet along `points`: a line between two planes, between a plane and
/// a cylinder lying along it, or between two cylinders along one direction; a circle where a
/// plane is square to a surface of revolution's axis; else fitted (the points themselves).
pub fn edge_curve(a: &Surface, b: &Surface, points: &[V3]) -> EdgeCurve {
    let (Some(&first), Some(&last)) = (points.first(), points.last()) else { return EdgeCurve::Fitted };
    let closed = points.len() > 2 && geom::norm(geom::sub(first, last)) < 1e-9;
    let square = 0.5f64.to_radians().cos();
    let mid = points[points.len() / 2];
    // A straight run along `dir`: its ends, on the line through the point of both surfaces
    // nearest the run's middle.
    let line = |dir: V3| -> EdgeCurve {
        if closed {
            return EdgeCurve::Fitted;
        }
        let q = on_both(a, b, mid);
        let at = |x: V3| geom::add(q, geom::scale(dir, geom::dot(geom::sub(x, q), dir)));
        EdgeCurve::Line { a: at(first), b: at(last) }
    };
    let plane_and = |p: V3, n: V3, other: &Surface| -> EdgeCurve {
        match other {
            Surface::Plane { normal, .. } => match geom::unit(geom::cross(n, *normal)) {
                Some(dir) => line(dir),
                None => EdgeCurve::Fitted,
            },
            Surface::Cylinder { origin, axis, radius } if geom::dot(*axis, n).abs() >= square => {
                let t = geom::dot(geom::sub(p, *origin), n) / geom::dot(*axis, n);
                EdgeCurve::Circle { centre: geom::add(*origin, geom::scale(*axis, t)), axis: *axis, radius: *radius }
            }
            Surface::Cylinder { axis, .. } if geom::dot(*axis, n).abs() <= 1.0 - square => line(*axis),
            Surface::Cone { apex, axis, half_angle } if geom::dot(*axis, n).abs() >= square => {
                let t = geom::dot(geom::sub(p, *apex), n) / geom::dot(*axis, n);
                EdgeCurve::Circle { centre: geom::add(*apex, geom::scale(*axis, t)), axis: *axis, radius: t.abs() * half_angle.tan() }
            }
            Surface::Torus { centre, axis, .. } if geom::dot(*axis, n).abs() >= square => {
                let t = geom::dot(geom::sub(p, *centre), n) / geom::dot(*axis, n);
                let c = geom::add(*centre, geom::scale(*axis, t));
                let r = points.iter().map(|x| geom::norm(geom::sub(*x, c))).sum::<f64>() / points.len() as f64;
                EdgeCurve::Circle { centre: c, axis: *axis, radius: r }
            }
            Surface::Sphere { centre, radius } => {
                let h = geom::dot(geom::sub(*centre, p), n);
                let r2 = radius * radius - h * h;
                if r2 <= 0.0 {
                    return EdgeCurve::Fitted;
                }
                EdgeCurve::Circle { centre: geom::sub(*centre, geom::scale(n, h)), axis: n, radius: r2.sqrt() }
            }
            _ => EdgeCurve::Fitted,
        }
    };
    match (a, b) {
        (Surface::Plane { point, normal }, other) | (other, Surface::Plane { point, normal }) => plane_and(*point, *normal, other),
        (Surface::Cylinder { axis: a1, .. }, Surface::Cylinder { axis: a2, .. }) if geom::dot(*a1, *a2).abs() >= square => line(*a1),
        _ => EdgeCurve::Fitted,
    }
}

/// A mesh edge between two faces: its vertices, the angle across it, and whether it is convex.
type EdgeSeg = (u32, u32, f64, bool);

/// Whether a round and a flat face touch along a line, as near as the mesh tells: the flat face lies
/// one radius from the round's axis, within ε. A round's last strip lies within ε of its wall over a
/// few degrees, so the wall can take it, and the round then ends that much short of the line where
/// they touch (decision 9-p19.8).
fn touching(ctx: &Ctx, model: &FaceModel, (a, b): (u32, u32)) -> bool {
    let surface = |f: u32| model.faces.get(f as usize).and_then(|x| x.surface.as_ref());
    match (surface(a), surface(b)) {
        (Some(Surface::Cylinder { origin, axis, radius }), Some(Surface::Plane { point, normal })) | (Some(Surface::Plane { point, normal }), Some(Surface::Cylinder { origin, axis, radius })) => {
            let off = geom::dot(geom::sub(*point, *origin), *normal).abs();
            geom::dot(*axis, *normal).abs() < 1e-3 && (off - radius).abs() <= ctx.eps
        }
        _ => false,
    }
}

/// The edges between the faces (E1 step 5) and the corners where three or more meet (step 6).
fn edges_and_corners(ctx: &Ctx, model: &mut FaceModel) {
    let mesh = ctx.mesh;
    // Each mesh edge between two faces once: (face pair, its two vertices, angle, convex).
    let mut segs: HashMap<(u32, u32), Vec<EdgeSeg>> = HashMap::new();
    let mut at_vertex: HashMap<u32, Vec<u32>> = HashMap::new();
    for (t, ids) in mesh.triangles.iter().enumerate() {
        let a = model.of.get(t).copied().unwrap_or(u32::MAX);
        for k in 0..3 {
            let Some(u) = ctx.neighbours.get(t).and_then(|n| n[k]) else { continue };
            let b = model.of.get(u as usize).copied().unwrap_or(u32::MAX);
            if a == b || a == u32::MAX || b == u32::MAX || a > b {
                continue;
            }
            let (p, q) = (ids[k], ids[(k + 1) % 3]);
            let (Some(nt), Some(nu)) = (ctx.facets.get(t).copied().flatten(), ctx.facets.get(u as usize).copied().flatten()) else { continue };
            // The angle between the faces' own surfaces where the edge runs (facet normals lean by
            // the chord angle on each side: two blends meeting tangentially read as a few degrees),
            // the facets' where a face has no surface.
            let angle = angle_between(mesh, model, (p, q), (a, b), (nt.1, nu.1));
            // Surfaces' normals have no side: past 90° between the facets, the bend is the
            // supplement (a knife edge).
            let angle = if geom::dot(nt.1, nu.1) < 0.0 { 180.0 - angle } else { angle };
            // Convex when the other triangle's far corner lies below this one's plane.
            let far = mesh.triangles.get(u as usize).and_then(|w| w.iter().copied().find(|v| *v != p && *v != q));
            let convex = match (far.and_then(|v| mesh.vertices.get(v as usize)), mesh.vertices.get(p as usize)) {
                (Some(w), Some(pp)) => geom::dot(geom::sub(*w, *pp), nt.1) < 0.0,
                _ => true,
            };
            segs.entry((a, b)).or_default().push((p, q, angle, convex));
            for v in [p, q] {
                let list = at_vertex.entry(v).or_default();
                for f in [a, b] {
                    if !list.contains(&f) {
                        list.push(f);
                    }
                }
            }
        }
    }
    let mut pairs: Vec<(u32, u32)> = segs.keys().copied().collect();
    pairs.sort_unstable();
    for pair in pairs {
        let list = &segs[&pair];
        // Chain the segments: vertex → its segments.
        let mut by_vertex: HashMap<u32, Vec<usize>> = HashMap::new();
        for (i, (p, q, _, _)) in list.iter().enumerate() {
            by_vertex.entry(*p).or_default().push(i);
            by_vertex.entry(*q).or_default().push(i);
        }
        let mut used = vec![false; list.len()];
        // Start chains at ends (a vertex with one segment) first, then round closed loops.
        let mut starts: Vec<u32> = by_vertex.iter().filter(|(_, v)| v.len() == 1).map(|(k, _)| *k).collect();
        starts.sort_unstable();
        let mut loops: Vec<u32> = list.iter().map(|s| s.0).collect();
        loops.sort_unstable();
        for start in starts.into_iter().chain(loops) {
            let mut chain = vec![start];
            let (mut angle, mut convex, mut n) = (0.0, 0usize, 0usize);
            let mut at = start;
            while let Some(&i) = by_vertex.get(&at).and_then(|v| v.iter().find(|&&i| !used[i])) {
                used[i] = true;
                let (p, q, a, c) = list[i];
                at = if p == at { q } else { p };
                chain.push(at);
                angle += a;
                convex += usize::from(c);
                n += 1;
            }
            if n == 0 {
                continue;
            }
            let angle = angle / n as f64;
            let kind = if angle < 2.0 || (angle < 5.0 && touching(ctx, model, pair)) {
                EdgeKind::Tangent
            } else if 2 * convex >= n {
                EdgeKind::Convex
            } else {
                EdgeKind::Concave
            };
            let polyline = chain.iter().filter_map(|v| mesh.vertices.get(*v as usize).copied()).collect();
            model.edges.push(Edge { faces: [pair.0, pair.1], polyline, kind, angle_deg: angle });
        }
    }
    let mut corners: Vec<(u32, Vec<u32>)> = at_vertex.into_iter().filter(|(_, f)| f.len() >= 3).collect();
    corners.sort_unstable_by_key(|c| c.0);
    model.corners = corners
        .into_iter()
        .filter_map(|(v, mut faces)| {
            faces.sort_unstable();
            Some(Corner { point: *mesh.vertices.get(v as usize)?, faces })
        })
        .collect();
}

/// How complex a kind of surface is, simplest first. A band one facet wide (two circles of
/// vertices) lies on a sphere as well as on a cone; a chamfer is far likelier (golden washer).
fn rank(s: &Surface) -> u8 {
    match s {
        Surface::Plane { .. } => 0,
        Surface::Cylinder { .. } => 1,
        Surface::Cone { .. } => 2,
        Surface::Sphere { .. } => 3,
        Surface::Torus { .. } => 4,
    }
}

/// Each curved face fitted again, whole, by every kind (about the known axes too): the simplest
/// that fits all its vertices replaces a more complex one. Grown from a seed whose neighbourhood
/// straddled two faces, a flat face can come out as a nearly flat cone (golden cross-plate), and a
/// chamfer band as a sphere.
fn simplify(ctx: &Ctx, model: &mut FaceModel) {
    let known = ctx.axes.borrow().clone();
    // The axes of the round faces beside each as well: the known ones are the first few of a part
    // with many rounds, and a chamfer round a corner turns about the corner's (decision 9-p21.13).
    let beside: Vec<Vec<(V3, V3)>> = (0..model.faces.len() as u32).map(|id| {
        let mut around: Vec<u32> = model.faces[id as usize].triangles.iter().flat_map(|&t| ctx.neighbours[t as usize]).flatten().map(|u| model.of[u as usize]).filter(|&f| f != u32::MAX && f != id).collect();
        around.sort_unstable();
        around.dedup();
        around.into_iter().filter_map(|f| match model.faces[f as usize].surface {
            Some(Surface::Cylinder { origin, axis, .. }) => Some((origin, axis)),
            Some(Surface::Cone { apex, axis, .. }) => Some((apex, axis)),
            _ => None,
        }).filter(|x| !known.contains(x)).collect()
    }).collect();
    for (f, beside) in model.faces.iter_mut().zip(&beside) {
        let Some(cur) = f.surface.clone() else { continue };
        let below = rank(&cur);
        if below == 0 {
            continue;
        }
        let taken = ctx.take(&f.triangles);
        let s = taken.sample();
        let all = |c: &Surface| taken.through(c, ctx.eps);
        // Free fits first, simplest first; then about the known axes.
        let free = fit3d::simplest_below(&s, ctx.eps, below).filter(all);
        // Only the axes the facets' normal lines pass near (as `Ctx::about_axes`).
        let (lo, hi) = geom::bounds(s.points.iter().copied()).unwrap_or(([0.0; 3], [0.0; 3]));
        let reach = 0.5 * geom::norm(geom::sub(hi, lo)) + 10.0 * ctx.eps;
        let near = |p: V3, a: V3| {
            let mut d: Vec<f64> = s.facets.iter().filter(|(_, nn, _)| geom::dot(*nn, a).abs() < 0.95).map(|(c, nn, _)| lines_apart(*c, *nn, p, a)).collect();
            if d.is_empty() {
                return true;
            }
            d.sort_by(f64::total_cmp);
            d[d.len() / 2] <= reach
        };
        let found = free.or_else(|| {
            known.iter()
                .chain(beside)
                .filter(|(p, a)| near(*p, *a))
                .flat_map(|(p, a)| fit3d::about_axis_kinds(&s, *p, *a, ctx.eps, below))
                .map(|(c, _)| c)
                .filter(all)
                .min_by_key(rank)
        });
        if let Some(simpler) = found {
            f.surface = Some(simpler);
        }
    }
}

/// How far a face's facets lie from its surface at most: its own chord sag.
fn sag(ctx: &Ctx, f: &Face) -> f64 {
    let Some(s) = &f.surface else { return f64::INFINITY };
    let step = f.triangles.len().div_ceil(2000).max(1);
    f.triangles.iter().step_by(step).map(|&t| ctx.depth(s, t)).fold(0.0, f64::max)
}

/// Takes apart each torus that is mostly a wall (decision 129-p8d.1): a circle goes through any
/// three points, so one torus goes through a wall's last two rows of points and the first row of the
/// round beside it (golden reducer-coupler from strips), or through a low wall and a row on either
/// side (turned-pin-blends). The wall is a plane, cylinder or cone that holds more than half of the
/// torus's area: a face beside it, or the surface of its largest facets. Where those lie on a flat
/// (a coarse wall's facets are not all of one width), it is the wall about the torus's own axis
/// through their points. The rest goes to the faces it lies on; where a piece lies on none, the
/// torus stays whole. A torus on part of a turn is taken apart too: the lugs in the user's HYDRO_4,
/// 20° each (decision 129-p15.2).
fn give_back(ctx: &Ctx, model: &mut FaceModel) {
    let area = |ts: &[u32]| ts.iter().filter_map(|&t| ctx.facets.get(t as usize).copied().flatten()).map(|f| f.2).sum::<f64>();
    let mut alike = vec![false; ctx.mesh.triangles.len()];
    let mut changed = false;
    for id in 0..model.faces.len() {
        let Some(own @ (Surface::Torus { .. } | Surface::Cylinder { .. })) = model.faces[id].surface.clone() else { continue };
        let tris = model.faces[id].triangles.clone();
        let mut around: Vec<u32> = tris.iter().flat_map(|&t| ctx.neighbours[t as usize]).flatten().map(|u| model.of[u as usize]).filter(|&f| f != u32::MAX && f as usize != id).collect();
        around.sort_unstable();
        around.dedup();
        let near: Vec<(u32, Surface)> = around.into_iter().filter(|&f| trusted(ctx, &model.faces[f as usize])).filter_map(|f| Some((f, model.faces[f as usize].surface.clone()?))).collect();
        // What lies on no face beside it, when that is a flat (decision 129-p20.1). One triangle is
        // flat whatever it was cut from, so it shows nothing.
        let between = || {
            let rest: Vec<u32> = tris.iter().copied().filter(|&t| !near.iter().any(|(_, s)| ctx.on(s, t))).collect();
            if rest.len() < 2 || rest.len() == tris.len() {
                return None;
            }
            let s = ctx.fit(&rest).filter(|s| rank(s) == 0 && rest.iter().all(|&t| ctx.on(s, t)))?;
            Some((None, s, rest))
        };
        let most = |s: &Surface| Some(tris.iter().copied().filter(|&t| ctx.on(s, t)).collect::<Vec<u32>>()).filter(|on| 2.0 * area(on) > area(&tris));
        let beside = || near.iter().filter(|(_, s)| rank(s) <= 2).find_map(|(f, s)| Some((Some(*f), s.clone(), most(s)?)));
        let mut mostly = |centre: V3, axis: V3| beside().or_else(|| {
            let seed = tris.iter().copied().max_by(|a, b| area(&[*a]).total_cmp(&area(&[*b])).then(b.cmp(a)))?;
            let like = |t: &u32| (area(&[seed]) / ALIKE_FACET..=area(&[seed]) * ALIKE_FACET).contains(&area(&[*t]));
            tris.iter().filter(|t| like(t)).for_each(|&t| alike[t as usize] = true);
            let hood = neighbourhood(ctx, seed, &alike, SEED_POINTS);
            tris.iter().for_each(|&t| alike[t as usize] = false);
            let own = ctx.fit(&hood).filter(|s| rank(s) <= 2).and_then(|s| Some((None, s.clone(), most(&s)?)));
            own.or_else(|| {
                let largest = ctx.take(&tris.iter().copied().filter(like).collect::<Vec<u32>>());
                let found = fit3d::about_axis_kinds(&largest.sample(), centre, axis, ctx.eps, 3);
                found.into_iter().map(|(s, _)| s).min_by_key(rank).and_then(|s| Some((None, s.clone(), most(&s)?)))
            })
        });
        let found = between().or_else(|| match own {
            Surface::Torus { centre, axis, .. } => mostly(centre, axis),
            _ => None,
        });
        let Some((wall, surface, back)) = found else { continue };
        // What is left, in connected pieces, each with the face it lies on.
        let mut left: HashSet<u32> = tris.iter().copied().collect();
        for t in &back {
            left.remove(t);
        }
        let mut homes: Vec<(Option<u32>, Vec<u32>)> = Vec::new();
        for &seed in &tris {
            if !left.remove(&seed) {
                continue;
            }
            let mut piece = vec![seed];
            let mut k = 0;
            while k < piece.len() {
                piece.extend(ctx.neighbours[piece[k] as usize].iter().flatten().copied().filter(|u| left.remove(u)));
                k += 1;
            }
            homes.push((near.iter().find(|(_, s)| piece.iter().all(|&t| ctx.on(s, t))).map(|(f, _)| *f), piece));
        }
        if homes.iter().any(|(home, _)| home.is_none()) {
            continue;
        }
        match wall {
            Some(_) => {
                model.faces[id].triangles.clear();
                model.faces[id].area = 0.0;
                homes.push((wall, back));
            }
            None => model.faces[id] = Face { surface: Some(surface), area: area(&back), triangles: back },
        }
        for (home, piece) in homes {
            let Some(to) = home else { continue };
            for &t in &piece {
                model.of[t as usize] = to;
            }
            model.faces[to as usize].area += area(&piece);
            model.faces[to as usize].triangles.extend(piece);
        }
        changed = true;
    }
    if changed {
        drop_empty(ctx, model);
    }
}

/// How sharply both rims of a torus of two rows must meet the faces beyond them (degrees), and how
/// much wider one row must be than the other, for [`two_rows`].
const SHARP_RIM_DEG: f64 = 30.0;
const UNEVEN_ROWS: f64 = 1.1;

/// Takes apart each torus that is only two rows of facets, one much wider than the other, between
/// two sharp edges (decision 9-p17.11). Three rings of points about an axis always lie on one torus,
/// so it is no evidence of a round: a hole's wall and the flare at its mouth make one (the 3-Way
/// module). A round runs on into a face beside it, and an arc's rows are equally wide.
fn two_rows(ctx: &Ctx, model: &mut FaceModel) {
    for id in 0..model.faces.len() {
        let Some(Surface::Torus { centre, axis, .. }) = model.faces[id].surface else { continue };
        let tris = model.faces[id].triangles.clone();
        let Some(rows) = rows_apart(ctx, &tris, centre, axis) else { continue };
        let simple = |row: &Vec<u32>| {
            let taken = ctx.take(row);
            let found = fit3d::about_axis_kinds(&taken.sample(), centre, axis, ctx.eps, 3).into_iter().map(|(s, _)| s).min_by_key(rank)?;
            row.iter().all(|&t| ctx.on(&found, t)).then_some(found)
        };
        let [Some(a), Some(b)] = rows.each_ref().map(simple) else { continue };
        let [first, second] = rows;
        let area = |ts: &[u32]| ts.iter().filter_map(|&t| ctx.facets.get(t as usize).copied().flatten()).map(|f| f.2).sum::<f64>();
        model.faces[id] = Face { surface: Some(a), area: area(&first), triangles: first };
        push(model, ctx, Some(b), second);
    }
}

/// The two rows of `tris` about the axis, where they are what [`two_rows`] takes apart.
fn rows_apart(ctx: &Ctx, tris: &[u32], centre: V3, axis: V3) -> Option<[Vec<u32>; 2]> {
    let rh = |p: V3| {
        let w = geom::sub(p, centre);
        let h = geom::dot(w, axis);
        [geom::norm(geom::sub(w, geom::scale(axis, h))), h]
    };
    let apart = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).hypot(p[1] - q[1]);
    // The rings of points, and the ring each triangle's corners are on.
    let mut rings: Vec<[f64; 2]> = Vec::new();
    let mut of: Vec<[usize; 3]> = Vec::with_capacity(tris.len());
    for &t in tris {
        let mut on = [0; 3];
        for (k, p) in ctx.mesh.corners(t as usize)?.into_iter().enumerate() {
            let q = rh(p);
            on[k] = match rings.iter().position(|r| apart(*r, q) <= 2.0 * ctx.eps) {
                Some(i) => i,
                None if rings.len() == 3 => return None,
                None => {
                    rings.push(q);
                    rings.len() - 1
                }
            };
        }
        of.push(on);
    }
    // The middle one is on every triangle.
    let middle = (0..3).find(|m| of.iter().all(|on| on.contains(m)))?;
    let [first, second] = [(middle + 1) % 3, (middle + 2) % 3];
    let (Some(m), Some(a), Some(b)) = (rings.get(middle), rings.get(first), rings.get(second)) else { return None };
    let wide = [apart(*m, *a), apart(*m, *b)];
    if wide[0].max(wide[1]) < UNEVEN_ROWS * wide[0].min(wide[1]) {
        return None;
    }
    let mut rows = [Vec::new(), Vec::new()];
    for (&t, on) in tris.iter().zip(&of) {
        let row = usize::from(on.contains(&second));
        if row == 1 && on.contains(&first) {
            return None;
        }
        rows[row].push(t);
        for k in 0..3 {
            if on[k] != middle && on[k] == on[(k + 1) % 3] {
                let (n, u) = (ctx.facets.get(t as usize).copied().flatten()?.1, ctx.neighbours[t as usize][k]?);
                let bend = geom::dot(n, ctx.facets.get(u as usize).copied().flatten()?.1).clamp(-1.0, 1.0).acos().to_degrees();
                if bend < SHARP_RIM_DEG {
                    return None;
                }
            }
        }
    }
    Some(rows)
}

/// A cone this near straight (radians; 0.6 degrees) can be a cylinder pulled off its shape.
const STRAIGHT_CONE: f64 = 0.01;

/// Gives a cylinder back its true shape where points of the round or corner beside it, a hair off it,
/// were fitted with it (decision 129-p8e.1): it came out tilted, or as a nearly straight cone, and
/// two pieces of one round no longer matched. The triangles off it go to the face they lie on; one
/// triangle of each piece that lies on none is returned, for after [`absorb`].
fn true_rounds(ctx: &Ctx, model: &mut FaceModel) -> Vec<u32> {
    let area = |ts: &[u32]| ts.iter().filter_map(|&t| ctx.facets.get(t as usize).copied().flatten()).map(|f| f.2).sum::<f64>();
    let mut loose = Vec::new();
    let mut found: Vec<(V3, V3)> = Vec::new();
    for id in 0..model.faces.len() {
        let tris = model.faces[id].triangles.clone();
        let points = ctx.vertices(&tris);
        let (origin, axis) = match &model.faces[id].surface {
            Some(s @ Surface::Cylinder { origin, axis, .. }) => {
                // All its points lie on it: nothing pulled it off.
                if points.iter().all(|p| s.distance(*p) <= ctx.eps / 20.0) {
                    found.push((*origin, *axis));
                    continue;
                }
                (*origin, *axis)
            }
            Some(Surface::Cone { apex, axis, half_angle }) if *half_angle < STRAIGHT_CONE => {
                let mid = points.iter().map(|p| geom::dot(geom::sub(*p, *apex), *axis)).sum::<f64>() / points.len().max(1) as f64;
                (geom::add(*apex, geom::scale(*axis, mid)), *axis)
            }
            _ => continue,
        };
        // Its own axis first, then those of the cylinders already put right that run beside it.
        let beside = found.iter().copied().filter(|(p, a)| geom::norm(geom::cross(*a, axis)) < STRAIGHT_CONE && lines_apart(origin, geom::frame(axis).0, *p, *a).max(lines_apart(origin, geom::frame(axis).1, *p, *a)) < 10.0 * ctx.eps);
        let Some(round) = std::iter::once((origin, axis)).chain(beside).find_map(|(p, a)| exact_cylinder(&points, p, a, ctx.eps / 20.0)) else { continue };
        let (back, off): (Vec<u32>, Vec<u32>) = tris.iter().partition(|&&t| ctx.on(&round, t));
        if area(&back) < 0.8 * area(&tris) {
            continue;
        }
        if let Surface::Cylinder { origin, axis, .. } = &round {
            found.push((*origin, *axis));
        }
        model.faces[id] = Face { surface: Some(round), area: area(&back), triangles: back };
        let mut left: HashSet<u32> = off.iter().copied().collect();
        for seed in off {
            if !left.remove(&seed) {
                continue;
            }
            let mut piece = vec![seed];
            let mut k = 0;
            while k < piece.len() {
                piece.extend(ctx.neighbours[piece[k] as usize].iter().flatten().copied().filter(|u| left.remove(u)));
                k += 1;
            }
            let around: std::collections::BTreeSet<u32> = piece.iter().flat_map(|&t| ctx.neighbours[t as usize]).flatten().map(|u| model.of[u as usize]).filter(|&f| f != u32::MAX && f as usize != id).collect();
            let home = around.into_iter().find(|&f| {
                let to = &model.faces[f as usize];
                trusted(ctx, to) && to.surface.as_ref().is_some_and(|s| piece.iter().all(|&t| ctx.on(s, t)))
            });
            let to = home.unwrap_or_else(|| {
                loose.push(seed);
                model.faces.push(Face { surface: None, area: 0.0, triangles: Vec::new() });
                model.faces.len() as u32 - 1
            });
            for &t in &piece {
                model.of[t as usize] = to;
            }
            model.faces[to as usize].area += area(&piece);
            model.faces[to as usize].triangles.extend(piece);
        }
    }
    loose
}

/// The cylinder that a third of the points or more lie on within `exact`, sought from an axis. A
/// mesh's points lie on the surface they were made from, so that many cannot by chance.
fn exact_cylinder(points: &[V3], p: V3, a: V3, exact: f64) -> Option<Surface> {
    if points.len() < 12 {
        return None;
    }
    let third = |mut v: Vec<f64>| {
        v.sort_by(f64::total_cmp);
        v[v.len() / 3]
    };
    let radius = |q: &V3| {
        let v = geom::sub(*q, p);
        geom::norm(geom::sub(v, geom::scale(a, geom::dot(v, a))))
    };
    let mut radii: Vec<f64> = points.iter().map(radius).collect();
    radii.sort_by(f64::total_cmp);
    // From the middle radius, then from near the least and the largest: a round beside the wall
    // puts its points all on one side of it, and they can be the more.
    [3, 1, 5].into_iter().find_map(|sixth| {
        let mut round = Surface::Cylinder { origin: p, axis: a, radius: radii[radii.len() * sixth / 6] };
        let mut near = third(points.iter().map(|q| round.distance(*q)).collect());
        // Fitted again and again to the nearest third of the points, while that brings it nearer.
        for _ in 0..40 {
            if near <= 0.1 * exact {
                break;
            }
            let kept: Vec<V3> = points.iter().copied().filter(|q| round.distance(*q) <= near).collect();
            let next = fit3d::polish(&round, &kept);
            let nearer = third(points.iter().map(|q| next.distance(*q)).collect());
            if nearer > 0.999 * near {
                break;
            }
            (round, near) = (next, nearer);
        }
        (near <= exact).then_some(round)
    })
}

/// Drops the faces left with no triangles, and numbers the rest again.
fn drop_empty(ctx: &Ctx, model: &mut FaceModel) {
    let old = std::mem::take(&mut model.faces);
    model.of = vec![u32::MAX; ctx.mesh.triangles.len()];
    for f in old.into_iter().filter(|f| !f.triangles.is_empty()) {
        let id = model.faces.len() as u32;
        for &t in &f.triangles {
            model.of[t as usize] = id;
        }
        model.faces.push(f);
    }
}

/// Hands a small face to a much bigger neighbour (four times its triangles) that it lies on: every
/// vertex within ε of the neighbour's surface, and every facet no farther from it ([`Ctx::depth`]) than
/// the neighbour's own facets' (with ε to spare). Seeded before the neighbour was found, part of
/// one face can be fitted as something else (golden flanged-bushing: a chamfer cone split by a
/// tilted cylinder of 10 facets). A flat on a shaft has its corners on the shaft too, but its
/// facets' middles lie well inside it, so it stays.
///
/// An arc's last strip may be up to twice as wide as its others, where the export left out the point
/// partway (golden pump-impeller on a coarse mesh). It goes to the arc too, as long as it lies no
/// deeper than the mesh's own chords do on some other cylinder (decision 129-p16.1).
fn swallow(ctx: &Ctx, model: &mut FaceModel) -> bool {
    let chord = model.faces.iter().filter(|f| matches!(f.surface, Some(Surface::Cylinder { .. })) && trusted(ctx, f)).map(|f| sag(ctx, f)).fold(0.0, f64::max);
    let mut order: Vec<usize> = (0..model.faces.len()).collect();
    order.sort_by_key(|&i| model.faces[i].triangles.len());
    let mut sags: HashMap<u32, f64> = HashMap::new();
    // Faces found trusted: here a face only grows, and stays trusted as it does (#11: each was
    // tested once for every triangle beside a smaller face, each test a pass over its own).
    let mut sure: HashSet<u32> = HashSet::new();
    let mut changed = false;
    for id in order {
        let tris = model.faces[id].triangles.clone();
        if tris.is_empty() {
            continue;
        }
        let mut around: Vec<u32> = tris
            .iter()
            .flat_map(|&t| ctx.neighbours.get(t as usize).map(|n| n.to_vec()).unwrap_or_default())
            .flatten()
            .filter_map(|u| model.of.get(u as usize).copied())
            .collect();
        around.sort_unstable();
        around.dedup();
        around.retain(|&f| {
            f as usize != id
                && model.faces.get(f as usize).is_some_and(|b| {
                    b.triangles.len() >= 4 * tris.len() && b.surface.is_some() && (sure.contains(&f) || (trusted(ctx, b) && sure.insert(f)))
                })
        });
        let verts = ctx.vertices(&tris);
        let flat = matches!(model.faces[id].surface, Some(Surface::Plane { .. }));
        let mut fitted = None;
        let Some(to) = around.into_iter().find(|&b| {
            let Some(mut s) = model.faces[b as usize].surface.clone() else { return false };
            if !verts.iter().all(|p| s.distance(*p) <= ctx.eps) {
                // A round's last strip, left out of its fit (decision 9-p19.8).
                let Some(round) = flat.then(|| round_with(ctx, &model.faces[b as usize], &s, &verts)).flatten() else { return false };
                fitted = Some((b, round.clone()));
                s = round;
            }
            // A lone triangle with all its corners on a curved face is that face's (decision 129-p17.1).
            if let ([t], false) = (tris.as_slice(), matches!(s, Surface::Plane { .. })) {
                return ctx.on(&s, *t);
            }
            let own = *sags.entry(b).or_insert_with(|| sag(ctx, &model.faces[b as usize]));
            // Twice as wide is four times as deep.
            let deepest = if matches!(s, Surface::Cylinder { .. }) { own.max(chord.min(4.0 * own)) } else { own };
            tris.iter().all(|&t| ctx.depth(&s, t) <= deepest + ctx.eps)
        }) else {
            continue;
        };
        if let Some((b, round)) = fitted
            && b == to
        {
            model.faces[to as usize].surface = Some(round);
        }
        for &t in &tris {
            model.of[t as usize] = to;
        }
        let area = model.faces[id].area;
        model.faces[to as usize].triangles.extend(tris);
        model.faces[to as usize].area += area;
        model.faces[id].triangles.clear();
        model.faces[id].area = 0.0;
        sags.remove(&to);
        changed = true;
    }
    if changed {
        drop_empty(ctx, model);
    }
    changed
}

/// The cylinder of `face`, fitted again with the points `more` a hair off it: the one on which every
/// point of both lies within 3ε (an export's round is often a curve that only comes near a circle). Grown from one side, a round can stop a strip short of its wall with
/// a radius a few ε off, and then no fillet joins the two walls.
fn round_with(ctx: &Ctx, face: &Face, s: &Surface, more: &[V3]) -> Option<Surface> {
    if !matches!(s, Surface::Cylinder { .. }) || more.iter().any(|p| s.distance(*p) > 5.0 * ctx.eps) {
        return None;
    }
    let mut points = ctx.vertices(&face.triangles);
    points.extend(more);
    let round = fit3d::polish(s, &points);
    (matches!(round, Surface::Cylinder { .. }) && points.iter().all(|p| round.distance(*p) <= 3.0 * ctx.eps)).then_some(round)
}

/// The triangles at most a fragment has: a small curved face fitted on too few vertices to mean
/// anything, whose every vertex lies on a neighbouring face's surface, is the tessellation passing
/// from one face to the next (golden u-channel: a few triangles where a fillet meets an end).
const FRAGMENT: usize = 12;

/// How many parameters a surface has (a fit through fewer than twice as many vertices means
/// little).
fn params(s: &Surface) -> usize {
    match s {
        Surface::Plane { .. } => 3,
        Surface::Sphere { .. } => 4,
        Surface::Cylinder { .. } => 5,
        Surface::Cone { .. } => 6,
        Surface::Torus { .. } => 7,
    }
}

/// Whether a face's surface is well determined: a plane, or a fit through at least twice as many
/// vertices as it has parameters.
fn trusted(ctx: &Ctx, f: &Face) -> bool {
    match &f.surface {
        None => false,
        Some(s @ Surface::Plane { .. }) => params(s) > 0,
        Some(s) => ctx.vertices(&f.triangles).len() >= 2 * params(s),
    }
}

/// Hands each fragment's triangles to the neighbouring face that holds most of its corners, until
/// none is left that can go.
fn absorb(ctx: &Ctx, model: &mut FaceModel) {
    for _ in 0..4 {
        if !absorb_once(ctx, model) {
            break;
        }
    }
}

fn absorb_once(ctx: &Ctx, model: &mut FaceModel) -> bool {
    let mut changed = false;
    for id in 0..model.faces.len() {
        let tris = model.faces[id].triangles.clone();
        if tris.is_empty() || tris.len() > FRAGMENT {
            continue;
        }
        // Only a curved fit on too few vertices to mean anything (a small flat face is real, and
        // its corners all lie on its neighbours too).
        if trusted(ctx, &model.faces[id]) {
            continue;
        }
        // The neighbouring faces whose surfaces are well determined.
        let mut around: Vec<u32> = tris
            .iter()
            .flat_map(|&t| ctx.neighbours.get(t as usize).map(|n| n.to_vec()).unwrap_or_default())
            .flatten()
            .filter_map(|u| model.of.get(u as usize).copied())
            .filter(|&f| f as usize != id && model.faces.get(f as usize).is_some_and(|f| !f.triangles.is_empty() && trusted(ctx, f)))
            .collect();
        around.sort_unstable();
        around.dedup();
        if around.is_empty() {
            continue;
        }
        let surfaces: Vec<(u32, Surface)> = around.iter().filter_map(|&f| Some((f, model.faces[f as usize].surface.clone()?))).collect();
        let on = |s: &Surface, p: &V3| s.distance(*p) <= ctx.eps;
        let verts = ctx.vertices(&tris);
        if !verts.iter().all(|p| surfaces.iter().any(|(_, s)| on(s, p))) {
            continue;
        }
        // A wall between two flat ends has every corner on the ends, and stands square to both: it
        // goes to neither (#121).
        let home = |t: u32| {
            let c = ctx.mesh.corners(t as usize)?;
            surfaces.iter().filter(|(_, s)| ctx.along(s, t)).max_by_key(|(_, s)| c.iter().filter(|p| on(s, p)).count()).map(|(to, _)| *to)
        };
        let Some(homes) = tris.iter().map(|&t| home(t)).collect::<Option<Vec<u32>>>() else { continue };
        for (&t, to) in tris.iter().zip(homes) {
            model.of[t as usize] = to;
            model.faces[to as usize].triangles.push(t);
            model.faces[to as usize].area += ctx.facets.get(t as usize).copied().flatten().map_or(0.0, |f| f.2);
        }
        model.faces[id].triangles.clear();
        model.faces[id].area = 0.0;
        changed = true;
    }
    drop_empty(ctx, model);
    changed
}

/// Triangles joined across edges bending less than [`segment::SHARP_DEG`], flat faces not split
/// out (unlike `segment::patches`): a cylinder's facets come in long coplanar strips along a bar
/// (golden rail-frame), which the flat split takes for faces; here the growing tells them apart.
fn smooth_patches(ctx: &Ctx) -> Vec<Vec<u32>> {
    let cos = crate::segment::SHARP_DEG.to_radians().cos();
    let n = ctx.mesh.triangles.len();
    let mut of = vec![u32::MAX; n];
    let mut out: Vec<Vec<u32>> = Vec::new();
    for seed in 0..n {
        if of[seed] != u32::MAX {
            continue;
        }
        let id = out.len() as u32;
        of[seed] = id;
        let mut members = vec![seed as u32];
        let mut stack = vec![seed];
        while let Some(t) = stack.pop() {
            let nt = ctx.facets.get(t).copied().flatten().map(|f| f.1);
            for &u in ctx.neighbours.get(t).map(|n| n.as_slice()).unwrap_or(&[]).iter().flatten() {
                let u = u as usize;
                if of.get(u).copied() != Some(u32::MAX) {
                    continue;
                }
                let nu = ctx.facets.get(u).copied().flatten().map(|f| f.1);
                if nt.zip(nu).is_some_and(|(a, b)| geom::dot(a, b) >= cos) {
                    of[u] = id;
                    members.push(u as u32);
                    stack.push(u);
                }
            }
        }
        out.push(members);
    }
    out
}

fn push(model: &mut FaceModel, ctx: &Ctx, surface: Option<Surface>, tris: Vec<u32>) {
    let id = model.faces.len() as u32;
    let mut area = 0.0;
    for &t in &tris {
        if let Some(slot) = model.of.get_mut(t as usize) {
            *slot = id;
        }
        area += ctx.facets.get(t as usize).copied().flatten().map_or(0.0, |f| f.2);
    }
    model.faces.push(Face { surface, triangles: tris, area });
}

/// The fewest triangles of a curved patch that is taken as one face: many surfaces go through few.
const ONE_SURFACE: usize = 32;

/// The one surface through a whole patch, flat or round. Grown from a facet instead, a small cone
/// can end in scraps: its first facets fit many surfaces, and once a freeform part has filled the
/// list of known axes its own axis isn't kept (decision 235-p15.1).
fn one_surface(ctx: &Ctx, members: &[u32]) -> Option<Surface> {
    let s = ctx.fit(members).filter(|s| matches!(s, Surface::Plane { .. }) || members.len() >= ONE_SURFACE)?;
    ctx.note_axis(&s);
    Some(s)
}

/// Splits one curved patch into faces.
/// `spent`: the work budget is used up; what is still free in the patch is then left as one
/// freeform face (golden block-setback-corners: one smooth patch of setback corners and the rounds
/// round them took 274 million residuals of the 55 million allowed).
fn grow_patch(ctx: &Ctx, members: &[u32], model: &mut FaceModel, spent: &dyn Fn() -> bool) {
    // Free: in this patch and not yet in a face (a flag per triangle of the mesh, set for the
    // patch's own; flat arrays, not hash sets, for speed).
    let mut free = vec![false; ctx.mesh.triangles.len()];
    for &t in members {
        free[t as usize] = true;
    }
    let area = |t: u32| ctx.facets.get(t as usize).copied().flatten().map_or(0.0, |f| f.2);
    let size = |tris: &[u32]| tris.iter().map(|&t| area(t)).sum::<f64>();
    let mut order: Vec<u32> = members.to_vec();
    order.sort_by(|a, b| area(*b).total_cmp(&area(*a)).then(a.cmp(b)));
    let scrap = (members.len() / 100).max(32);
    let mut tiny_run = 0usize;
    let mut grown = false;
    // The faces tried before the patch has given one of some size.
    let mut tried = 0usize;
    for seed in order {
        if !free[seed as usize] {
            continue;
        }
        if !grown && tried >= SMOOTH {
            freeform_rest(ctx, members, &mut free, model);
            return;
        }
        if spent() {
            let rest: Vec<u32> = members.iter().copied().filter(|&t| free[t as usize]).collect();
            model.complete = false;
            push(model, ctx, None, rest);
            return;
        }
        // A flat face of few triangles beside a blend (an export with two triangles to a face):
        // the coplanar triangles round the seed, when clearly wider than the triangles around
        // them, are a plane face outright. A cylinder's facets are coplanar strips too, but no
        // wider than the strips beside them.
        if let Some((plane, tris)) = flat_face(ctx, seed, &free) {
            for &t in &tris {
                free[t as usize] = false;
            }
            push(model, ctx, Some(plane), tris);
            continue;
        }
        // The neighbourhood: free triangles round the seed, breadth first, until it has enough
        // vertices; fewer when no surface fits that many (it may straddle two faces).
        let mut cands: Vec<Surface> = Vec::new();
        let mut want = SEED_POINTS;
        while want >= 6 && cands.is_empty() {
            let hood = neighbourhood(ctx, seed, &free, want);
            cands = ctx.candidates(&hood);
            // Flat: a plane, nothing else (a cone about a known axis at nearly 90° is flat too,
            // and grows on over the faces round it).
            if !cands.iter().any(|c| matches!(c, Surface::Plane { .. })) {
                cands.extend(ctx.about_axes(&hood));
            }
            cands.retain(|s| ctx.on(s, seed));
            want /= 2;
        }
        // No plane and no cylinder: the neighbourhood may hold two faces' facets, as where a wall
        // with points only at its two ends runs into a fillet. Facets of the seed's size alone are
        // the wall's.
        if !cands.iter().any(|c| rank(c) <= 1) {
            let hood = alike_facets(ctx, seed, &free, SEED_POINTS);
            if hood.len() >= 4 {
                cands.extend(ctx.candidates(&hood).into_iter().filter(|s| ctx.on(s, seed)));
            }
        }
        // Each kind that fits is grown, and the one that grows furthest is the face (a narrow
        // band of a cone fits a cylinder too, but the cylinder soon stops; golden keyed-shaft's
        // chamfers). A more complex kind (`rank`) must grow clearly further than a simpler one: a
        // cone of almost no angle fits a cylinder's facets and may take a triangle or two more.
        cands.sort_by_key(rank);
        let mut best: Option<(Surface, Vec<u32>)> = None;
        for c in cands {
            let (surface, face) = grow(ctx, seed, c, &free);
            // Further in triangles and in area: a strip of a fillet has as many triangles as the
            // wall it was taken in with, and little of its area.
            let better = |b: &Vec<u32>| face.len() as f64 > 1.05 * b.len() as f64 + 2.0 && size(&face) > 1.05 * size(b);
            if best.as_ref().is_none_or(|(_, b)| better(b)) {
                best = Some((surface, face));
            }
        }
        let Some((surface, face)) = best else {
            free[seed as usize] = false;
            push(model, ctx, None, vec![seed]);
            tried += 1;
            continue;
        };
        for t in &face {
            free[*t as usize] = false;
        }
        ctx.note_axis(&surface);
        // A run of scraps: what is left is a freeform blend (golden block-setback-corners' G2
        // corner patches, which no surface fits: hundreds of 4–100 triangle tori, 100,000
        // residuals each).
        // Counted only once the patch has given a face of some size: a long cone's first seeds
        // give a few scraps before it grows whole (golden funnel).
        grown |= face.len() >= scrap;
        tried += 1;
        tiny_run = if face.len() < scrap && grown { tiny_run + 1 } else { 0 };
        push(model, ctx, Some(surface), face);
        // ...once most of the patch is in faces: the user's over-split STLs reach such runs with
        // most still to fit (perno stond 11%, whose rounds the blend builder then lost), the
        // setback corners with two thirds fitted.
        if tiny_run >= SCRAPS && 10 * members.iter().filter(|&&t| free[t as usize]).count() <= 4 * members.len() {
            freeform_rest(ctx, members, &mut free, model);
            return;
        }
    }
}

/// Faces in a row, each a scrap (fewer than 32 triangles or 1% of its patch), after the patch
/// has given a bigger face, after which the rest of the patch is freeform. Every golden but
/// block-setback-corners (909) has runs of at most 9 and HYDRO_5 21 (its 28 faces need them:
/// the merges tidy them up); the user's over-split STLs have 126–247.
const SCRAPS: usize = 30;

/// The faces a patch may give, each a scrap, before one of some size. Past them it is one smooth
/// surface that no plain one follows, such as a loft's side or a thread's flank, and all of it is
/// freeform. Each scrap costs a fit about every axis known: a loft's 8,936 triangles took 4,379 of
/// them, and 7.4 seconds (decision 424-p2.1).
const SMOOTH: usize = 100;

/// The fewest triangles of a patch's rest that are tried as one face.
const WHOLE: usize = 32;

/// The patch's triangles not yet in a face: one face per connected piece, on the one surface that
/// goes through all of it, or freeform. No seed was tried in it yet, so it can be a face like any
/// other (decision 9-p22.11); a piece of few triangles isn't tried, as many surfaces go through one.
fn freeform_rest(ctx: &Ctx, members: &[u32], free: &mut [bool], model: &mut FaceModel) {
    for &seed in members {
        if !free[seed as usize] {
            continue;
        }
        free[seed as usize] = false;
        let mut piece = vec![seed];
        let mut k = 0;
        while let Some(&t) = piece.get(k) {
            k += 1;
            for &u in ctx.neighbours.get(t as usize).map(|n| n.as_slice()).unwrap_or(&[]).iter().flatten() {
                if free.get(u as usize) == Some(&true) {
                    free[u as usize] = false;
                    piece.push(u);
                }
            }
        }
        let whole = if piece.len() >= WHOLE { ctx.candidates(&piece).into_iter().filter(|s| piece.iter().all(|&t| ctx.on(s, t))).min_by_key(rank) } else { None };
        push(model, ctx, whole, piece);
    }
}

/// The face grown from `seed` on `surface`: free neighbours whose corners all lie on it, refitted
/// as the face doubles. When it stalls, the surface is refitted to the face and the neighbours
/// that failed are tried again, until a refit takes none of them in.
fn grow(ctx: &Ctx, seed: u32, surface: Surface, free: &[bool]) -> (Surface, Vec<u32>) {
    let mut surface = surface;
    let mut face = vec![seed];
    // 0: untried, 1: in the face, 2: tried and refused (for now).
    let mut state = vec![0u8; free.len()];
    state[seed as usize] = 1;
    let mut queue = VecDeque::from([seed]);
    let mut refused: Vec<u32> = Vec::new();
    let mut next_refit = 32usize;
    loop {
        while let Some(t) = queue.pop_front() {
            for &u in ctx.neighbours.get(t as usize).map(|n| n.as_slice()).unwrap_or(&[]).iter().flatten() {
                if free.get(u as usize) != Some(&true) || state[u as usize] != 0 {
                    continue;
                }
                if ctx.on(&surface, u) {
                    state[u as usize] = 1;
                    face.push(u);
                    queue.push_back(u);
                } else {
                    state[u as usize] = 2;
                    refused.push(u);
                }
            }
            // Refitted as the face doubles too: a surface fitted on the seed's few vertices can
            // take in the next face's triangles before a stall corrects it (the user's HYDRO_5:
            // 28 faces with these refits, 397 without; decision 132).
            if face.len() >= next_refit {
                next_refit *= 2;
                if let Some(s) = ctx.refit(&surface, &face) {
                    surface = s;
                }
            }
        }
        if refused.is_empty() {
            break;
        }
        // Stalled: refit to the face as it is, and try the refused again.
        let Some(s) = ctx.refit(&surface, &face) else { break };
        surface = s;
        let before = face.len();
        let mut still = Vec::new();
        for u in refused.drain(..) {
            if ctx.on(&surface, u) {
                state[u as usize] = 1;
                face.push(u);
                queue.push_back(u);
            } else {
                still.push(u);
            }
        }
        refused = still;
        if face.len() == before {
            break;
        }
    }
    (surface, face)
}

/// The free triangles coplanar with `seed` and joined to it (normals within 0.05°), as a plane
/// face, when they are clearly wider than the free triangles bordering them (three times, or twenty
/// for one triangle), and every vertex lies on the plane.
fn flat_face(ctx: &Ctx, seed: u32, free: &[bool]) -> Option<(Surface, Vec<u32>)> {
    let cos = 0.05f64.to_radians().cos();
    let normal = |t: u32| ctx.facets.get(t as usize).copied().flatten().map(|f| f.1);
    let n0 = normal(seed)?;
    let mut region = vec![seed];
    let mut seen: HashSet<u32> = HashSet::from([seed]);
    let mut border: Vec<u32> = Vec::new();
    let mut i = 0;
    while let Some(&t) = region.get(i) {
        i += 1;
        for &u in ctx.neighbours.get(t as usize).map(|n| n.as_slice()).unwrap_or(&[]).iter().flatten() {
            if !seen.insert(u) || free.get(u as usize) != Some(&true) {
                continue;
            }
            if normal(u).is_some_and(|n| geom::dot(n, n0) >= cos) {
                region.push(u);
            } else {
                border.push(u);
            }
        }
    }
    if border.is_empty() {
        return None;
    }
    let width = |tris: &[u32]| -> f64 {
        let area: f64 = tris.iter().filter_map(|&t| ctx.facets.get(t as usize).copied().flatten()).map(|f| f.2).sum();
        let pts = ctx.vertices(tris);
        let (lo, hi) = geom::bounds(pts.iter().copied()).unwrap_or(([0.0; 3], [0.0; 3]));
        let long = geom::norm(geom::sub(hi, lo));
        if long > 0.0 { area / long } else { 0.0 }
    };
    let mut around: Vec<f64> = border.iter().map(|&t| width(&[t])).collect();
    around.sort_by(f64::total_cmp);
    let median = around[around.len() / 2];
    // One triangle alone, as a pyramid's side is, must stand out more: it shows no edge across it
    // that is flat (decision 9-p20.2).
    if width(&region) < if region.len() < 2 { 20.0 } else { 3.0 } * median {
        return None;
    }
    let plane = fit3d::plane(&ctx.vertices(&region))?;
    (fit3d::max_residual(&plane, &ctx.vertices(&region)) <= ctx.eps).then_some((plane, region))
}

/// Free triangles round `seed` within its patch, breadth first, until they hold `want` vertices.
fn neighbourhood(ctx: &Ctx, seed: u32, free: &[bool], want: usize) -> Vec<u32> {
    let mut out = vec![seed];
    let mut seen: HashSet<u32> = HashSet::from([seed]);
    let mut verts: HashSet<u32> = HashSet::new();
    let add_verts = |t: u32, verts: &mut HashSet<u32>| {
        for &v in ctx.mesh.triangles.get(t as usize).map(|t| t.as_slice()).unwrap_or(&[]) {
            verts.insert(v);
        }
    };
    add_verts(seed, &mut verts);
    let mut queue = VecDeque::from([seed]);
    while let Some(t) = queue.pop_front() {
        if verts.len() >= want {
            break;
        }
        for &u in ctx.neighbours.get(t as usize).map(|n| n.as_slice()).unwrap_or(&[]).iter().flatten() {
            if free.get(u as usize) == Some(&true) && seen.insert(u) {
                out.push(u);
                add_verts(u, &mut verts);
                queue.push_back(u);
            }
        }
    }
    out
}

/// A facet is of the seed's size when its area is within this factor of the seed's.
const ALIKE_FACET: f64 = 1.25;

/// The free triangles of about `seed`'s area that join it through one another, breadth first,
/// until they have `want` vertices.
fn alike_facets(ctx: &Ctx, seed: u32, free: &[bool], want: usize) -> Vec<u32> {
    let area = |t: u32| ctx.facets.get(t as usize).copied().flatten().map_or(0.0, |f| f.2);
    let own = area(seed);
    let alike: Vec<bool> = free.iter().enumerate().map(|(t, f)| *f && (own / ALIKE_FACET..=own * ALIKE_FACET).contains(&area(t as u32))).collect();
    neighbourhood(ctx, seed, &alike, want)
}

/// Alike pieces' areas differ by at most this share of the bigger.
const ALIKE_AREA: f64 = 0.1;

/// Pieces of one surface of revolution cut apart, each too narrow to fix the surface on its own,
/// are fitted together. A piece is a connected set of curved faces. Pieces of about one area (a
/// chamfer cone's corners on a hex, or a pattern's equal rounds) are fitted as one, and when one
/// surface goes through every vertex of all of them, each piece becomes one face on it (decision
/// 6-p9b2.1). Golden hex-cone-chamfer's six corner pieces are each a band over 60° of turn under
/// a millimetre wide: many cones fit one within ε, and the faces grown in it were tilted cylinders
/// and cones; the six together fix the cone. Whether anything changed.
fn alike_pieces(ctx: &Ctx, model: &mut FaceModel) -> bool {
    let curved = |f: &Face| f.surface.as_ref().is_some_and(|s| !matches!(s, Surface::Plane { .. }));
    // The pieces: curved faces joined by mesh edges.
    let n = model.faces.len();
    let mut piece_of = vec![usize::MAX; n];
    let mut pieces: Vec<Vec<usize>> = Vec::new();
    for start in 0..n {
        if piece_of[start] != usize::MAX || !curved(&model.faces[start]) {
            continue;
        }
        let id = pieces.len();
        piece_of[start] = id;
        let mut piece = vec![start];
        let mut k = 0;
        while let Some(&f) = piece.get(k) {
            k += 1;
            for &t in &model.faces[f].triangles {
                for &u in ctx.neighbours.get(t as usize).map(|n| n.as_slice()).unwrap_or(&[]).iter().flatten() {
                    let g = model.of.get(u as usize).copied().unwrap_or(u32::MAX) as usize;
                    if g < n && piece_of[g] == usize::MAX && curved(&model.faces[g]) {
                        piece_of[g] = id;
                        piece.push(g);
                    }
                }
            }
        }
        pieces.push(piece);
    }
    let area = |p: &[usize]| p.iter().map(|&f| model.faces[f].area).sum::<f64>();
    let mut order: Vec<usize> = (0..pieces.len()).collect();
    order.sort_by(|&a, &b| area(&pieces[a]).total_cmp(&area(&pieces[b])));
    // Runs of pieces of about one area, each run fitted as one.
    let mut found: Vec<(Vec<usize>, Surface)> = Vec::new();
    let mut i = 0;
    while i < order.len() {
        let lo = area(&pieces[order[i]]);
        let mut j = i + 1;
        while j < order.len() && area(&pieces[order[j]]) <= lo / (1.0 - ALIKE_AREA) {
            j += 1;
        }
        if j - i >= 2 {
            let run: Vec<usize> = order[i..j].to_vec();
            let tris: Vec<u32> = run.iter().flat_map(|&p| pieces[p].iter().flat_map(|&f| model.faces[f].triangles.iter().copied())).collect();
            // A torus or a sphere only where no piece holds a cylinder or a cone: a circle goes
            // through the ends of any two equal walls side by side, so one torus goes through
            // every corner of a thin tube's bore and outside, and lies far off both between them
            // (#121).
            let ruled = |s: &Surface| matches!(s, Surface::Cylinder { .. } | Surface::Cone { .. });
            let held = run.iter().flat_map(|&p| &pieces[p]).any(|&f| model.faces[f].surface.as_ref().is_some_and(ruled));
            if let Some(s) = ctx.fit(&tris).filter(|s| ruled(s) || !(held || matches!(s, Surface::Plane { .. }))) {
                found.push((run, s));
            }
        }
        i = j;
    }
    if found.is_empty() {
        return false;
    }
    // Each piece of a fitted run: one face on the run's surface.
    for (run, s) in found {
        for p in run {
            let first = pieces[p][0];
            let mut tris = Vec::new();
            let mut total = 0.0;
            for &f in &pieces[p] {
                tris.append(&mut model.faces[f].triangles);
                total += model.faces[f].area;
                model.faces[f].area = 0.0;
            }
            model.faces[first] = Face { surface: Some(s.clone()), triangles: tris, area: total };
        }
    }
    let old = std::mem::take(&mut model.faces);
    model.of = vec![u32::MAX; ctx.mesh.triangles.len()];
    for f in old.into_iter().filter(|f| !f.triangles.is_empty()) {
        let id = model.faces.len() as u32;
        for &t in &f.triangles {
            model.of[t as usize] = id;
        }
        model.faces.push(f);
    }
    true
}

/// Joins adjacent faces on one surface (an exporter or the growing can split one face), and
/// adjacent freeform faces.
/// Two known axes are copies of one when parallel within about 0.6° ...
const COPY_DOT: f64 = 0.99995;
/// ... and within this many ε of each other beside the facets being fitted.
const COPY_EPS: f64 = 10.0;

/// A fingerprint of two faces in order: their surfaces bit for bit and their triangles, all that
/// `merge`'s answer for the pair depends on.
fn fingerprint(a: &Face, b: &Face) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for f in [a, b] {
        f.surface.as_ref().map(surface_bits).hash(&mut h);
        f.triangles.hash(&mut h);
    }
    h.finish()
}

/// A surface's kind and parameters as exact bits.
fn surface_bits(s: &Surface) -> (u8, Vec<u64>) {
    let v = |p: &V3| p.iter().map(|x| x.to_bits()).collect::<Vec<u64>>();
    match s {
        Surface::Plane { point, normal } => (0, [v(point), v(normal)].concat()),
        Surface::Cylinder { origin, axis, radius } => (1, [v(origin), v(axis), vec![radius.to_bits()]].concat()),
        Surface::Cone { apex, axis, half_angle } => (2, [v(apex), v(axis), vec![half_angle.to_bits()]].concat()),
        Surface::Sphere { centre, radius } => (3, [v(centre), vec![radius.to_bits()]].concat()),
        Surface::Torus { centre, axis, major, minor } => (4, [v(centre), v(axis), vec![major.to_bits(), minor.to_bits()]].concat()),
    }
}

/// How far, in ε, the smaller of two faces may lie from the bigger one's surface for a refit
/// through both to be tried. Both together fit about the bigger one, so a refit can't take in
/// points that far off it. On the threaded rod the refits that joined two faces had the smaller
/// within 5.7 ε; of those that failed, 3,601 of 5,615 had it beyond 50 ε (#11, decision 250).
const REFIT_REACH: f64 = 100.0;

/// Whether every point of `small` lies within [`REFIT_REACH`] ε of `big`.
fn within_reach(big: &Surface, small: &[V3], eps: f64) -> bool {
    small.iter().all(|p| big.distance(*p) <= REFIT_REACH * eps)
}

/// Whether the groups of faces rooted at `ra` and `rb` (each joined pair found on one surface) are
/// one face together: two lone faces always, a bigger group only when the biggest face's surface,
/// as it is or refitted, goes through all of it, as the joined face's surface must. Pairs alone chain: a
/// sliver of a triangle where a hex's side touches the circle of its top lies on both planes, and
/// joined the side to the top through it (golden hex-cone-chamfer).
fn joins(ctx: &Ctx, model: &FaceModel, members: &[Vec<usize>], ra: usize, rb: usize) -> bool {
    if members[ra].len() + members[rb].len() <= 2 {
        return true;
    }
    let ids: Vec<usize> = members[ra].iter().chain(&members[rb]).copied().collect();
    let biggest = ids.iter().copied().max_by(|&a, &b| model.faces[a].area.total_cmp(&model.faces[b].area)).unwrap_or(ra);
    let Some(s) = &model.faces[biggest].surface else { return true };
    let tris: Vec<u32> = ids.iter().flat_map(|&i| model.faces[i].triangles.iter().copied()).collect();
    ctx.vertices(&tris).iter().all(|p| s.distance(*p) <= ctx.eps) || ctx.refit(s, &tris).is_some()
}

fn merge(ctx: &Ctx, model: &mut FaceModel) {
    let n = model.faces.len();
    let mut parent: Vec<usize> = (0..n).collect();
    fn root(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    // Adjacent pairs.
    let mut pairs: HashSet<(u32, u32)> = HashSet::new();
    for (t, nb) in ctx.neighbours.iter().enumerate() {
        let a = model.of.get(t).copied().unwrap_or(u32::MAX);
        for &u in nb.iter().flatten() {
            let b = model.of.get(u as usize).copied().unwrap_or(u32::MAX);
            if a != b && a != u32::MAX && b != u32::MAX {
                pairs.insert((a.min(b), a.max(b)));
            }
        }
    }
    let mut pairs: Vec<(u32, u32)> = pairs.into_iter().collect();
    pairs.sort_unstable();
    // Each group's faces, by its root.
    let mut members: Vec<Vec<usize>> = (0..n).map(|i| vec![i]).collect();
    // Each face's vertices, found once: a big face borders many small ones (#11).
    let mut known: HashMap<u32, std::rc::Rc<Vec<V3>>> = HashMap::new();
    for (a, b) in pairs {
        let (fa, fb) = (&model.faces[a as usize], &model.faces[b as usize]);
        let key = fingerprint(fa, fb);
        if ctx.apart.borrow().contains(&key) {
            continue;
        }
        let mut verts = |f: u32| known.entry(f).or_insert_with(|| std::rc::Rc::new(ctx.vertices(&model.faces[f as usize].triangles))).clone();
        let same = match (&fa.surface, &fb.surface) {
            (None, None) => true,
            (Some(sa), Some(sb)) => {
                std::mem::discriminant(sa) == std::mem::discriminant(sb)
                    && ((verts(b).iter().all(|p| sa.distance(*p) <= ctx.eps)
                        && verts(a).iter().all(|p| sb.distance(*p) <= ctx.eps))
                        // Or one surface through both (each fitted on a part, a little apart).
                        || ({
                            let (big, small) = if fa.triangles.len() >= fb.triangles.len() { (sa, b) } else { (sb, a) };
                            within_reach(big, &verts(small), ctx.eps)
                        } && ctx.refit(sa, &[fa.triangles.as_slice(), fb.triangles.as_slice()].concat()).is_some()))
            }
            _ => false,
        };
        if !same {
            ctx.apart.borrow_mut().insert(key);
        }
        if same {
            let (ra, rb) = (root(&mut parent, a as usize), root(&mut parent, b as usize));
            if ra != rb && joins(ctx, model, &members, ra, rb) {
                parent[rb] = ra;
                let moved = std::mem::take(&mut members[rb]);
                members[ra].extend(moved);
            }
        }
    }
    let mut groups: HashMap<usize, Vec<usize>> = HashMap::new();
    for i in 0..n {
        let r = root(&mut parent, i);
        groups.entry(r).or_default().push(i);
    }
    if groups.len() == n {
        return;
    }
    let mut keys: Vec<usize> = groups.keys().copied().collect();
    keys.sort_unstable();
    let old = std::mem::take(&mut model.faces);
    model.of = vec![u32::MAX; ctx.mesh.triangles.len()];
    for k in keys {
        let ids = &groups[&k];
        let tris: Vec<u32> = ids.iter().flat_map(|&i| old[i].triangles.iter().copied()).collect();
        // The biggest member's surface, refitted to all of it when that still fits.
        let biggest = ids.iter().copied().max_by(|&a, &b| old[a].area.total_cmp(&old[b].area)).unwrap_or(k);
        let surface = old[biggest].surface.clone().map(|s| ctx.refit(&s, &tris).unwrap_or(s));
        push(model, ctx, surface, tris);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_face_far_off_the_bigger_ones_surface_is_never_refitted_with_it() {
        let shaft = Surface::Cylinder { origin: [0.0; 3], axis: [0.0, 0.0, 1.0], radius: 5.0 };
        let eps = 1e-3;
        // A piece of the shaft fitted a little apart: tried.
        assert!(within_reach(&shaft, &[[5.002, 0.0, 1.0], [0.0, 4.999, 2.0]], eps));
        // A thread's flank 0.5 mm off it: not.
        assert!(!within_reach(&shaft, &[[5.002, 0.0, 1.0], [5.5, 0.0, 2.0]], eps));
    }
    use crate::stl::Soup;

    #[test]
    fn a_round_that_ends_short_of_its_wall_touches_it() {
        let mesh = Mesh::weld(&Soup { triangles: vec![[[0.0; 3], [10.0, 0.0, 0.0], [0.0, 10.0, 10.0]]], ascii: false }, 1e-9);
        let ctx = Ctx::new(&mesh);
        // A round of radius 3 along z beside a flat face square to y, `y` from its axis.
        let beside = |y: f64, normal: V3| {
            let faces = [Surface::Cylinder { origin: [0.0; 3], axis: [0.0, 0.0, 1.0], radius: 3.0 }, Surface::Plane { point: [-5.0, y, 1.0], normal }];
            let model = FaceModel { faces: faces.map(|s| Face { surface: Some(s), triangles: Vec::new(), area: 1.0 }).to_vec(), ..FaceModel::default() };
            touching(&ctx, &model, (0, 1)) && touching(&ctx, &model, (1, 0))
        };
        assert!(beside(3.0 + 0.5 * ctx.eps, [0.0, 1.0, 0.0]) && beside(-3.0, [0.0, 1.0, 0.0]));
        // A wall that cuts into the round or stands off it, and one across the round's end.
        assert!(!beside(3.0 - 3.0 * ctx.eps, [0.0, 1.0, 0.0]) && !beside(3.0 + 3.0 * ctx.eps, [0.0, 1.0, 0.0]) && !beside(3.0, [0.0, 0.0, 1.0]));
    }

    #[test]
    fn a_round_takes_its_last_strip_where_one_cylinder_holds_both() {
        // A quarter round of radius 3, 10 high, of 22 facets and a last flat strip, `end` its far side.
        let swallowed = |end: [f64; 2]| {
            let at = |j: usize| (std::f64::consts::FRAC_PI_2 * j as f64 / 23.0).sin_cos();
            let mut edges: Vec<[f64; 2]> = (0..23).map(at).map(|(s, c)| [3.0 * c, 3.0 * s]).collect();
            edges.push(end);
            let up = |p: [f64; 2], z: f64| [p[0], p[1], z];
            let triangles = edges.windows(2).flat_map(|w| [[up(w[0], 0.0), up(w[1], 0.0), up(w[1], 10.0)], [up(w[0], 0.0), up(w[1], 10.0), up(w[0], 10.0)]]).collect();
            let mesh = Mesh::weld(&Soup { triangles, ascii: false }, 1e-9);
            let ctx = Ctx::new(&mesh);
            let mut model = FaceModel { of: (0..46).map(|t| u32::from(t >= 44)).collect(), ..FaceModel::default() };
            // The round's own fit leans to one side: right at its start, off at its end.
            let round = Surface::Cylinder { origin: [-4e-4, 0.0, 0.0], axis: [0.0, 0.0, 1.0], radius: 3.0004 };
            assert!(round.distance(up([0.0, 3.0], 0.0)) > ctx.eps);
            model.faces.push(Face { surface: Some(round), triangles: (0..44).collect(), area: 45.0 });
            model.faces.push(Face { surface: ctx.fit(&[44, 45]), triangles: vec![44, 45], area: 2.0 });
            swallow(&ctx, &mut model);
            let Some(Surface::Cylinder { radius, .. }) = model.faces[0].surface else { panic!("a cylinder") };
            (model.faces.len(), radius)
        };
        let (faces, radius) = swallowed([0.0, 3.0]);
        assert!(faces == 1 && (radius - 3.0).abs() < 1e-5, "{faces} {radius}");
        // A strip that leaves the round is a wall of its own, and the round stays as it was.
        assert_eq!(swallowed([-0.3, 3.0]), (2, 3.0004));
    }

    #[test]
    fn a_sliver_on_two_planes_never_joins_them() {
        // A top (z = 1) and a wall (x = 1) meet at P; the sliver X lies on both within ε, beside
        // each, as where a hex's side touches the circle of its top (golden hex-cone-chamfer).
        let d = 1e-5;
        let (p, q, r) = ([1.0, 0.4, 1.0], [1.0, 0.6, 1.0], [1.0 + d, 0.5, 1.0 - d]);
        let (u, s) = ([2.0, 0.5, 1.0], [1.0, 0.5, 0.0]);
        let top = [[p, q, u], [q, [2.0, 1.0, 1.0], u]];
        let wall = [[p, r, s], [p, s, [1.0, 0.0, 0.0]]];
        let soup = Soup { triangles: vec![top[0], top[1], [q, p, r], wall[0], wall[1]], ascii: false };
        let mesh = Mesh::weld(&soup, 1e-9);
        let ctx = Ctx::new(&mesh);
        let mut model = FaceModel { of: vec![0, 0, 1, 2, 2], ..FaceModel::default() };
        for tris in [vec![0, 1], vec![2], vec![3, 4]] {
            let area = tris.iter().map(|&t: &u32| ctx.facets[t as usize].map_or(0.0, |f| f.2)).sum();
            model.faces.push(Face { surface: ctx.fit(&tris), triangles: tris, area });
        }
        merge(&ctx, &mut model);
        // The wall stays apart from the top.
        let faces: Vec<Vec<u32>> = model.faces.iter().map(|f| { let mut t = f.triangles.clone(); t.sort_unstable(); t }).collect();
        assert!(faces.iter().all(|f| !(f.contains(&0) && f.contains(&3))), "{faces:?}");
    }

    #[test]
    fn a_chamfer_round_a_corner_turns_about_the_corners_axis() {
        // A quarter of a bore of radius 10, 5 deep, and the 45° chamfer of 2.4 at its mouth. The
        // chamfer is one strip between two circles that are cut into 10 and 11 steps, so no cone
        // is found from its facets alone. It came as a sphere.
        let at = |r: f64, k: usize, n: usize, z: f64| {
            let t = std::f64::consts::FRAC_PI_2 * k as f64 / n as f64;
            [r * t.cos(), r * t.sin(), z]
        };
        let mut soup = Soup::default();
        for k in 0..10 {
            let (a, b) = (at(10.0, k, 10, 0.0), at(10.0, k + 1, 10, 0.0));
            soup.triangles.extend([[a, b, [b[0], b[1], -5.0]], [a, [b[0], b[1], -5.0], [a[0], a[1], -5.0]]]);
        }
        for k in 0..11 {
            soup.triangles.push([at(12.4, k, 11, 2.4), at(12.4, k + 1, 11, 2.4), at(10.0, k.min(10), 10, 0.0)]);
        }
        for k in 0..10 {
            soup.triangles.push([at(10.0, k, 10, 0.0), at(12.4, k + 1, 11, 2.4), at(10.0, k + 1, 10, 0.0)]);
        }
        let mesh = Mesh::weld(&soup, 1e-9);
        let ctx = Ctx::new(&mesh);
        let mut model = FaceModel { of: (0..41).map(|t| u32::from(t >= 20)).collect(), ..FaceModel::default() };
        for (tris, surface) in [((0..20).collect::<Vec<u32>>(), Surface::Cylinder { origin: [0.0; 3], axis: [0.0, 0.0, 1.0], radius: 10.0 }), ((20..41).collect(), Surface::Sphere { centre: [0.0, 0.0, 12.4], radius: 15.93 })] {
            let area = tris.iter().map(|&t| ctx.facets[t as usize].map_or(0.0, |f| f.2)).sum();
            model.faces.push(Face { surface: Some(surface), triangles: tris, area });
        }
        simplify(&ctx, &mut model);
        assert!(matches!(model.faces[1].surface, Some(Surface::Cone { half_angle, .. }) if (half_angle - 45f64.to_radians()).abs() < 1e-3), "{:?}", model.faces[1].surface);
    }

    #[test]
    fn alike_bands_apart_on_one_cone_get_that_cone() {
        // Three bands of a cone (apex 20 mm up the z axis, half angle 60°), each over 60° of turn
        // and 1 mm of height in three rings (two circles alone lie on a sphere too), 120° apart: a
        // hex's chamfer corners. Each is fitted alone first.
        let k = 3f64.sqrt();
        let at = |deg: f64, z: f64| {
            let (r, t) = ((20.0 - z) * k, deg.to_radians());
            [r * t.cos(), r * t.sin(), z]
        };
        let mut soup = Soup::default();
        for band in 0..3 {
            for i in 0..12 {
                let (a, b) = (120.0 * band as f64 + 5.0 * i as f64, 120.0 * band as f64 + 5.0 * (i + 1) as f64);
                for (lo, hi) in [(14.0, 14.5), (14.5, 15.0)] {
                    soup.triangles.push([at(a, lo), at(b, lo), at(b, hi)]);
                    soup.triangles.push([at(a, lo), at(b, hi), at(a, hi)]);
                }
            }
        }
        let mesh = Mesh::weld(&soup, 1e-9);
        let ctx = Ctx::new(&mesh);
        let mut model = FaceModel { of: (0..144).map(|t| t / 48).collect(), ..FaceModel::default() };
        for band in 0..3u32 {
            let tris: Vec<u32> = (48 * band..48 * (band + 1)).collect();
            let area = tris.iter().map(|&t| ctx.facets[t as usize].map_or(0.0, |f| f.2)).sum();
            model.faces.push(Face { surface: Some(Surface::Cylinder { origin: [0.0; 3], axis: [1.0, 0.0, 0.0], radius: 1.0 }), triangles: tris, area });
        }
        assert!(alike_pieces(&ctx, &mut model));
        assert_eq!(model.faces.len(), 3);
        for f in &model.faces {
            let Some(Surface::Cone { apex, axis, half_angle }) = f.surface else { panic!("{:?}", f.surface) };
            assert!(axis[2].abs() > 1.0 - 1e-6 && geom::norm(geom::sub(apex, [0.0, 0.0, 20.0])) < 1e-3 && (half_angle - 60f64.to_radians()).abs() < 1e-4, "{:?}", f.surface);
        }
    }

    #[test]
    fn a_smooth_surface_that_nothing_fits_is_given_up_early() {
        // A dented sheet, 60 x 60, whose bend changes from facet to facet.
        let at = |i: usize, k: usize| {
            let (x, y) = (i as f64, k as f64);
            [x, y, 3.0 * (0.31 * x).sin() * (0.37 * y).cos() + 0.02 * x * y]
        };
        let mut soup = Soup::default();
        for i in 0..60 {
            for k in 0..60 {
                soup.triangles.push([at(i, k), at(i + 1, k), at(i + 1, k + 1)]);
                soup.triangles.push([at(i, k), at(i + 1, k + 1), at(i, k + 1)]);
            }
        }
        let mesh = Mesh::weld(&soup, 1e-9);
        let ctx = Ctx::new(&mesh);
        let members: Vec<u32> = (0..mesh.triangles.len() as u32).collect();
        let mut model = FaceModel { of: vec![u32::MAX; members.len()], ..FaceModel::default() };
        grow_patch(&ctx, &members, &mut model, &|| false);
        // The scraps tried, and the rest whole: not a scrap for every few facets.
        let largest = model.faces.iter().map(|f| f.triangles.len()).max().unwrap_or(0);
        assert!(model.faces.len() < 2 * SMOOTH && largest > members.len() / 2, "{} faces, the largest of {largest}", model.faces.len());
        assert_eq!(model.faces.iter().map(|f| f.triangles.len()).sum::<usize>(), members.len());
        assert!(model.of.iter().all(|&f| (f as usize) < model.faces.len()));
    }

    /// A countersink's cone, 9 to 4.5 mm across at 45°, in rings of staggered facets, as float32.
    fn countersink() -> Soup {
        let at = |ring: usize, k: usize| {
            let (r, t) = (4.5 - 0.375 * ring as f64, std::f64::consts::TAU * (k as f64 + 0.5 * (ring % 2) as f64) / 48.0);
            [r * t.cos(), 5.0 - 0.375 * ring as f64, 50.0 + r * t.sin()].map(|v| f64::from(v as f32))
        };
        let mut soup = Soup::default();
        for ring in 0..6 {
            for k in 0..48 {
                let (near, next) = if ring % 2 == 0 { (k, k + 1) } else { (k + 1, k + 1) };
                soup.triangles.push([at(ring, k), at(ring, k + 1), at(ring + 1, near)]);
                soup.triangles.push([at(ring + 1, near), at(ring, if ring % 2 == 0 { k + 1 } else { k }), at(ring + 1, if ring % 2 == 0 { next } else { k })]);
            }
        }
        soup
    }

    #[test]
    fn a_whole_cone_is_one_face_with_the_list_of_axes_full() {
        let mesh = Mesh::weld(&countersink(), 1e-9);
        let ctx = Ctx::new(&mesh);
        // A freeform arm's scraps came first: 64 axes that have nothing to do with the cone.
        for k in 0..64 {
            let t = 0.1 * k as f64;
            ctx.note_axis(&Surface::Cylinder { origin: [40.0 + k as f64, 0.0, 0.0], axis: geom::unit([t.cos(), t.sin(), 1.0]).expect("an axis"), radius: 5.0 });
        }
        let members: Vec<u32> = (0..mesh.triangles.len() as u32).collect();
        let mut grown = FaceModel { of: vec![u32::MAX; members.len()], ..FaceModel::default() };
        grow_patch(&ctx, &members, &mut grown, &|| false);
        assert!(grown.faces.len() > 1, "grown from facets it is scraps");
        let s = one_surface(&ctx, &members);
        assert!(matches!(s, Some(Surface::Cone { half_angle, .. }) if (half_angle - 45f64.to_radians()).abs() < 1e-3), "{s:?}");
        // A few of its facets alone aren't: many surfaces go through them.
        assert!(one_surface(&ctx, &members[..12]).is_none());
    }

    /// A cylinder of radius 20 about Z: rows of points at three heights, and `off` more, spread
    /// round the foot, as far outside it as `by` says.
    fn rows_and_strays(off: usize, by: impl Fn(usize) -> f64) -> Vec<V3> {
        let at = |k: usize, n: usize, r: f64, z: f64| {
            let t = std::f64::consts::TAU * k as f64 / n as f64;
            [r * t.cos(), r * t.sin(), z]
        };
        (0..3).flat_map(|row| (0..32).map(move |k| at(k, 32, 20.0, 10.0 * row as f64))).chain((0..off).map(|k| at(k, off, 20.0 + by(k), 0.01 * (k % 7) as f64))).collect()
    }

    /// A wall whose foot took in more points of the round beside it than it has of its own (the
    /// user's 3-Way module, golden block-all-round): the true cylinder is found, from a tilted axis.
    #[test]
    fn a_cylinder_is_found_among_the_points_of_the_round_beside_it() {
        let points = rows_and_strays(150, |k| 0.004 * (k % 11) as f64 / 10.0 + 0.0005);
        let tilted = geom::unit([1e-4, -2e-4, 1.0]).unwrap();
        let Some(Surface::Cylinder { axis, radius, .. }) = exact_cylinder(&points, [0.003, -0.002, 10.0], tilted, 1e-4) else { panic!("no cylinder") };
        assert!((radius - 20.0).abs() < 1e-4 && geom::norm(geom::cross(axis, [0.0, 0.0, 1.0])) < 1e-5, "{radius} {axis:?}");
    }

    /// Points that lie on no cylinder that closely (here a barrel, 0.004 mm proud half way) give none.
    #[test]
    fn a_shape_that_is_only_nearly_a_cylinder_is_not_made_one() {
        let points: Vec<V3> = (0..12).flat_map(|row| (0..32).map(move |k| {
            let (t, z) = (std::f64::consts::TAU * k as f64 / 32.0, row as f64 / 11.0);
            let r = 20.0 + 0.004 * (std::f64::consts::PI * z).sin() + 0.001 * ((k * 7 + row * 5) % 9) as f64 / 8.0;
            [r * t.cos(), r * t.sin(), 20.0 * z]
        })).collect();
        assert!(exact_cylinder(&points, [0.0; 3], [0.0, 0.0, 1.0], 1e-4).is_none());
    }

    /// The solid that `profile` ((radius, height) points in order, the first and last on the axis)
    /// turns, meshed as most exporters do: `n` facets round, and points only at the profile's.
    fn turned(profile: &[(f64, f64)], n: usize) -> Soup {
        turned_at(profile, &(0..n).map(|i| std::f64::consts::TAU * i as f64 / n as f64).collect::<Vec<f64>>())
    }

    /// [`turned`], with the facets' edges at `angles`.
    fn turned_at(profile: &[(f64, f64)], angles: &[f64]) -> Soup {
        let n = angles.len();
        let mut soup = Soup::default();
        let at = |i: usize, (r, z): (f64, f64)| {
            let t = angles[i % n];
            [r * t.cos(), r * t.sin(), z]
        };
        for w in profile.windows(2) {
            for i in 0..n {
                let (a, b, c, d) = (at(i, w[0]), at(i + 1, w[0]), at(i + 1, w[1]), at(i, w[1]));
                if w[0].0 > 0.0 {
                    soup.triangles.push([a, b, c]);
                }
                if w[1].0 > 0.0 {
                    soup.triangles.push([a, c, d]);
                }
            }
        }
        soup
    }

    #[test]
    fn a_thin_tubes_two_walls_are_two_cylinders() {
        // Bore and outside differ in area by 5%, and their four rings of points lie on one torus
        // too (#121): 3.8 mm off a tall tube's walls at mid height, and a ring lower than it is
        // wide has the walls of a shallow groove.
        let n = 48;
        let at = |i: usize, r: f64, z: f64| {
            let t = std::f64::consts::TAU * (i % n) as f64 / n as f64;
            [r * t.cos(), r * t.sin(), z]
        };
        for h in [8.0, 0.2] {
            let mut soup = Soup::default();
            for i in 0..n {
                for ((r0, z0), (r1, z1)) in [((9.0, 0.0), (9.5, 0.0)), ((9.5, 0.0), (9.5, h)), ((9.5, h), (9.0, h)), ((9.0, h), (9.0, 0.0))] {
                    soup.triangles.push([at(i, r0, z0), at(i + 1, r0, z0), at(i + 1, r1, z1)]);
                    soup.triangles.push([at(i, r0, z0), at(i + 1, r1, z1), at(i, r1, z1)]);
                }
            }
            let m = faces(&Mesh::weld(&soup, 1e-9));
            assert_eq!(m.counts(), vec![("cylinder", 2), ("plane", 2)], "{h} high: {:?}", m.faces.iter().map(|f| &f.surface).collect::<Vec<_>>());
        }
    }

    #[test]
    fn alike_walls_with_their_chamfers_are_never_one_torus() {
        // The two halves two flats leave of a round head and its chamfer (#121): each a cylinder
        // and a cone, 90° of turn, with points at three heights, all on one torus.
        let rings = [(20.0, 10.0), (20.0, 29.0), (19.0, 30.0)];
        let at = |deg: f64, (r, z): (f64, f64)| [r * deg.to_radians().cos(), r * deg.to_radians().sin(), z];
        let mut soup = Soup::default();
        for half in 0..2 {
            for w in rings.windows(2) {
                for i in 0..24 {
                    let (a, b) = (180.0 * half as f64 - 45.0 + 3.75 * i as f64, 180.0 * half as f64 - 45.0 + 3.75 * (i + 1) as f64);
                    soup.triangles.push([at(a, w[0]), at(b, w[0]), at(b, w[1])]);
                    soup.triangles.push([at(a, w[0]), at(b, w[1]), at(a, w[1])]);
                }
            }
        }
        let m = faces(&Mesh::weld(&soup, 1e-9));
        assert_eq!(m.counts(), vec![("cone", 2), ("cylinder", 2)], "{:?}", m.faces.iter().map(|f| &f.surface).collect::<Vec<_>>());
    }

    #[test]
    fn a_plain_wall_on_a_fillet_is_a_cylinder() {
        // A boss 30 mm high on a round plate, its foot rounded. Its wall has points at its top and
        // its foot only, and one torus goes through those and the round's next ring, 0.5 mm off
        // the wall at mid height.
        let mut profile = vec![(0.0, 0.0), (40.0, 0.0), (40.0, 5.0)];
        profile.extend((0..=12).map(|k| (7.5 * k as f64).to_radians()).map(|t| (25.0 - 5.0 * t.sin(), 10.0 - 5.0 * t.cos())));
        profile.extend([(20.0, 40.0), (0.0, 40.0)]);
        let m = faces(&Mesh::weld(&turned(&profile, 96), 1e-9));
        assert_eq!(m.counts(), vec![("cylinder", 2), ("plane", 3), ("torus", 1)], "{:?}", m.faces.iter().map(|f| &f.surface).collect::<Vec<_>>());
    }

    #[test]
    fn a_facets_depth_is_its_widths_however_its_strip_is_cut() {
        // Golden hole-stacks from a coarse mesh: a wall of radius 5.5 has strips 21.6 degrees wide with
        // a point partway across, and others 21.0 degrees wide cut corner to corner. The narrower
        // one's middle is the deeper of the two.
        let at = |deg: f64, z: f64| [5.5 * deg.to_radians().cos(), 5.5 * deg.to_radians().sin(), z];
        let soup = Soup { triangles: vec![[at(0.0, 0.0), at(21.6, 0.0), at(12.0, 1.1)], [at(90.0, 0.0), at(111.0, 0.0), at(111.0, 2.4)]], ..Soup::default() };
        let mesh = Mesh::weld(&soup, 1e-9);
        let ctx = Ctx::new(&mesh);
        let wall = Surface::Cylinder { origin: [0.0; 3], axis: [0.0, 0.0, 1.0], radius: 5.5 };
        let middle = |t: usize| ctx.facets[t].map_or(0.0, |f| wall.distance(f.0));
        assert!(middle(1) > middle(0) + 0.005, "{} {}", middle(0), middle(1));
        assert!(ctx.depth(&wall, 1) < ctx.depth(&wall, 0), "{} {}", ctx.depth(&wall, 0), ctx.depth(&wall, 1));
    }

    #[test]
    fn a_lone_triangle_with_its_corners_on_a_round_wall_is_the_walls() {
        // A wall of radius 5.5, 36 facets round. On its top edge stands a triangle 20 degrees wide,
        // twice a facet: its corners are on the wall, its middle deeper than any of the wall's own.
        // Read as a flat of its own, as the facets of a coarse mesh can be, it goes to the wall.
        let at = |deg: f64, z: f64| [5.5 * deg.to_radians().cos(), 5.5 * deg.to_radians().sin(), z];
        let mut soup = turned(&[(5.5, 0.0), (5.5, 10.0)], 36);
        soup.triangles.push([at(0.0, 10.0), at(10.0, 10.0), at(20.0, 11.0)]);
        let mesh = Mesh::weld(&soup, 1e-9);
        let mut m = faces(&mesh);
        assert_eq!(m.counts(), vec![("cylinder", 1)]);
        let t = mesh.triangles.len() as u32 - 1;
        let mut lone = m.faces[0].clone();
        let (point, normal) = (mesh.corners(t as usize).expect("corners")[0], mesh.normal_area(t as usize).expect("a normal").0);
        (lone.triangles, lone.surface) = (vec![t], Some(Surface::Plane { point, normal }));
        m.faces[0].triangles.retain(|x| *x != t);
        m.faces.push(lone);
        m.of[t as usize] = 1;
        assert!(swallow(&Ctx::new(&mesh), &mut m));
        assert_eq!(m.counts(), vec![("cylinder", 1)]);
    }

    #[test]
    fn an_arcs_wide_last_strip_is_the_arcs() {
        // A blade's side of radius 22.1 in strips of 5.45 degrees, the last one twice as wide, and
        // another wall somewhere else, of radius 4.
        let strips = |x: f64, r: f64, angles: &[f64]| {
            let at = |deg: f64, z: f64| [x + r * deg.to_radians().cos(), r * deg.to_radians().sin(), z];
            angles.windows(2).flat_map(|w| [[at(w[0], 0.0), at(w[1], 0.0), at(w[1], 9.0)], [at(w[0], 0.0), at(w[1], 9.0), at(w[0], 9.0)]]).collect::<Vec<_>>()
        };
        // The arc's faces: how many, with that wall in strips so wide and the last strip that wide.
        let faces = |wall: f64, last: f64| {
            let mut arc: Vec<f64> = (0..13).map(|k| 5.45 * k as f64).collect();
            arc.push(arc[12] + last);
            let mut triangles = strips(0.0, 22.1, &arc);
            triangles.extend(strips(100.0, 4.0, &(0..12).map(|k| wall * k as f64).collect::<Vec<_>>()));
            let mesh = Mesh::weld(&Soup { triangles, ..Soup::default() }, 1e-9);
            let ctx = Ctx::new(&mesh);
            let mut model = FaceModel { of: vec![u32::MAX; mesh.triangles.len()], complete: true, ..FaceModel::default() };
            for (x, tris) in [(Some(0.0), 0..24), (None, 24..26), (Some(100.0), 26..48)] {
                let tris: Vec<u32> = tris.collect();
                let s = x.map(|x| Surface::Cylinder { origin: [x, 0.0, 0.0], axis: [0.0, 0.0, 1.0], radius: if x > 0.0 { 4.0 } else { 22.1 } });
                push(&mut model, &ctx, s.or_else(|| ctx.fit(&tris)), tris);
            }
            swallow(&ctx, &mut model);
            model.faces.len() - 1
        };
        assert_eq!(faces(25.0, 10.4), 1, "as deep as the mesh's chords elsewhere");
        assert_eq!(faces(10.0, 10.4), 2, "deeper than any chord of the mesh: a flat");
        assert_eq!(faces(25.0, 13.0), 2, "more than twice as wide: a flat");
    }

    #[test]
    fn a_coarse_rounds_rim_on_a_flat_is_tangent() {
        // A post of radius 6, its foot's edge rounded 2 mm, 16 facets round. The round's rim on the
        // flat foot has radius 4, and the middle of each of its chords is 0.08 mm inside it, where
        // the round leans 2.2 degrees.
        let mut profile = vec![(0.0, 0.0)];
        profile.extend((-4..=0).map(|k| (22.5 * f64::from(k)).to_radians()).map(|t| (4.0 + 2.0 * t.cos(), 2.0 + 2.0 * t.sin())));
        profile.extend([(6.0, 10.0), (0.0, 10.0)]);
        let mesh = Mesh::weld(&turned(&profile, 16), 1e-9);
        let m = faces(&mesh);
        assert_eq!(m.counts(), vec![("cylinder", 1), ("plane", 2), ("torus", 1)], "{:?}", m.faces.iter().map(|f| &f.surface).collect::<Vec<_>>());
        let tangent = m.edges.iter().filter(|e| e.kind == EdgeKind::Tangent && e.angle_deg < 0.01).count();
        assert_eq!((tangent, m.edges.len()), (2, 3), "{:?}", m.edges.iter().map(|e| (e.kind, e.angle_deg)).collect::<Vec<_>>());
        let blends = crate::blends::blends(&mesh, &m);
        assert!(matches!(blends.blends.as_slice(), [b] if matches!(b.kind, crate::blends::BlendKind::Fillet { r } if (r - 2.0).abs() < 1e-3)), "{:?}", blends.blends);
    }

    #[test]
    fn a_low_wall_between_two_rounds_is_a_cylinder() {
        // A disc 10 mm thick, its rims rounded 2 mm in 12 steps. The wall between is 6 mm high, its
        // facets 0.35 mm wide with points at their ends only, so the points nearest any facet are
        // the rounds' as much as the wall's (a half-round end of the user's perno stond, read as
        // dozens of small tori).
        let round = |from: f64, z: f64| (0..=12).map(move |k| (from + 7.5 * k as f64).to_radians()).map(move |t| (18.0 + 2.0 * t.cos(), z + 2.0 * t.sin()));
        let mut profile = vec![(0.0, 0.0)];
        profile.extend(round(-90.0, 2.0));
        profile.extend(round(0.0, 8.0));
        profile.push((0.0, 10.0));
        let m = faces(&Mesh::weld(&turned(&profile, 360), 1e-9));
        assert_eq!(m.counts(), vec![("cylinder", 1), ("plane", 2), ("torus", 2)], "{:?}", m.faces.iter().map(|f| (f.triangles.len(), &f.surface)).collect::<Vec<_>>());
    }

    /// The face of each band of `rows` ((radius, height), turned) after [`give_back`], and each face's
    /// kind. `of`: each band's face before; a face is fitted afresh, or is what `given` says.
    fn given_back(rows: &[(f64, f64)], of: &[u32], given: &[(usize, Option<Surface>)]) -> (Vec<u32>, Vec<&'static str>) {
        given_back_at(rows, &(0..96).map(|i| std::f64::consts::TAU * i as f64 / 96.0).collect::<Vec<f64>>(), of, given)
    }

    /// [`given_back`], with the facets' edges at `angles`.
    fn given_back_at(rows: &[(f64, f64)], angles: &[f64], of: &[u32], given: &[(usize, Option<Surface>)]) -> (Vec<u32>, Vec<&'static str>) {
        let n = angles.len();
        let mesh = Mesh::weld(&turned_at(rows, angles), 1e-9);
        let ctx = Ctx::new(&mesh);
        let mut model = FaceModel { of: vec![u32::MAX; mesh.triangles.len()], ..FaceModel::default() };
        for f in 0..=*of.iter().max().unwrap() {
            let tris: Vec<u32> = (0..mesh.triangles.len() as u32).filter(|t| of[*t as usize / (2 * n)] == f).collect();
            let surface = given.iter().find(|g| g.0 == f as usize).map_or_else(|| ctx.fit(&tris), |g| g.1.clone());
            push(&mut model, &ctx, surface, tris);
        }
        assert_eq!(model.faces[1].kind(), "torus", "the face the test is about");
        give_back(&ctx, &mut model);
        assert!((model.faces.iter().map(|f| f.area).sum::<f64>() - (0..mesh.triangles.len()).map(|t| ctx.facets[t].unwrap().2).sum::<f64>()).abs() < 1e-6);
        ((0..of.len()).map(|b| model.of[b * 2 * n]).collect(), model.faces.iter().map(Face::kind).collect())
    }

    /// A wall 20 mm in radius with rows of points 3.5 mm apart, on a 3 mm round in rows of 7.5°
    /// (golden reducer-coupler from strips).
    fn wall_on_a_round() -> Vec<(f64, f64)> {
        let mut rows = vec![(20.0, 0.0), (20.0, 3.5)];
        rows.extend((0..=6).map(|k| (7.5 * k as f64).to_radians()).map(|t| (23.0 - 3.0 * t.cos(), 7.0 + 3.0 * t.sin())));
        rows
    }

    #[test]
    fn a_torus_through_a_wall_and_a_rounds_first_row_goes_back_to_both() {
        let (of, kinds) = given_back(&wall_on_a_round(), &[0, 1, 1, 2, 2, 2, 2, 2], &[]);
        assert_eq!((of, kinds), (vec![0, 0, 1, 1, 1, 1, 1, 1], vec!["cylinder", "torus"]));
    }

    #[test]
    fn a_torus_through_a_narrow_ledge_and_a_rounds_first_row_is_the_ledge() {
        // A 0.5 mm ledge at the foot of a 1.5 mm round in rows of 22.5° (golden stepped-shaft on a
        // coarse mesh): the ledge is the smaller part of the torus.
        let mut rows = vec![(10.0, -5.0), (10.0, 0.0), (9.5, 0.0)];
        rows.extend((1..=4).map(|k| (22.5 * k as f64).to_radians()).map(|t| (9.5 - 1.5 * t.sin(), 1.5 - 1.5 * t.cos())));
        let (of, kinds) = given_back(&rows, &[0, 1, 1, 2, 2, 2], &[]);
        assert_eq!((of, kinds), (vec![0, 1, 2, 2, 2, 2], vec!["cylinder", "plane", "torus"]));
    }

    /// The top of a rib, 1 mm wide between two 1.5 mm rounds in rows of 15° (golden u-channel on a
    /// coarse mesh), after [`give_back`]. The flat's four edges and the first row of either round
    /// lie on one cylinder of 3.5 mm. `flat`: how many of the flat's six triangles that face has;
    /// the others are in no face.
    fn rib_given_back(flat: usize) -> Vec<(&'static str, usize)> {
        let round = |deg: f64| [0.5 + 1.5 * deg.to_radians().sin(), 1.5 * deg.to_radians().cos()];
        let mut rows: Vec<[f64; 2]> = (0..=6).rev().map(|k| round(15.0 * k as f64)).map(|[x, z]| [-x, z]).collect();
        rows.extend((0..=6).map(|k| round(15.0 * k as f64)));
        let mut soup = crate::stl::Soup::default();
        for w in rows.windows(2) {
            let at = |k: usize, y: f64| [w[k][0], y, w[k][1]];
            for y in [0.0, 2.0, 4.0] {
                soup.triangles.extend([[at(0, y), at(1, y), at(1, y + 2.0)], [at(0, y), at(1, y + 2.0), at(0, y + 2.0)]]);
            }
        }
        let mesh = Mesh::weld(&soup, 1e-9);
        let ctx = Ctx::new(&mesh);
        let mut model = FaceModel { of: vec![u32::MAX; mesh.triangles.len()], ..FaceModel::default() };
        let no_face = 36 + flat..42;
        for bands in [0..5, 5..8, 8..13] {
            let tris: Vec<u32> = (0..mesh.triangles.len() as u32).filter(|t| bands.contains(&(*t as usize / 6)) && !no_face.contains(&(*t as usize))).collect();
            push(&mut model, &ctx, ctx.fit(&tris), tris);
        }
        assert_eq!(model.faces.iter().map(Face::kind).collect::<Vec<_>>(), ["cylinder"; 3]);
        give_back(&ctx, &mut model);
        model.faces.iter().map(|f| (f.kind(), f.triangles.len())).collect()
    }

    #[test]
    fn a_cylinder_through_a_flat_and_a_row_of_the_round_either_side_is_the_flat() {
        assert_eq!(rib_given_back(6), [("cylinder", 36), ("plane", 6), ("cylinder", 36)]);
    }

    #[test]
    fn one_triangle_of_a_curved_face_is_no_flat() {
        // Golden block-setback-corners on a coarse mesh: a corner's torus of five triangles, one of
        // them on no face beside it.
        assert_eq!(rib_given_back(1), [("cylinder", 30), ("cylinder", 13), ("cylinder", 30)]);
        assert_eq!(rib_given_back(2)[1], ("plane", 2));
    }

    /// A neck 5 mm in radius and 2 mm high between two 0.5 mm rounds (golden turned-pin-blends).
    fn neck_between_rounds() -> Vec<(f64, f64)> {
        let round = |deg: f64| (5.5 - 0.5 * deg.to_radians().cos(), 0.5 * deg.to_radians().sin());
        let mut rows: Vec<(f64, f64)> = (0..=6).rev().map(|k| round(15.0 * k as f64)).map(|(r, h)| (r, -h)).collect();
        rows.extend((0..=6).map(|k| round(15.0 * k as f64)).map(|(r, h)| (r, 2.0 + h)));
        rows
    }

    #[test]
    fn a_coarse_neck_of_wide_and_narrow_facets_is_the_wall() {
        // Each quarter has facets of 20°, four of 10°, 20° and 10°: the widest are never
        // beside each other, and each alone is a flat.
        let angles: Vec<f64> = (0..4).flat_map(|q| [5.0, 25.0, 35.0, 45.0, 55.0, 65.0, 85.0].map(|a| f64::to_radians(a + 90.0 * q as f64))).collect();
        let (of, kinds) = given_back_at(&neck_between_rounds(), &angles, &[0, 0, 0, 0, 0, 1, 1, 1, 2, 2, 2, 2, 2], &[]);
        assert_eq!((of, kinds), (vec![0, 0, 0, 0, 0, 0, 1, 2, 2, 2, 2, 2, 2], vec!["torus", "cylinder", "torus"]));
    }

    #[test]
    fn a_torus_over_a_whole_low_wall_and_a_row_either_side_is_the_wall() {
        let (of, kinds) = given_back(&neck_between_rounds(), &[0, 0, 0, 0, 0, 1, 1, 1, 2, 2, 2, 2, 2], &[]);
        assert_eq!((of, kinds), (vec![0, 0, 0, 0, 0, 0, 1, 2, 2, 2, 2, 2, 2], vec!["torus", "cylinder", "torus"]));
    }

    #[test]
    fn a_round_of_few_rows_stays_a_torus() {
        // Two rows, one of them most of its area: that row alone lies on a cone, and the other on no
        // face beside it.
        let at = |deg: f64| (23.0 - 3.0 * f64::cos(deg.to_radians()), 7.0 + 3.0 * f64::sin(deg.to_radians()));
        let rows = [(20.0, 0.0), at(0.0), at(28.0), at(45.0), (24.0, 12.0)];
        let (of, kinds) = given_back(&rows, &[0, 1, 1, 2], &[]);
        assert_eq!((of, &kinds[..2]), (vec![0, 1, 1, 2], &["cylinder", "torus"][..]));
    }

    #[test]
    fn a_false_torus_on_part_of_a_turn_goes_back_too() {
        // 21 facets of 3.75° of the wall and its round.
        let mut soup = turned_at(&wall_on_a_round(), &(0..22).map(|i| (3.75 * i as f64).to_radians()).collect::<Vec<f64>>());
        soup.triangles = soup.triangles.chunks(2).enumerate().filter(|(i, _)| i % 22 != 21).flat_map(|(_, t)| t.to_vec()).collect();
        let mesh = Mesh::weld(&soup, 1e-9);
        let ctx = Ctx::new(&mesh);
        let mut model = FaceModel { of: vec![u32::MAX; mesh.triangles.len()], ..FaceModel::default() };
        let round = Surface::Torus { centre: [0.0, 0.0, 7.0], axis: [0.0, 0.0, 1.0], major: 23.0, minor: 3.0 };
        for bands in [0..1, 1..3, 3..8] {
            let tris: Vec<u32> = (0..mesh.triangles.len() as u32).filter(|t| bands.contains(&(*t as usize / 42))).collect();
            // The round's own surface: a fit of all its points at once finds none on part of a turn.
            let surface = if bands.start == 3 { Some(round.clone()) } else { ctx.fit(&tris) };
            push(&mut model, &ctx, surface, tris);
        }
        assert_eq!(model.faces[1].kind(), "torus", "the face the test is about");
        give_back(&ctx, &mut model);
        assert_eq!((0..8).map(|b| model.of[b * 42]).collect::<Vec<u32>>(), [0, 0, 1, 1, 1, 1, 1, 1]);
        assert_eq!(model.faces.iter().map(Face::kind).collect::<Vec<_>>(), ["cylinder", "torus"]);
    }

    #[test]
    fn a_wall_and_its_flare_between_sharp_edges_are_no_torus() {
        // A hole 10 mm in radius through a floor, its last 2.75 mm flared to 11.
        let kinds = |rows: &[(f64, f64)]| {
            let mesh = Mesh::weld(&turned(rows, 96), 1e-9);
            let mut kinds: Vec<&'static str> = faces(&mesh).faces.iter().map(Face::kind).collect();
            kinds.sort_unstable();
            kinds
        };
        let floor = |inside: &[(f64, f64)]| [&[(11.0, 0.0), (30.0, 0.0), (30.0, 4.4)][..], inside, &[(11.0, 0.0)]].concat();
        assert_eq!(kinds(&floor(&[(10.0, 4.4), (10.0, 2.75)])), ["cone", "cylinder", "cylinder", "plane", "plane"]);
        // Two equal rows of an arc between sharp edges stay a round.
        let arc = |deg: f64| (6.0 + 5.0 * f64::cos(deg.to_radians()), 2.2 + 5.0 * f64::sin(deg.to_radians()));
        let even = [(30.0, arc(-10.0).1), (30.0, arc(10.0).1), arc(10.0), arc(0.0), arc(-10.0), (30.0, arc(-10.0).1)];
        assert_eq!(kinds(&even), ["cylinder", "plane", "plane", "torus"]);
    }

    #[test]
    fn a_shallow_round_beside_a_wall_stays_a_torus() {
        // A waist 300 mm in radius: its second row of points leaves the wall by 0.015 mm.
        let mut rows = vec![(20.0, 0.0)];
        rows.extend((0..=3).map(|k| 3.0 * k as f64).map(|h| (320.0 - (300.0f64 * 300.0 - h * h).sqrt(), 5.0 + h)));
        let (of, kinds) = given_back(&rows, &[0, 1, 1, 1], &[]);
        assert_eq!((of, kinds), (vec![0, 1, 1, 1], vec!["cylinder", "torus"]));
    }

    #[test]
    fn a_patchs_rest_on_one_surface_is_that_surfaces_face() {
        // The round of 1 at the end of a wall 4 thick with a full round on top: a torus of 1 and 1,
        // half a turn of it. `bump` lifts its points off it by as much.
        let rest = |bump: f64| {
            const N: usize = 12;
            let at = |i: usize, j: usize| {
                let (u, v) = (std::f64::consts::PI * i as f64 / N as f64, std::f64::consts::FRAC_PI_2 * j as f64 / N as f64);
                let r = 1.0 + v.cos() + bump * (5.0 * u).sin() * (3.0 * v).sin();
                [r * u.cos(), v.sin(), r * u.sin()]
            };
            let mut soup = crate::stl::Soup::default();
            for i in 0..N {
                for j in 0..N {
                    soup.triangles.push([at(i, j), at(i + 1, j), at(i + 1, j + 1)]);
                    soup.triangles.push([at(i, j), at(i + 1, j + 1), at(i, j + 1)]);
                }
            }
            let mesh = Mesh::weld(&soup, 1e-9);
            let ctx = Ctx::new(&mesh);
            let n = mesh.triangles.len();
            let mut model = FaceModel { of: vec![u32::MAX; n], complete: true, ..FaceModel::default() };
            freeform_rest(&ctx, &(0..n as u32).collect::<Vec<_>>(), &mut vec![true; n], &mut model);
            model.faces.iter().map(|f| f.surface.clone()).collect::<Vec<_>>()
        };
        let whole = rest(0.0);
        assert!(matches!(&whole[..], [Some(Surface::Torus { major, minor, .. })] if (major - 1.0).abs() < 1e-3 && (minor - 1.0).abs() < 1e-3), "{whole:?}");
        assert!(matches!(&rest(0.1)[..], [None]));
    }

    #[test]
    fn a_torus_whose_rest_has_no_home_stays_whole() {
        // Beyond it is a face with no surface, and two rows of the round are on nothing simpler.
        let torus = Surface::Torus { centre: [0.0, 0.0, 5.0], axis: [0.0, 0.0, 1.0], major: 50.0, minor: 30.0 };
        let (of, kinds) = given_back(&wall_on_a_round(), &[0, 1, 1, 1, 2, 2, 2, 2], &[(1, Some(torus)), (2, None)]);
        assert_eq!((of, kinds), (vec![0, 1, 1, 1, 2, 2, 2, 2], vec!["cylinder", "torus", "freeform"]));
    }

    #[test]
    fn a_flat_wall_is_never_a_long_chord_of_its_surface() {
        // An elliptical post 84 mm high, with points at its two ends only. Any two rows of points
        // lie on one cylinder lying down, as wide as the wall is high: each facet would then span
        // half a turn of it (the user's Dyson mount).
        let n = 60;
        let at = |i: usize, z: f64| {
            let t = std::f64::consts::TAU * (i % n) as f64 / n as f64;
            [30.0 * t.cos(), 20.0 * t.sin(), z]
        };
        let mut soup = Soup::default();
        for i in 0..n {
            soup.triangles.push([at(i, 0.0), at(i + 1, 0.0), at(i + 1, 84.0)]);
            soup.triangles.push([at(i, 0.0), at(i + 1, 84.0), at(i, 84.0)]);
            soup.triangles.push([[0.0, 0.0, 0.0], at(i + 1, 0.0), at(i, 0.0)]);
            soup.triangles.push([[0.0, 0.0, 84.0], at(i, 84.0), at(i + 1, 84.0)]);
        }
        let mesh = Mesh::weld(&soup, 1e-9);
        let m = faces(&mesh);
        for f in &m.faces {
            let Some(s) = &f.surface else { continue };
            for &t in &f.triangles {
                let Some(c) = mesh.corners(t as usize) else { continue };
                for (a, b) in [(c[0], c[1]), (c[1], c[2]), (c[2], c[0])] {
                    let (off, long) = (s.distance(geom::scale(geom::add(a, b), 0.5)), geom::norm(geom::sub(b, a)));
                    assert!(off < 0.12 * long, "an edge of {long:.1} mm is {off:.1} mm off {s:?}");
                }
            }
        }
    }

    /// A closed cylinder (radius r, height h, n facets round) with flat caps.
    fn cylinder_soup(r: f64, h: f64, n: usize) -> Soup {
        let mut soup = Soup::default();
        let at = |i: usize, z: f64| {
            let t = std::f64::consts::TAU * i as f64 / n as f64;
            [r * t.cos(), r * t.sin(), z]
        };
        for i in 0..n {
            let j = (i + 1) % n;
            soup.triangles.push([at(i, 0.0), at(j, 0.0), at(j, h)]);
            soup.triangles.push([at(i, 0.0), at(j, h), at(i, h)]);
            soup.triangles.push([[0.0, 0.0, 0.0], at(j, 0.0), at(i, 0.0)]);
            soup.triangles.push([[0.0, 0.0, h], at(i, h), at(j, h)]);
        }
        soup
    }

    #[test]
    fn a_rounded_pyramids_sides_are_flat_with_one_triangle_each() {
        // 40 square at the bottom and 20 high, its corners round by 0.5 all the way up: each side is
        // one triangle, smooth with the round at either end of it.
        let (r, n) = (0.5, 6);
        let mut soup = Soup::default();
        for turn in 0..4 {
            let at = |[x, y, z]: [f64; 3]| (0..turn).fold([x, y, z], |[x, y, z], _| [-y, x, z]);
            let round = |k: i32, half: f64, z: f64| {
                let a = std::f64::consts::FRAC_PI_2 * f64::from(k) / f64::from(n);
                at([half + r * a.cos(), half + r * a.sin(), z])
            };
            let (foot, top) = (|k: i32| round(k, 19.5, 0.0), |k: i32| round(k, 0.0, 20.0));
            soup.triangles.push([at([20.0, -19.5, 0.0]), foot(0), top(0)]);
            soup.triangles.push([at([0.0; 3]), foot(0), at([20.0, -19.5, 0.0])]);
            for k in 0..n {
                soup.triangles.extend([[foot(k), foot(k + 1), top(k + 1)], [foot(k), top(k + 1), top(k)]]);
                soup.triangles.extend([[at([0.0; 3]), foot(k + 1), foot(k)], [[0.0, 0.0, 20.0], top(k), top(k + 1)]]);
            }
        }
        let mesh = Mesh::weld(&soup, 1e-9);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let m = faces(&mesh);
        let sides = m.faces.iter().filter(|f| f.kind() == "plane" && f.triangles.len() == 1).count();
        assert_eq!(sides, 4, "{:?}", m.faces.iter().map(|f| (f.kind(), f.triangles.len())).collect::<Vec<_>>());
    }

    #[test]
    fn a_box_is_six_planes() {
        let mesh = Mesh::weld(&crate::mesh::tests::box_soup([0.0; 3], [3.0, 2.0, 1.0]), 1e-9);
        let m = faces(&mesh);
        assert_eq!(m.counts(), vec![("plane", 6)]);
    }

    #[test]
    fn a_box_has_twelve_convex_edges_and_eight_corners() {
        let mesh = Mesh::weld(&crate::mesh::tests::box_soup([0.0; 3], [3.0, 2.0, 1.0]), 1e-9);
        let m = faces(&mesh);
        assert_eq!(m.edges.len(), 12, "{:?}", m.edges.iter().map(|e| e.faces).collect::<Vec<_>>());
        assert!(m.edges.iter().all(|e| e.kind == EdgeKind::Convex && (e.angle_deg - 90.0).abs() < 1e-9 && e.polyline.len() == 2));
        assert_eq!(m.corners.len(), 8);
        assert!(m.corners.iter().all(|c| c.faces.len() == 3));
    }

    #[test]
    fn a_cylinder_is_one_cylinder_and_two_planes() {
        let mesh = Mesh::weld(&cylinder_soup(5.0, 12.0, 48), 1e-9);
        let m = faces(&mesh);
        assert_eq!(m.counts(), vec![("cylinder", 1), ("plane", 2)], "{:?}", m.faces.iter().map(|f| (f.kind(), f.triangles.len())).collect::<Vec<_>>());
        let cyl = m.faces.iter().find(|f| f.kind() == "cylinder").and_then(|f| f.surface.clone());
        assert!(matches!(cyl, Some(Surface::Cylinder { radius, .. }) if (radius - 5.0).abs() < 1e-6));
        // Two closed circular edges, no corners.
        assert_eq!(m.edges.len(), 2);
        assert!(m.edges.iter().all(|e| e.kind == EdgeKind::Convex && e.polyline.len() == 49 && e.polyline.first() == e.polyline.last()));
        assert!(m.corners.is_empty());
    }
}
