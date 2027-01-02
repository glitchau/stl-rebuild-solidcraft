//! Tree assembly (DESIGN.md §4.5): the candidates that explain the sharp model's faces with the
//! fewest features, in a designer's order, with the key sizes named, as a Program. Blends come
//! back last as Fillet and Chamfer features; faces nothing explains are the gaps (decision 170),
//! left out of the solid and listed.
//!
//! **Choosing.** For each of the largest solid prisms as the base, the other candidates are added
//! greedily, most newly explained area first (a tie goes to a cut, decision 172), while each adds
//! some; then any feature the others make redundant is dropped. A boss is added only once the
//! face it stands on is explained; a block whose walls stop short of its end is kept only if cuts
//! explain where they stop. The tree with the least unexplained area wins, then the one with the
//! fewest features, then the one with more cuts.

use std::collections::HashMap;

mod bores;
mod coil;
mod corners;
mod follow;
mod letters;
mod lips;
pub mod search;
pub(crate) mod setback;
mod ties;
mod open_ends;
mod outline;
mod places;
mod reach;
mod rims;
mod round_outline;
mod teeth;
mod turned;
mod wall;

use crate::blends::BlendKind;
use crate::faces::EdgeKind;
use crate::geom::{self, V3};
use crate::profile::{self, Loop, Seg};
use crate::program::{
    self, Chamfer, Constraint, Curve, Dimension, DimensionKind, EdgeRef, Explains, Extent, ExtentDirection, Feature, Fillet, Hole, Leftover, Op, Operation, Parameter, Pattern, Plane, Program, Size, SketchAxis, Unit,
    WorldPlane,
};
use crate::recognise::{extrude::WIDER, Candidate, Kind, Part, Shape};

/// A region of faces no feature explains.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Gap {
    pub faces: Vec<u32>,
    pub area: f64,
    /// The kinds of surface in it (plane, cylinder, freeform...).
    pub kinds: Vec<String>,
    pub centre: V3,
    pub min: V3,
    pub max: V3,
    /// What it is, where that is known (a knurl).
    pub why: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Tree {
    pub program: Program,
    pub gaps: Vec<Gap>,
    /// The share of the part's area its features explain.
    pub explained: f64,
    /// For each Program feature (by id), the candidate kind it came from.
    pub kinds: Vec<(String, &'static str)>,
    /// The candidates it was built from, by their place in the list given.
    pub chosen: Vec<usize>,
}

/// What a set of candidates explains.
#[derive(Clone, Default)]
struct Cover {
    whole: Vec<bool>,
    /// Per face, per direction: covered intervals.
    spans: HashMap<(u32, usize), Vec<(f64, f64)>>,
    /// The sides of the lips in it: what stands on a lip goes on along them ([`Cover::crossed_share`]).
    lips: Vec<u32>,
}

struct Ctx<'a> {
    part: &'a Part<'a>,
    dirs: Vec<V3>,
    total: f64,
    /// Faces to explain: the sharp model's faces.
    wanted: Vec<bool>,
    /// Which prisms share space, and whether that joins them.
    meets: Meets,
}

/// Which prisms share space.
#[derive(Default)]
struct Meets {
    /// For a cut and a prism that adds, whether they share some space ([`cuts_nothing`]); for two
    /// prisms that add, whether the first is one body with the second and no boss on it ([`crosses`]).
    known: std::cell::RefCell<HashMap<(usize, usize), bool>>,
    /// For a cut and a prism, which points of the cut's grid lie in the prism ([`cuts_nothing`]).
    within: std::cell::RefCell<HashMap<(usize, usize), [u64; GRID_WORDS]>>,
    /// Whether a solid prism that runs into the tree's along the base's axis joins it ([`crosses`]).
    joining: bool,
    /// The cuts that have a wider form among the proposals, with it ([`wider_forms`]).
    wider: std::cell::OnceCell<HashMap<usize, usize>>,
    /// For each candidate, how many are one hole feature's with it, itself among them ([`least`]).
    equal: std::cell::OnceCell<Vec<usize>>,
}

/// The step cuts proposed twice, with the wider form each has: the same floor and depth, but drawn
/// past what goes on far beyond the first one's outline (decision 235-p32.1). The wider form is no
/// proposal of its own: the search swaps it in where that brings its tree nearer.
fn wider_forms(all: &[Candidate]) -> HashMap<usize, usize> {
    let cut = |i: usize| match &all[i].shape {
        Shape::Prism(p) if all[i].kind == Kind::Step && !p.adds => Some((all[i].confidence == WIDER, p)),
        _ => None,
    };
    let steps: Vec<(usize, (bool, &crate::recognise::Prism))> = (0..all.len()).filter_map(|i| Some((i, cut(i)?))).collect();
    let mut out = HashMap::new();
    for &(i, (_, p)) in steps.iter().filter(|s| !s.1.0) {
        let form = steps.iter().find(|(j, (wider, q))| {
            *wider && all[*j].faces == all[i].faces && q.frame.normal == p.frame.normal && q.sketch == p.sketch && q.to == p.to && q.outer.area() > p.outer.area() + 1e-6
        });
        if let Some(&(j, _)) = form {
            out.insert(i, j);
        }
    }
    out
}

impl Ctx<'_> {
    fn dir_index(&mut self, d: V3) -> usize {
        if let Some(i) = self.dirs.iter().position(|e| geom::dot(*e, d).abs() >= crate::recognise::CAP_COS) {
            return i;
        }
        self.dirs.push(d);
        self.dirs.len() - 1
    }
}

fn merge_spans(v: &mut Vec<(f64, f64)>, slack: f64) {
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<(f64, f64)> = Vec::new();
    for &(a, b) in v.iter() {
        if let Some(last) = out.last_mut()
            && a <= last.1 + slack
        {
            last.1 = last.1.max(b);
            continue;
        }
        out.push((a, b));
    }
    *v = out;
}

/// The part of the flat polygon `poly` where `way * (p·n)` is at least `at`.
fn clipped(poly: Vec<V3>, n: V3, way: f64, at: f64) -> Vec<V3> {
    if at == f64::NEG_INFINITY {
        return poly;
    }
    let off = |p: &V3| way * geom::dot(*p, n) - at;
    let mut out = Vec::with_capacity(poly.len() + 1);
    for (i, p) in poly.iter().enumerate() {
        let q = &poly[(i + 1) % poly.len()];
        let (a, b) = (off(p), off(q));
        if a >= 0.0 {
            out.push(*p);
        }
        if (a >= 0.0) != (b >= 0.0) {
            out.push(geom::add(*p, geom::scale(geom::sub(*q, *p), a / (a - b))));
        }
    }
    out
}

/// The area of a flat convex polygon.
fn polygon_area(poly: &[V3]) -> f64 {
    poly.windows(2).skip(1).map(|w| 0.5 * geom::norm(geom::cross(geom::sub(w[0], poly[0]), geom::sub(w[1], poly[0])))).sum()
}

impl Cover {
    fn new(n: usize) -> Cover {
        Cover { whole: vec![false; n], spans: HashMap::new(), lips: Vec::new() }
    }

    /// How much of face `f` is explained, 0 to 1.
    fn share(&self, ctx: &Ctx, f: u32) -> f64 {
        if self.whole.get(f as usize).copied().unwrap_or(false) {
            return 1.0;
        }
        let mut best: f64 = 0.0;
        // The face's spans, by direction: looked up, not searched for among every face's.
        for (k, v) in (0..ctx.dirs.len()).filter_map(|k| self.spans.get(&(f, k)).map(|v| (k, v))) {
            let (lo, hi) = ctx.part.sharp_span(f, ctx.dirs[k]);
            let len = (hi - lo).max(1e-12);
            let covered: f64 = v.iter().map(|(a, b)| (b.min(hi) - a.max(lo)).max(0.0)).sum();
            let slack = 2.0 * ctx.part.same_level();
            best = best.max(if covered >= len - slack { 1.0 } else { covered / len });
        }
        if best < 1.0 && self.lips.contains(&f) { best.max(self.crossed_share(ctx, f)) } else { best }
    }

    /// How much of a lip's flat side `f` is explained along two directions together: the lip's own
    /// height, and over it the hooks that go on up from it, each as wide as it is (decision
    /// 541-p3.1). 0 where one direction has all its spans.
    fn crossed_share(&self, ctx: &Ctx, f: u32) -> f64 {
        let along: Vec<(V3, &Vec<(f64, f64)>)> = (0..ctx.dirs.len()).filter_map(|k| Some((ctx.dirs[k], self.spans.get(&(f, k))?))).collect();
        let [(d, first), (e, second)] = along[..] else { return 0.0 };
        if geom::dot(d, e).abs() > 1e-6 || !matches!(ctx.part.surface(f), Some(crate::surface::Surface::Plane { .. })) {
            return 0.0;
        }
        let slack = 2.0 * ctx.part.same_level();
        // What the spans along one direction leave of the face.
        let open = |spans: &[(f64, f64)]| -> Vec<(f64, f64)> {
            let mut from = f64::NEG_INFINITY;
            let mut out = Vec::new();
            for &(a, b) in spans {
                out.push((from, a));
                from = b;
            }
            out.push((from, f64::INFINITY));
            out
        };
        let (rows, columns) = (open(first), open(second));
        let Some(face) = ctx.part.model.faces.get(f as usize) else { return 0.0 };
        let mut left = 0.0;
        for t in face.triangles.iter().filter_map(|&t| ctx.part.mesh.corners(t as usize)) {
            for r in &rows {
                for c in &columns {
                    let piece = [(d, 1.0, r.0), (d, -1.0, -r.1), (e, 1.0, c.0), (e, -1.0, -c.1)].into_iter().fold(t.to_vec(), |poly, (n, way, at)| clipped(poly, n, way, at));
                    left += polygon_area(&piece);
                }
            }
        }
        let area = ctx.part.area(f);
        if left <= slack * area.sqrt() { 1.0 } else { 1.0 - left / area }
    }

    /// What it knows of `faces`: enough to weigh a candidate that touches no others, without a copy
    /// of every face's spans (decision 424-p7.1).
    fn of(&self, ctx: &Ctx, faces: &[u32]) -> Cover {
        let spans = faces.iter().flat_map(|&f| (0..ctx.dirs.len()).map(move |k| (f, k))).filter_map(|key| Some((key, self.spans.get(&key)?.clone()))).collect();
        Cover { whole: self.whole.clone(), spans, lips: self.lips.clone() }
    }

    fn explained(&self, ctx: &Ctx, f: u32) -> bool {
        self.share(ctx, f) >= 1.0
    }

    fn add(&mut self, ctx: &mut Ctx, c: &Candidate) {
        for &f in &c.faces {
            if let Some(w) = self.whole.get_mut(f as usize) {
                *w = true;
            }
        }
        if c.confidence == crate::recognise::lip::CONFIDENCE {
            self.lips.extend(c.walls.iter().map(|w| w.face));
        }
        let slack = ctx.part.same_level();
        for w in &c.walls {
            let k = ctx.dir_index(w.dir);
            let v = self.spans.entry((w.face, k)).or_default();
            v.push((w.lo, w.hi));
            merge_spans(v, slack);
        }
    }

    /// The explained area.
    fn area(&self, ctx: &Ctx) -> f64 {
        (0..ctx.wanted.len() as u32).filter(|&f| ctx.wanted[f as usize]).map(|f| ctx.part.area(f) * self.share(ctx, f)).sum()
    }
}

/// The faces a tree is to explain: those of the sharp model, and a round that was put aside for want
/// of a size where a rising top's candidate makes it (decision 9-p16b.1).
fn wanted(part: &Part, all: &[Candidate]) -> Vec<bool> {
    let risen: Vec<u32> = all.iter().filter(|c| crate::recognise::crest::is_crest(c)).flat_map(|c| c.faces.iter().copied()).chain(all.iter().flat_map(crate::recognise::slope_round::rounded)).collect();
    (0..part.model.faces.len() as u32).map(|f| part.sharp.kept(f) || risen.contains(&f)).collect()
}

/// The area `c` would newly explain over `cover`.
fn gain(ctx: &mut Ctx, cover: &Cover, c: &Candidate) -> f64 {
    let mut touched: Vec<u32> = c.faces.clone();
    touched.extend(c.walls.iter().map(|w| w.face));
    touched.sort_unstable();
    touched.dedup();
    let before: f64 = touched.iter().filter(|&&f| ctx.wanted[f as usize]).map(|&f| ctx.part.area(f) * cover.share(ctx, f)).sum();
    let mut next = cover.of(ctx, &touched);
    next.add(ctx, c);
    let after: f64 = touched.iter().filter(|&&f| ctx.wanted[f as usize]).map(|&f| ctx.part.area(f) * next.share(ctx, f)).sum();
    after - before
}

/// What candidate `i` must explain more to be a feature of its own: a ten-thousandth of the part's surface.
/// Equal holes in one plane are one feature, so each needs only its part of that (decision
/// 9-p17.3).
fn least(ctx: &Ctx, all: &[Candidate], i: usize) -> f64 {
    let equal = ctx.meets.equal.get_or_init(|| {
        all.iter().map(|c| match &c.shape {
            Shape::Hole(h) => all.iter().filter(|o| matches!(&o.shape, Shape::Hole(k) if like(h, k, ctx.part.tol))).count(),
            _ => 1,
        }).collect()
    });
    1e-4 * ctx.total / equal[i].max(1) as f64
}

/// Whether two holes are one feature's: the same size and depth, drilled the same way from one plane.
fn like(a: &crate::recognise::HoleShape, b: &crate::recognise::HoleShape, tol: f64) -> bool {
    let near = |x: f64, y: f64| (x - y).abs() <= tol;
    let depth = match (a.depth, b.depth) {
        (Some(x), Some(y)) => near(x, y),
        (None, None) => true,
        _ => false,
    };
    depth
        && near(a.diameter, b.diameter)
        && geom::dot(a.into, b.into) >= crate::recognise::CAP_COS
        && geom::dot(geom::sub(a.at, b.at), a.into).abs() <= tol
        && a.counterbore.is_some() == b.counterbore.is_some()
        && a.countersink.is_some() == b.countersink.is_some()
}

/// The cover of `chosen`.
fn cover_of(ctx: &mut Ctx, all: &[Candidate], chosen: &[usize]) -> Cover {
    let mut cover = Cover::new(ctx.wanted.len());
    for &i in chosen {
        cover.add(ctx, &all[i]);
    }
    cover
}

/// The world point `q` turned about `r`'s axis onto its sketch, in the sketch's coordinates.
fn turned_onto(r: &crate::recognise::revolve::RevolveShape, q: V3) -> [f64; 2] {
    let w = geom::sub(q, r.origin);
    let h = geom::dot(w, r.dir);
    let radius = geom::norm(geom::sub(w, geom::scale(r.dir, h)));
    let on = geom::add(geom::scale(r.radial, radius), geom::scale(r.dir, h));
    let on = if matches!(r.plane, Plane::World { .. }) { geom::add(on, r.origin) } else { on };
    [geom::dot(on, r.x), geom::dot(on, r.y)]
}

/// Whether `shape`, a whole turn, draws the face with vertices `verts` itself: they all lie on one
/// line or arc of its profile (decision 9-p1.5).
fn draws(shape: &Shape, verts: &[V3], tol: f64) -> bool {
    let Shape::Revolve(r) = shape else { return false };
    let at: Vec<[f64; 2]> = verts.iter().map(|q| turned_onto(r, *q)).collect();
    r.angle.is_none() && !at.is_empty() && r.loops.iter().flat_map(|l| &l.segs).any(|s| at.iter().all(|q| crate::recognise::revolve::seg_distance(s, *q) <= tol))
}

/// Whether `shape`, a solid it adds, has a flat square to `n` at the world point `q`: a whole turn's
/// flat ring, a prism's end (a drafted or tapered one's only where it is sketched), or a straight
/// prism's flat side.
fn flat_at(shape: &Shape, n: V3, q: V3, tol: f64) -> bool {
    let along = |d: V3| geom::dot(d, n).abs() >= crate::recognise::CAP_COS;
    match shape {
        Shape::Revolve(r) if r.adds && r.angle.is_none() && along(r.dir) => {
            let at = turned_onto(r, q);
            // The axis in the sketch's coordinates.
            let axis = [geom::dot(r.dir, r.x), geom::dot(r.dir, r.y)];
            r.loops.iter().flat_map(|l| &l.segs).any(|s| match s {
                Seg::Line { a, b } => ((b[0] - a[0]) * axis[0] + (b[1] - a[1]) * axis[1]).abs() <= tol && crate::recognise::revolve::seg_distance(s, at) <= tol,
                _ => false,
            })
        }
        Shape::Prism(p) if p.adds && along(p.frame.normal) => {
            let l = p.frame.level(q);
            let straight = p.draft.is_none() && p.taper == 0.0;
            let at_end = (l - p.sketch).abs() <= tol || straight && p.to.is_some_and(|t| (l - t).abs() <= tol);
            let q2 = p.frame.to2(q);
            at_end && p.outer.contains(q2) && !p.islands.iter().any(|i| i.contains(q2))
        }
        // A straight extrude's flat side: along one of its lines, between its ends.
        Shape::Prism(p) if p.adds && p.draft.is_none() && p.taper == 0.0 && geom::dot(p.frame.normal, n).abs() <= 1e-6 => {
            let (l, q2, n2) = (p.frame.level(q), p.frame.to2(q), p.frame.to2(n));
            let between = p.to.is_some_and(|t| l >= p.sketch.min(t) - tol && l <= p.sketch.max(t) + tol);
            between
                && p.outer.segs.iter().any(|s| match s {
                    Seg::Line { a, b } => ((b[0] - a[0]) * n2[0] + (b[1] - a[1]) * n2[1]).abs() <= tol && crate::recognise::revolve::seg_distance(s, q2) <= tol,
                    _ => false,
                })
        }
        _ => false,
    }
}

/// Whether `shape`, a revolve it adds, has a wall at the world point `q`: a line or arc of its
/// profile, within its turn.
fn wall_at(shape: &Shape, q: V3, tol: f64) -> bool {
    let Shape::Revolve(r) = shape else { return false };
    // Part of a turn is drawn at its middle.
    let turned = r.angle.is_none_or(|a| {
        let w = geom::sub(q, r.origin);
        let out = geom::sub(w, geom::scale(r.dir, geom::dot(w, r.dir)));
        let from_middle = geom::dot(out, geom::cross(r.dir, r.radial)).atan2(geom::dot(out, r.radial)).abs();
        geom::norm(out) * (from_middle - 0.5 * a.to_radians()) <= tol
    });
    let at = turned_onto(r, q);
    r.adds && turned && r.loops.iter().flat_map(|l| &l.segs).any(|s| crate::recognise::revolve::seg_distance(s, at) <= tol)
}

/// Marks as explained each face that several features make together: every part of it is a flat
/// (decision 9-p1.2) or a turned wall (decision 9-p2g.1) of one of them. Golden funnel-spoked's
/// bottom is the turned rim's, the hub's and the four spokes' feet in one plane, and none of them
/// makes it all; a socket's sloped mouth can carry on over the lugs inside it.
fn made_together(ctx: &Ctx, all: &[Candidate], chosen: &[usize], cover: &mut Cover) {
    let part = ctx.part;
    let tol = part.same_level();
    for f in 0..ctx.wanted.len() {
        if !ctx.wanted[f] || cover.explained(ctx, f as u32) {
            continue;
        }
        let Some(surface) = part.surface(f as u32) else { continue };
        let flat = match surface {
            crate::surface::Surface::Plane { normal, .. } => Some(*normal),
            _ => None,
        };
        let maker = |q: V3| {
            chosen.iter().copied().find(|&i| match flat {
                Some(n) => flat_at(&all[i].shape, n, q, tol),
                // The point of the surface itself: a mesh cuts inside a round face.
                None => wall_at(&all[i].shape, surface.project(q), tol),
            })
        };
        // Most round faces nothing explains have a corner on no feature's wall: they end here.
        if flat.is_none() && part.verts[f].iter().any(|&p| maker(p).is_none()) {
            continue;
        }
        let mut makers = Vec::new();
        let mut made = 0.0;
        for &t in &part.model.faces[f].triangles {
            let [a, b, c] = part.mesh.triangles[t as usize].map(|v| part.mesh.vertices[v as usize]);
            let area = 0.5 * geom::norm(geom::cross(geom::sub(b, a), geom::sub(c, a)));
            // The middles of its 64 equal parts: a long triangle can cross from one maker to another.
            let k = 8u32;
            let mut points = Vec::new();
            for i in 0..k {
                for j in 0..k - i {
                    points.push((f64::from(i) + 1.0 / 3.0, f64::from(j) + 1.0 / 3.0));
                    if i + j + 1 < k {
                        points.push((f64::from(i) + 2.0 / 3.0, f64::from(j) + 2.0 / 3.0));
                    }
                }
            }
            let each = area / points.len() as f64;
            for (u, v) in points {
                let (u, v) = (u / f64::from(k), v / f64::from(k));
                let q = geom::add(a, geom::add(geom::scale(geom::sub(b, a), u), geom::scale(geom::sub(c, a), v)));
                if let Some(i) = maker(q) {
                    made += each;
                    if !makers.contains(&i) {
                        makers.push(i);
                    }
                }
            }
        }
        if makers.len() > 1 && made >= 0.995 * part.area(f as u32) {
            cover.whole[f] = true;
        }
    }
}

/// Whether `chosen` is a tree that can be built: each boss's face explained by another, each
/// short wall explained where the prism runs past it.
fn valid(ctx: &mut Ctx, all: &[Candidate], chosen: &[usize]) -> bool {
    let cover = cover_of(ctx, all, chosen);
    for &i in chosen {
        let c = &all[i];
        for &(w, _) in &c.short {
            if !cover.explained(ctx, w) {
                return false;
            }
        }
    }
    true
}

/// A prism or revolve whose axis is within about 25 degrees of the base's is along it, not a branch.
const BRANCH_COS: f64 = 0.9;

/// The least share of what the largest base explains that another one tried must (9-p14.3).
const SMALL_BASE: f64 = 0.2;

/// A candidate's axis: a prism's direction, a revolve's axis.
fn axis_of(c: &Candidate) -> Option<V3> {
    match &c.shape {
        Shape::Prism(p) => Some(p.frame.normal),
        Shape::Revolve(r) => Some(r.dir),
        _ => None,
    }
}

/// Whether the cut `i` would meet no material of the tree `chosen`: the space between posts that
/// are not there yet, or above a channel's sides (golden arch-rack). It explains the faces beside
/// it all the same, and so would be taken before the posts themselves; or a tube's own bore, drawn
/// round the lugs in it, which hides the lugs (decision 160-p4i.2). Judged only where everything the
/// tree adds is a prism or a revolve.
fn cuts_nothing(ctx: &Ctx, all: &[Candidate], chosen: &[usize], i: usize) -> bool {
    let Shape::Prism(cut) = &all[i].shape else { return false };
    if cut.adds || cut.to.is_none() {
        return false;
    }
    let mut adders = Vec::new();
    for &k in chosen {
        match &all[k].shape {
            Shape::Prism(p) if p.adds && p.to.is_some() => adders.push(k),
            Shape::Revolve(r) if r.adds => adders.push(k),
            Shape::Revolve(_) => {}
            Shape::Prism(p) if !p.adds => {}
            Shape::Hole(_) => {}
            _ => return false,
        }
    }
    // Asked again for every tree tried, and the same each time.
    if !adders.into_iter().any(|k| {
        *ctx.meets.known.borrow_mut().entry((i, k)).or_insert_with(|| match &all[k].shape {
            // A sloped side reaches past its sketch, or stops short of it: everything between the
            // two ends counts (decision 129-p15.1).
            Shape::Prism(p) if p.taper != 0.0 || p.draft.is_some() => meets(cut, &|q| between_ends(p, q)),
            Shape::Prism(p) => meets(cut, &|q| inside_prism(p, q)),
            Shape::Revolve(r) => {
                let holds = |q: V3| inside_revolve(r, q, 0.5 * ctx.part.tol);
                meets(cut, &holds) || in_front(ctx.part, &all[i], ctx.part.tol).into_iter().any(|q| inside_prism(cut, q) && holds(q))
            }
            _ => true,
        })
    }) {
        return true;
    }
    // The grid reads upright prisms only: with another solid in the tree, what is left is not known.
    if chosen.iter().any(|&k| matches!(&all[k].shape, Shape::Revolve(r) if r.adds) || matches!(&all[k].shape, Shape::Prism(p) if p.adds && (p.taper != 0.0 || p.draft.is_some()))) {
        return false;
    }
    // Only what the tree's other cuts take away already: the space inside a U under its frames,
    // once their windows are cut (decision 9-p21.5).
    let mut within = ctx.meets.within.borrow_mut();
    let mut at = |k: usize, p: &crate::recognise::Prism| *within.entry((i, k)).or_insert_with(|| grid_within(cut, p));
    let cuts: Vec<(usize, _)> = chosen.iter().filter_map(|&k| if let Shape::Prism(p) = &all[k].shape { (!p.adds && p.taper == 0.0).then(|| (k, at(k, p))) } else { None }).collect();
    let mut left = [0u64; GRID_WORDS];
    for &k in chosen {
        if let Shape::Prism(p) = &all[k].shape
            && p.adds
        {
            let mut own = at(k, p);
            // What stands on a cut's floor is joined after that cut, which takes nothing from it.
            for (_, m) in cuts.iter().filter(|(j, _)| !all[k].needs.iter().any(|f| all[*j].faces.contains(f))) {
                own.iter_mut().zip(m).for_each(|(o, m)| *o &= !m);
            }
            own.iter().zip(&mut left).for_each(|(m, l)| *l |= m);
        }
    }
    left.iter().all(|w| *w == 0)
}

/// Whether the solid prism `i` along the base's axis is one body with the tree `chosen` and no boss
/// on it: it shares space with a solid prism of the tree, and reaches out past that one, by its
/// outline or by an end. A boss on a face of the tree's shares no space with it.
fn crosses(ctx: &Ctx, all: &[Candidate], chosen: &[usize], i: usize) -> bool {
    let Shape::Prism(a) = &all[i].shape else { return false };
    a.to.is_some()
        && chosen.iter().any(|&k| {
            let Shape::Prism(b) = &all[k].shape else { return false };
            b.adds
                && b.to.is_some()
                && geom::dot(a.frame.normal, b.frame.normal).abs() > 1.0 - 1e-6
                && *ctx.meets.known.borrow_mut().entry((i, k)).or_insert_with(|| reaches_past(a, b) && meets(a, &|q| inside_prism(b, q)))
        })
}

/// Whether any two of `all`'s solid prisms run into each other along one axis, neither inside the other.
fn any_cross(all: &[Candidate]) -> bool {
    let solids: Vec<&crate::recognise::Prism> = all.iter().filter_map(|c| match &c.shape {
        Shape::Prism(p) if c.kind == Kind::Prism && p.adds && p.to.is_some() => Some(p),
        _ => None,
    }).collect();
    solids.iter().enumerate().any(|(i, a)| solids[i + 1..].iter().any(|b| geom::dot(a.frame.normal, b.frame.normal).abs() > 1.0 - 1e-6 && reaches_past(a, b) && reaches_past(b, a) && meets(a, &|q| inside_prism(b, q))))
}

/// Whether some of prism `a` lies outside `b`, a prism along the same line: past one of its ends,
/// or past its outline.
fn reaches_past(a: &crate::recognise::Prism, b: &crate::recognise::Prism) -> bool {
    let ends = |p: &crate::recognise::Prism| {
        let (x, y) = (geom::dot(p.frame.to3([0.0; 2], p.sketch), b.frame.normal), geom::dot(p.frame.to3([0.0; 2], p.to.unwrap_or(p.sketch)), b.frame.normal));
        (x.min(y), x.max(y))
    };
    let ((a0, a1), (b0, b1)) = (ends(a), ends(b));
    a0 < b0 - 1e-2 || a1 > b1 + 1e-2 || outline_grid(&a.outer).into_iter().any(|q| !b.outer.contains(b.frame.to2(a.frame.to3(q, a.sketch))))
}

/// Points `off` in front of the faces the cut `c` explains: where it took material away, that was
/// there. A cut that takes only a corner of a lug is found so, where a grid over the cut misses it.
fn in_front(part: &Part, c: &Candidate, off: f64) -> Vec<V3> {
    let mut out = Vec::new();
    for f in c.faces.iter().copied().chain(c.walls.iter().map(|w| w.face)) {
        let triangles = &part.model.faces[f as usize].triangles;
        for &t in triangles.iter().step_by(1 + triangles.len() / 64) {
            let [a, b, d] = part.mesh.triangles[t as usize].map(|v| part.mesh.vertices[v as usize]);
            let Some(n) = geom::unit(geom::cross(geom::sub(b, a), geom::sub(d, a))) else { continue };
            const AT: [[f64; 3]; 4] = [[1.0 / 3.0; 3], [0.8, 0.1, 0.1], [0.1, 0.8, 0.1], [0.1, 0.1, 0.8]];
            out.extend(AT.map(|[u, v, w]| geom::add(geom::add(geom::scale(a, u), geom::scale(b, v)), geom::add(geom::scale(d, w), geom::scale(n, off)))));
        }
    }
    out
}

/// Where [`grid`] puts its points across a prism, as shares of its size.
const GRID: [f64; 13] = [0.002, 0.02, 0.06, 0.13, 0.25, 0.37, 0.5, 0.63, 0.75, 0.87, 0.94, 0.98, 0.998];
const GRID_WORDS: usize = (GRID.len() * GRID.len() * GRID.len()).div_ceil(64);

/// A grid of points over prism `a`, close to its sides and ends too, each with its place in the grid.
fn grid(a: &crate::recognise::Prism) -> impl Iterator<Item = (usize, V3)> + '_ {
    let to = a.to.unwrap_or(a.sketch);
    // Round the outline itself: a box round an arc's whole circle is so wide that a narrow slit falls
    // between the points (decision 235-p13.3).
    let corners = a.outer.polygon();
    let (lo, hi) = corners.iter().fold(([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]), |(l, h), p| ([l[0].min(p[0]), l[1].min(p[1])], [h[0].max(p[0]), h[1].max(p[1])]));
    let n = GRID.len();
    (0..n * n).filter_map(move |uv| {
        let q = [lo[0] + GRID[uv / n] * (hi[0] - lo[0]), lo[1] + GRID[uv % n] * (hi[1] - lo[1])];
        a.outer.contains(q).then_some((uv, q))
    }).flat_map(move |(uv, q)| GRID.iter().enumerate().map(move |(w, s)| (uv * n + w, a.frame.to3(q, a.sketch + s * (to - a.sketch)))))
}

/// Which points of `a`'s grid lie in prism `b`, a bit each.
fn grid_within(a: &crate::recognise::Prism, b: &crate::recognise::Prism) -> [u64; GRID_WORDS] {
    let mut out = [0u64; GRID_WORDS];
    for (k, q) in grid(a) {
        if inside_prism(b, q) {
            out[k / 64] |= 1 << (k % 64);
        }
    }
    out
}

/// Whether the prism `a` shares some space with a solid that `holds` its points, by a grid of
/// points over `a`, close to its sides and ends too: one may reach only a little way into the other.
fn meets(a: &crate::recognise::Prism, holds: &dyn Fn(V3) -> bool) -> bool {
    grid(a).any(|(_, q)| holds(q))
}

/// Whether the solid prism `i` runs along the tree's base and goes on past it out of the space they
/// share: a post or a frame that stands in the base's wall down to its foot, not a second body
/// (decision 9-p21.3).
fn rises_from(ctx: &Ctx, all: &[Candidate], chosen: &[usize], i: usize) -> bool {
    let (Shape::Prism(p), Some(Shape::Prism(b))) = (&all[i].shape, chosen.first().map(|&k| &all[k].shape)) else { return false };
    let plain = |x: &crate::recognise::Prism| x.adds && x.taper == 0.0 && x.draft.is_none();
    let (Some(pt), Some(bt)) = (p.to, b.to) else { return false };
    if !plain(p) || !plain(b) || geom::dot(p.frame.normal, b.frame.normal).abs() < crate::recognise::CAP_COS {
        return false;
    }
    let same = ctx.part.same_level();
    let ((lo, hi), (blo, bhi)) = ((p.sketch.min(pt), p.sketch.max(pt)), (b.sketch.min(bt), b.sketch.max(bt)));
    // From one end of the base, past its other.
    let past = (lo - blo).abs() <= same && hi > bhi + same || (hi - bhi).abs() <= same && lo < blo - same;
    past && *ctx.meets.known.borrow_mut().entry((i, chosen[0])).or_insert_with(|| meets(p, &|q| inside_prism(b, q)))
}

/// [`GRID`]'s points inside the outline `lp`.
fn outline_grid(lp: &Loop) -> Vec<[f64; 2]> {
    let corners: Vec<[f64; 2]> = lp.segs.iter().flat_map(|s| match s {
        crate::profile::Seg::Line { a, b } => [*a, *b],
        crate::profile::Seg::Arc { c, r, .. } | crate::profile::Seg::Circle { c, r } => [[c[0] - r, c[1] - r], [c[0] + r, c[1] + r]],
    }).collect();
    let (lo, hi) = corners.iter().fold(([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]), |(l, h), p| ([l[0].min(p[0]), l[1].min(p[1])], [h[0].max(p[0]), h[1].max(p[1])]));
    let at = |u: f64, v: f64| [lo[0] + u * (hi[0] - lo[0]), lo[1] + v * (hi[1] - lo[1])];
    GRID.iter().flat_map(|&u| GRID.iter().map(move |&v| at(u, v))).filter(|q| lp.contains(*q)).collect()
}

/// Greedy cover from `start` (the base, and the shell when the tree has one).
/// Whether candidate `i` may join the tree `chosen` (its cover `cover`) after its base: with
/// `branch_from`, the base's direction, a solid prism or a branch revolve on another axis joins
/// as a branch (decision 233).
fn addable(ctx: &Ctx, all: &[Candidate], chosen: &[usize], cover: &Cover, i: usize, branch_from: Option<V3>) -> bool {
    let c = &all[i];
    // A swept arm that stands on a face joins once something explains that face (decision 235-p14.1).
    if c.kind == Kind::Sweep && !c.needs.is_empty() {
        return !chosen.contains(&i) && c.needs.iter().all(|&f| cover.explained(ctx, f));
    }
    if chosen.contains(&i) || matches!(c.kind, Kind::Prism) && !c.adds() {
        return false;
    }
    if c.confidence == WIDER {
        return false;
    }
    // A solid prism on another axis than the base's is a branch, joined (the tester and the
    // clean-up judge it). One along the base's axis is a second body, unless it shares space with
    // what the tree adds and reaches out past it: a hub or an end boss that a lever's arm runs into
    // (decision 235-p1.1), tried where the tree without it doesn't fit. A shell is tried from the start or not at all. A revolve proposed as a
    // branch, closed at its root, joins too (decision 236).
    let joins = match &c.shape {
        Shape::Prism(_) => c.kind == Kind::Prism && c.adds(),
        Shape::Revolve(r) => r.branch,
        _ => false,
    };
    // A turned piece standing on a face it needs joins on any axis, the base's too (decision
    // 9-p2c.1), and so does a solid prism that runs into the tree's.
    let stands = matches!(&c.shape, Shape::Revolve(r) if r.branch) && !c.needs.is_empty() || joins && ctx.meets.joining && branch_from.is_some() && crosses(ctx, all, chosen, i);
    let branch = stands || joins && branch_from.is_some_and(|b| axis_of(c).is_some_and(|d| geom::dot(b, d).abs() < BRANCH_COS)) || joins && branch_from.is_some() && rises_from(ctx, all, chosen, i);
    if matches!(c.kind, Kind::Prism | Kind::Shell | Kind::Hollow | Kind::Revolve | Kind::Sweep) && !branch {
        return false;
    }
    // A cut whose floor is the shell's inside carves the cavity the shell made.
    if !c.adds() && chosen.iter().any(|&s| all[s].kind == Kind::Shell && c.faces.iter().any(|f| all[s].faces.contains(f))) {
        return false;
    }
    c.needs.iter().all(|&f| cover.whole.get(f as usize).copied().unwrap_or(false) || cover.explained(ctx, f)) && !cuts_nothing(ctx, all, chosen, i)
}

fn grow(ctx: &mut Ctx, all: &[Candidate], start: &[usize], branches: bool) -> Vec<usize> {
    let mut chosen = start.to_vec();
    // The base's direction: a solid prism on another axis is a branch or a port standing on the
    // part (decision 233), not a second body.
    let base_dir = start.first().and_then(|&b| axis_of(&all[b]));
    let mut cover = cover_of(ctx, all, &chosen);
    // Each candidate's gain, until one that touches the same faces is chosen (decision 424-p7.1).
    let mut gains: Vec<Option<f64>> = vec![None; all.len()];
    let touches = |c: &Candidate| -> Vec<u32> { c.faces.iter().copied().chain(c.walls.iter().map(|w| w.face)).collect() };
    loop {
        let mut best: Option<(usize, f64)> = None;
        for (i, c) in all.iter().enumerate() {
            if !addable(ctx, all, &chosen, &cover, i, branches.then_some(base_dir).flatten()) {
                continue;
            }
            let g = *gains[i].get_or_insert_with(|| gain(ctx, &cover, c));
            if g <= least(ctx, all, i) {
                continue;
            }
            let better = match best {
                None => true,
                Some((j, bg)) => {
                    if (g - bg).abs() <= 0.01 * bg.max(g) {
                        // A tie: cutting from the block wins (decision 172), then a hole.
                        // A keyway is a pocket from its open side before a groove along itself
                        // (decision 9-p21.1).
                        let rank = |c: &Candidate| match c.kind {
                            Kind::Step if c.faces.len() > 1 => 1,
                            Kind::Pocket | Kind::Step | Kind::Through => 0,
                            Kind::Hole => 2,
                            _ => 3,
                        };
                        rank(c) < rank(&all[j])
                    } else {
                        g > bg
                    }
                }
            };
            if better {
                best = Some((i, g));
            }
        }
        crate::time_up::at(crate::time_up::Stage::Search, "growing covers");
        let Some((i, _)) = best else { break };
        chosen.push(i);
        cover.add(ctx, &all[i]);
        let new = touches(&all[i]);
        for (k, g) in gains.iter_mut().enumerate().filter(|(_, g)| g.is_some()) {
            if touches(&all[k]).iter().any(|f| new.contains(f)) {
                *g = None;
            }
        }
    }
    // Drop what the rest explain anyway (the base stays).
    let full = cover_of(ctx, all, &chosen).area(ctx);
    let mut k = chosen.len();
    while k > 1 {
        k -= 1;
        let mut without = chosen.clone();
        let gone = without.remove(k);
        let area = cover_of(ctx, all, &without).area(ctx);
        let needs_ok = without.iter().all(|&i| all[i].needs.iter().all(|&f| without.iter().any(|&j| j != i && (all[j].faces.contains(&f) || all[j].walls.iter().any(|w| w.face == f)))));
        if area >= full - least(ctx, all, gone) && needs_ok {
            chosen = without;
        }
    }
    chosen
}

/// Whether world point `q` lies inside prism `p`'s volume.
fn inside_prism(p: &crate::recognise::Prism, q: V3) -> bool {
    let h = p.frame.level(q);
    let (lo, hi) = match p.to {
        Some(t) => (p.sketch.min(t), p.sketch.max(t)),
        None if p.towards > 0.0 => (p.sketch, f64::INFINITY),
        None => (f64::NEG_INFINITY, p.sketch),
    };
    let q2 = p.frame.to2(q);
    h > lo + 1e-6 && h < hi - 1e-6 && p.outer.contains(q2) && !p.islands.iter().any(|i| i.contains(q2))
}

/// Whether world point `q` lies between the two ends of prism `p`, whatever its outline.
fn between_ends(p: &crate::recognise::Prism, q: V3) -> bool {
    let (h, to) = (p.frame.level(q), p.to.unwrap_or(p.sketch));
    h > p.sketch.min(to) + 1e-6 && h < p.sketch.max(to) - 1e-6
}

/// Whether world point `q` lies inside the solid of revolve `r`, at least `by` from its sides: a cut
/// drawn along them can be a hair off.
fn inside_revolve(r: &crate::recognise::revolve::RevolveShape, q: V3, by: f64) -> bool {
    if let Some(angle) = r.angle {
        let w = geom::sub(q, r.origin);
        let out = geom::sub(w, geom::scale(r.dir, geom::dot(w, r.dir)));
        let turn = geom::dot(geom::cross(r.radial, out), r.dir).atan2(geom::dot(r.radial, out));
        if (0.5 * angle.to_radians() - turn.abs()) * geom::norm(out) <= by {
            return false;
        }
    }
    let at = turned_onto(r, q);
    r.loops.iter().filter(|l| l.contains(at)).count() % 2 == 1 && !r.loops.iter().flat_map(|l| &l.segs).any(|s| crate::recognise::revolve::seg_distance(s, at) <= by)
}

/// The area of the faces no feature explains that lie inside material the tree adds and no cut
/// of it removes: gaps the tree would fill.
fn filled(ctx: &Ctx, all: &[Candidate], chosen: &[usize], cover: &Cover) -> f64 {
    let part = ctx.part;
    let mut out = 0.0;
    for f in 0..ctx.wanted.len() as u32 {
        if !ctx.wanted[f as usize] || cover.explained(ctx, f) {
            continue;
        }
        let Some(q) = crate::recognise::extrude::inside_point(part, f) else { continue };
        // A point a hair inside the material, off the face itself.
        let q = geom::sub(q, geom::scale(part.outward[f as usize], 1e-3 * part.size.max(1.0)));
        let added = chosen.iter().any(|&i| matches!(&all[i].shape, Shape::Prism(p) if p.adds && inside_prism(p, q)));
        let cut = chosen.iter().any(|&i| matches!(&all[i].shape, Shape::Prism(p) if !p.adds && inside_prism(p, q)));
        if added && !cut {
            out += part.area(f) * (1.0 - cover.share(ctx, f));
        }
    }
    out
}

/// A tree's score, least best: unexplained area (in steps), no shell, features, area drawn, and
/// cuts (counted down).
type Score = (i64, u8, usize, i64, usize);

/// Blends made by one feature: level, kind, sizes.
type BlendKey = (usize, u8, i64, i64);

/// The trees' starts: the eight bases that explain the most, each alone and with each shell.
fn starts(ctx: &mut Ctx, all: &[Candidate]) -> Vec<Vec<usize>> {
    let mut bases: Vec<(usize, f64)> = Vec::new();
    let empty = Cover::new(ctx.wanted.len());
    for (i, c) in all.iter().enumerate() {
        let branch = matches!(&c.shape, Shape::Revolve(r) if r.branch);
        // A loft that adds can be the base too (decision 9-p7c.1).
        if (c.kind == Kind::Prism || c.kind == Kind::Loft) && c.adds() || c.kind == Kind::Revolve && !branch || c.kind == Kind::Sweep && c.needs.is_empty() {
            let g = gain(ctx, &empty, c);
            bases.push((i, g));
        }
    }
    // Most explained first; on a tie, the larger footprint (a box is sketched on its largest
    // face), so the first of equal trees is the one a designer draws. Of equal footprints, one
    // sketched on the ground: a cube is drawn on XY and pulled up (decision 8-p1.1).
    let footprint = |i: usize| if let Shape::Prism(p) = &all[i].shape { p.outer.area() } else { 0.0 };
    let raised = |i: usize| !matches!(&all[i].shape, Shape::Prism(p) if p.frame.normal[2].abs() > 1.0 - 1e-6);
    let step = 0.002 * ctx.total;
    bases.sort_by(|a, b| ((b.1 / step).round()).total_cmp(&(a.1 / step).round()).then(((footprint(b.0) / step).round()).total_cmp(&(footprint(a.0) / step).round())).then(raised(a.0).cmp(&raised(b.0))));
    // A part is started from its main body: a piece that explains far less than the largest does is
    // a post or a rib on it (decision 9-p14.3).
    let main = SMALL_BASE * bases.first().map_or(0.0, |b| b.1);
    bases.retain(|b| b.1 >= main);
    let shells: Vec<usize> = all.iter().enumerate().filter(|(_, c)| c.kind == Kind::Shell).map(|(i, _)| i).collect();
    // A hollow reading starts with all its steps: the base, the branches, the cavity and the bores
    // (decision 9-p17.2).
    let hollow: Vec<usize> = all.iter().enumerate().filter(|(_, c)| c.kind == Kind::Hollow).map(|(i, _)| i).collect();
    let hollowed = hollow.split_first().map(|(&base, rest)| {
        // The last one: the branch as it stands in a solid base comes after the bores.
        let branch = |bore: &usize| all.iter().rposition(|c| c.kind == Kind::Prism && crate::recognise::hollow::branch_walls(c) == all[*bore].needs);
        let branches = rest.iter().skip(1).filter_map(branch);
        std::iter::once(base).chain(branches).chain(rest.iter().copied()).collect::<Vec<usize>>()
    });
    hollowed.into_iter().chain(bases.iter().take(8).flat_map(|&(b, _)| std::iter::once(vec![b]).chain(shells.iter().map(move |&s| vec![b, s])))).collect()
}

/// The best tree of `all` candidates: the indices chosen, base first.
fn choose(ctx: &mut Ctx, all: &[Candidate], branches: bool) -> Vec<Vec<usize>> {
    let mut ranked: Vec<(Vec<usize>, Score)> = Vec::new();
    let bucket = 0.002 * ctx.total;
    // The area a tree's sketches draw, past its base.
    let drawn = |chosen: &[usize]| -> f64 {
        chosen.iter().skip(1).filter_map(|&i| if let Shape::Prism(p) = &all[i].shape { Some(p.outer.area() - p.islands.iter().map(Loop::area).sum::<f64>()) } else { None }).sum()
    };
    for start in &starts(ctx, all) {
        let chosen = grow(ctx, all, start, branches);
        if !valid(ctx, all, &chosen) {
            continue;
        }
        let cover = cover_of(ctx, all, &chosen);
        // Gaps inside added material are filled, which decision 170 forbids: they weigh double.
        let left = ctx.total - cover.area(ctx) + filled(ctx, all, &chosen, &cover);
        let cuts = chosen.iter().filter(|&&i| matches!(all[i].kind, Kind::Pocket | Kind::Step | Kind::Through)).count();
        // A tie in features goes to the tree that draws less (the ribs, not the gaps between
        // them; the step, not the block beside it), then to cutting from the block (decisions
        // 172 and 187).
        let base_area = match &all[chosen[0]].shape {
            Shape::Prism(p) => p.outer.area().max(1e-9),
            // A turned base's largest section square to its axis, as a prism's footprint is
            // (decision 9-p3b.1): its faces' farthest point from the axis.
            Shape::Revolve(r) => {
                let reach = all[chosen[0]].faces.iter().flat_map(|&f| ctx.part.verts[f as usize].iter()).fold(0.0f64, |m, p| {
                    let w = geom::sub(*p, r.origin);
                    m.max(geom::norm(geom::sub(w, geom::scale(r.dir, geom::dot(w, r.dir)))))
                });
                (std::f64::consts::PI * reach * reach).max(1e-9)
            }
            _ => 1.0,
        };
        // A shell that explains as much is how the part was made: it wins (decision 197).
        let no_shell = u8::from(!chosen.iter().any(|&i| all[i].kind == Kind::Shell));
        let score = ((left / bucket.max(1e-12)).round() as i64, no_shell, chosen.len(), (100.0 * drawn(&chosen) / base_area).round() as i64, usize::MAX - cuts);
        if !ranked.iter().any(|(c, _)| *c == chosen) {
            ranked.push((chosen, score));
        }
    }
    // Best first by the cover; the search tries the first few with the tester (decision 224).
    ranked.sort_by_key(|a| a.1);
    ranked.into_iter().map(|(c, _)| c).collect()
}

/// A shelled tree's solid-base reading (DESIGN.md §4.4, decision 234): where the base is a
/// revolved tube, its bore running from one end cap to the other, and the tree has a shell, the
/// base is drawn solid to the axis and its two end caps become openings of the shell. That is how
/// a person makes a shelled tube with ports (golden tower-segment-ports: a solid revolve, the
/// ports, then a shell open at both ends and at every port). Read as a hollow tube instead, the
/// branches block its bore, and SolidCraft won't shell it. `None` where it doesn't apply.
fn solid_base(tree: &Tree) -> Option<Tree> {
    let mut out = tree.clone();
    let shell_at = out.program.features.iter().position(|f| matches!(f.op, Op::Shell(_)))?;
    let base = out.program.features.first_mut()?;
    let Op::Revolve { sketch, axis, angle: None, .. } = &mut base.op else { return None };
    let [lp] = sketch.loops.as_slice() else { return None };
    let (o, x, y) = turned_frame(&sketch.plane, axis)?;
    let pts: Vec<[f64; 2]> = lp.iter().map(Curve::start).collect();
    let eps = 1e-6;
    if pts.iter().any(|p| p[0] <= eps) || lp.iter().any(|c| !matches!(c, Curve::Line(_) | Curve::Arc { .. })) {
        return None;
    }
    let (lo, hi) = pts.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), p| (l.min(p[1]), h.max(p[1])));
    // The end caps: a straight curve at the lowest and at the highest height.
    let cap = |h: f64| lp.iter().position(|c| matches!(c, Curve::Line([a, b]) if (a[1] - h).abs() <= eps && (b[1] - h).abs() <= eps));
    let (bottom, top) = (cap(lo)?, cap(hi)?);
    let n = lp.len();
    // The two chains between the caps; the inner one (nearer the axis) is the bore.
    let chain = |from: usize, to: usize| -> Vec<usize> { (1..n).map(|k| (from + k) % n).take_while(|&i| i != to).collect() };
    let (c1, c2) = (chain(bottom, top), chain(top, bottom));
    let mean_x = |c: &[usize]| c.iter().map(|&i| 0.5 * (lp[i].start()[0] + lp[i].end()[0])).sum::<f64>() / c.len().max(1) as f64;
    if c1.is_empty() || c2.is_empty() {
        return None;
    }
    let (outer, outer_first) = if mean_x(&c1) >= mean_x(&c2) { (c1, true) } else { (c2, false) };
    // Walk the outer chain from the bottom cap's outer end to the top cap's outer end.
    let mut curves: Vec<Curve> = outer.iter().map(|&i| lp[i].clone()).collect();
    if !outer_first {
        curves = curves.into_iter().rev().map(|c| reverse(&c)).collect();
    }
    let (start, end) = (curves.first()?.start(), curves.last()?.end());
    let cap_mid = |i: usize| match &lp[i] {
        Curve::Line([a, b]) => [0.5 * (a[0] + b[0]), a[1]],
        _ => [0.0, 0.0],
    };
    let (mb, mt) = (cap_mid(bottom), cap_mid(top));
    curves.push(Curve::Line([end, [0.0, hi]]));
    curves.push(Curve::Line([[0.0, hi], [0.0, lo]]));
    curves.push(Curve::Line([[0.0, lo], start]));
    sketch.loops = vec![curves];
    sketch.dimensions.clear();
    sketch.constraints.clear();
    // The end caps become openings, by a point on each in the world.
    let to3 = |q: [f64; 2]| geom::add(o, geom::add(geom::scale(x, q[0]), geom::scale(y, q[1])));
    let Op::Shell(sh) = &mut out.program.features[shell_at].op else { return None };
    sh.faces.extend([to3(mb), to3(mt)].map(|p| p.map(round6)));
    Some(out)
}

/// The frame (origin, x, y) of a turned profile's sketch whose y axis is the turning axis: x is the
/// radius, y the height. `None` where the axis lies elsewhere in the sketch.
fn turned_frame(plane: &Plane, axis: &program::Axis) -> Option<(V3, V3, V3)> {
    let (o, x, y) = match plane {
        Plane::World { world, offset: Size::Number(off) } => {
            let (n, x, y) = world.axes();
            (geom::scale(n, *off), x, y)
        }
        Plane::Frame { origin, x_dir, y_dir } => (*origin, *x_dir, *y_dir),
        _ => return None,
    };
    let across = geom::dot(geom::sub(axis.origin, o), x);
    (across.abs() <= 1e-6 && geom::dot(axis.dir, x).abs() <= 1e-6 && geom::dot(axis.dir, y).abs() >= 1.0 - 1e-6).then_some((o, x, y))
}

/// A curve run the other way.
fn reverse(c: &Curve) -> Curve {
    match c {
        Curve::Line([a, b]) => Curve::Line([*b, *a]),
        Curve::Arc { center, radius, start, end, ccw } => Curve::Arc { center: *center, radius: *radius, start: *end, end: *start, ccw: !*ccw },
        Curve::Circle { .. } => c.clone(),
    }
}

/// Trees grown with branches, at most this many, are built and tested too.
const TESTED_BRANCHED: usize = 2;

/// Trees from the starting bases tried, at most this many, are built and tested both ways.
const TESTED_STARTS: usize = 4;

/// A tree's fit within this share of the STL is a fit: the first such tree is kept untested.
const FITS: f64 = 1e-3;

/// Rounds a level or size the way a designer types it, within `tol`.
fn snap(v: f64, tol: f64) -> f64 {
    profile::snap(v, tol)
}

/// A prism as a person sketches it: its outlines and the levels it runs between typed to two
/// decimal places (decision 226).
fn typed_prism(p: &crate::recognise::Prism, tol: f64, move_tol: f64) -> crate::recognise::Prism {
    let mut p = p.clone();
    p.outer = profile::typed_loop(&p.outer, tol, move_tol);
    p.islands = p.islands.iter().map(|l| profile::typed_loop(l, tol, move_tol)).collect();
    p.sketch = profile::typed(p.sketch, tol);
    p.to = p.to.map(|t| profile::typed(t, tol));
    p
}

/// The candidates' prisms with their sizes typed, and the points that pick their sketches'
/// regions, each made once for every tree built from one part's candidates. The search builds
/// hundreds of trees from the same candidates, and a region's point (the deepest of a 32 by 32
/// grid) costs more than the rest of a tree's build.
#[derive(Default)]
struct Typed {
    prisms: HashMap<usize, crate::recognise::Prism>,
    /// By candidate, and whether its islands are left out.
    regions: HashMap<(usize, bool), Option<profile::P2>>,
    /// Whether the STL has material at the points of the bores ([`bores::cut_again`]).
    asked: bores::Asked,
}

impl Typed {
    /// Candidate `i`'s prism, typed (`typed_prism`); None for another shape.
    fn prism(&mut self, all: &[Candidate], i: usize, tol: f64, move_tol: f64) -> Option<crate::recognise::Prism> {
        let Shape::Prism(p) = &all[i].shape else { return None };
        Some(self.prisms.entry(i).or_insert_with(|| typed_prism(p, tol, move_tol)).clone())
    }

    /// A point in the region of candidate `i`'s typed prism `p`, its islands left out with `bare`.
    fn region(&mut self, i: usize, p: &crate::recognise::Prism, bare: bool) -> Option<profile::P2> {
        *self.regions.entry((i, bare)).or_insert_with(|| p.outer.region_point(if bare { &[] } else { &p.islands }))
    }
}

/// Points sketched square to `into`, a world axis: their two coordinates in the sketch typed.
fn typed_points(points: Vec<V3>, into: V3, tol: f64) -> Vec<V3> {
    let Some(k) = (0..3).find(|&k| into[k].abs() > 1.0 - 1e-9) else { return points };
    points.into_iter().map(|q| std::array::from_fn(|i| if i == k { q[i] } else { profile::typed(q[i], tol) })).collect()
}

/// Where a sketch picks its face: `q`, a point of the face, moved onto the sketch's plane (at
/// `level` along `normal`), unless typing the level is all that moved the plane, by no more than
/// `move_tol`. Then on the face itself, so that the sketch goes on the face and what it adds
/// touches the body (golden boss-on-slope's boss, at 37.9473 along the slope's normal typed
/// 37.95, floated 2.7 µm off it as a shell of its own; #13, decision 245).
fn face_pick(q: V3, normal: V3, level: f64, move_tol: f64) -> V3 {
    let off = level - geom::dot(q, normal);
    let q = if off.abs() <= move_tol { q } else { geom::add(q, geom::scale(normal, off)) };
    q.map(round6)
}

fn round6(v: f64) -> f64 {
    (v * 1e6).round() / 1e6 + 0.0
}

/// The sketch plane square to `normal` at `level`.
fn plane(normal: V3, x: V3, y: V3, level: f64) -> Plane {
    for (w, n) in [(WorldPlane::XY, [0.0, 0.0, 1.0]), (WorldPlane::XZ, [0.0, 1.0, 0.0]), (WorldPlane::YZ, [1.0, 0.0, 0.0])] {
        if geom::dot(normal, n) > 1.0 - 1e-9 {
            return Plane::World { world: w, offset: Size::Number(round6(level)) };
        }
    }
    let o = geom::scale(normal, level);
    Plane::Frame { origin: o.map(round6), x_dir: x, y_dir: y }
}

/// The loop's curves for the Program. Points keep nine places, as the builder sends them:
/// SolidCraft measures an arc's radius from its ends, and ends on six places made 6 mm 5.999999.
pub(crate) fn curves(lp: &Loop) -> Vec<Curve> {
    let p = |q: [f64; 2]| q.map(|v| (v * 1e9).round() / 1e9 + 0.0);
    lp.segs
        .iter()
        .map(|s| match s {
            Seg::Line { a, b } => Curve::Line([p(*a), p(*b)]),
            Seg::Arc { c, r, a, b, ccw } => Curve::Arc { center: p(*c), radius: round6(*r), start: p(*a), end: p(*b), ccw: *ccw },
            Seg::Circle { c, r } => Curve::Circle { center: p(*c), radius: round6(*r) },
        })
        .collect()
}

/// A rectangle's sides along the sketch's axes: (width along x, height along y).
fn rectangle(lp: &Loop) -> Option<(f64, f64)> {
    if lp.segs.len() != 4 {
        return None;
    }
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    for s in &lp.segs {
        let Seg::Line { a, b } = s else { return None };
        if (a[0] - b[0]).abs() > 1e-6 && (a[1] - b[1]).abs() > 1e-6 {
            return None;
        }
        xs.extend([a[0], b[0]]);
        ys.extend([a[1], b[1]]);
    }
    let span = |v: &[f64]| v.iter().copied().fold(f64::NEG_INFINITY, f64::max) - v.iter().copied().fold(f64::INFINITY, f64::min);
    Some((span(&xs), span(&ys)))
}

/// How far, in mm, a rounded rectangle's points may move onto its typed sizes: a corner read from few
/// facets is up to this far off the other three.
const ROUNDED_OFF: f64 = 0.02;

/// A rectangle along the sketch's axes with one radius on its four corners (decision 436-p2.1).
struct Rounded {
    /// Its width along x, its height along y and the radius, as typed.
    sizes: [f64; 3],
    /// Its two sides along x, and its two along y.
    sides: [[usize; 2]; 2],
    arcs: [usize; 4],
    /// Whether it is centred on the sketch's origin, along x and along y.
    centred: [bool; 2],
    /// The outline with exactly those sizes.
    exact: Loop,
}

fn rounded_rectangle(lp: &Loop, snap_tol: f64) -> Option<Rounded> {
    if lp.segs.len() != 8 {
        return None;
    }
    let along = |k: usize| -> Option<[usize; 2]> { (0..8).filter(|&i| matches!(lp.segs[i], Seg::Line { a, b } if (a[1 - k] - b[1 - k]).abs() <= ROUNDED_OFF && (a[k] - b[k]).abs() > ROUNDED_OFF)).collect::<Vec<_>>().try_into().ok() };
    let sides = [along(0)?, along(1)?];
    let arcs: [usize; 4] = (0..8).filter(|&i| matches!(lp.segs[i], Seg::Arc { .. })).collect::<Vec<_>>().try_into().ok()?;
    let mut radii: Vec<f64> = lp.segs.iter().filter_map(|s| if let Seg::Arc { r, .. } = s { Some(*r) } else { None }).collect();
    radii.sort_by(f64::total_cmp);
    let r = profile::typed(0.5 * (radii[1] + radii[2]), snap_tol);
    // Where the two sides square to axis `k` are, and the size and middle they make.
    let across = |k: usize| {
        let [a, b] = sides[1 - k].map(|i| lp.segs[i].start()[k]);
        let mid = 0.5 * (a + b);
        ((a - b).abs(), if mid.abs() <= ROUNDED_OFF { 0.0 } else { mid })
    };
    let [(w, x), (h, y)] = [across(0), across(1)];
    let (w, h) = (profile::typed(w, snap_tol), profile::typed(h, snap_tol));
    let (mid, half) = ([x, y], [0.5 * w, 0.5 * h]);
    if half.iter().any(|v| *v <= r) {
        return None;
    }
    // A corner's centre, and an arc's end: a radius from it along the axis it is further along.
    let centre = |c: profile::P2| [0, 1].map(|k| mid[k] + (half[k] - r).copysign(c[k] - mid[k]));
    let end = |c: profile::P2, p: profile::P2| {
        let (d, m) = ([p[0] - c[0], p[1] - c[1]], centre(c));
        let k = usize::from(d[1].abs() > d[0].abs());
        let mut q = m;
        q[k] += r.copysign(d[k]);
        q
    };
    let mut segs = lp.segs.clone();
    for i in arcs {
        let Seg::Arc { c, a, b, ccw, .. } = lp.segs[i] else { return None };
        let (a, b) = (end(c, a), end(c, b));
        segs[i] = Seg::Arc { c: centre(c), r, a, b, ccw };
        for (j, first) in [((i + 7) % 8, false), ((i + 1) % 8, true)] {
            let Seg::Line { a: from, b: to } = segs[j] else { return None };
            segs[j] = if first { Seg::Line { a: b, b: to } } else { Seg::Line { a: from, b: a } };
        }
    }
    let near = |p: profile::P2, q: profile::P2| (p[0] - q[0]).abs() <= ROUNDED_OFF && (p[1] - q[1]).abs() <= ROUNDED_OFF;
    let same = segs.iter().zip(&lp.segs).all(|(s, t)| near(s.start(), t.start()) && near(s.end(), t.end()));
    (same && radii.iter().all(|q| (q - r).abs() <= ROUNDED_OFF)).then_some(Rounded { sizes: [w, h, r], sides, arcs, centred: [x == 0.0, y == 0.0], exact: Loop { segs } })
}

/// Adds parameter `name` (made unique) with `value`; its name.
fn add_param(params: &mut Vec<Parameter>, name: String, value: f64, role: &str, unit: Unit) -> String {
    let mut unique = name.clone();
    // A second `height_2` is `height_3`, not `height_2_2`.
    let (stem, mut k) = match name.rsplit_once('_').and_then(|(stem, n)| Some((stem, n.parse::<usize>().ok()?))) {
        Some((stem, n)) if n >= 2 => (stem, n + 1),
        _ => (name.as_str(), 2),
    };
    while params.iter().any(|p| p.name == unique) {
        unique = format!("{stem}_{k}");
        k += 1;
    }
    params.push(Parameter { name: unique.clone(), value: round6(value), role: role.to_string(), comment: String::new(), unit });
    unique
}

/// Whether a rectangle whose sides lean in by `taper` degrees closes, to a point or a ridge, `far`
/// from where it is drawn (decision 9-p20.12).
fn tapers_shut(outer: &Loop, taper: f64, far: f64, tol: f64) -> bool {
    taper < -1e-6 && rectangle(outer).is_some_and(|(w, h)| (0.5 * w.min(h) / taper.to_radians().tan().abs() - far).abs() <= tol)
}

/// The ellipse that the drawn outline `lp` follows, its length and width named.
fn ellipse_sizes(lp: &Loop, key: &str, params: &mut Vec<Parameter>, snap_tol: f64, tol: f64) -> Option<program::Ellipse> {
    let e = crate::ellipse::Ellipse::of(lp, 0.5 * tol)?;
    let mut size = |what: &str, r: f64| Size::Expr(add_param(params, format!("{key}_{what}"), profile::typed(2.0 * r, snap_tol), &format!("profile.{what}"), Unit::Mm));
    let (length, width) = (size("length", e.radii[0]), size("width", e.radii[1]));
    Some(program::Ellipse { center: e.centre.map(|v| profile::typed(v, snap_tol)), angle: profile::snap_steps(e.angle, 0.05, &[1.0, 0.5, 0.1]), length, width })
}

/// Names `lp`'s key sizes in `sk`, under `key`: a rectangle's sides (kept centred when it is),
/// a circle's diameter, a regular polygon's one size, else what [`profile_sizes`] dimensions.
/// `up`: as there.
/// `whole`: the outline is the feature's own all round, so each of its sizes says something.
fn name_sizes(sk: &mut program::Sketch, lp: &Loop, key: &str, (up, whole): (bool, bool), params: &mut Vec<Parameter>, snap_tol: f64) {
    let settled = if whole && rectangle(lp).is_none() && lp.regular().is_none() { outline::settled(lp, up) } else { None };
    if let (Some(on), Some(first)) = (&settled, sk.loops.first_mut()) {
        *first = curves(on);
    }
    let lp = settled.as_ref().unwrap_or(lp);
    if let Some((w, h)) = rectangle(lp) {
        let (wn, hn) = (format!("{key}_length"), format!("{key}_width"));
        let wn = add_param(params, wn, profile::typed(w, snap_tol), "profile.length", Unit::Mm);
        let hn = add_param(params, hn, profile::typed(h, snap_tol), "profile.width", Unit::Mm);
        // The first side along x and the first along y.
        let xi = lp.segs.iter().position(|s| matches!(s, Seg::Line { a, b } if (a[1] - b[1]).abs() <= 1e-6)).unwrap_or(0);
        let yi = lp.segs.iter().position(|s| matches!(s, Seg::Line { a, b } if (a[0] - b[0]).abs() <= 1e-6)).unwrap_or(1);
        sk.dimensions.push(Dimension { name: wn, kind: DimensionKind::Length, curve: xi, to: None, along: None });
        sk.dimensions.push(Dimension { name: hn, kind: DimensionKind::Length, curve: yi, to: None, along: None });
        // Centred on the sketch's origin: its sides symmetric about the axes, so it
        // stays centred as its sizes change (decision 199).
        let along = |k: usize| -> Vec<usize> { lp.segs.iter().enumerate().filter(|(_, s)| matches!(s, Seg::Line { a, b } if (a[k] - b[k]).abs() <= 1e-6)).map(|(i, _)| i).collect() };
        let mid = |k: usize| lp.segs.iter().map(|s| s.start()[k]).fold(f64::INFINITY, f64::min) + 0.5 * if k == 0 { w } else { h };
        for (k, about) in [(0, SketchAxis::YAxis), (1, SketchAxis::XAxis)] {
            let sides = along(k);
            if mid(k).abs() <= snap_tol.max(1e-6) && sides.len() == 2 {
                sk.constraints.push(Constraint::Symmetric { curves: [sides[0], sides[1]], about });
            }
        }
    } else if let Some(rounded) = rounded_rectangle(lp, snap_tol) {
        if let Some(first) = sk.loops.first_mut() {
            *first = curves(&rounded.exact);
        }
        let (Rounded { sides, arcs, .. }, [w, h, r]) = (&rounded, rounded.sizes);
        let mut size = |what: &str, v: f64| add_param(params, format!("{key}_{what}"), v, "profile.size", Unit::Mm);
        let (w, h, r) = (size("length", w), size("width", h), size("corner_radius", r));
        for (name, [i, j]) in [(w, sides[1]), (h, sides[0])] {
            sk.dimensions.push(Dimension { name, kind: DimensionKind::Distance, curve: i, to: Some(j), along: None });
        }
        sk.dimensions.push(Dimension { name: r, kind: DimensionKind::Radius, curve: arcs[0], to: None, along: None });
        sk.constraints.extend(arcs[1..].iter().map(|&a| Constraint::Equal([arcs[0], a])));
        for (k, about) in [(0, SketchAxis::YAxis), (1, SketchAxis::XAxis)] {
            if rounded.centred[k] {
                sk.constraints.push(Constraint::Symmetric { curves: sides[1 - k], about });
            }
        }
    } else if let Some((_, r)) = lp.circle() {
        let dn = add_param(params, format!("{key}_diameter"), profile::typed(2.0 * r, snap_tol), "profile.diameter", Unit::Mm);
        sk.dimensions.push(Dimension { name: dn, kind: DimensionKind::Diameter, curve: 0, to: None, along: None });
    } else if let Some(size) = lp.regular() {
        // Across its flats, the size of the key that fits it; an odd one has a side (decision 438-p3.1).
        let n = lp.segs.len();
        let typed = profile::typed(size, snap_tol);
        // Its corners aren't typed: a size that would move its sides stays as measured.
        let value = if (typed - size).abs() <= 1e-3 { typed } else { size };
        let (what, kind, to) = if n.is_multiple_of(2) { ("across_flats", DimensionKind::Distance, Some(n / 2)) } else { ("side", DimensionKind::Length, None) };
        let name = add_param(params, format!("{key}_{what}"), value, "profile.size", Unit::Mm);
        sk.dimensions.push(Dimension { name, kind, curve: 0, to, along: None });
        sk.constraints.push(Constraint::Regular((0..n).collect()));
    } else if (whole || round_outline::bent_sheet(lp))
        && let Some((sizes, relations)) = outline::sizes(lp, up).or_else(|| round_outline::sizes(lp, up).filter(|_| profile_sizes(lp, up).is_empty()))
    {
        // The sketch is on a plane of its own: its axes are the outline's.
        // Sizes of one name are one: two lugs as far from the middle.
        let mut named: Vec<(String, String)> = Vec::new();
        for s in sizes {
            let (value, unit) = if s.kind == DimensionKind::Angle { (s.value, Unit::Deg) } else { (profile::typed(s.value, snap_tol), Unit::Mm) };
            let name = named.iter().find(|n| n.0 == s.name).map(|n| n.1.clone()).unwrap_or_else(|| add_param(params, format!("{key}_{}", s.name), value, "profile.size", unit));
            named.push((s.name, name.clone()));
            sk.dimensions.push(Dimension { name, kind: s.kind, curve: s.curve, to: s.to, along: s.along });
        }
        sk.constraints.extend(relations);
    } else {
        for (name, kind, curve, to, value) in profile_sizes(lp, up) {
            let n = add_param(params, format!("{key}_{name}"), if kind == DimensionKind::Angle { snap(value, snap_tol) } else { profile::typed(value, snap_tol) }, "profile.size", if kind == DimensionKind::Angle { Unit::Deg } else { Unit::Mm });
            sk.dimensions.push(Dimension { name: n, kind, curve, to, along: None });
        }
    }
}

/// The sizes a designer gives a profile that is not a rectangle or a circle, each once and none
/// following from the others, where the sketch still rebuilds when they change (decision 202):
/// - a profile of lines all along the sketch's axes (an L, a step, a T): the lengths of its
///   lines, longest first, then shortest up, each kept only when it sets a width or height the
///   ones before don't;
/// - a slot (two parallel lines and two round ends): its width and its straight length.
///
/// Profiles with slanted sides or corner arcs are left to auto-constrain: a length fixed there
/// fights the constraints it adds when the size changes. Each: its name's end, kind, curve,
/// other curve, value. `up`: the sketch's y is the world's up (its sizes along y are heights).
fn profile_sizes(lp: &Loop, up: bool) -> Vec<(String, DimensionKind, usize, Option<usize>, f64)> {
    let mut out = Vec::new();
    let segs = &lp.segs;
    let n = segs.len();
    let line = |s: &Seg| if let Seg::Line { a, b } = s { Some((*a, *b)) } else { None };
    let length = |a: [f64; 2], b: [f64; 2]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
    let square = |s: &Seg| line(s).is_some_and(|(a, b)| (a[0] - b[0]).abs() <= 1e-6 || (a[1] - b[1]).abs() <= 1e-6);
    // A slot: line, round end, line, round end, the ends half turns of one radius.
    if n == 4 {
        let arcs: Vec<(usize, f64)> = segs.iter().enumerate().filter_map(|(i, s)| if let Seg::Arc { r, .. } = s { Some((i, *r)) } else { None }).collect();
        let lines: Vec<usize> = (0..n).filter(|&i| line(&segs[i]).is_some()).collect();
        if arcs.len() == 2 && lines.len() == 2 && (arcs[0].1 - arcs[1].1).abs() <= 1e-3 && arcs[0].0 % 2 == arcs[1].0 % 2 {
            let (a, b) = line(&segs[lines[0]]).unwrap_or_default();
            out.push(("width".to_string(), DimensionKind::Diameter, arcs[0].0, None, 2.0 * arcs[0].1));
            out.push(("length".to_string(), DimensionKind::Length, lines[0], None, length(a, b)));
        }
        return out;
    }
    if !segs.iter().all(square) {
        return out;
    }
    // Lines along x set widths between x values, lines along y heights between y values: a line
    // is kept when its two values aren't yet tied by the lines kept before it. The overall size
    // first, then the shortest up (an L's thicknesses, a step's width and depth), as a designer
    // dimensions them.
    let mut order: Vec<usize> = (0..n).filter(|&k| line(&segs[k]).is_some()).collect();
    let len_of = |i: usize| {
        let (a, b) = line(&segs[i]).unwrap_or_default();
        length(a, b)
    };
    order.sort_by(|&i, &j| len_of(i).total_cmp(&len_of(j)));
    for axis in 0..2usize {
        // The longest line along this axis goes first.
        let along = |i: usize| {
            let (a, b) = line(&segs[i]).unwrap_or_default();
            (a[1 - axis] - b[1 - axis]).abs() <= 1e-6 && (a[axis] - b[axis]).abs() > 1e-6
        };
        if let Some(pos) = order.iter().enumerate().filter(|(_, i)| along(**i)).map(|(k, _)| k).next_back() {
            let i = order.remove(pos);
            order.insert(0, i);
        }
    }
    for axis in 0..2 {
        let along = 1 - axis;
        // Union-find over the values along `axis`, rounded.
        let key = |v: f64| (v * 1e4).round() as i64;
        let mut parent: HashMap<i64, i64> = HashMap::new();
        fn root(p: &mut HashMap<i64, i64>, x: i64) -> i64 {
            let mut r = x;
            while let Some(&q) = p.get(&r) {
                if q == r {
                    break;
                }
                r = q;
            }
            p.insert(x, r);
            r
        }
        let mut k = 0;
        for &i in &order {
            let (a, b) = line(&segs[i]).unwrap_or_default();
            if (a[along] - b[along]).abs() > 1e-6 || (a[axis] - b[axis]).abs() <= 1e-6 {
                continue;
            }
            let (x, y) = (key(a[axis]), key(b[axis]));
            parent.entry(x).or_insert(x);
            parent.entry(y).or_insert(y);
            let (rx, ry) = (root(&mut parent, x), root(&mut parent, y));
            if rx == ry {
                continue;
            }
            parent.insert(rx, ry);
            k += 1;
            let base = if axis == 0 { "length" } else if up { "height" } else { "width" };
            let name = if k == 1 { base.to_string() } else { format!("{base}_{k}") };
            out.push((name, DimensionKind::Length, i, None, (a[axis] - b[axis]).abs()));
        }
    }
    out
}

/// A size of a turned profile ([`turned_sizes`]): its name's end, kind, curve, value, whether
/// the dimension takes half the value (a diameter dimensioned as its radius from the axis), and
/// the dimension's `to` and `along`.
type TurnedSize = (String, DimensionKind, usize, f64, bool, (Option<usize>, Option<SketchAxis>));

/// The sizes a designer gives a turned profile of lines along and across its axis (issue #9,
/// part 4a; decision 9-p4a.1): each line along the axis off it is a diameter, dimensioned as its
/// distance from the axis (half the diameter), the lines at one radius sharing it, largest first;
/// then the lines along the axis set its lengths, the longest first and then the shortest up,
/// each kept only when it sets a length the ones before don't. The shoulders are left to auto-constrain.
///
/// `at` and `dir`: the axis in the sketch's coordinates, a point on it and its direction. The
/// distance is measured from the sketch's origin, so `None` when the axis misses the origin. A
/// profile with a slanted line or an arc: [`sloped_sizes`].
fn turned_profile(lp: &Loop, at: [f64; 2], dir: [f64; 2], base: bool) -> Option<(Vec<TurnedSize>, Loop)> {
    let n = dir[0].hypot(dir[1]);
    if n < 1e-9 {
        return None;
    }
    let dir = [dir[0] / n, dir[1] / n];
    let cross = |u: [f64; 2]| u[0] * dir[1] - u[1] * dir[0];
    if cross(at).abs() > 1e-6 {
        return None;
    }
    // Past a cone or an arc, auto-constrain closed the chain of sizes with lengths that refused a
    // changed diameter (a V pulley's groove refused its rim's): such a profile names its slopes too.
    let square = |s: &Seg| match s {
        Seg::Line { a, b } => {
            let u = [b[0] - a[0], b[1] - a[1]];
            let len = u[0].hypot(u[1]);
            len > 1e-6 && (cross(u).abs() <= 1e-6 * len || (u[0] * dir[0] + u[1] * dir[1]).abs() <= 1e-6 * len)
        }
        _ => false,
    };
    if !lp.segs.iter().all(square) {
        return sloped_sizes(lp, at, dir);
    }
    // The lines along the axis: (curve, length, radius, where along the axis each end is).
    let mut along = Vec::new();
    for (i, s) in lp.segs.iter().enumerate() {
        let Seg::Line { a, b } = s else { continue };
        let u = [b[0] - a[0], b[1] - a[1]];
        let len = u[0].hypot(u[1]);
        if len <= 1e-6 || cross([u[0] / len, u[1] / len]).abs() > 1e-6 {
            continue;
        }
        let t = |p: [f64; 2]| (p[0] - at[0]) * dir[0] + (p[1] - at[1]) * dir[1];
        along.push((i, len, cross([a[0] - at[0], a[1] - at[1]]).abs(), t(*a), t(*b)));
    }
    let key = |v: f64| (v * 1e4).round() as i64;
    let mut out = Vec::new();
    // Diameters: each radius once, largest first; every line at it dimensioned by it.
    let mut radii: Vec<f64> = along.iter().map(|l| l.2).filter(|&r| r > 1e-6).collect();
    radii.sort_by(|a, b| b.total_cmp(a));
    radii.dedup_by(|a, b| key(*a) == key(*b));
    // The line further out that a line along the axis faces, where 10% more on its diameter would
    // reach it: golden dish-hole-rings' 60 mm inside in its 64 mm rim (decision 131-p4.1). In the
    // `base` alone: a lug's or a groove's two radii stand on the walls of the features before it.
    let rim = |l: &(usize, f64, f64, f64, f64)| {
        let over = |m: &(usize, f64, f64, f64, f64)| l.3.max(l.4).min(m.3.max(m.4)) - l.3.min(l.4).max(m.3.min(m.4));
        along.iter().filter(|m| m.2 > l.2 + 1e-6 && m.2 <= 1.1 * l.2 && over(m) > 1e-6).min_by(|m, k| m.2.total_cmp(&k.2)).filter(|m| ((m.2 - l.2) * 100.0 - ((m.2 - l.2) * 100.0).round()).abs() <= 1e-4).map(|m| (m.0, m.2 - l.2))
    };
    let across_axis = if dir[0].abs() < 1e-9 { SketchAxis::XAxis } else { SketchAxis::YAxis };
    let square_to_sketch = dir[0].abs() < 1e-9 || dir[1].abs() < 1e-9;
    let mut walls: Vec<i64> = Vec::new();
    let mut k = 0;
    for r in &radii {
        let lines: Vec<_> = along.iter().filter(|l| key(l.2) == key(*r)).collect();
        // Named by the wall round it: every line at this radius has one.
        let rims: Vec<(usize, f64)> = lines.iter().filter_map(|l| rim(l)).collect();
        if base && square_to_sketch && *r > 1e-6 && rims.len() == lines.len() {
            for (l, (outer, wall)) in lines.iter().zip(rims) {
                let at = walls.iter().position(|w| *w == key(wall)).unwrap_or_else(|| {
                    walls.push(key(wall));
                    walls.len() - 1
                });
                let name = if at == 0 { "wall".to_string() } else { format!("wall_{}", at + 1) };
                out.push((name, DimensionKind::Distance, l.0, wall, false, (Some(outer), Some(across_axis))));
            }
            continue;
        }
        k += 1;
        let name = if k == 1 { "diameter".to_string() } else { format!("diameter_{k}") };
        for l in lines {
            out.push((name.clone(), DimensionKind::Distance, l.0, 2.0 * r, true, (None, None)));
        }
    }
    // Lengths: a line is kept when its two ends' places along the axis aren't yet tied by the
    // lines kept before it (union-find over the places, rounded). The longest first (the overall
    // length), then the shortest up, as a designer dimensions a groove and a step: the length
    // left to follow is then a long one, which a changed size moves least (a circlip groove's
    // width followed from the shaft's lengths, and a longer shaft closed it).
    along.sort_by(|a, b| a.1.total_cmp(&b.1));
    if let Some(longest) = along.pop() {
        along.insert(0, longest);
    }
    let mut parent: HashMap<i64, i64> = HashMap::new();
    fn root(p: &mut HashMap<i64, i64>, x: i64) -> i64 {
        let mut r = x;
        while let Some(&q) = p.get(&r) {
            if q == r {
                break;
            }
            r = q;
        }
        p.insert(x, r);
        r
    }
    let mut k = 0;
    for &(i, len, _, ta, tb) in &along {
        let (x, y) = (key(ta), key(tb));
        parent.entry(x).or_insert(x);
        parent.entry(y).or_insert(y);
        let (rx, ry) = (root(&mut parent, x), root(&mut parent, y));
        if rx == ry {
            continue;
        }
        parent.insert(rx, ry);
        k += 1;
        out.push((if k == 1 { "length".to_string() } else { format!("length_{k}") }, DimensionKind::Length, i, len, false, (None, None)));
    }
    Some((out, lp.clone()))
}

/// [`turned_profile`]'s sizes alone.
#[cfg(test)]
fn turned_sizes(lp: &Loop, at: [f64; 2], dir: [f64; 2]) -> Option<Vec<TurnedSize>> {
    turned_profile(lp, at, dir, true).map(|t| t.0)
}

/// The sizes a designer gives a turned profile with slopes or arcs (issue #9, part 4c; decision
/// 9-p4c.1), each once and none following from the others, so a changed size still solves. Each
/// point of the profile has a radius and a place along the axis; a size ties two of them (or a
/// radius to the axis), and one that ties nothing new is left out. In order:
/// - the diameters of the lines along the axis, as a square profile's ([`turned_sizes`]);
/// - each arc's radius (an arc's centre must lie on the axis, where the builder holds it);
/// - the longest round line along the axis (the overall length);
/// - each shoulder inside a thin wall, from the one round it at the same angle (decision
///   131-p4.1);
/// - each slope at a round angle (a whole or half degree), from the axis or from across it,
///   whichever is smaller: a chamfer's 45°, a V groove's flank;
/// - the other round lengths along the axis, shortest first;
/// - a point's diameter where no line gives it (a cone's mouth), largest first, and a line across
///   the axis from it (the wall at the mouth);
/// - a slope's run along the axis where nothing else sets it (a funnel's cone), or at 45° its step
///   across the axis (a spigot's shoulder).
///
/// A round size is a whole number of hundredths: what follows from the others is left to
/// auto-constrain. `None` for a full circle or an arc whose centre is off the axis, a loop whose
/// curves don't join end to end, or an axis not along the sketch's x or y.
fn sloped_sizes(lp: &Loop, at: [f64; 2], dir: [f64; 2]) -> Option<(Vec<TurnedSize>, Loop)> {
    let lp = &straightened(lp);
    let segs = &lp.segs;
    let n = segs.len();
    // The profile's points, the start of each curve: a slope named by its angle moves its far end
    // onto that angle.
    let mut pts: Vec<profile::P2> = segs.iter().map(Seg::start).collect();
    // The axis along the sketch's y (radii along x) or x (radii along y).
    let (along_axis, across_axis) = match (dir[0].abs() < 1e-9, dir[1].abs() < 1e-9) {
        (true, false) => (SketchAxis::YAxis, SketchAxis::XAxis),
        (false, true) => (SketchAxis::XAxis, SketchAxis::YAxis),
        _ => return None,
    };
    let rt = |p: profile::P2| {
        let q = [p[0] - at[0], p[1] - at[1]];
        ((q[0] * dir[1] - q[1] * dir[0]).abs(), q[0] * dir[0] + q[1] * dir[1])
    };
    let joined = |a: profile::P2, b: profile::P2| (a[0] - b[0]).hypot(a[1] - b[1]) <= 1e-6;
    if (0..n).any(|i| !joined(segs[i].end(), segs[(i + 1) % n].start())) {
        return None;
    }
    // Within a millionth of a mm: a profile read from faces carries rounding noise.
    let round = |v: f64| (v * 100.0 - (v * 100.0).round()).abs() <= 1e-4;
    // Nodes: point i's radius is i, its place along the axis n + i; arc k's centre 2n + 2k (radius)
    // and 2n + 2k + 1 (place); the axis last.
    let arcs: Vec<usize> = (0..n).filter(|&i| matches!(segs[i], Seg::Arc { .. })).collect();
    let axis = 2 * n + 2 * arcs.len();
    let mut uf: Vec<usize> = (0..=axis).collect();
    fn root(p: &mut [usize], x: usize) -> usize {
        let mut r = x;
        while p[r] != r {
            r = p[r];
        }
        p[x] = r;
        r
    }
    // Ties two nodes: whether they were apart.
    let tie = |p: &mut Vec<usize>, a: usize, b: usize| {
        let (ra, rb) = (root(p, a), root(p, b));
        p[ra] = rb;
        ra != rb
    };
    let same = |p: &mut Vec<usize>, a: usize, b: usize| root(p, a) == root(p, b);
    let next = |i: usize| (i + 1) % n;
    // What each curve is: a line along the axis, across it, a slope, or an arc (its node pair).
    #[derive(Clone, Copy, PartialEq)]
    enum Piece {
        Along,
        Across,
        Slope,
        Arc(usize),
    }
    let mut kinds = Vec::with_capacity(n);
    for (i, s) in segs.iter().enumerate() {
        kinds.push(match s {
            Seg::Line { a, b } => {
                let ((ra, ta), (rb, tb)) = (rt(*a), rt(*b));
                if (ra - rb).abs() <= 1e-6 && (ta - tb).abs() > 1e-6 {
                    Piece::Along
                } else if (ta - tb).abs() <= 1e-6 && (ra - rb).abs() > 1e-6 {
                    Piece::Across
                } else {
                    Piece::Slope
                }
            }
            Seg::Arc { c, .. } if rt(*c).0 <= 1e-6 => Piece::Arc(2 * n + 2 * arcs.iter().position(|&k| k == i).unwrap_or(0)),
            _ => return None,
        });
    }
    // What the sketch's lines hold: a line along the axis keeps its radius, one across it its
    // place; a line on the axis and an arc's centre are held on the axis.
    for (i, kind) in kinds.iter().enumerate() {
        match *kind {
            Piece::Along => {
                tie(&mut uf, i, next(i));
                if rt(pts[i]).0 <= 1e-6 {
                    tie(&mut uf, i, axis);
                }
            }
            Piece::Across => {
                tie(&mut uf, n + i, n + next(i));
            }
            Piece::Arc(c) => {
                tie(&mut uf, c, axis);
            }
            Piece::Slope => {}
        }
    }
    // Lines across the axis on one level are held in line with each other.
    for [i, j] in level_lines(lp, at, dir) {
        tie(&mut uf, n + i, n + j);
    }
    let mut out: Vec<TurnedSize> = Vec::new();
    let named = |out: &[TurnedSize], base: &str| {
        let k = out.iter().filter(|s| s.0 == base || s.0.starts_with(&format!("{base}_"))).map(|s| s.0.clone()).collect::<std::collections::BTreeSet<_>>().len();
        if k == 0 { base.to_string() } else { format!("{base}_{}", k + 1) }
    };
    // Sizes of one value share a name (the lines at one radius, a V groove's two flanks).
    let name_of = |out: &[TurnedSize], base: &str, kind: DimensionKind, value: f64| {
        out.iter().find(|s| s.1 == kind && (s.0 == base || s.0.starts_with(&format!("{base}_"))) && (s.3 - value).abs() <= 1e-9).map(|s| s.0.clone()).unwrap_or_else(|| named(out, base))
    };
    let key = |v: f64| (v * 1e4).round() as i64;
    // A thin wall's bore: a line along the axis that faces one further out, over a common stretch
    // of the axis, by less than a tenth of that one's diameter. The designer names the wall (the
    // line across that joins them, below), not the bore: golden reducer-coupler's 55 mm bore in a
    // 60 mm tube can't grow 10% (decision 9-p4c.1). So too a spigot that one slope joins to such a
    // line: golden strainer's 54.6 spigot, 10% larger, turned its 45° shoulder round.
    let span = |i: usize| {
        let (a, b) = (rt(pts[i]).1, rt(pts[(i + 1) % n]).1);
        (a.min(b), a.max(b))
    };
    let bore = |i: usize| {
        let (r, (lo, hi)) = (rt(pts[i]).0, span(i));
        (0..n).any(|j| {
            let (rj, (lj, hj)) = (rt(pts[j]).0, span(j));
            let shoulder = (next(next(i)) == j && kinds[next(i)] == Piece::Slope) || (next(next(j)) == i && kinds[next(j)] == Piece::Slope);
            kinds[j] == Piece::Along && rj > r + 1e-6 && rj - r < 0.2 * rj && (lo.max(lj) < hi.min(hj) - 1e-6 || shoulder)
        })
    };
    // The points on a bore: their diameter is never named, by a line or by the point.
    let on_bore: Vec<usize> = (0..n).filter(|&i| kinds[i] == Piece::Along && bore(i)).flat_map(|i| [i, next(i)]).collect();
    // Diameters of the lines along the axis, largest first.
    let mut radii: Vec<f64> = (0..n).filter(|&i| kinds[i] == Piece::Along && !bore(i)).map(|i| rt(pts[i]).0).filter(|&r| r > 1e-6).collect();
    radii.sort_by(|a, b| b.total_cmp(a));
    radii.dedup_by(|a, b| key(*a) == key(*b));
    for r in &radii {
        let name = named(&out, "diameter");
        for i in (0..n).filter(|&i| kinds[i] == Piece::Along && key(rt(pts[i]).0) == key(*r)) {
            tie(&mut uf, i, axis);
            out.push((name.clone(), DimensionKind::Distance, i, 2.0 * r, true, (None, None)));
        }
    }
    // Each bore's wall: its distance from the nearest line it faces, so the bore follows its tube.
    // Through a chain of other sizes it went its own way: golden reducer-coupler's 60 mm end 10%
    // larger, through its wall and a 45° slope, put the 35 mm bore past the 40 mm tube round it.
    for i in (0..n).filter(|&i| kinds[i] == Piece::Along && bore(i)) {
        let (r, (lo, hi)) = (rt(pts[i]).0, span(i));
        let facing = (0..n)
            .filter(|&j| {
                let (rj, (lj, hj)) = (rt(pts[j]).0, span(j));
                kinds[j] == Piece::Along && rj > r + 1e-6 && rj - r < 0.2 * rj && lo.max(lj) < hi.min(hj) - 1e-6
            })
            .min_by(|&j, &k| rt(pts[j]).0.total_cmp(&rt(pts[k]).0));
        let Some(j) = facing else { continue };
        let wall = rt(pts[j]).0 - r;
        if round(wall) && tie(&mut uf, i, j) {
            let name = name_of(&out, "wall", DimensionKind::Distance, wall);
            // Across the axis from the facing line's end to the bore's (two lines would be an angle).
            out.push((name, DimensionKind::Distance, i, wall, false, (Some(j), Some(across_axis))));
        }
    }
    // Each arc's radius.
    for &i in &arcs {
        let Seg::Arc { r, .. } = segs[i] else { continue };
        let name = name_of(&out, "radius", DimensionKind::Radius, r);
        out.push((name, DimensionKind::Radius, i, r, false, (None, None)));
    }
    // What the slopes at round angles and the arcs then fix, until nothing more.
    let slope = |pts: &[profile::P2], i: usize| {
        let ((ra, ta), (rb, tb)) = (rt(pts[i]), rt(pts[(i + 1) % n]));
        let from_axis = (ra - rb).abs().atan2((ta - tb).abs()).to_degrees();
        // From the axis or from across it, whichever is smaller; with the axis to measure from.
        if from_axis <= 45.0 { (from_axis, along_axis) } else { (90.0 - from_axis, across_axis) }
    };
    // The ends of arcs: a slope's angle never moves them.
    let arc_ends: Vec<usize> = arcs.iter().flat_map(|&i| [i, next(i)]).collect();
    // The points whose radius (`off` 0) or place (`off` n) is tied to point `p`'s, moved by `by`
    // along the radius or the axis: how many, and the points after. `None` where that would move
    // an arc's end, or make a round line long (a rim's 2 mm).
    let shifted = |uf: &mut Vec<usize>, pts: &[profile::P2], off: usize, p: usize, by: f64| -> Option<(usize, Vec<profile::P2>)> {
        let group: Vec<usize> = (0..n).filter(|&v| same(uf, off + v, off + p)).collect();
        if group.iter().any(|v| arc_ends.contains(v)) || (0..arcs.len()).any(|k| same(uf, 2 * n + 2 * k + usize::from(off > 0), off + p)) {
            return None;
        }
        let mut moved = pts.to_vec();
        for &v in &group {
            let q = [pts[v][0] - at[0], pts[v][1] - at[1]];
            let t = q[0] * dir[0] + q[1] * dir[1];
            let (x, y) = (q[0] - t * dir[0], q[1] - t * dir[1]);
            let r = x.hypot(y);
            let u = if off > 0 { dir } else if r > 1e-9 { [x / r, y / r] } else { return None };
            moved[v] = [pts[v][0] + by * u[0], pts[v][1] + by * u[1]];
        }
        let len = |q: &[profile::P2], i: usize| (q[i][0] - q[next(i)][0]).hypot(q[i][1] - q[next(i)][1]);
        let kept = (0..n).all(|i| matches!(segs[i], Seg::Arc { .. }) || !round(len(pts, i)) || round(len(&moved, i)));
        kept.then_some((group.len(), moved))
    };
    let settle = |uf: &mut Vec<usize>, pts: &mut Vec<profile::P2>, out: &mut Vec<TurnedSize>| loop {
        let mut moved = false;
        for (i, kind) in kinds.iter().enumerate() {
            let (a, b) = (i, next(i));
            match *kind {
                Piece::Slope => {
                    let (deg, from) = slope(pts, i);
                    let whole = (deg * 2.0).round() / 2.0;
                    if (deg - whole).abs() > 0.01 || whole < 0.5 {
                        continue;
                    }
                    let (r, t) = (same(uf, a, b), same(uf, n + a, n + b));
                    if r == t {
                        continue;
                    }
                    // The far end onto the angle: the run along the axis follows the rise across it,
                    // or the rise the run.
                    let tan = (if from == along_axis { whole } else { 90.0 - whole }).to_radians().tan();
                    let ((ra, ta), (rb, tb)) = (rt(pts[a]), rt(pts[b]));
                    // The end whose tied points are fewer moves, the far one on a tie.
                    let (off, by) = if r { (n, (tb - ta).signum() * (rb - ra).abs() / tan - (tb - ta)) } else { (0, (rb - ra).signum() * (tb - ta).abs() * tan - (rb - ra)) };
                    let ends = [(b, by), (a, -by)].map(|(p, by)| if off == 0 && same(uf, p, axis) { None } else { shifted(uf, pts, off, p, by) });
                    let best = ends.into_iter().flatten().min_by_key(|e| e.0);
                    if let Some((_, onto)) = best.filter(|_| by.abs() <= 0.01) {
                        *pts = onto;
                        tie(uf, a, b);
                        tie(uf, n + a, n + b);
                        let name = name_of(out, "angle", DimensionKind::Angle, whole);
                        out.push((name, DimensionKind::Angle, i, whole, false, (None, Some(from))));
                        moved = true;
                    }
                }
                Piece::Arc(c) => {
                    // A point on the arc: its radius and its place from the centre's, each from the other.
                    for p in [a, b] {
                        if same(uf, p, axis) != same(uf, n + p, c + 1) {
                            tie(uf, p, axis);
                            tie(uf, n + p, c + 1);
                            moved = true;
                        }
                    }
                }
                _ => {}
            }
        }
        if !moved {
            break;
        }
    };
    // The wide end of a slope inside a thin wall, with the wide end of the slope round it at the
    // same angle.
    let shoulders = |pts: &[profile::P2], i: usize| -> Option<(usize, usize)> {
        let wide = |i: usize| if rt(pts[i]).0 > rt(pts[next(i)]).0 { (i, next(i)) } else { (next(i), i) };
        let steep = |i: usize| {
            let (a, b) = wide(i);
            let ((ra, ta), (rb, tb)) = (rt(pts[a]), rt(pts[b]));
            (ta - tb) / (ra - rb)
        };
        if kinds[i] != Piece::Slope || !on_bore.contains(&wide(i).0) {
            return None;
        }
        let (p, s) = (wide(i).0, steep(i));
        let (r, t) = rt(pts[p]);
        // How far out the other slope's line is, at the place of this one's wide end.
        let wall = |j: usize| rt(pts[wide(j).0]).0 + (t - rt(pts[wide(j).0]).1) / s - r;
        (0..n)
            .filter(|&j| j != i && kinds[j] == Piece::Slope && (steep(j).atan() - s.atan()).abs() <= 0.01f64.to_radians())
            .filter(|&j| {
                let (o, w) = (rt(pts[wide(j).0]), wall(j));
                w > 1e-6 && w < 0.2 * o.0 && (o.1 - t).abs() <= w && round((o.1 - t).abs())
            })
            .min_by(|&j, &k| wall(j).total_cmp(&wall(k)))
            .map(|j| (p, wide(j).0))
    };
    // The slopes and arcs, then the lengths: the overall first, then the shortest up.
    let mut along: Vec<(usize, f64)> = (0..n).filter(|&i| kinds[i] == Piece::Along).map(|i| (i, (rt(pts[i]).1 - rt(pts[(i + 1) % n]).1).abs())).filter(|l| round(l.1)).collect();
    along.sort_by(|a, b| a.1.total_cmp(&b.1));
    if let Some(longest) = along.pop() {
        along.insert(0, longest);
    }
    settle(&mut uf, &mut pts, &mut out);
    // A cone's wall has one angle on both its sides (decision 131-p4i.1). A length that ends on one
    // of them waits for that side's angle, below. Named first, it left that side to follow from its
    // two ends, and a changed angle turned the other side alone, out through it.
    let cone = |i: usize| {
        let at = |i: usize| {
            let (a, b) = (rt(pts[i]), rt(pts[next(i)]));
            let deg = slope(&pts, i).0;
            let is_round = kinds[i] == Piece::Slope && (deg - (deg * 2.0).round() / 2.0).abs() <= 0.01 && deg >= 0.5;
            is_round.then_some(if a.1 < b.1 { (a, b) } else { (b, a) })
        };
        let Some(((ra, ta), (rb, tb))) = at(i) else { return false };
        // A shoulder, less than a fifth of its radius high, has its own rules (131-p4.1, 131-p4h.1).
        if (rb - ra).abs() < 0.2 * ra.max(rb) {
            return false;
        }
        let s = (rb - ra) / (tb - ta);
        (0..n).filter(|&j| j != i).any(|j| {
            let Some(((rc, tc), (rd, td))) = at(j) else { return false };
            // As steep, side by side for most of their length, and a thin wall apart.
            let wall = (rc + (ta - tc) * s - ra).abs();
            let beside = tb.min(td) - ta.max(tc);
            ((rd - rc) / (td - tc) - s).abs() <= 1e-3 && beside > 0.5 * (tb - ta) && wall > 1e-6 && wall < 0.2 * rb.max(rd)
        })
    };
    let cones: Vec<usize> = (0..n).filter(|&i| cone(i)).collect();
    let waits: Vec<usize> = along.iter().skip(1).map(|l| l.0).filter(|&i| cones.contains(&next(i)) || cones.contains(&((i + n - 1) % n))).collect();
    for (k, &(i, len)) in along.iter().enumerate() {
        if waits.contains(&i) {
            continue;
        }
        // Where this length would leave a 45° shoulder's height to follow from the lengths, the
        // shoulder's step is named first (decision 131-p4j.1). The shoulder gave the spigot's
        // radius then, so any length of the part moved the spigot's wall in or out.
        let mut tried = uf.clone();
        if tie(&mut tried, n + i, n + next(i)) {
            let shoulder = (0..n).find(|&j| {
                let (a, b) = (j, next(j));
                let ((ra, ta), (rb, tb)) = (rt(pts[a]), rt(pts[b]));
                let step = (ra - rb).abs();
                kinds[j] == Piece::Slope
                    && round(step)
                    && (step - (ta - tb).abs()).abs() <= 1e-6
                    && same(&mut uf, a, axis) != same(&mut uf, b, axis)
                    && on_bore.contains(if same(&mut uf, a, axis) { &b } else { &a })
                    && same(&mut tried, n + a, n + b)
                    && !same(&mut uf, n + a, n + b)
            });
            if let Some(j) = shoulder {
                tie(&mut uf, j, next(j));
                let step = (rt(pts[j]).0 - rt(pts[next(j)]).0).abs();
                let name = named(&out, "length");
                out.push((name, DimensionKind::Distance, j, step, false, (Some((j + n - 1) % n), Some(across_axis))));
                settle(&mut uf, &mut pts, &mut out);
            }
        }
        if tie(&mut uf, n + i, n + next(i)) {
            let name = named(&out, "length");
            out.push((name, DimensionKind::Length, i, len, false, (None, None)));
            settle(&mut uf, &mut pts, &mut out);
        }
        // Once the overall length is there: each inner shoulder from the outer one round it, so
        // the inside follows the outside. By lengths of its own it went its own way: golden
        // reducer-coupler's bore, 10% longer, came out through its 45° cone (decision 131-p4.1).
        for i in (0..n).filter(|_| k == 0) {
            let Some((p, q)) = shoulders(&pts, i) else { continue };
            if !tie(&mut uf, n + p, n + q) {
                continue;
            }
            let apart = (rt(pts[p]).1 - rt(pts[q]).1).abs();
            // Level with each other: no size ([`name_turned`]).
            let name = if apart <= 1e-6 { "0".to_string() } else { name_of(&out, "shoulder", DimensionKind::Distance, apart) };
            out.push((name, DimensionKind::Distance, (p + n - 1) % n, if apart <= 1e-6 { 0.0 } else { apart }, false, (Some((q + n - 1) % n), Some(along_axis))));
            settle(&mut uf, &mut pts, &mut out);
        }
    }
    // Radii no line along the axis gives, until nothing more:
    // - a line across from a known radius (a wall): a thin one, less than a fifth of its outer
    //   radius, one that meets a bore first, then the thinnest (golden end-cap-drain's 2.5 mm tube
    //   wall, not the 21.3 mm floor beside it, which 10% longer went through the wall);
    // - else the point's own diameter, largest first, but not a chamfer's end;
    // - else a slope's run along the axis, from the end of the curve before it to its own end, when
    //   both its ends' radii are set, or one is and the slope is at a round angle, which then sets
    //   the other (golden strainer's 45° shoulder to its spigot). Not otherwise: auto-constrain
    //   then sets the slope by its length, and a longer run than that length can't solve (golden
    //   net-cup's walls, decision 9-p4c.1).
    let across = |pts: &[profile::P2], i: usize| (rt(pts[i]).0 - rt(pts[(i + 1) % n]).0).abs();
    let thin = |pts: &[profile::P2], i: usize| across(pts, i) < 0.2 * rt(pts[i]).0.max(rt(pts[(i + 1) % n]).0);
    loop {
        let wall = (0..n)
            .filter(|&i| kinds[i] == Piece::Across && round(across(&pts, i)) && thin(&pts, i) && same(&mut uf, i, axis) != same(&mut uf, next(i), axis))
            .min_by(|&i, &j| (!on_bore.contains(&i) && !on_bore.contains(&next(i))).cmp(&(!on_bore.contains(&j) && !on_bore.contains(&next(j)))).then(across(&pts, i).total_cmp(&across(&pts, j))));
        if let Some(i) = wall {
            tie(&mut uf, i, next(i));
            let name = named(&out, "wall");
            out.push((name, DimensionKind::Length, i, across(&pts, i), false, (None, None)));
            settle(&mut uf, &mut pts, &mut out);
            continue;
        }
        let run = |pts: &[profile::P2], i: usize| (rt(pts[i]).1 - rt(pts[(i + 1) % n]).1).abs();
        let at_angle = |pts: &[profile::P2], i: usize| {
            let deg = slope(pts, i).0;
            let whole = (deg * 2.0).round() / 2.0;
            (deg - whole).abs() <= 0.01 && whole >= 0.5
        };
        // A chamfer's end: a slope at a round angle joins it to a set radius less than a fifth away.
        // The slope's run then sets it, below: golden end-cap-drain's 62 mm chamfer top, 10% larger,
        // was past the 66 mm flange it is cut from.
        let chamfered = |uf: &mut Vec<usize>, p: usize| {
            [(p, next(p)), ((p + n - 1) % n, (p + n - 1) % n)].into_iter().any(|(i, q)| {
                let (rp, rq) = (rt(pts[p]).0, rt(pts[q]).0);
                kinds[i] == Piece::Slope && at_angle(&pts, i) && round(run(&pts, i)) && !same(uf, n + i, n + next(i)) && same(uf, q, axis) && (rp - rq).abs() < 0.2 * rp.max(rq)
            })
        };
        let mut open: Vec<usize> = (0..n).filter(|&p| rt(pts[p]).0 > 1e-6 && round(2.0 * rt(pts[p]).0) && !same(&mut uf, p, axis) && !on_bore.contains(&p) && !chamfered(&mut uf, p)).collect();
        open.sort_by(|&p, &q| rt(pts[q]).0.total_cmp(&rt(pts[p]).0));
        if let Some(&p) = open.first() {
            tie(&mut uf, p, axis);
            let name = named(&out, "diameter");
            // The point is the end of the curve before it.
            out.push((name, DimensionKind::Distance, (p + n - 1) % n, 2.0 * rt(pts[p]).0, true, (None, Some(across_axis))));
            settle(&mut uf, &mut pts, &mut out);
            continue;
        }
        let Some(i) = (0..n).find(|&i| {
            let (ra, rb) = (same(&mut uf, i, axis), same(&mut uf, next(i), axis));
            kinds[i] == Piece::Slope && round(run(&pts, i)) && !same(&mut uf, n + i, n + next(i)) && ((ra && rb) || ((ra || rb) && at_angle(&pts, i)))
        }) else {
            break;
        };
        let name = named(&out, "length");
        // At 45° its step across the axis is as long. Measured there, a changed angle leaves both
        // radii, and what stands on them, in place (decision 131-p4h.1).
        let step = (across(&pts, i) - run(&pts, i)).abs() <= 1e-6 && tie(&mut uf, i, next(i));
        if !step {
            tie(&mut uf, n + i, n + next(i));
        }
        out.push((name, DimensionKind::Distance, i, run(&pts, i), false, (Some((i + n - 1) % n), Some(if step { across_axis } else { along_axis }))));
        settle(&mut uf, &mut pts, &mut out);
    }
    // A point whose radius nothing names is held where it is, by its distance from the axis (no
    // parameter: the name is the number). Auto-constrain held it by a line's length instead, and a
    // changed size then dragged it: golden net-cup's 66 mm flange pulled the cup's inner rim 3.3 mm
    // out, through its 1.6 mm wall.
    // A chamfer's end is held from the edge it is cut from instead, where that edge's radius is set:
    // held where it is, a tube 10% wider turned the slope between them round.
    loop {
        let round_slope = |i: usize| {
            let deg = slope(&pts, i).0;
            kinds[i] == Piece::Slope && (deg - (deg * 2.0).round() / 2.0).abs() <= 0.01 && deg >= 0.5
        };
        let set: Vec<bool> = (0..n).map(|p| rt(pts[p]).0 <= 1e-6 || same(&mut uf, p, axis)).collect();
        // An arc's end on a flat is where the arc's middle puts it, at a round distance from the flat (a
        // ball's room open at the top of its socket, decision 443-p5.4).
        let middle = (0..n).filter(|&p| !set[p]).find_map(|p| {
            [p, (p + n - 1) % n].into_iter().find_map(|i| {
                let (Piece::Arc(c), Seg::Arc { c: centre, .. }) = (kinds[i], &segs[i]) else { return None };
                let deep = (rt(pts[p]).1 - rt(*centre).1).abs();
                (deep > 1e-6 && round(deep) && !same(&mut uf, n + p, c + 1)).then_some((p, i, c, deep))
            })
        });
        if let Some((p, i, c, deep)) = middle {
            tie(&mut uf, n + p, c + 1);
            let name = named(&out, "center_offset");
            out.push((name, DimensionKind::Middle, i, deep, false, (Some((p + n - 1) % n), Some(along_axis))));
            settle(&mut uf, &mut pts, &mut out);
            continue;
        }
        let beside = (0..n).filter(|&p| !set[p]).find_map(|p| {
            let before = (p + n - 1) % n;
            [(p, next(p)), (before, before)].into_iter().find(|&(i, q)| {
                let (rp, rq) = (rt(pts[p]).0, rt(pts[q]).0);
                round_slope(i) && set[q] && (rp - rq).abs() < 0.2 * rp.max(rq)
            }).map(|(_, q)| (p, q))
        });
        if let Some((p, q)) = beside {
            tie(&mut uf, p, q);
            let off = (rt(pts[p]).0 - rt(pts[q]).0).abs();
            out.push((format!("{}", (off * 1e9).round() / 1e9), DimensionKind::Distance, (p + n - 1) % n, off, false, (Some((q + n - 1) % n), Some(across_axis))));
            settle(&mut uf, &mut pts, &mut out);
            continue;
        }
        let Some(p) = (0..n).find(|&p| !set[p]) else { break };
        tie(&mut uf, p, axis);
        let r = rt(pts[p]).0;
        out.push((format!("{}", (r * 1e9).round() / 1e9), DimensionKind::Distance, (p + n - 1) % n, r, false, (None, Some(across_axis))));
    }
    // The lengths that waited, where the cone's angle didn't give them.
    for &(i, len) in along.iter().filter(|l| waits.contains(&l.0)) {
        if tie(&mut uf, n + i, n + next(i)) {
            let name = named(&out, "length");
            out.push((name, DimensionKind::Length, i, len, false, (None, None)));
            settle(&mut uf, &mut pts, &mut out);
        }
    }
    // The profile through the points as they now are (arcs never move).
    let segs = (0..n).map(|i| match segs[i] {
        Seg::Line { .. } => Seg::Line { a: pts[i], b: pts[next(i)] },
        ref arc => arc.clone(),
    });
    Some((out, Loop { segs: segs.collect() }))
}

/// `lp` with each run of lines along one straight line as a single line: a slot's edge crossing a
/// turned face leaves a point on its profile that is no corner, and a size named there is no
/// designer's (decision 9-p4c.1).
fn straightened(lp: &Loop) -> Loop {
    let mut segs = lp.segs.clone();
    let mut i = 0;
    while segs.len() > 3 && i < segs.len() {
        let j = (i + 1) % segs.len();
        let joined = match (&segs[i], &segs[j]) {
            (Seg::Line { a, b }, Seg::Line { a: c, b: d }) => {
                let (u, v) = ([b[0] - a[0], b[1] - a[1]], [d[0] - a[0], d[1] - a[1]]);
                let len = v[0].hypot(v[1]);
                let on = (b[0] - c[0]).hypot(b[1] - c[1]) <= 1e-6 && (u[0] * v[1] - u[1] * v[0]).abs() <= 1e-6 * len;
                (on && u[0] * v[0] + u[1] * v[1] > 0.0 && u[0].hypot(u[1]) < len).then_some(Seg::Line { a: *a, b: *d })
            }
            _ => None,
        };
        match joined {
            Some(s) => {
                segs[i] = s;
                segs.remove(j);
                // The first line can be the end of the last: nothing before `i` moved otherwise.
                i -= usize::from(j < i);
            }
            None => i += 1,
        }
    }
    Loop { segs }
}

/// The lines of a profile with a slope or an arc that lie across the axis on one level, each with
/// the first of its level: a hub's bottom and its ring's (decision 9-p4d.1). None for a square
/// profile, whose lengths set its levels.
fn level_lines(lp: &Loop, at: [f64; 2], dir: [f64; 2]) -> Vec<[usize; 2]> {
    let level = |p: profile::P2| (p[0] - at[0]) * dir[0] + (p[1] - at[1]) * dir[1];
    let radius = |p: profile::P2| ((p[0] - at[0]) * dir[1] - (p[1] - at[1]) * dir[0]).abs();
    let mut levels: Vec<(usize, f64)> = Vec::new();
    let (mut out, mut square) = (Vec::new(), true);
    for (i, s) in lp.segs.iter().enumerate() {
        let Seg::Line { a, b } = s else {
            square = false;
            continue;
        };
        if (level(*a) - level(*b)).abs() > 1e-6 {
            square &= (radius(*a) - radius(*b)).abs() <= 1e-6;
            continue;
        }
        match levels.iter().find(|l| (l.1 - level(*a)).abs() <= 1e-6) {
            Some(l) => out.push([l.0, i]),
            None => levels.push((i, level(*a))),
        }
    }
    if square { Vec::new() } else { out }
}

/// Names a turned profile's sizes in `sk` under `key` ([`turned_sizes`]): `false` when it names
/// none that way. `axis` (the revolve's, in the world) and `diameters` (each diameter a revolve
/// named, with its axis): a diameter an earlier revolve about this axis named is its (decision
/// 9-p4b.1), so a lug's root is the body's spigot.
#[allow(clippy::too_many_arguments)]
pub fn name_turned(sk: &mut program::Sketch, lp: &Loop, (at, dir): ([f64; 2], [f64; 2]), key: &str, snap_tol: f64, params: &mut Vec<Parameter>, diameters: &mut Vec<(V3, V3, f64, String)>, axis: (V3, V3)) -> bool {
    let Some((sizes, typed_lp)) = turned_profile(lp, at, dir, key == "base") else { return false };
    // A slope named by its angle has its far end moved onto it, by less than 0.01 mm.
    if typed_lp != *lp
        && let Some(first) = sk.loops.first_mut()
    {
        *first = curves(&typed_lp);
    }
    sk.constraints.extend(level_lines(&typed_lp, at, dir).into_iter().map(Constraint::Collinear));
    let mut named: HashMap<String, String> = HashMap::new();
    let mut new_diameters = 0;
    for (name, kind, curve, value, half, (to, along)) in sizes {
        // Two shoulders at one place along the axis.
        if let (true, Some(to), Some(along)) = (value == 0.0, to, along) {
            sk.constraints.push(Constraint::Level { ends: [curve, to], along });
            continue;
        }
        // A point held where it is: no parameter.
        if name.parse::<f64>().is_ok() {
            sk.dimensions.push(Dimension { name, kind, curve, to, along });
            continue;
        }
        let typed = profile::typed(value, snap_tol);
        let n = match named.get(&name) {
            Some(n) => n.clone(),
            None => {
                let shared = half.then(|| diameters.iter().find(|d| same_axis(d.0, d.1, axis.0, axis.1) && (d.2 - typed).abs() <= 1e-9)).flatten();
                let n = match shared {
                    Some(d) => d.3.clone(),
                    None if half => {
                        new_diameters += 1;
                        let end = if new_diameters == 1 { "diameter".to_string() } else { format!("diameter_{new_diameters}") };
                        let n = add_param(params, format!("{key}_{end}"), typed, "profile.size", Unit::Mm);
                        diameters.push((axis.0, axis.1, typed, n.clone()));
                        n
                    }
                    // A slope's angle is a whole or half degree already.
                    None if kind == DimensionKind::Angle => add_param(params, format!("{key}_{name}"), value, "profile.angle", Unit::Deg),
                    None => add_param(params, format!("{key}_{name}"), typed, "profile.size", Unit::Mm),
                };
                named.insert(name, n.clone());
                n
            }
        };
        sk.dimensions.push(Dimension { name: if half { format!("{n} / 2") } else { n }, kind, curve, to, along });
    }
    true
}

/// Names the sizes of a turned base's outline `l`, after its first: a tray that ribs hold inside a
/// tube, revolved with it (decision 131-p4e.2). Its largest diameter is not named where the tube's
/// wall is less than a tenth of that wall's diameter away: the gap to the wall is, so a wider tube
/// takes the tray along. `sk` is left as it was where the outline can't be named that way.
#[allow(clippy::too_many_arguments)]
fn name_inner(sk: &mut program::Sketch, l: usize, lp: &Loop, (at, dir): ([f64; 2], [f64; 2]), snap_tol: f64, params: &mut Vec<Parameter>, diameters: &mut Vec<(V3, V3, f64, String)>, axis: (V3, V3)) {
    let mut own = program::Sketch::new(sk.plane.clone(), vec![sk.loops[l].clone()]);
    let known = diameters.len();
    if !name_turned(&mut own, lp, (at, dir), &format!("base_{}", l + 1), snap_tol, params, diameters, axis) {
        return;
    }
    let before: usize = sk.loops[..l].iter().map(Vec::len).sum();
    let radius = |q: [f64; 2]| ((q[0] - at[0]) * dir[1] - (q[1] - at[1]) * dir[0]).abs();
    let place = |q: [f64; 2]| (q[0] - at[0]) * dir[0] + (q[1] - at[1]) * dir[1];
    // A line along the axis: its radius, and where it runs.
    let along = |c: &Curve| match c {
        Curve::Line([a, b]) if (radius(*a) - radius(*b)).abs() <= 1e-6 => Some((radius(*a), place(*a).min(place(*b)), place(*a).max(place(*b)))),
        _ => None,
    };
    // The nearest wall of the first outline round the largest diameter this one named.
    let largest = diameters.get(known).cloned();
    let gap = largest.as_ref().and_then(|(.., v, n)| {
        let half = format!("{n} / 2");
        let (_, lo, hi) = own.dimensions.iter().filter(|d| d.name == half && d.to.is_none()).find_map(|d| along(&own.loops[0][d.curve]))?;
        let round = sk.loops[0].iter().enumerate().filter_map(|(j, c)| Some((j, along(c)?))).filter(|(_, w)| w.0 > v / 2.0 + 1e-6 && w.0 - v / 2.0 < 0.2 * w.0 && w.1.max(lo) < w.2.min(hi) - 1e-6);
        let (j, w) = round.min_by(|a, b| a.1.0.total_cmp(&b.1.0))?;
        Some((n.clone(), half, j, w.0 - v / 2.0))
    });
    if let Some((n, half, j, width)) = gap {
        params.retain(|p| p.name != n);
        diameters.remove(known);
        let name = add_param(params, format!("base_{}_gap", l + 1), profile::typed(width, snap_tol), "profile.size", Unit::Mm);
        let across = if dir[0].abs() < 1e-9 { SketchAxis::XAxis } else { SketchAxis::YAxis };
        for d in own.dimensions.iter_mut().filter(|d| d.name == half) {
            // `to` is the first outline's curve: taken back by `before`, which is added below.
            *d = Dimension { name: name.clone(), to: Some(j.wrapping_sub(before)), along: Some(across), ..d.clone() };
        }
    }
    let moved = |i: usize| i.wrapping_add(before);
    sk.dimensions.extend(own.dimensions.into_iter().map(|d| Dimension { curve: moved(d.curve), to: d.to.map(moved), ..d }));
    sk.constraints.extend(own.constraints.into_iter().map(|c| match c {
        Constraint::Symmetric { curves, about } => Constraint::Symmetric { curves: curves.map(moved), about },
        Constraint::Horizontal(i) => Constraint::Horizontal(moved(i)),
        Constraint::Vertical(i) => Constraint::Vertical(moved(i)),
        Constraint::Equal(p) => Constraint::Equal(p.map(moved)),
        Constraint::Collinear(p) => Constraint::Collinear(p.map(moved)),
        Constraint::Tangent(p) => Constraint::Tangent(p.map(moved)),
        Constraint::Centered { curve, on } => Constraint::Centered { curve: moved(curve), on },
        Constraint::Concentric(p) => Constraint::Concentric(p.map(moved)),
        Constraint::Radial(c) => Constraint::Radial(moved(c)),
        Constraint::Level { ends, along } => Constraint::Level { ends: ends.map(moved), along },
        Constraint::Regular(curves) => Constraint::Regular(curves.into_iter().map(moved).collect()),
        Constraint::Measured { end, along, name } => Constraint::Measured { end: moved(end), along, name },
    }));
    sk.loops[l] = own.loops.remove(0);
}

/// Whether the axis through `o` along `d` is the one through `p` along `e` (either way round).
fn same_axis(o: V3, d: V3, p: V3, e: V3) -> bool {
    // A slanted direction written to six places is not quite one long.
    let [d, e] = [d, e].map(|v| geom::scale(v, 1.0 / geom::norm(v).max(1e-12)));
    let off = geom::sub(p, o);
    let across = geom::sub(off, geom::scale(d, geom::dot(off, d)));
    geom::dot(d, e).abs() > 1.0 - 1e-9 && geom::norm(across) <= 1e-6
}

/// Builds the Program of the tree for `part` from `all` candidates.
/// The tree: the starting bases' trees, best covers first, are built and tested both ways in the
/// plugin's own geometry (`evaluate::score`), and the one nearest the STL is kept; on a near tie,
/// the better cover (decision 224). A cover can explain every face and still fill the space
/// between ribs (golden ribbed-tray's base drawn from an end rib's outline): the test sees it.
pub fn assemble(part: &Part, all: &[Candidate], body_name: &str) -> Tree {
    assemble_with(part, all, body_name, &Once::default())
}

/// What the search and [`assemble`], its fallback, both need of one part and its candidates: each
/// is made once, by whichever asks first (decision 424-p1.1).
#[derive(Default)]
struct Once {
    points: std::cell::OnceCell<(Vec<crate::sample::Point>, f64)>,
    covers: [std::cell::OnceCell<Vec<Vec<usize>>>; 2],
    /// By the body's name in it.
    greedy: std::cell::OnceCell<(String, Tree)>,
}

impl Once {
    /// The STL's test points (the winding numbers are most of the cost), and its volume.
    fn points(&self, part: &Part) -> &(Vec<crate::sample::Point>, f64) {
        self.points.get_or_init(|| (crate::sample::points(part.mesh, part.tol, 1500, 1000, 1.5e8), part.mesh.stats().volume.abs()))
    }

    /// The greedy covers, without or with branches. Those with crossing prisms joined are others,
    /// and only one search asks for them.
    fn covers(&self, ctx: &mut Ctx, all: &[Candidate], branches: bool) -> Vec<Vec<usize>> {
        if ctx.meets.joining {
            return choose(ctx, all, branches);
        }
        self.covers[usize::from(branches)].get_or_init(|| choose(ctx, all, branches)).clone()
    }

    /// [`assemble`]'s tree.
    fn greedy(&self, part: &Part, all: &[Candidate], body_name: &str) -> Tree {
        let (name, tree) = self.greedy.get_or_init(|| (body_name.to_string(), assemble_with(part, all, body_name, self)));
        if name == body_name { tree.clone() } else { assemble_with(part, all, body_name, self) }
    }
}

fn assemble_with(part: &Part, all: &[Candidate], body_name: &str, once: &Once) -> Tree {
    let n = part.model.faces.len();
    let wanted = wanted(part, all);
    let total_kept: f64 = (0..n as u32).filter(|&f| wanted[f as usize]).map(|f| part.area(f)).sum();
    let mut ctx = Ctx { part, dirs: Vec::new(), total: total_kept.max(1e-12), wanted, meets: Default::default() };
    // The trees grown as before (the best four starts), then the two best grown with branches: a
    // prism on another axis than the base's, joined (decision 233). The plain trees come first,
    // so a branch tree wins only by fitting nearer.
    let plain = once.covers(&mut ctx, all, false);
    let branched = once.covers(&mut ctx, all, true);
    let ranked: Vec<(Vec<usize>, bool)> = plain.into_iter().take(TESTED_STARTS).map(|c| (c, false)).chain(branched.into_iter().take(TESTED_BRANCHED).map(|c| (c, true))).collect();
    let total = ctx.total;
    // The tester's answers after the steps the trees share (the same scores, sooner).
    let mut prefixes = crate::evaluate::Prefixes::default();
    let mut tested: Vec<(Tree, f64, bool)> = Vec::new();
    let mut typed = Typed::default();
    // Each tree, and its solid-base reading where it has one (decision 234).
    let trees = ranked.into_iter().flat_map(|(chosen, with_branches)| {
        let tree = build_with(part, all, body_name, chosen, &mut typed);
        let solid = solid_base(&tree);
        std::iter::once((tree, with_branches)).chain(solid.map(|t| (t, with_branches)))
    });
    for (tree, with_branches) in trees {
        // Two starts can grow the same tree, its sketches drawn a little differently: it is tested
        // once.
        let same = |a: &Tree, b: &Tree| {
            // Names, sizes, and the shape of each sketch and shell (a solid-base reading keeps the
            // names and sizes of the tree it comes from).
            let shape = |f: &Feature| match &f.op {
                Op::Extrude { sketch, .. } | Op::Revolve { sketch, .. } => sketch.loops.iter().map(Vec::len).sum::<usize>(),
                Op::Shell(sh) => sh.faces.len(),
                _ => 0,
            };
            let key = |t: &Tree| (t.program.features.iter().map(|f| (f.id.clone(), shape(f))).collect::<Vec<_>>(), t.program.parameters.iter().map(|p| (p.value * 1e3).round() as i64).collect::<Vec<_>>());
            key(a) == key(b)
        };
        if tested.iter().any(|(t, _, _)| same(t, &tree)) {
            continue;
        }
        let (pts, volume) = once.points(part);
        crate::time_up::at(crate::time_up::Stage::Finish, "greedy trees");
        let off = crate::evaluate::off(&tree.program, pts, *volume, part.tol, &mut prefixes);
        if std::env::var("STLR_DEBUG").is_ok() {
            eprintln!("tested tree: {} features ({}), {:.4} off", tree.program.features.len(), tree.program.features.iter().map(|f| f.id.as_str()).collect::<Vec<_>>().join(", "), off);
        }
        let fits = off <= FITS;
        tested.push((tree, off, with_branches));
        if fits {
            break;
        }
    }
    if tested.is_empty() {
        return build(part, all, body_name, Vec::new());
    }
    let (pts, volume) = once.points(part);
    // The nearest first; on a near tie the better cover (the earlier) stays first.
    tested.sort_by(|a, b| ((a.1 / FITS).round()).total_cmp(&(b.1 / FITS).round()));
    // The nearest tree grown without branches and the nearest grown with them are each cleaned
    // up before the last choice: the end cap's plain tree is 35% off before its clean-up and 3.2%
    // after, its branch tree 4.8% either way (decision 233).
    let first_plain = tested.iter().position(|t| !t.2);
    let first_branched = tested.iter().position(|t| t.2);
    let mut keep: Vec<usize> = [first_plain, first_branched].into_iter().flatten().collect();
    keep.sort_unstable();
    let tested: Vec<(Tree, f64)> = tested.into_iter().enumerate().filter(|(i, _)| keep.contains(i)).map(|(_, (t, o, _))| (t, o)).collect();
    let mut best: Option<(Tree, f64)> = None;
    for (tree, off) in tested {
        let (tree, off) = if off > FITS { clean_up(part, tree, off, pts, *volume, total, &mut prefixes) } else { (tree, off) };
        if std::env::var("STLR_DEBUG").is_ok() {
            eprintln!("cleaned tree: {} features ({}), {:.4} off", tree.program.features.len(), tree.program.features.iter().map(|f| f.id.as_str()).collect::<Vec<_>>().join(", "), off);
        }
        if best.as_ref().is_none_or(|(_, b)| off < b - FITS) {
            best = Some((tree, off));
        }
    }
    best.map_or_else(|| build(part, all, body_name, Vec::new()), |(t, _)| t)
}

/// The most trees the clean-up tests.
const CLEAN_UP_TRIES: usize = 30;

/// `program` without the features `ids` and whatever copies them, and their copies in turn; and
/// the ids of all it leaves out.
fn leave_out(program: &Program, ids: &[String]) -> (Program, Vec<String>) {
    let mut drop = ids.to_vec();
    loop {
        let copies = |f: &&Feature| match &f.op {
            Op::Pattern(c) => c.features.iter().any(|x| drop.contains(x)),
            Op::Mirror(m) => m.features.iter().any(|x| drop.contains(x)),
            _ => false,
        };
        let more: Vec<String> = program.features.iter().filter(|f| !drop.contains(&f.id)).filter(copies).map(|f| f.id.clone()).collect();
        if more.is_empty() {
            break;
        }
        drop.extend(more);
    }
    let mut without = program.clone();
    without.features.retain(|f| !drop.contains(&f.id));
    (without, drop)
}

/// `gaps` as a Program lists them.
fn leftovers(gaps: &[Gap]) -> Vec<Leftover> {
    gaps.iter().enumerate().map(|(k, g)| Leftover { region: k as u32, kind: g.kinds.join(", "), area_mm2: (g.area * 100.0).round() / 100.0, faces: g.faces.clone(), centre: Some(g.centre.map(round6)) }).collect()
}

/// The clean-up (DESIGN.md §4.8, decision 225): a feature whose removal brings the tree nearer
/// the STL both ways is taken out, with the patterns and mirrors that copy it, and the faces it
/// claimed become a gap. A reading can explain faces and still be wrong (golden end-cap-drain's
/// "step" cuts through the top plate). Blends are left: their bands are unknown to the tester.
/// `prefixes` holds the tester's answers after steps scored before, at `pts`.
fn clean_up(part: &Part, mut tree: Tree, mut off: f64, pts: &[crate::sample::Point], volume: f64, total: f64, prefixes: &mut crate::evaluate::Prefixes) -> (Tree, f64) {
    let mut tries = 0;
    // The current tree's surface share and unknown points: a removal must not make the surface
    // worse, nor leave more points unknown (a blend's corner the tester can no longer read widens
    // its band, and fewer known points can look like a better fit: the user's 18 DP).
    let Ok((now, mut unknown)) = crate::evaluate::score_with(&tree.program, pts, volume, part.tol, prefixes) else { return (tree, off) };
    let mut surface = now.surface_share;
    'again: while tries < CLEAN_UP_TRIES && !crate::time_up::is_up(crate::time_up::Stage::Finish) {
        let features = &tree.program.features;
        for idx in (1..features.len()).rev() {
            if matches!(features[idx].op, Op::Fillet(_) | Op::Chamfer(_)) {
                continue;
            }
            // The feature and whatever copies it, and their copies in turn.
            let (without, drop) = leave_out(&tree.program, &[features[idx].id.clone()]);
            if without.check().is_err() {
                continue;
            }
            if crate::time_up::is_up(crate::time_up::Stage::Finish) {
                break 'again;
            }
            tries += 1;
            crate::time_up::at(crate::time_up::Stage::Finish, "clean-up");
            let Ok((c, u)) = crate::evaluate::score_with(&without, pts, volume, part.tol, prefixes) else { continue };
            let o = c.surface_share.max(c.volume_share);
            // Nor may the tree be one the tester can't see: with every point hidden it fits
            // perfectly (decision 9-p22.4).
            if u > crate::evaluate::BLIND {
                continue;
            }
            if o < off - FITS && c.surface_share <= surface + FITS && u <= unknown + 0.01 {
                surface = c.surface_share;
                unknown = u;
                let faces: Vec<u32> = tree.program.features.iter().filter(|f| drop.contains(&f.id)).flat_map(|f| f.explains.iter().flat_map(|e| e.faces.iter().copied())).collect();
                let mut faces = faces;
                faces.sort_unstable();
                faces.dedup();
                unexplained(&without, &mut faces);
                let area: f64 = faces.iter().map(|&f| part.area(f)).sum();
                tree.explained = (tree.explained - area / total).max(0.0);
                tree.gaps.extend(regions(part, &faces));
                tree.gaps.sort_by(|a, b| b.area.total_cmp(&a.area));
                tree.kinds.retain(|(id, _)| !drop.contains(id));
                tree.program = without;
                off = o;
                continue 'again;
            }
            if tries >= CLEAN_UP_TRIES {
                break;
            }
        }
        break;
    }
    (tree, off)
}

/// Keeps of `faces` those no feature of `program` explains: what a feature that stays explains too
/// is no gap (decision 9-p21.2).
fn unexplained(program: &Program, faces: &mut Vec<u32>) {
    faces.retain(|f| !program.features.iter().any(|x| x.explains.iter().any(|e| e.faces.contains(f))));
}

/// The tree of the candidates `chosen` (the base first): ordered, named and sized.
fn build(part: &Part, all: &[Candidate], body_name: &str, chosen: Vec<usize>) -> Tree {
    build_with(part, all, body_name, chosen, &mut Typed::default())
}

/// [`build`], with the prisms typed, and their regions' points, kept for earlier trees of the
/// same candidates.
fn build_with(part: &Part, all: &[Candidate], body_name: &str, chosen: Vec<usize>, typed: &mut Typed) -> Tree {
    let n = part.model.faces.len();
    let wanted = wanted(part, all);
    let total_kept: f64 = (0..n as u32).filter(|&f| wanted[f as usize]).map(|f| part.area(f)).sum();
    let mut ctx = Ctx { part, dirs: Vec::new(), total: total_kept.max(1e-12), wanted, meets: Default::default() };
    let mut cover = cover_of(&mut ctx, all, &chosen);
    made_together(&ctx, all, &chosen, &mut cover);
    let snap_tol = (0.2 * part.tol).min(0.01);
    let alike = part.mesh.alike();
    let move_tol = 0.5 * part.tol;

    // Designer order: base, bosses (each after the feature that makes its face), cuts, holes.
    // The shell straight after the base: what stands on its outside comes after it too, or the
    // shell would hollow it.
    let rank = |k: Kind| match k {
        Kind::Prism | Kind::Revolve | Kind::Sweep => 0,
        Kind::Shell | Kind::Hollow => 1,
        Kind::Boss | Kind::Loft => 2,
        Kind::Pocket | Kind::Step | Kind::Through | Kind::Channel => 3,
        Kind::Hole => 4,
    };
    let mut order: Vec<usize> = chosen.clone();
    if let Some((&base, rest)) = chosen.split_first() {
        let mut rest = rest.to_vec();
        // A piece the shell has no wall of stands on the outside as a boss does, whichever way it is
        // drawn: the eye on a float's end (decision 582-p1.1).
        let outer: Vec<u32> = chosen.iter().filter_map(|&i| if let Shape::Shell(sh) = &all[i].shape { Some(&sh.outer) } else { None }).flatten().copied().collect();
        let solid = |i: usize| all[i].kind == Kind::Prism && !outer.is_empty() && !all[i].faces.iter().copied().chain(all[i].walls.iter().map(|w| w.face)).any(|f| outer.contains(&f));
        rest.sort_by_key(|&i| rank(if solid(i) { Kind::Boss } else { all[i].kind }));
        order = vec![base];
        // A boss goes after whatever explains the face it stands on.
        // A hole that goes on from a wider one's drill point goes after it: SolidCraft would clear
        // the narrow one's way in from outside, and leave the wide one nothing on its axis to start in
        // (decision 9-p22.5).
        let mut pending = rest;
        // A tower's storey goes after the cuts it stands between, or they would cut it too, and
        // after the storey below, which has no cap to need. The other cuts wait for its storeys
        // (decision 9-p20.4).
        let storey = |i: usize| all[i].kind == Kind::Boss && all[i].faces.is_empty();
        let cuts = |j: usize| matches!(all[j].kind, Kind::Pocket | Kind::Step | Kind::Through);
        // A cut with a wall that turns from the storey's is a doorway through it.
        let meets = |i: usize, j: usize, kind: EdgeKind| all[i].walls.iter().any(|w| part.sharp.neighbours(w.face).iter().any(|&(g, k)| k == kind && !all[i].needs.contains(&g) && all[j].walls.iter().any(|x| x.face == g)));
        let between = |i: usize, j: usize| storey(i) && cuts(j) && meets(i, j, EdgeKind::Concave) && !meets(i, j, EdgeKind::Convex);
        let above = |i: usize, j: usize| (storey(i) || matches!(&all[i].shape, Shape::Loft(l) if !l.adds)) && all[j].kind == Kind::Boss && all[j].walls.iter().any(|w| all[i].needs.contains(&w.face));
        let waits = |i: usize, pending: &[usize]| cuts(i) && pending.iter().any(|&j| storey(j)) && !pending.iter().any(|&j| between(j, i));
        // The hollow of a room's ceiling after the room it goes on up from, whose corners are
        // rounded first (decision 9-p20.9).
        let over = |i: usize, j: usize| matches!(&all[i].shape, Shape::Loft(l) if !l.adds) && all[j].kind == Kind::Pocket && all[j].walls.iter().any(|w| all[i].faces.contains(&w.face) || all[i].walls.iter().any(|x| x.face == w.face));
        let mut guard = 0;
        while !pending.is_empty() && guard < 1000 {
            guard += 1;
            let pos = pending.iter().position(|&i| {
                let deeper = |&j: &usize| matches!((&all[i].shape, &all[j].shape), (Shape::Hole(h), Shape::Hole(wide)) if h.goes_on_from(wide, part.tol));
                if pending.iter().any(deeper) || waits(i, &pending) || pending.iter().any(|&j| j != i && (between(i, j) || above(i, j) || over(i, j))) {
                    return false;
                }
                all[i].needs.iter().all(|&f| order.iter().any(|&j| all[j].faces.contains(&f) || all[j].walls.iter().any(|w| w.face == f)))
                    || !pending.iter().any(|&j| j != i && all[i].needs.iter().any(|&f| all[j].faces.contains(&f)))
            });
            let i = pending.remove(pos.unwrap_or(0));
            order.push(i);
        }
    }

    // Equal cuts turned about an axis (the base's, then the axis finder's), each on its own
    // plane: the first and a circular pattern of it (decision 242), as for branches (decision 235).
    // Found first, so two opposite ones aren't paired into one sketch.
    let mut cut_rings: Vec<(usize, Vec<usize>, Pattern)> = Vec::new();
    {
        let cut = |j: usize| -> Option<&crate::recognise::Prism> {
            match &all[j].shape {
                Shape::Prism(p) if !p.adds && order.first() != Some(&j) => Some(p),
                _ => None,
            }
        };
        if order.iter().filter(|&&j| cut(j).is_some()).count() >= 3 {
            let base_line = order.first().and_then(|&b| if let Shape::Revolve(r) = &all[b].shape { Some((r.origin, r.dir)) } else { None });
            let lines: Vec<(V3, V3)> = base_line.into_iter().chain(crate::axes::axes(part.model, part.tol).into_iter().map(|a| (a.origin, a.dir))).collect();
            let eps = (0.2 * part.tol).max(1e-3);
            for &i in &order {
                let taken = |j: usize| cut_rings.iter().any(|(_, m, _)| m.contains(&j));
                let Some(p) = cut(i).filter(|_| !taken(i)) else { continue };
                let others: Vec<(usize, &crate::recognise::Prism)> = order.iter().filter(|&&j| j != i && !taken(j)).filter_map(|&j| cut(j).map(|q| (j, q))).collect();
                // A cut is the same either way round: the other may be the seed turned, or the
                // seed turned and seen from its other side (the region fit picks a side, decision 241),
                // or drawn on its own plane and seen from behind (a window opposite the seed,
                // decision 9-p3c.1).
                let ids: Vec<usize> = others.iter().map(|&(j, _)| j).collect();
                let turn = |j: usize, o: V3, d: V3| {
                    let q = others.iter().find(|(k, _)| *k == j).map(|&(_, q)| q)?;
                    turn_between(p, q, o, d, eps).or_else(|| turn_between(p, &flipped(q), o, d, eps)).or_else(|| turn_between(p, &from_behind(q), o, d, eps))
                };
                // Three or more: two cuts are drawn in one sketch where they can be (decision 189).
                if let Some((members, mut axis)) = ring_of(i, Some(p.frame.normal), &ids, &lines, &turn).filter(|(m, _)| m.len() >= 3) {
                    // Where a designer put it: a fitted axis a hair off the centre turns the copies
                    // as far off the edges they should meet (decision 9-p14.1).
                    axis.origin = axis.origin.map(|v| snap(v, snap_tol));
                    let count = members.len() as u32;
                    cut_rings.push((i, members, Pattern::Circular { axis, count, angle: None, counted: None }));
                }
            }
        }
    }
    // Equal prisms in a row, a grid or round an axis: the first and a pattern of it.
    let mut pgroups: Vec<(usize, Vec<usize>)> = Vec::new();
    for &i in order.iter().skip(1) {
        let Shape::Prism(p) = &all[i].shape else { continue };
        if pgroups.iter().any(|(_, m)| m.contains(&i)) || cut_rings.iter().any(|(_, m, _)| m.contains(&i)) {
            continue;
        }
        let members: Vec<usize> = order
            .iter()
            .copied()
            .filter(|&j| {
                j == i
                    || (!pgroups.iter().any(|(_, m)| m.contains(&j))
                        && !cut_rings.iter().any(|(_, m, _)| m.contains(&j))
                        && all[j].kind == all[i].kind
                        && matches!(&all[j].shape, Shape::Prism(q) if alike_prisms(p, q, alike)))
            })
            .collect();
        if members.len() >= 2 {
            pgroups.push((i, members));
        }
    }
    // Each group's seed and pattern (a group that makes none is left as it is).
    let mut patterns: Vec<(usize, Vec<usize>, Pattern)> = cut_rings;
    // Two alike are one feature with both profiles in its sketch (decision 189).
    let pairs: Vec<(usize, usize)> = pgroups.iter().filter(|(_, m)| m.len() == 2).map(|(_, m)| (m[0], m[1])).collect();
    for (_, members) in pgroups.iter().filter(|(_, m)| m.len() >= 3) {
        let refs: Vec<V3> = members.iter().map(|&j| if let Shape::Prism(q) = &all[j].shape { reference(q) } else { [0.0; 3] }).collect();
        let Shape::Prism(p0) = &all[members[0]].shape else { continue };
        let mut spacing: Vec<(String, f64)> = Vec::new();
        // Copies by a move only when every member is the first moved.
        let moved = members.iter().zip(&refs).all(|(&j, r)| {
            let Shape::Prism(q) = &all[j].shape else { return false };
            let d = geom::sub(*r, refs[0]);
            same_loop(&shifted(&p0.outer, [geom::dot(d, p0.frame.x), geom::dot(d, p0.frame.y)]), &q.outer, alike)
        });
        let (seed, pattern) = pattern_of(&refs, p0.frame.normal, snap_tol, alike, moved, &mut |name, v| {
            spacing.push((name.to_string(), v));
            name.to_string()
        });
        let Some(pattern) = pattern else { continue };
        let Some(k) = refs.iter().position(|r| geom::norm(geom::sub(*r, seed[0])) < 1e-6) else { continue };
        // A turn copies by rotation: every member must be the seed turned.
        if let Pattern::Circular { axis, count, angle, .. } = &pattern {
            let Shape::Prism(sp) = &all[members[k]].shape else { continue };
            // The turn between copies: a full turn shared out, or the spread over the gaps.
            let spread = angle.as_ref().and_then(|a| match a {
                Size::Expr(e) => spacing.iter().find(|(n, _)| n == e).map(|x| x.1),
                Size::Number(v) => Some(*v),
            });
            let each = match spread {
                Some(deg) => deg.to_radians() / (*count as f64 - 1.0).max(1.0),
                None => std::f64::consts::TAU / *count as f64,
            };
            let ok = members.iter().all(|&j| {
                let Shape::Prism(q) = &all[j].shape else { return false };
                (0..*count).any(|step| turned(sp, axis, each * step as f64).is_some_and(|t| same_loop(&t, &q.outer, alike)))
            });
            if !ok {
                continue;
            }
        }
        patterns.push((members[k], members.clone(), named_pattern(pattern, &spacing)));
    }
    // Equal ones one behind another along their own direction: the first and a row of it
    // (decision 7-p4d.1).
    for &i in order.iter().skip(1) {
        let free = |j: usize| !patterns.iter().any(|(_, m, _)| m.contains(&j)) && !pairs.iter().any(|&(a, b)| a == j || b == j);
        let prisms: Vec<(usize, &crate::recognise::Prism)> = order.iter().skip(1).filter(|&&j| free(j) && all[j].kind == all[i].kind).filter_map(|&j| if let Shape::Prism(q) = &all[j].shape { Some((j, q)) } else { None }).collect();
        if let Some((members, dir, step)) = row_behind(i, &prisms, alike) {
            let pattern = Pattern::Grid { dir1: dir.map(round6), count1: members.len() as u32, spacing1: Size::Number(snap(step, snap_tol)), dir2: None, count2: None, spacing2: None, counted: [None, None], centred: false, skip: Vec::new() };
            patterns.push((i, members, pattern));
        }
    }
    // Two in one sketch, and the same two again behind them: a row of that sketch's feature.
    for &pair in &pairs {
        let free: Vec<(usize, usize)> = pairs.iter().copied().filter(|x| !patterns.iter().any(|(_, m, _)| m.contains(&x.0))).collect();
        let prism = |j: usize| if let Shape::Prism(q) = &all[j].shape { Some(q.clone()) } else { None };
        if free.contains(&pair)
            && let Some((others, dir, step)) = pairs_behind(pair, &free, &prism, alike)
        {
            let pattern = Pattern::Grid { dir1: dir.map(round6), count1: others.len() as u32 / 2 + 1, spacing1: Size::Number(snap(step, snap_tol)), dir2: None, count2: None, spacing2: None, counted: [None, None], centred: false, skip: Vec::new() };
            patterns.push((pair.0, std::iter::once(pair.0).chain(others).collect(), pattern));
        }
    }
    // Equal branches turned about an axis (the base's, then the axis finder's, largest first): the
    // first and a circular pattern of it (decision 235).
    let branch = |j: usize| -> Option<&crate::recognise::Prism> {
        match &all[j].shape {
            Shape::Prism(p) if (all[j].kind == Kind::Prism || all[j].kind == Kind::Boss && p.face_point.is_none()) && p.adds && order.first() != Some(&j) => Some(p),
            _ => None,
        }
    };
    let free = |j: usize, patterns: &[(usize, Vec<usize>, Pattern)]| !patterns.iter().any(|(_, m, _)| m.contains(&j)) && !pairs.iter().any(|&(a, b)| a == j || b == j);
    if order.iter().filter(|&&j| branch(j).is_some()).count() >= 2 {
        let base_line = order.first().and_then(|&b| if let Shape::Revolve(r) = &all[b].shape { Some((r.origin, r.dir)) } else { None });
        let lines: Vec<(V3, V3)> = base_line.into_iter().chain(crate::axes::axes(part.model, part.tol).into_iter().map(|a| (a.origin, a.dir))).collect();
        let eps = (0.2 * part.tol).max(1e-3);
        for &i in &order {
            let Some(p) = branch(i).filter(|_| free(i, &patterns)) else { continue };
            let others: Vec<(usize, &crate::recognise::Prism)> = order.iter().filter(|&&j| j != i && free(j, &patterns)).filter_map(|&j| branch(j).map(|q| (j, q))).collect();
            if let Some((members, axis)) = branch_ring((i, p), &others, &lines, eps) {
                let count = members.len() as u32;
                patterns.push((i, members, Pattern::Circular { axis, count, angle: None, counted: None }));
            }
        }
    }

    // Blends whose supports are both explained, as Fillet and Chamfer features: one per kind and
    // size at each level (a blend on another blend's face comes after it).
    let blends = &part.blends.blends;
    let explained_face = |f: u32| cover.explained(&ctx, f);
    // Blends a feature has taken (a countersink found as a chamfer) are that feature's.
    let mut taken: Vec<u32> = chosen.iter().flat_map(|&i| all[i].faces.iter().copied()).collect();
    // So is one a revolve's profile already has as a line or an arc of its own.
    let drawn: Vec<(u32, usize)> =
        blends.iter().filter_map(|b| Some((b.face, chosen.iter().copied().find(|&i| part.verts.get(b.face as usize).is_some_and(|v| draws(&all[i].shape, v, part.same_level())))?))).collect();
    taken.extend(drawn.iter().map(|d| d.0));
    // And one that an outline drawn along its flat's edge goes round.
    taken.extend(chosen.iter().filter(|&&i| all[i].confidence == crate::recognise::drawn::CONFIDENCE).flat_map(|&i| all[i].walls.iter().map(|w| w.face)));
    let usable: Vec<usize> = (0..blends.len()).filter(|&b| part.sharp.blend_of.get(blends[b].face as usize).copied().flatten() == Some(b) && !taken.contains(&blends[b].face)).filter(|&b| blends[b].sharp_edge.len() >= 2 && blends[b].supports.iter().all(|&s| part.sharp.kept(s) && explained_face(s) || part.sharp.blend_of.get(s as usize).is_some_and(Option::is_some) || part.blends.deep.iter().any(|d| d.face == s))).collect();
    let level_of = |b: usize| -> usize {
        let mut l = 0;
        let mut at = b;
        for _ in 0..4 {
            match blends[at].supports.iter().find_map(|&s| part.sharp.blend_of.get(s as usize).copied().flatten()) {
                Some(next) if next != at => {
                    l += 1;
                    at = next;
                }
                _ => break,
            }
        }
        l
    };
    let size_key = |k: &BlendKind| -> (u8, i64, i64) {
        let q = |v: f64| (snap(v, snap_tol) * 1e4).round() as i64;
        match k {
            BlendKind::Fillet { r } => (0, q(*r), 0),
            BlendKind::VariableFillet { r1, r2 } => (1, q(*r1), q(*r2)),
            BlendKind::Chamfer { d1, d2 } => (2, q(d1.min(*d2)), q(d1.max(*d2))),
        }
    };
    // One feature per kind and size at each level, convex and concave together, as a designer
    // picks every edge of one radius at once.
    // Two sizes a hair apart can round to two values (decision 9-p19.13).
    let same = |a: i64, b: i64| (a - b).abs() as f64 <= 1e4 * snap_tol + 1.0;
    let mut groups: Vec<(BlendKey, Vec<usize>)> = Vec::new();
    for &b in &usable {
        let (k, x, y) = size_key(&blends[b].kind);
        // A variable round is a feature of its own.
        // Of every level: a round running on round another one of its size (a top outline round
        // over a vertical round) is the same pick (the group goes at its members' last level).
        // One that runs into a round the other way (an S) goes one fillet later.
        let key = (level_of(b) + usize::from(s_curve(part.blends, b)), k, x, if k == 1 { b as i64 } else { y });
        match groups.iter_mut().find(|(g, v)| g.1 == k && same(g.2, key.2) && (if k == 1 { g.3 == key.3 } else { same(g.3, key.3) }) && s_curve(part.blends, v[0]) == s_curve(part.blends, b)) {
            Some((g, v)) => {
                g.0 = g.0.max(key.0);
                v.push(b);
            }
            None => groups.push((key, vec![b])),
        }
    }
    groups.sort_by_key(|(k, _)| (k.0, k.1 == 2));
    // Blends the shell offsets (both supports outer faces it hollows) go before it.
    let shell_outer: Vec<u32> = chosen.iter().find_map(|&i| if let Shape::Shell(sh) = &all[i].shape { Some(sh.outer.clone()) } else { None }).unwrap_or_default();
    let before_shell = |m: &[usize]| !shell_outer.is_empty() && m.iter().all(|&b| blends[b].convex && blends[b].supports.iter().all(|s| shell_outer.contains(s) || part.sharp.blend_of.get(*s as usize).is_some_and(Option::is_some)));
    // Blends of a turned base's own rims, one of which later cuts split, go straight after the base,
    // as its designer rounds the whole rim before cutting through it (decision 9-p1.6). So do a
    // boss's, straight after the boss (decision 9-p5f.3), and those of a round base that is
    // extruded (decision 235-p8.1). The feature they follow, by its place.
    let rims = |i: usize, s: u32| match &all[i].shape {
        Shape::Revolve(r) => order.first() == Some(&i) && r.angle.is_none() && all[i].faces.contains(&s),
        Shape::Prism(p) => (all[i].kind == Kind::Boss || order.first() == Some(&i) && p.outer.circle().is_some()) && p.adds && (all[i].faces.contains(&s) || all[i].walls.iter().any(|w| w.face == s)),
        _ => false,
    };
    // And blends wholly on the base's own faces that a piece added later touches: the base was
    // finished before the piece went on it (decision 9-p15.2).
    let added = |i: usize| match &all[i].shape {
        Shape::Prism(p) => p.adds,
        Shape::Revolve(r) => r.adds,
        Shape::Loft(l) => l.adds,
        _ => all[i].kind == Kind::Sweep,
    };
    // So was a tapered block before channels were cut down its sides: they leave too little of the
    // faces beside its edges for the blend (decision 9-p20.3).
    let leans = order.first().is_some_and(|&i| matches!(&all[i].shape, Shape::Prism(p) if p.taper != 0.0));
    let of_base = |s: u32| order.first().is_some_and(|&i| all[i].faces.contains(&s) || all[i].walls.iter().any(|w| w.face == s));
    let built_on = |m: &[usize]| {
        let beside: Vec<u32> = m.iter().filter_map(|&b| part.model.loops.get(blends[b].face as usize)).flatten().flat_map(|l| l.edges.iter().map(|e| e.other)).collect();
        let touches = |i: usize| all[i].faces.iter().copied().chain(all[i].walls.iter().map(|w| w.face)).any(|f| beside.contains(&f) && !of_base(f));
        // The floor of a channel down a tapered base's side can be the longer of the faces beside
        // the chamfer: the side itself is there on either hand of it.
        let floor = |b: usize, s: u32| {
            let sides = part.model.loops.get(blends[b].face as usize).into_iter().flatten().flat_map(|l| &l.edges).filter(|e| of_base(e.other) && !blends[b].supports.contains(&e.other)).count();
            leans && sides >= 2 && order.iter().skip(1).any(|&i| !added(i) && all[i].faces.contains(&s))
        };
        m.iter().all(|&b| blends[b].convex && blends[b].supports.iter().all(|&s| of_base(s) || floor(b, s))) && order.iter().skip(1).any(|&i| (added(i) || leans) && touches(i))
    };
    // And the rounds up a room's corners that a later cut runs out through: beside its doorway too
    // little of the wall is left for them (decision 9-p20.9). The room they follow.
    let room_of = |m: &[usize]| -> Option<usize> {
        let (at, room) = order.iter().copied().enumerate().find(|&(_, i)| {
            let wall = |s: &u32| all[i].walls.iter().any(|w| w.face == *s);
            all[i].kind == Kind::Pocket && matches!(&all[i].shape, Shape::Prism(_)) && m.iter().all(|&b| !blends[b].convex && blends[b].supports.iter().all(wall))
        })?;
        let beside: Vec<u32> = m.iter().filter_map(|&b| part.model.loops.get(blends[b].face as usize)).flatten().flat_map(|l| l.edges.iter().map(|e| e.other)).collect();
        let own = |f: u32| all[room].faces.contains(&f) || all[room].walls.iter().any(|w| w.face == f);
        let cut = |i: usize| matches!(all[i].kind, Kind::Pocket | Kind::Step | Kind::Through) && all[i].walls.iter().any(|w| beside.contains(&w.face) && !own(w.face));
        order[at + 1..].iter().any(|&i| cut(i)).then_some(room)
    };
    // A round in the base's upright corner, whose walls end in full rounds: the cuts along the
    // rounds take the walls' tops away, and it was made before them (decision 9-p22.7).
    let base_way = order.first().and_then(|&i| if let Shape::Prism(p) = &all[i].shape { Some(p.frame.normal) } else { None });
    let under_a_crest = |m: &[usize]| {
        let Some(up) = base_way else { return false };
        let crest = |s: u32| {
            let n = part.outward.get(s as usize).copied();
            part.sharp.neighbours(s).iter().any(|(g, _)| n.is_some_and(|n| crate::recognise::full_round::full_round(part, *g, n).is_some()) && order.iter().skip(1).any(|&j| all[j].kind == Kind::Step && all[j].walls.iter().any(|w| w.face == *g)))
        };
        m.iter().all(|&b| {
            let e = &blends[b].sharp_edge;
            let upright = e.first().zip(e.last()).and_then(|(a, z)| geom::unit(geom::sub(*z, *a))).is_some_and(|d| geom::dot(d, up).abs() >= crate::recognise::CAP_COS);
            !blends[b].convex && upright && blends[b].supports.iter().all(|&s| of_base(s) && crest(s))
        })
    };
    // And the rounds of the base's own corners, over its whole height, where a boss stands on the
    // face they run into: a boss made larger reaches the rounds, and can't be in their way when it
    // comes after them (decision 235-p8.2).
    let corners_under = |m: &[usize]| {
        let Some((base, Shape::Prism(p))) = order.first().map(|&i| (i, &all[i].shape)) else { return false };
        let (Some(to), n) = (p.to, p.frame.normal) else { return false };
        let ends: Vec<u32> = m.iter().filter_map(|&b| part.model.loops.get(blends[b].face as usize)).flatten().flat_map(|l| l.edges.iter().map(|e| e.other)).filter(|&f| all[base].faces.contains(&f) && part.cap_side(f, n).is_some()).collect();
        let corner = |b: usize| {
            let (lo, hi) = part.verts[blends[b].face as usize].iter().map(|q| geom::dot(*q, n)).fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| (l.min(v), h.max(v)));
            blends[b].convex && (lo - p.sketch.min(to)).abs() <= part.tol && (hi - p.sketch.max(to)).abs() <= part.tol && blends[b].supports.iter().all(|&s| of_base(s) && part.is_wall(s, n))
        };
        p.adds && m.iter().all(|&b| corner(b)) && order.iter().skip(1).any(|&i| added(i) && all[i].needs.iter().any(|f| ends.contains(f)))
    };
    // And a rim's chamfer that lugs stand flush with: once they are there, its foot is on their
    // edge, where SolidCraft makes none. It follows the last feature that makes its two faces
    // (decision 9-p17.24).
    let under_lugs = |m: &[usize]| -> Option<usize> {
        let has = |i: usize, f: u32| all[i].faces.contains(&f) || all[i].walls.iter().any(|w| w.face == f);
        let supports = |f: &u32| m.iter().any(|&b| blends[b].supports.contains(f));
        let beside: Vec<u32> = m.iter().filter_map(|&b| part.model.loops.get(blends[b].face as usize)).flatten().flat_map(|l| l.edges.iter().map(|e| e.other)).filter(|f| !supports(f)).collect();
        let lug = |i: usize| matches!(&all[i].shape, Shape::Revolve(r) if r.adds && r.angle.is_some()) && beside.iter().any(|&f| has(i, f));
        if !m.iter().all(|&b| blends[b].convex && matches!(blends[b].kind, BlendKind::Chamfer { .. })) {
            return None;
        }
        let first = order.iter().position(|&i| lug(i))?;
        let made = |f: u32| order.iter().position(|&i| has(i, f));
        let last = m.iter().flat_map(|&b| blends[b].supports).map(made).collect::<Option<Vec<_>>>()?.into_iter().max()?;
        (last < first).then(|| order[last])
    };
    let split_rim = |m: &[usize]| -> Option<usize> {
        let split = || m.iter().enumerate().any(|(k, &a)| m[..k].iter().any(|&b| one_rim(part, &blends[a], &blends[b])));
        // Not the last feature: nothing after it cuts.
        let before = order.split_last().map_or(&[][..], |x| x.1);
        let whole = || before.iter().copied().find(|&i| m.iter().all(|&b| blends[b].convex && blends[b].supports.iter().all(|&s| rims(i, s))));
        if !shell_outer.is_empty() {
            None
        } else if built_on(m) || under_a_crest(m) || corners_under(m) {
            order.first().copied()
        } else if let Some(i) = under_lugs(m) {
            Some(i)
        } else if split() {
            whole()
        } else {
            room_of(m)
        }
    };
    let stage = |m: &[usize]| if before_shell(m) { Stage::BeforeShell } else { split_rim(m).map_or(Stage::Last, Stage::After) };
    let groups: Vec<(Stage, u8, Vec<usize>)> = groups.into_iter().map(|((_, k, _, _), m)| (stage(&m), k, m)).collect();
    let has_shell = !shell_outer.is_empty();
    let mut blend_k = (0usize, 0usize);
    // Partial revolves alike (profile, angle, cut or join) evenly round their axis: the first and
    // a circular pattern of it.
    let mut rev_patterns: Vec<(usize, Vec<usize>, Pattern)> = Vec::new();
    for &i in &order {
        let Shape::Revolve(a) = &all[i].shape else { continue };
        if a.angle.is_none() || rev_patterns.iter().any(|(_, m, _)| m.contains(&i)) {
            continue;
        }
        let members: Vec<usize> = order
            .iter()
            .copied()
            .filter(|&j| {
                matches!(&all[j].shape, Shape::Revolve(b) if b.angle.is_some_and(|x| a.angle.is_some_and(|y| (x - y).abs() < 1e-3))
                    && b.adds == a.adds
                    && geom::dot(a.dir, b.dir) > 1.0 - 1e-6
                    && geom::norm(geom::sub(a.origin, b.origin)) < 1e-6
                    && a.loops.len() == b.loops.len()
                    && a.loops.iter().zip(&b.loops).all(|(x, y)| same_loop(x, y, (0.2 * part.tol).max(1e-3))))
                    && !rev_patterns.iter().any(|(_, m, _)| m.contains(&j))
            })
            .collect();
        if members.len() < 2 {
            continue;
        }
        // Evenly round a full turn, the copies' angles from the first.
        let perp = geom::cross(a.dir, a.radial);
        let angle_of = |j: usize| if let Shape::Revolve(b) = &all[j].shape { geom::dot(b.radial, perp).atan2(geom::dot(b.radial, a.radial)).rem_euclid(std::f64::consts::TAU) } else { 0.0 };
        let mut angles: Vec<f64> = members.iter().map(|&j| angle_of(j)).collect();
        angles.sort_by(f64::total_cmp);
        let step = std::f64::consts::TAU / members.len() as f64;
        if angles.iter().enumerate().all(|(k, x)| (x - step * k as f64).abs() < 1e-3) {
            rev_patterns.push((i, members.clone(), Pattern::Circular { axis: program::Axis { origin: a.origin.map(round6), dir: a.dir.map(round6) }, count: members.len() as u32, angle: None, counted: None }));
        }
    }

    // Equal revolved branches turned about an axis: the first and a circular pattern of it
    // (decision 238), as for branch prisms. Bores turned about their own axes alike, also along
    // the line they stand round (decision 9-p17.7).
    let rev_branch = |j: usize| -> Option<&crate::recognise::revolve::RevolveShape> {
        match &all[j].shape {
            Shape::Revolve(r) if r.branch || bores(r) => Some(r),
            _ => None,
        }
    };
    if order.iter().filter(|&&j| rev_branch(j).is_some()).count() >= 2 {
        let base_line = order.first().and_then(|&b| if let Shape::Revolve(r) = &all[b].shape { Some((r.origin, r.dir)) } else { None });
        let lines: Vec<(V3, V3)> = base_line.into_iter().chain(crate::axes::axes(part.model, part.tol).into_iter().map(|a| (a.origin, a.dir))).collect();
        let eps = (0.2 * part.tol).max(1e-3);
        for &i in &order {
            let Some(a) = rev_branch(i).filter(|_| !rev_patterns.iter().any(|(_, m, _)| m.contains(&i))) else { continue };
            let others: Vec<usize> = order.iter().copied().filter(|&j| j != i && rev_branch(j).is_some() && !rev_patterns.iter().any(|(_, m, _)| m.contains(&j))).collect();
            let turn = |j: usize, o: V3, d: V3| rev_branch(j).and_then(|b| revolve_turn(a, b, o, d, eps));
            if let Some((members, axis)) = ring_of(i, (!bores(a)).then_some(a.dir), &others, &lines, &turn) {
                let count = members.len() as u32;
                rev_patterns.push((i, members, Pattern::Circular { axis, count, angle: None, counted: None }));
            }
        }
    }

    let mut prog = Program::new(body_name);
    let mut kinds: Vec<(String, &'static str)> = Vec::new();
    let mut counts: HashMap<&'static str, usize> = HashMap::new();
    // The diameters revolves have named: their axis (a point, a direction), value and parameter.
    let mut turned_diameters: Vec<(V3, V3, f64, String)> = Vec::new();
    let mut params: Vec<Parameter> = Vec::new();
    let explains = |c: &Candidate| -> Explains {
        let mut faces = c.faces.clone();
        faces.extend(c.walls.iter().map(|w| w.face));
        faces.sort_unstable();
        faces.dedup();
        let area = faces.iter().map(|&f| part.area(f)).sum::<f64>();
        Explains { faces, area_mm2: (area * 100.0).round() / 100.0, sharp_edges: Vec::new() }
    };

    // Holes alike are one feature (patterned where they are in a row, grid or circle).
    let mut hole_groups: Vec<Vec<usize>> = Vec::new();
    for &i in &order {
        let Shape::Hole(h) = &all[i].shape else { continue };
        let same = |j: usize| {
            let Shape::Hole(g) = &all[j].shape else { return false };
            let close = |a: f64, b: f64| (a - b).abs() <= 1e-3;
            let opt = |a: Option<f64>, b: Option<f64>| match (a, b) {
                (None, None) => true,
                (Some(a), Some(b)) => close(a, b),
                _ => false,
            };
            let pair = |a: Option<(f64, f64)>, b: Option<(f64, f64)>| match (a, b) {
                (None, None) => true,
                (Some(a), Some(b)) => close(a.0, b.0) && close(a.1, b.1),
                _ => false,
            };
            close(h.diameter, g.diameter)
                && opt(h.depth, g.depth)
                && opt(h.tip_angle, g.tip_angle)
                && pair(h.counterbore, g.counterbore)
                && pair(h.countersink, g.countersink)
                && geom::dot(h.into, g.into) > 1.0 - 1e-6
                && (geom::dot(h.at, h.into) - geom::dot(g.at, g.into)).abs() <= 1e-3
        };
        match hole_groups.iter_mut().find(|grp| same(grp[0])) {
            Some(grp) => grp.push(i),
            None => hole_groups.push(vec![i]),
        }
    }
    // Holes in no one pattern are a feature for each ring they make, and one for the rest.
    // The rings of one group (its place in `hole_groups`) are the same size, and share it.
    let hole_groups: Vec<(usize, Vec<usize>)> = hole_groups.into_iter().enumerate().flat_map(|(k, grp)| by_ring(all, grp, snap_tol, alike).into_iter().map(move |g| (k, g))).collect();
    let mut hole_sizes: HashMap<usize, HoleSizes> = HashMap::new();
    let groups = {
        // Where each candidate is made: a copy with the first of its pattern, pair or holes alike.
        let seed = |i: usize| -> usize {
            let ring = patterns.iter().chain(&rev_patterns).find(|(_, m, _)| m.contains(&i)).map(|(s, ..)| *s);
            let pair = pairs.iter().find(|&&(_, b)| b == i).map(|&(a, _)| a);
            let hole = hole_groups.iter().find(|(_, g)| g.contains(&i)).map(|(_, g)| g[0]);
            ring.or(pair).or(hole).unwrap_or(i)
        };
        let made: Vec<(usize, usize)> = order.iter().enumerate().map(|(at, &i)| (i, order.iter().position(|&j| j == seed(i)).unwrap_or(at))).collect();
        let last: Vec<usize> = groups.iter().filter(|g| g.0 == Stage::Last).flat_map(|g| g.2.iter().copied()).collect();
        in_places(groups, &if has_shell { Vec::new() } else { places::places(part, all, &made, &last) }, &order)
    };
    let mut blend_sizes: HashMap<usize, Vec<String>> = HashMap::new();

    for (at, &i) in order.iter().enumerate() {
        if let Some(&before) = at.checked_sub(1).and_then(|k| order.get(k)) {
            for g in groups.iter().filter(|g| g.stage == Stage::After(before)) {
                blend_feature(part, snap_tol, g, &mut prog, &mut params, &mut kinds, &mut blend_k, blend_sizes.entry(g.of).or_default());
            }
        }
        let c = &all[i];
        // A pattern's copies are made by its Pattern feature.
        if patterns.iter().any(|(seed, m, _)| *seed != i && m.contains(&i)) || pairs.iter().any(|&(_, b)| b == i) {
            continue;
        }
        let pair = pairs.iter().find(|&&(a, _)| a == i).map(|&(_, b)| b);
        match &c.shape {
            Shape::Prism(_) => {
                let Some(p) = &typed.prism(all, i, snap_tol, move_tol) else { continue };
                // A solid prism along the base's axis stands on the base's two sides: a boss.
                let along = order.first().and_then(|&b| axis_of(&all[b])).is_some_and(|b| geom::dot(b, p.frame.normal).abs() >= BRANCH_COS);
                let role = match c.kind {
                    Kind::Prism if !prog.features.is_empty() => if along { "boss" } else { "branch" },
                    Kind::Prism => "base",
                    Kind::Boss => "boss",
                    Kind::Pocket => "pocket",
                    Kind::Step => "step",
                    Kind::Hollow => "bore",
                    _ => "cut",
                };
                let first = prog.features.is_empty();
                let k = counts.entry(role).or_default();
                *k += 1;
                let label = if first { "Base".to_string() } else { format!("{}{} {}", role[..1].to_uppercase(), &role[1..], k) };
                let key = if first { "base".to_string() } else { format!("{role}_{k}") };
                let sketch_level = p.sketch;
                let twin = pair.and_then(|b| typed.prism(all, b, snap_tol, move_tol));
                // Two outlines of one cut that cross, each drawn past a groove between them, are one
                // outline: SolidCraft finds no region in crossing ones (decision 235-p33.1).
                let joined = twin.as_ref().filter(|_| p.islands.is_empty()).and_then(|q| {
                    let one = crate::union::tidy(&crate::union::union(&[vec![p.outer.clone()], vec![q.outer.clone()]], 1e-7)?, 0.1 * part.tol);
                    let [one] = <[Loop; 1]>::try_from(one).ok()?;
                    let (a, b) = (p.outer.area(), q.outer.area());
                    // Side by side they are two outlines still.
                    (one.area() < a + b - 1e-5 * a.min(b)).then_some(one)
                });
                let twin = twin.filter(|_| joined.is_none());
                let outer = joined.as_ref().unwrap_or(&p.outer);
                let mut loops = vec![curves(outer)];
                loops.extend(p.islands.iter().map(curves));
                if let Some(q) = &twin {
                    loops.push(curves(&q.outer));
                }
                let mut sk = program::Sketch::new(plane(p.frame.normal, p.frame.x, p.frame.y, sketch_level), loops);
                sk.name = Some(format!("{label} sketch"));
                sk.face = p.face_point.map(|q| face_pick(q, p.frame.normal, sketch_level, move_tol));
                if c.kind == Kind::Step {
                    // Sketched past the edge: on its plane, not the face (decision 186).
                    sk.face = None;
                }
                if !p.islands.is_empty() || !p.adds {
                    // The region drawn, by a point in it (a face's sketch holds its outline too).
                    if let Some(q) = typed.region(i, p, false) {
                        sk.regions = vec![[round6(q[0]), round6(q[1])]];
                    }
                    if let Some(q) = pair.zip(twin.as_ref()).and_then(|(b, q)| typed.region(b, q, true)) {
                        sk.regions.push([round6(q[0]), round6(q[1])]);
                    }
                }
                // Named sizes: a rectangle's sides, a circle's diameter.
                let up = geom::dot(p.frame.y, [0.0, 0.0, 1.0]).abs() > 0.9;
                let drawn = c.confidence == crate::recognise::drawn::CONFIDENCE;
                if drawn && sk.loops.len() == 1 {
                    sk.ellipse = ellipse_sizes(outer, &key, &mut params, snap_tol, part.tol);
                }
                sk.group = drawn && sk.ellipse.is_none();
                if sk.group {
                    sk.free = sk.loops.iter().enumerate().flat_map(|(k, l)| crate::free_curve::runs(l, k)).collect();
                }
                // A boss's height is how far it is pushed: its name is kept from its outline's sizes.
                let mut pushed = None;
                if !drawn {
                    // A cut's outline goes on past the part, and what stands on a turned part is sized
                    // from its walls ([`follow`]) (decision 442-p3.2).
                    let turned = matches!(prog.features.first(), Some(Feature { op: Op::Revolve { .. }, .. }));
                    let whole = first || p.adds && sk.face.is_none() && !turned && !round_outline::seated(outer);
                    let at = params.len();
                    if let Some(t) = p.to.filter(|_| whole && !first && !round_outline::bent_sheet(outer) && p.taper.abs() <= 1e-6) {
                        pushed = Some(add_param(&mut params, format!("{key}_height"), profile::typed((t - sketch_level).abs(), snap_tol), "extent.distance", Unit::Mm));
                    }
                    name_sizes(&mut sk, outer, &key, (up, whole), &mut params, snap_tol);
                    if p.adds {
                        wall::follows(&mut sk, &key, &mut params, snap_tol);
                    }
                    if pushed.is_some() {
                        params[at..].rotate_left(1);
                    }
                }
                // A rectangle that tapers to its point or ridge has no height of its own.
                let to_tip = p.to.is_some_and(|t| tapers_shut(&p.outer, p.taper, (t - sketch_level).abs(), part.tol));
                let mut extent = match p.to {
                    Some(t) if to_tip => Extent { distance: None, direction: if t > sketch_level { ExtentDirection::Positive } else { ExtentDirection::Negative }, ..Default::default() },
                    Some(t) => {
                        let dist = (t - sketch_level).abs();
                        let what = if round_outline::bent_sheet(outer) { format!("{key}_{}", if up { "width" } else { "depth" }) } else if first { "base_height".to_string() } else if p.adds { format!("{key}_height") } else { format!("{key}_depth") };
                        let name = pushed.take().unwrap_or_else(|| add_param(&mut params, what, profile::typed(dist, snap_tol), "extent.distance", Unit::Mm));
                        Extent { distance: Some(Size::Expr(name)), direction: if t > sketch_level { ExtentDirection::Positive } else { ExtentDirection::Negative }, ..Default::default() }
                    }
                    None => Extent { distance: None, direction: if p.towards > 0.0 { ExtentDirection::Positive } else { ExtentDirection::Negative }, ..Default::default() },
                };
                // Drafted walls: a tapered extrude, its angle named.
                if p.taper.abs() > 1e-6 {
                    let a = profile::snap_steps(p.taper.abs(), 0.05, &[1.0, 0.5, 0.25]);
                    let name = add_param(&mut params, format!("{key}_draft_angle"), a, "extent.taper", Unit::Deg);
                    if to_tip && let [.., l, w] = &sk.dimensions[..] {
                        extent.distance = Some(Size::Expr(format!("min({}, {}) / 2 / tan({name})", l.name, w.name)));
                    }
                    extent.taper = Some(Size::Expr(if p.taper > 0.0 { name } else { format!("-{name}") }));
                }
                let operation = if first {
                    Operation::New
                } else if p.adds {
                    Operation::Join
                } else {
                    Operation::Cut
                };
                prog.features.push(Feature {
                    id: label.clone(),
                    name: Some(label.clone()),
                    after: Vec::new(),
                    op: Op::Extrude { sketch: sk, extent, operation },
                    explains: Some({
                        let mut e = explains(c);
                        if let Some(b) = pair {
                            e.faces.extend(explains(&all[b]).faces);
                            e.faces.sort_unstable();
                            e.faces.dedup();
                            e.area_mm2 = (e.faces.iter().map(|&f| part.area(f)).sum::<f64>() * 100.0).round() / 100.0;
                        }
                        e
                    }),
                    confidence: c.confidence,
                });
                kinds.push((label.clone(), c.kind.feature_kind()));
                if let Some((_, members, pattern)) = patterns.iter().find(|(seed, _, _)| *seed == i) {
                    let mut pattern = pattern.clone();
                    // The spacings as parameters of this feature's.
                    if let Pattern::Grid { dir1, spacing1, dir2, spacing2, centred, skip, .. } = &mut pattern {
                        let is_rows = *centred || !skip.is_empty() || dir2.is_some_and(|d| geom::dot(d, *dir1).abs() > 1e-6);
                        // Rows with one step both ways have one spacing (decision 437-p3.1).
                        let one = is_rows && spacing2.as_ref() == Some(&*spacing1);
                        for sz in std::iter::once(&mut *spacing1).chain(spacing2.as_mut().filter(|_| !one)) {
                            if let Size::Number(v) = sz {
                                *sz = Size::Expr(add_param(&mut params, format!("{key}_spacing"), *v, "pattern.spacing", Unit::Mm));
                            }
                        }
                        if one {
                            *spacing2 = Some(spacing1.clone());
                        }
                    }
                    if let Pattern::Circular { angle: Some(sz), .. } = &mut pattern
                        && let Size::Number(v) = sz
                    {
                        *sz = Size::Expr(add_param(&mut params, format!("{key}_angle"), *v, "pattern.angle", Unit::Deg));
                    }
                    let mut faces: Vec<u32> = Vec::new();
                    for &j in members.iter().filter(|&&j| j != i) {
                        faces.extend(explains(&all[j]).faces);
                    }
                    faces.sort_unstable();
                    faces.dedup();
                    let area = faces.iter().map(|&f| part.area(f)).sum::<f64>();
                    let plabel = format!("{label} pattern");
                    prog.features.push(Feature {
                        id: plabel.clone(),
                        name: Some(plabel.clone()),
                        after: Vec::new(),
                        op: Op::Pattern(program::Copies { features: vec![label.clone()], pattern }),
                        explains: Some(Explains { faces, area_mm2: (area * 100.0).round() / 100.0, sharp_edges: Vec::new() }),
                        confidence: 1.0,
                    });
                    kinds.push((plabel, "pattern"));
                }
                // Steep sides: one Draft of the sides of this feature and its copies (decision 6-p8b.1).
                if let Some(d) = &p.draft {
                    // Sides that lean from another plane (a mirrored groove's end) have a Draft of their own.
                    let mut drafts = vec![(d.origin, d.pull, d.faces.clone())];
                    let copies: Vec<usize> = patterns.iter().find(|(seed, _, _)| *seed == i).map(|(_, m, _)| m.clone()).into_iter().flatten().chain(pair).collect();
                    for &j in copies.iter().filter(|&&j| j != i) {
                        let Shape::Prism(q) = &all[j].shape else { continue };
                        let Some(e) = &q.draft else { continue };
                        let one = |(o, n, _): &&mut (V3, V3, Vec<V3>)| geom::dot(*n, e.pull) > 1.0 - 1e-9 && geom::dot(geom::sub(e.origin, *o), *n).abs() <= part.tol;
                        match drafts.iter_mut().find(one) {
                            Some(x) => x.2.extend(e.faces.iter().copied()),
                            None => drafts.push((e.origin, e.pull, e.faces.clone())),
                        }
                    }
                    let a = profile::snap_steps(d.angle, 0.05, &[1.0, 0.5, 0.25]);
                    let name = add_param(&mut params, format!("{key}_draft_angle"), a, "draft.angle", Unit::Deg);
                    for (n, (origin, normal, faces)) in drafts.into_iter().enumerate() {
                        let dlabel = if n == 0 { format!("{label} draft") } else { format!("{label} draft {}", n + 1) };
                        let draft = program::Drafted { faces, angle: Size::Expr(name.clone()), origin, normal };
                        prog.features.push(Feature { id: dlabel.clone(), name: Some(dlabel.clone()), after: Vec::new(), op: Op::Draft(draft), explains: None, confidence: c.confidence });
                        kinds.push((dlabel, "draft"));
                    }
                }
            }
            Shape::Revolve(rv) => {
                // A copy in a pattern of partial revolves is made by the pattern.
                if rev_patterns.iter().any(|(seed, m, _)| *seed != i && m.contains(&i)) {
                    continue;
                }
                // Its axis typed, unless it is a turned base's or a pattern goes round with it (decision 9-p16h.1).
                let own_axis = !order.first().is_some_and(|&b| matches!(all[b].shape, Shape::Revolve(_))) && !rev_patterns.iter().any(|(_, m, _)| m.contains(&i));
                let rv = &turned::on_its_axis(if own_axis { turned::typed(rv, snap_tol) } else { rv.clone() });
                let first = prog.features.is_empty();
                // A full revolve on another axis than the base's is a branch.
                let off_base = order.first().and_then(|&b| axis_of(&all[b])).is_some_and(|b| geom::dot(b, rv.dir).abs() < BRANCH_COS);
                let role = match (rv.angle.is_some(), rv.adds) {
                    (false, true) if !first && off_base => "branch",
                    (false, false) if c.kind == Kind::Hollow => "cavity",
                    (false, false) if c.kind == Kind::Hole => "bore",
                    (false, _) => "revolve",
                    (true, true) => "lug",
                    (true, false) => "slot",
                };
                let k = counts.entry(role).or_default();
                *k += 1;
                let label = if first { "Base".to_string() } else { format!("{}{} {k}", role[..1].to_uppercase(), &role[1..]) };
                let key = if first { "base".to_string() } else { format!("{role}_{k}") };
                let loops: Vec<Loop> = rv.loops.iter().map(|l| profile::typed_loop(l, snap_tol, move_tol)).collect();
                // A plane through the axis is written as the axis is, rounded alike: on a slanted
                // axis, a plane left exact and an axis rounded part company by a hair, and
                // SolidCraft finds the axis off the plane (decision 236).
                let plane = match &rv.plane {
                    Plane::Frame { origin, x_dir, y_dir } if geom::norm(geom::sub(*origin, rv.origin)) < 1e-9 && geom::norm(geom::sub(*y_dir, rv.dir)) < 1e-9 => {
                        Plane::Frame { origin: origin.map(round6), x_dir: *x_dir, y_dir: y_dir.map(round6) }
                    }
                    other => other.clone(),
                };
                let mut sk = program::Sketch::new(plane, loops.iter().map(curves).collect());
                sk.name = Some(format!("{label} sketch"));
                // A turned profile's diameters, slopes and lengths along the axis (decisions 9-p4a.1 and 9-p4c.1); where
                // the axis misses the sketch's origin, its lengths along and across the axis.
                // The axis in the sketch's coordinates: a world plane's are (p·x, p·y), a frame
                // plane's are from its origin.
                let from = if let Plane::Frame { origin, .. } = &rv.plane { geom::sub(rv.origin, *origin) } else { rv.origin };
                let at = [geom::dot(from, rv.x), geom::dot(from, rv.y)];
                let dir = [geom::dot(rv.dir, rv.x), geom::dot(rv.dir, rv.y)];
                // One that follows a curve keeps its shape, as an extrude's outline does.
                sk.group = c.confidence == crate::recognise::drawn::CONFIDENCE;
                if sk.group {
                    sk.free = sk.loops.iter().enumerate().flat_map(|(k, l)| crate::free_curve::runs(l, k)).collect();
                } else if let Some(lp) = loops.first()
                    && !name_turned(&mut sk, lp, (at, dir), &key, snap_tol, &mut params, &mut turned_diameters, (rv.origin, rv.dir))
                {
                    for (name, kind, curve, to, value) in profile_sizes(lp, rv.up) {
                        let n = add_param(&mut params, format!("{key}_{name}"), profile::typed(value, snap_tol), "profile.size", Unit::Mm);
                        sk.dimensions.push(Dimension { name: n, kind, curve, to, along: None });
                    }
                }
                if first && !sk.group {
                    for (l, inner) in loops.iter().enumerate().skip(1) {
                        name_inner(&mut sk, l, inner, (at, dir), snap_tol, &mut params, &mut turned_diameters, (rv.origin, rv.dir));
                    }
                }
                prog.features.push(Feature {
                    id: label.clone(),
                    name: Some(label.clone()),
                    after: Vec::new(),
                    op: Op::Revolve {
                        sketch: sk,
                        axis: program::Axis { origin: rv.origin.map(round6), dir: rv.dir.map(round6) },
                        angle: rv.angle.map(|a| Size::Expr(add_param(&mut params, format!("{key}_angle"), profile::snap_steps(a, 0.05, &[1.0, 0.5]), "revolve.angle", Unit::Deg))),
                        symmetric: rv.angle.is_some(),
                        operation: if first {
                            Operation::New
                        } else if rv.adds {
                            Operation::Join
                        } else {
                            Operation::Cut
                        },
                    },
                    explains: Some(explains(c)),
                    confidence: c.confidence,
                });
                kinds.push((label.clone(), "revolve"));
                if let Some((_, members, pattern)) = rev_patterns.iter().find(|(seed, _, _)| *seed == i) {
                    let mut faces: Vec<u32> = members.iter().filter(|&&j| j != i).flat_map(|&j| explains(&all[j]).faces).collect();
                    faces.sort_unstable();
                    faces.dedup();
                    let area = faces.iter().map(|&f| part.area(f)).sum::<f64>();
                    let plabel = format!("{label} pattern");
                    prog.features.push(Feature {
                        id: plabel.clone(),
                        name: Some(plabel.clone()),
                        after: Vec::new(),
                        op: Op::Pattern(program::Copies { features: vec![label.clone()], pattern: pattern.clone() }),
                        explains: Some(Explains { faces, area_mm2: (area * 100.0).round() / 100.0, sharp_edges: Vec::new() }),
                        confidence: 1.0,
                    });
                    kinds.push((plabel, "pattern"));
                }
            }
            Shape::Loft(lf) => {
                let first = prog.features.is_empty();
                let k = counts.entry("loft").or_default();
                *k += 1;
                let label = if first { "Base".to_string() } else { format!("Loft {k}") };
                let key = if first { "base".to_string() } else { format!("loft_{k}") };
                let mut sections = Vec::new();
                for (n, (lp, &level)) in lf.loops.iter().zip(&lf.levels).enumerate() {
                    let end = match n {
                        0 => "start".to_string(),
                        n if n + 1 == lf.loops.len() => "end".to_string(),
                        1 if lf.loops.len() == 3 => "middle".to_string(),
                        n => format!("middle_{n}"),
                    };
                    let lp = profile::typed_loop(lp, snap_tol, move_tol);
                    let mut sk = program::Sketch::new(plane(lf.frame.normal, lf.frame.x, lf.frame.y, profile::typed(level, snap_tol)), vec![curves(&lp)]);
                    sk.name = Some(format!("{label} {} sketch", end.replace('_', " ")));
                    name_sizes(&mut sk, &lp, &format!("{key}_{end}"), (false, false), &mut params, snap_tol);
                    sections.push(sk);
                }
                let operation = if first {
                    Operation::New
                } else if lf.adds {
                    Operation::Join
                } else {
                    Operation::Cut
                };
                prog.features.push(Feature {
                    id: label.clone(),
                    name: Some(label.clone()),
                    after: Vec::new(),
                    op: Op::Loft(program::Lofted { sections, operation }),
                    explains: Some(explains(c)),
                    confidence: c.confidence,
                });
                kinds.push((label, "loft"));
            }
            Shape::Sweep(sw) => {
                // A bent tube or rod: the section's circles swept along the path's legs and bends
                // (decision 9-p8b2.1).
                let first = prog.features.is_empty();
                let (word, key) = if sw.cuts { ("Groove", "groove") } else { ("Sweep", "sweep") };
                let k = counts.entry(key).or_default();
                *k += 1;
                let (label, key) = if first { ("Base".to_string(), "base".to_string()) } else { (format!("{word} {k}"), format!("{key}_{k}")) };
                let mut sk = program::Sketch::new(sw.section_plane(), sw.radii.iter().map(|&r| vec![Curve::Circle { center: [0.0, 0.0], radius: r }]).collect());
                sk.name = Some(format!("{label} sketch"));
                let mut outside = String::new();
                for (j, &r) in sw.radii.iter().enumerate() {
                    let wall = snap(sw.radii[0] - r, snap_tol);
                    let n = if j > 0 && wall < 0.2 * sw.radii[0] {
                        // A thin tube names its wall, and its bore follows (decision 9-p8c.1): the
                        // bore 10% larger would be past the outside (golden elbow-90-bayonet's 55 in 60).
                        let w = add_param(&mut params, format!("{key}_wall"), wall, "sweep.wall", Unit::Mm);
                        format!("{outside} - 2 * {w}")
                    } else {
                        add_param(&mut params, format!("{key}_{}diameter", if j == 0 { "" } else { "bore_" }), snap(2.0 * r, snap_tol), "sweep.diameter", Unit::Mm)
                    };
                    if j == 0 {
                        outside.clone_from(&n);
                    }
                    sk.dimensions.push(Dimension { name: n, kind: DimensionKind::Diameter, curve: j, to: None, along: None });
                }
                if let Some(outer) = sw.section.first() {
                    sk.loops = sw.section.iter().map(curves).collect();
                    name_sizes(&mut sk, outer, &key, (false, true), &mut params, snap_tol);
                    // A half-round has its radius.
                    let round = outer.segs.iter().enumerate().find_map(|(i, s)| if let Seg::Arc { r, .. } = s { Some((i, *r)) } else { None });
                    if let (true, Some((curve, r))) = (sk.dimensions.is_empty(), round) {
                        let name = add_param(&mut params, format!("{key}_radius"), snap(r, snap_tol), "profile.radius", Unit::Mm);
                        sk.dimensions.push(Dimension { name, kind: DimensionKind::Radius, curve, to: None, along: None });
                    }
                }
                // A groove's path is on the world plane of the face it is cut into, to follow it.
                let (plane, curves) = Some(sw).filter(|s| s.cuts).and_then(|s| s.on_world_plane()).unwrap_or_else(|| (sw.path_plane(), sw.path.clone()));
                let then = sw.then.iter().map(|f| program::SweepPath { plane: f.plane(), curves: f.path.clone(), dimensions: Vec::new() }).collect();
                let operation = match (first, sw.cuts) {
                    (true, _) => Operation::New,
                    (_, true) => Operation::Cut,
                    _ => Operation::Join,
                };
                let op = Op::Sweep(program::Swept { sketch: sk, path: program::SweepPath { plane, curves, dimensions: Vec::new() }, then, operation });
                prog.features.push(Feature { id: label.clone(), name: Some(label.clone()), after: Vec::new(), op, explains: Some(explains(c)), confidence: c.confidence });
                kinds.push((label, "sweep"));
            }
            Shape::Shell(sh) => {
                // The outer blends it offsets first.
                for g in groups.iter().filter(|g| g.stage == Stage::BeforeShell) {
                    blend_feature(part, snap_tol, g, &mut prog, &mut params, &mut kinds, &mut blend_k, blend_sizes.entry(g.of).or_default());
                }
                let name = add_param(&mut params, "wall_thickness".to_string(), snap(sh.thickness, snap_tol), "shell.thickness", Unit::Mm);
                // A solid branch's end, which the shell opens to bring its bore back (decision
                // 236), unless the shell found that opening itself.
                let mut open = sh.open.clone();
                for &j in &order {
                    let Shape::Revolve(r) = &all[j].shape else { continue };
                    let Some(p) = r.opening else { continue };
                    // Off the branch's axis: the cap's middle, and any point the shell opens.
                    let off_axis = |x: V3| geom::norm(geom::sub(geom::sub(x, r.origin), geom::scale(r.dir, geom::dot(geom::sub(x, r.origin), r.dir))));
                    let reach = off_axis(p);
                    if !open.iter().any(|q| geom::dot(geom::sub(*q, p), r.dir).abs() <= part.tol.max(1e-3) && off_axis(*q) <= 1.5 * reach) {
                        open.push(p);
                    }
                }
                prog.features.push(Feature {
                    id: "Shell".to_string(),
                    name: Some("Shell".to_string()),
                    after: Vec::new(),
                    op: Op::Shell(program::Shelled { faces: open.iter().map(|q| q.map(round6)).collect(), thickness: Size::Expr(name) }),
                    explains: Some(explains(c)),
                    confidence: c.confidence,
                });
                kinds.push(("Shell".to_string(), "shell"));
            }
            Shape::Hole(_) => {
                // Each group once, at its first hole.
                let Some((same, grp)) = hole_groups.iter().find(|(_, g)| g[0] == i) else { continue };
                let holes: Vec<&crate::recognise::HoleShape> = grp.iter().filter_map(|&j| if let Shape::Hole(h) = &all[j].shape { Some(h) } else { None }).collect();
                let h0 = holes[0];
                let k = counts.entry("hole").or_default();
                *k += 1;
                let label = if grp.len() > 1 { format!("Holes {k}") } else { format!("Hole {k}") };
                let key = format!("hole_{k}");
                let (dia, depth, counterbore, countersink) = hole_sizes.entry(*same).or_insert_with(|| {
                    let dia = add_param(&mut params, format!("{key}_diameter"), snap(h0.diameter, snap_tol), "hole.diameter", Unit::Mm);
                    let depth = h0.depth.map(|d| Size::Expr(add_param(&mut params, format!("{key}_depth"), snap(d, snap_tol), "hole.depth", Unit::Mm)));
                    let counterbore = h0.counterbore.map(|(d, t)| program::Counterbore {
                        diameter: Size::Expr(add_param(&mut params, format!("{key}_counterbore_diameter"), snap(d, snap_tol), "hole.counterbore", Unit::Mm)),
                        depth: Size::Expr(add_param(&mut params, format!("{key}_counterbore_depth"), snap(t, snap_tol), "hole.counterbore", Unit::Mm)),
                    });
                    let countersink = h0.countersink.map(|(d, a)| program::Countersink {
                        diameter: Size::Expr(add_param(&mut params, format!("{key}_countersink_diameter"), snap(d, snap_tol), "hole.countersink", Unit::Mm)),
                        angle: Size::Number(profile::snap_steps(a, 0.5, &[1.0])),
                    });
                    (dia, depth, counterbore, countersink)
                }).clone();
                let tip_angle = h0.tip_angle.map(|a| Size::Number(profile::snap_steps(a, 0.5, &[1.0])));
                let points: Vec<V3> = holes.iter().map(|h| h.at.map(round6)).collect();
                let (at, pattern) = pattern_of(&points, h0.into, snap_tol, alike, true, &mut |name, v| if name == "angle" { add_param(&mut params, format!("{key}_{name}"), v, "pattern.angle", Unit::Deg) } else { add_param(&mut params, format!("{key}_{name}"), v, "pattern.spacing", Unit::Mm) });
                // Several in no pattern are points in one sketch.
                let at = if pattern.is_none() && at.len() > 1 { typed_points(at, h0.into, snap_tol) } else { at };
                let mut faces: Vec<u32> = grp.iter().flat_map(|&j| all[j].faces.iter().copied()).collect();
                faces.sort_unstable();
                faces.dedup();
                let area = faces.iter().map(|&f| part.area(f)).sum::<f64>();
                prog.features.push(Feature {
                    id: label.clone(),
                    name: Some(label.clone()),
                    after: Vec::new(),
                    op: Op::Hole(on_circle(Hole {
                        at,
                        direction: Some(h0.into.map(round6)),
                        diameter: Size::Expr(dia),
                        depth,
                        counterbore,
                        countersink,
                        tip_angle,
                        pattern: pattern.clone(),
                        circle: None, spacing: None,
                        plane: None,
                        face: h0.mouth_face.and_then(|g| crate::recognise::extrude::inside_point(part, g)).map(|q| q.map(round6)),
                    }, &key, &mut params)),
                    explains: Some(Explains { faces, area_mm2: (area * 100.0).round() / 100.0, sharp_edges: Vec::new() }),
                    confidence: 1.0,
                });
                kinds.push((label.clone(), "hole"));
                if pattern.is_some() {
                    kinds.push((format!("{label} pattern"), "pattern"));
                }
            }
        }
    }

    // Rounds as deep as their steps come first: the others run into them (decision 9-p21.9).
    let mut deep: Vec<Vec<&crate::blends::Blend>> = Vec::new();
    for b in part.blends.deep.iter().filter(|b| b.sharp_edge.len() >= 2 && !taken.contains(&b.face) && b.supports.iter().all(|&s| explained_face(s))) {
        match deep.iter_mut().find(|g| g[0].convex == b.convex && size_key(&g[0].kind) == size_key(&b.kind)) {
            Some(g) => g.push(b),
            None => deep.push(vec![b]),
        }
    }
    deep.sort_by_key(|g| g[0].convex);
    for members in &deep {
        deep_fillet(part, snap_tol, members, &mut prog, &mut params, &mut kinds, &mut blend_k.0);
    }
    for g in groups.iter().filter(|g| g.stage == Stage::Last) {
        blend_feature(part, snap_tol, g, &mut prog, &mut params, &mut kinds, &mut blend_k, blend_sizes.entry(g.of).or_default());
    }
    prog.parameters = params;
    // A bore that a shell can read is hollow by the shell, which opens its branches too.
    let shelled: Vec<u32> = all.iter().filter(|c| c.kind == Kind::Shell).flat_map(|c| c.faces.iter().copied()).collect();
    bores::cut_again(part, &mut prog, &mut kinds, &mut typed.asked, &shelled, snap_tol);
    // A blend a revolve draws is a face that revolve explains.
    for (f, i) in drawn {
        let own = |e: &&mut Explains| all[i].faces.first().is_some_and(|x| e.faces.contains(x));
        if let Some(e) = prog.features.iter_mut().filter_map(|x| x.explains.as_mut()).find(own)
            && !e.faces.contains(&f)
        {
            e.faces.push(f);
            e.faces.sort_unstable();
            e.area_mm2 = ((e.area_mm2 + part.area(f)) * 100.0).round() / 100.0;
        }
    }

    // The gaps: faces nothing explains, in connected regions.
    let blend_faces: Vec<u32> = prog.features.iter().flat_map(|f| f.explains.as_ref().map(|e| e.faces.clone()).unwrap_or_default()).collect();
    // Of the faces kept, a round has only the scraps of its setback corners.
    let rounded: Vec<u32> = prog.features.iter().filter(|f| matches!(f.op, Op::Fillet(_))).flat_map(|f| f.explains.iter().flat_map(|e| e.faces.iter().copied())).collect();
    let mut unexplained: Vec<u32> = (0..n as u32).filter(|&f| part.sharp.kept(f) && !cover.explained(&ctx, f) && !rounded.contains(&f)).collect();
    unexplained.extend((0..n as u32).filter(|&f| !part.sharp.kept(f) && !blend_faces.contains(&f)));
    if prog.features.is_empty() {
        unexplained = (0..n as u32).collect();
    }
    let gaps = regions(part, &unexplained);
    prog.leftovers = leftovers(&gaps);
    let all_area: f64 = part.model.faces.iter().map(|f| f.area).sum::<f64>().max(1e-12);
    let gap_area: f64 = gaps.iter().map(|g| g.area).sum();
    // Faces explained but only in part are part of a gap too: counted by share.
    let partial: f64 = (0..n as u32).filter(|&f| part.sharp.kept(f)).map(|f| part.area(f) * (1.0 - cover.share(&ctx, f))).sum::<f64>() - (0..n as u32).filter(|&f| part.sharp.kept(f) && !cover.explained(&ctx, f)).map(|f| part.area(f) * (1.0 - cover.share(&ctx, f))).sum::<f64>();
    let explained = (1.0 - (gap_area + partial.max(0.0)) / all_area).clamp(0.0, 1.0);
    let _ = EdgeKind::Convex;
    share_floors(&mut prog);
    turn_about_earlier_axes(&mut prog, snap_tol);
    Tree { program: prog, gaps, explained, kinds, chosen }
}

/// The axis (a point, a unit direction) a feature turns or stands about: a revolve's, or the middle
/// of a round extrude's circle.
fn turns_about(op: &Op) -> Option<(V3, V3)> {
    match op {
        Op::Revolve { axis, .. } => Some((axis.origin, geom::unit(axis.dir)?)),
        Op::Extrude { sketch, .. } => {
            let [only] = &sketch.loops[..] else { return None };
            let [Curve::Circle { center, .. }] = &only[..] else { return None };
            let (o, x, y) = (world_of(&sketch.plane, *center)?, world_of(&sketch.plane, [center[0] + 1.0, center[1]])?, world_of(&sketch.plane, [center[0], center[1] + 1.0])?);
            Some((o, geom::unit(geom::cross(geom::sub(x, o), geom::sub(y, o)))?))
        }
        _ => None,
    }
}

/// What turns about an earlier feature's axis within `near` turns about exactly that axis, as a
/// designer picks it (decision 9-p17.1). An axis read from the mesh is nanometres to microns off,
/// and what turns about it then misses the wall it stands on by as much. The earlier axes are the
/// base's, those of later revolves and round extrudes, and of their patterns' copies.
fn turn_about_earlier_axes(program: &mut Program, near: f64) {
    // The axes so far, each with its feature.
    let mut axes: Vec<(String, V3, V3)> = Vec::new();
    // The first of them that runs within `near` of the line through `o` along `d`, at `o` and `far` along it.
    let same = |axes: &[(String, V3, V3)], o: V3, d: V3, far: f64| -> Option<(V3, V3)> {
        axes.iter().find_map(|(_, p, n)| {
            let sign = geom::dot(d, *n).signum();
            let on = |q: V3| geom::add(*p, geom::scale(*n, geom::dot(geom::sub(q, *p), *n)));
            let off = |q: V3| geom::norm(geom::sub(q, on(q)));
            (geom::dot(d, *n).abs() > 1.0 - 1e-6 && off(o) <= near && off(geom::add(o, geom::scale(d, far))) <= near).then(|| (on(o), geom::scale(*n, sign)))
        })
    };
    for f in &mut program.features {
        match &mut f.op {
            Op::Revolve { axis, sketch, .. } => {
                let far = sketch.loops.iter().flatten().map(|c| c.start()[1].abs()).fold(0.0, f64::max);
                // Its sketch's frame stands on the axis and goes with it.
                if let Plane::Frame { origin, x_dir, y_dir } = &mut sketch.plane
                    && geom::norm(geom::sub(*origin, axis.origin)) <= 1e-6
                    && geom::dot(*y_dir, axis.dir) > 1.0 - 1e-6
                    && let Some((o, d)) = same(&axes, axis.origin, axis.dir, far)
                    && let Some(x) = geom::unit(geom::sub(*x_dir, geom::scale(d, geom::dot(*x_dir, d))))
                {
                    (*origin, *x_dir, *y_dir) = (o, x, d);
                    (axis.origin, axis.dir) = (o, d);
                }
            }
            Op::Pattern(program::Copies { pattern: Pattern::Circular { axis, .. }, .. }) | Op::Hole(Hole { pattern: Some(Pattern::Circular { axis, .. }), .. }) => {
                // Its height along the axis stays: it only says where the axis is drawn from.
                if let Some((o, d)) = same(&axes, axis.origin, axis.dir, 0.0) {
                    (axis.origin, axis.dir) = (o.map(round6), d);
                }
            }
            _ => {}
        }
        // The axes of a pattern's copies, or the feature's own.
        if let Op::Pattern(program::Copies { features, pattern: Pattern::Circular { axis, count, angle: None, .. } }) = &f.op {
            let made: Vec<(V3, V3)> = axes.iter().filter(|(id, ..)| features.contains(id)).map(|(_, o, d)| (*o, *d)).collect();
            for k in 1..*count {
                let turn = f64::from(k) * std::f64::consts::TAU / f64::from(*count);
                axes.extend(made.iter().map(|(o, d)| (f.id.clone(), crate::evaluate::rotate(*o, axis.origin, axis.dir, turn), crate::evaluate::rotate(*d, [0.0; 3], axis.dir, turn))));
            }
        } else if let Some((o, d)) = turns_about(&f.op) {
            axes.push((f.id.clone(), o, d));
        }
    }
}

/// A cut that starts on the floor of an earlier one and goes back towards its mouth starts at that
/// cut's depth, not at a number (decision 9-p2b.1): the two slots of a lipped groove have one
/// floor, and stay on it when the depth changes. The earlier cut's sketch lies on a world plane.
fn share_floors(program: &mut Program) {
    // Each cut down a world axis from the origin's plane by a parameter: its plane, that parameter
    // and its value.
    let mut floors: Vec<(program::WorldPlane, String, f64)> = Vec::new();
    for f in &mut program.features {
        let Op::Extrude { sketch, extent, operation: Operation::Cut } = &mut f.op else { continue };
        if extent.to.is_some() || extent.distance2.is_some() {
            continue;
        }
        let Plane::World { world, offset } = &mut sketch.plane else { continue };
        let Size::Number(at) = *offset else { continue };
        if extent.direction == ExtentDirection::Negative
            && let Some((_, name, _)) = floors.iter().find(|(w, _, v)| w == world && (v - at).abs() <= 1e-6)
        {
            *offset = Size::Expr(name.clone());
        } else if extent.direction == ExtentDirection::Positive
            && at.abs() <= 1e-9
            && let Some(Size::Expr(e)) = &extent.distance
            && let Some(p) = program.parameters.iter().find(|p| p.name == *e)
        {
            floors.push((*world, e.clone(), p.value));
        }
    }
}

/// When a group of blends is made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    /// Straight after the feature chosen from this candidate, whose own rims they are.
    After(usize),
    BeforeShell,
    Last,
}

/// The blends one feature makes.
struct BlendGroup {
    stage: Stage,
    kind: u8,
    members: Vec<usize>,
    /// Members that another one picks, or `None` where the rim's pieces are found by their faces.
    skip: Option<Vec<usize>>,
    /// Groups of one size: their features share it.
    of: usize,
}

/// Each group of one size, with those of its blends that are made before the end in features of
/// their own (decision 429-p1.1).
fn in_places(groups: Vec<(Stage, u8, Vec<usize>)>, places: &[places::Place], order: &[usize]) -> Vec<BlendGroup> {
    let mut out = Vec::new();
    for (of, (stage, kind, members)) in groups.into_iter().enumerate() {
        if stage != Stage::Last {
            out.push(BlendGroup { stage, kind, members, skip: None, of });
            continue;
        }
        let place = |b: usize| places.iter().find(|p| p.blend == b);
        let mut stops: Vec<Option<usize>> = members.iter().map(|&b| place(b).map(|p| p.after)).collect();
        stops.sort_by_key(|s| s.unwrap_or(usize::MAX));
        stops.dedup();
        for stop in stops {
            let here: Vec<usize> = members.iter().copied().filter(|&b| place(b).map(|p| p.after) == stop).collect();
            let skip = here.iter().copied().filter(|&b| place(b).is_some_and(|p| p.picked)).collect();
            out.push(BlendGroup { stage: stop.map_or(Stage::Last, |s| Stage::After(order[s])), kind, members: here, skip: Some(skip), of });
        }
    }
    out
}

/// Whether two blends are pieces of one rim: between the same two faces.
fn same_rim(a: &crate::blends::Blend, b: &crate::blends::Blend) -> bool {
    a.supports == b.supports || a.supports == [b.supports[1], b.supports[0]]
}

/// [`same_rim`], or between the pieces of one cylinder that a cut right across it left: two flats
/// leave a round head as two faces (decision 9-p3d.2). Slits across a tube's end leave its flat end
/// in pieces too (decision 235-p8.1).
fn one_rim(part: &Part, a: &crate::blends::Blend, b: &crate::blends::Blend) -> bool {
    let round = |f: u32| matches!(part.surface(f), Some(crate::surface::Surface::Cylinder { .. }));
    let flat = |f: u32| matches!(part.surface(f), Some(crate::surface::Surface::Plane { .. }));
    let same = |f: u32, g: u32| f == g || (round(f) || flat(f)) && part.one_surface(f, g);
    // Two flat faces cut in pieces are no one rim: a box's edge, cut through, is as often two.
    if [a, b].iter().any(|x| x.supports.iter().all(|&f| flat(f))) {
        return same_rim(a, b);
    }
    let ([a0, a1], [b0, b1]) = (a.supports, b.supports);
    same_rim(a, b) || same(a0, b0) && same(a1, b1) || same(a0, b1) && same(a1, b0)
}

/// Whether the fillet `b` runs into a round of its size the other way, an S: that round is made
/// first, in a feature of its own (decision 9-p21.12). One of another size is in another anyway.
fn s_curve(blends: &crate::blends::Blends, b: usize) -> bool {
    let b = &blends.blends[b];
    let BlendKind::Fillet { r } = b.kind else { return false };
    let other = |x: &crate::blends::Blend| b.supports.contains(&x.face) && x.convex != b.convex && matches!(x.kind, BlendKind::Fillet { r: q } if (q - r).abs() <= 0.02 * r);
    blends.blends.iter().chain(&blends.deep).any(other)
}

/// The middle of a polyline, by length.
fn middle(pts: &[V3]) -> V3 {
    let total: f64 = pts.windows(2).map(|w| geom::norm(geom::sub(w[1], w[0]))).sum();
    let mut acc = 0.0;
    for w in pts.windows(2) {
        let l = geom::norm(geom::sub(w[1], w[0]));
        if acc + l >= 0.5 * total && l > 0.0 {
            let t = (0.5 * total - acc) / l;
            return geom::add(w[0], geom::scale(geom::sub(w[1], w[0]), t));
        }
        acc += l;
    }
    pts.first().copied().unwrap_or([0.0; 3])
}

/// The Fillet feature for rounds of one size that are as deep as their steps, with the balls where
/// they meet.
fn deep_fillet(part: &Part, snap_tol: f64, members: &[&crate::blends::Blend], prog: &mut Program, params: &mut Vec<Parameter>, kinds: &mut Vec<(String, &'static str)>, k: &mut usize) {
    let Some(BlendKind::Fillet { r }) = members.first().map(|b| b.kind.clone()) else { return };
    let mut faces: Vec<u32> = members.iter().map(|b| b.face).collect();
    let balls = (0..part.model.faces.len() as u32).filter(|&f| {
        matches!(part.surface(f), Some(crate::surface::Surface::Sphere { radius, .. }) if (radius - r).abs() <= part.tol)
            && part.model.loops.get(f as usize).is_some_and(|ls| ls.iter().flat_map(|l| &l.edges).filter(|e| members.iter().any(|b| b.face == e.other)).count() >= 2)
    });
    faces.extend(balls.collect::<Vec<_>>());
    let area = faces.iter().map(|&f| part.area(f)).sum::<f64>();
    *k += 1;
    let label = format!("Fillet {k}");
    let name = add_param(params, format!("fillet_{k}_radius"), snap(r, snap_tol), "fillet.radius", Unit::Mm);
    let ends = |b: &crate::blends::Blend| [b.sharp_edge.first(), b.sharp_edge.last()].into_iter().flatten().map(|p| p.map(round6)).collect();
    let mut fl = Fillet::new(members.iter().map(|b| EdgeRef::Point(middle(&b.sharp_edge).map(round6))).collect(), Size::Expr(name));
    fl.tangent_chain = false;
    fl.hollow = members.iter().map(|b| !b.convex).collect();
    let explains = Some(Explains { faces, area_mm2: (area * 100.0).round() / 100.0, sharp_edges: members.iter().map(|b| ends(b)).collect() });
    prog.features.push(Feature { id: label.clone(), name: Some(label.clone()), after: Vec::new(), op: Op::Fillet(fl), explains, confidence: 1.0 });
    kinds.push((label, "fillet"));
}

/// The Fillet or Chamfer feature for one group of blends of one kind and size. Straight after the
/// feature whose rims they are, each rim is still whole: it is picked once.
#[allow(clippy::too_many_arguments)]
fn blend_feature(part: &Part, snap_tol: f64, group: &BlendGroup, prog: &mut Program, params: &mut Vec<Parameter>, kinds: &mut Vec<(String, &'static str)>, k: &mut (usize, usize), sizes: &mut Vec<String>) {
    let blends = &part.blends.blends;
    let BlendGroup { stage, kind, members, skip, .. } = group;
    // The size the features of one group share, named by the first.
    let mut size = |params: &mut Vec<Parameter>, nth: usize, name: String, value: f64, role: &str| {
        if sizes.len() <= nth {
            sizes.push(add_param(params, name, value, role, Unit::Mm));
        }
        sizes[nth].clone()
    };
        // Blends that make whole tangent chains are picked as a designer does: one edge of each
        // chain, the chain followed (a box's bottom round all round from one edge). Picks of
        // every piece go astray when the sizes change.
        let whole: Vec<&crate::blends::BlendChain> = part.blends.chains.iter().filter(|c| c.blends.len() > 1 && c.blends.iter().all(|b| members.contains(b))).collect();
        // Fillets only: chamfers chain at sharp corners too, which the pick's chain doesn't follow.
        let chained = *kind != 2 && !whole.is_empty() && members.iter().all(|b| whole.iter().any(|c| c.blends.contains(b)));
        let length = |b: usize| blends[b].sharp_edge.windows(2).map(|w| geom::norm(geom::sub(w[1], w[0]))).sum::<f64>();
        let picked: Vec<usize> = if chained {
            whole.iter().filter_map(|c| c.blends.iter().copied().max_by(|&a, &b| length(a).total_cmp(&length(b)))).filter(|b| skip.as_ref().is_none_or(|s| !s.contains(b))).collect()
        } else if let Some(skip) = skip {
            members.iter().copied().filter(|b| !skip.contains(b)).collect()
        } else if matches!(stage, Stage::After(_)) {
            members.iter().enumerate().filter(|(k, b)| !members[..*k].iter().any(|a| one_rim(part, &blends[*a], &blends[**b]))).map(|(_, &b)| b).collect()
        } else {
            members.to_vec()
        };
        let edges: Vec<EdgeRef> = picked.iter().flat_map(|&b| rims::picks(part, prog, &blends[b])).map(|p| EdgeRef::Point(p.map(round6))).collect();
        let mut faces: Vec<u32> = members.iter().map(|&b| blends[b].face).collect();
        // Corner patches beside these blends go with them.
        for (f, &patch) in part.sharp.corner_patch.iter().enumerate() {
            if patch && part.model.loops.get(f).is_some_and(|ls| ls.iter().flat_map(|l| l.edges.iter()).any(|e| faces.contains(&e.other))) && !faces.contains(&(f as u32)) {
                faces.push(f as u32);
            }
        }
        let first = &blends[members[0]];
        let set_back = if let BlendKind::Fillet { r } = first.kind {
            let corners = setback::corners(part, members);
            let patches = setback::patches(part, &corners, r, snap_tol);
            faces.extend(patches.into_iter().filter(|f| !faces.contains(f)).collect::<Vec<_>>());
            corners
        } else {
            Vec::new()
        };
        let area = faces.iter().map(|&f| part.area(f)).sum::<f64>();
        // The sharp edges themselves, thinned to at most 64 points each, for the tester's bands.
        let sharp_edges: Vec<Vec<V3>> = members
            .iter()
            .map(|&b| {
                let e = &blends[b].sharp_edge;
                let step = e.len().div_ceil(64).max(1);
                let mut pts: Vec<V3> = e.iter().step_by(step).map(|p| p.map(round6)).collect();
                if let Some(last) = e.last().filter(|_| !(e.len() - 1).is_multiple_of(step)) {
                    pts.push(last.map(round6));
                }
                pts
            })
            .collect();
        let ex = Some(Explains { faces, area_mm2: (area * 100.0).round() / 100.0, sharp_edges });
        match (kind, &first.kind) {
            (0, BlendKind::Fillet { r }) => {
                k.0 += 1;
                let fillet_k = k.0;
                let label = format!("Fillet {fillet_k}");
                let name = size(params, 0, format!("fillet_{fillet_k}_radius"), snap(*r, snap_tol), "fillet.radius");
                let mut fl = Fillet::new(edges, Size::Expr(name));
                setback::set_back(&mut fl, &set_back, fillet_k, params);
                fl.tangent_chain = chained;
                fl.hollow = members.iter().map(|&b| !blends[b].convex).collect();
                prog.features.push(Feature { id: label.clone(), name: Some(label.clone()), after: Vec::new(), op: Op::Fillet(fl), explains: ex, confidence: 1.0 });
                kinds.push((label, "fillet"));
            }
            (1, BlendKind::VariableFillet { r1, r2 }) => {
                k.0 += 1;
                let fillet_k = k.0;
                let label = format!("Fillet {fillet_k}");
                let n1 = size(params, 0, format!("fillet_{fillet_k}_radius"), snap(*r1, snap_tol), "fillet.radius");
                let n2 = size(params, 1, format!("fillet_{fillet_k}_radius2"), snap(*r2, snap_tol), "fillet.radius");
                let mut fl = Fillet::new(edges, Size::Expr(n1));
                fl.radius2 = Some(Size::Expr(n2));
                fl.start = first.sharp_edge.first().map(|p| p.map(round6));
                fl.tangent_chain = chained;
                fl.hollow = members.iter().map(|&b| !blends[b].convex).collect();
                prog.features.push(Feature { id: label.clone(), name: Some(label.clone()), after: Vec::new(), op: Op::Fillet(fl), explains: ex, confidence: 0.9 });
                kinds.push((label, "fillet"));
            }
            (2, BlendKind::Chamfer { d1, d2 }) => {
                k.1 += 1;
                let chamfer_k = k.1;
                let label = format!("Chamfer {chamfer_k}");
                // `distance` is along the support facing up most.
                let up = |s: u32| part.outward.get(s as usize).map_or(0.0, |n| n[2]);
                let (a, b) = if up(first.supports[0]) >= up(first.supports[1]) { (*d1, *d2) } else { (*d2, *d1) };
                let name = size(params, 0, format!("chamfer_{chamfer_k}_distance"), snap(a, snap_tol), "chamfer.distance");
                let mut ch = Chamfer::new(edges, Size::Expr(name));
                if (a - b).abs() > snap_tol.max(1e-3) {
                    ch.distance2 = Some(Size::Expr(size(params, 1, format!("chamfer_{chamfer_k}_distance2"), snap(b, snap_tol), "chamfer.distance")));
                }
                ch.tangent_chain = false;
                prog.features.push(Feature { id: label.clone(), name: Some(label.clone()), after: Vec::new(), op: Op::Chamfer(ch), explains: ex, confidence: 1.0 });
                kinds.push((label, "chamfer"));
            }
            _ => {}
        }
}

/// Whether two prisms' sides are drafted alike: neither, or both by one angle.
fn same_draft(a: &crate::recognise::Prism, b: &crate::recognise::Prism) -> bool {
    match (&a.draft, &b.draft) {
        (None, None) => true,
        (Some(x), Some(y)) => (x.angle - y.angle).abs() <= 0.01,
        _ => false,
    }
}

/// Whether two prisms taper alike: their far ends differ by no more than two copies' sizes may. A
/// drafted post's angle comes from a cone fitted to its facets (decision 436-p4.2).
fn same_taper(a: &crate::recognise::Prism, b: &crate::recognise::Prism) -> bool {
    let apart = (a.taper.to_radians().tan() - b.taper.to_radians().tan()).abs();
    match a.to {
        Some(to) => apart * (to - a.sketch).abs() <= 1e-3,
        None => apart <= 1e-6,
    }
}

/// Whether two prisms are copies of each other: the same kind of feature, levels, extent and
/// profile up to a move or a turn (the same curves, the same sizes).
fn alike_prisms(a: &crate::recognise::Prism, b: &crate::recognise::Prism, alike: f64) -> bool {
    let close = |x: f64, y: f64| (x - y).abs() <= alike;
    geom::dot(a.frame.normal, b.frame.normal) > 1.0 - 1e-9
        && a.adds == b.adds
        && same_taper(a, b)
        && same_draft(a, b)
        && close(a.sketch, b.sketch)
        && match (a.to, b.to) {
            (Some(x), Some(y)) => close(x, y),
            (None, None) => true,
            _ => false,
        }
        && a.islands.is_empty()
        && b.islands.is_empty()
        && a.outer.segs.len() == b.outer.segs.len()
        // A tapered one's outline is where fitted walls cross its level: as far apart as an outline of
        // that size with its edge moved that much. So is any outline of an STL that is off.
        && (a.outer.area() - b.outer.area()).abs() <= if a.taper == 0.0 && alike <= 1e-3 { 1e-3 } else { alike * (2.0 * (std::f64::consts::PI * a.outer.area()).sqrt()).max(1.0) }
        && {
            // The same sizes: sorted lengths and radii.
            let sizes = |l: &Loop| {
                let mut v: Vec<f64> = l.segs.iter().map(|s| match s {
                    Seg::Line { a, b } => ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt(),
                    Seg::Arc { r, .. } | Seg::Circle { r, .. } => 1e3 + r,
                }).collect();
                v.sort_by(f64::total_cmp);
                v
            };
            sizes(&a.outer).iter().zip(sizes(&b.outer)).all(|(x, y)| close(*x, y))
        }
}

/// How far along its own direction prism `p` moves to be `q`, whichever end each was drawn from;
/// `None` when it doesn't. A tapered or drafted one has two unlike ends.
fn moved_along(p: &crate::recognise::Prism, q: &crate::recognise::Prism, alike: f64) -> Option<f64> {
    p.to?;
    let turned_round = geom::dot(p.frame.normal, q.frame.normal) < 0.0;
    if turned_round && (q.taper != 0.0 || q.draft.is_some()) {
        return None;
    }
    let mut q = if turned_round { flipped(q) } else { q.clone() };
    let step = q.sketch - p.sketch;
    q.sketch = p.sketch;
    q.to = q.to.map(|t| t - step);
    let same_axes = geom::norm(geom::sub(q.frame.x, p.frame.x)) < 1e-9 && geom::norm(geom::sub(q.frame.y, p.frame.y)) < 1e-9;
    (same_axes && alike_prisms(p, &q, alike) && same_loop(&p.outer, &q.outer, alike)).then_some(step)
}

/// The row that the two prisms of one sketch, `a` and `b`, begin: the other pairs that are both of
/// them moved evenly along their direction, such as the two hooks at a lid's other end (decision
/// 541-p3.2). The other pairs' members, the way the row runs and its step.
fn pairs_behind((a, b): (usize, usize), pairs: &[(usize, usize)], prism: &dyn Fn(usize) -> Option<crate::recognise::Prism>, alike: f64) -> Option<(Vec<usize>, V3, f64)> {
    let (p, q) = (prism(a)?, prism(b)?);
    let mut row: Vec<(f64, (usize, usize))> = pairs.iter().filter(|x| **x != (a, b)).filter_map(|&(c, d)| {
        let (r, s) = (prism(c)?, prism(d)?);
        let both = |r, s| moved_along(&p, r, alike).zip(moved_along(&q, s, alike)).filter(|(x, y)| (x - y).abs() <= alike).map(|x| x.0);
        Some((both(&r, &s).or_else(|| both(&s, &r))?, (c, d)))
    }).collect();
    row.sort_by(|x, y| x.0.abs().total_cmp(&y.0.abs()));
    let step = row.first()?.0;
    let even = row.iter().enumerate().all(|(k, (at, _))| (at - step * (k + 1) as f64).abs() <= alike);
    (step.abs() > 1e-3 && even).then(|| (row.iter().flat_map(|r| [r.1.0, r.1.1]).collect(), geom::scale(p.frame.normal, step.signum()), step.abs()))
}

/// The row prism `i` begins: three or more of `prisms` that are it moved evenly along its own
/// direction, whichever end each was drawn from. Their places in order, the way the row runs and
/// its step; `None` when `i` is not at an end of its row.
fn row_behind(i: usize, prisms: &[(usize, &crate::recognise::Prism)], alike: f64) -> Option<(Vec<usize>, V3, f64)> {
    let p = prisms.iter().find(|(j, _)| *j == i)?.1;
    let mut row: Vec<(f64, usize)> = prisms.iter().filter_map(|&(j, q)| Some((moved_along(p, q, alike)?, j))).collect();
    row.sort_by(|a, b| a.0.abs().total_cmp(&b.0.abs()));
    let step = row.get(1)?.0;
    let even = row.iter().enumerate().all(|(k, (at, _))| (at - step * k as f64).abs() <= alike);
    (row.len() >= 3 && step.abs() > 1e-3 && even).then(|| (row.iter().map(|r| r.1).collect(), geom::scale(p.frame.normal, step.signum()), step.abs()))
}

/// The turn (radians) about the line through `o` along unit `d` that makes prism `p` into `q`,
/// where one does: the same kind, profile and levels, turned. Ends, centres and levels within `eps`.
fn turn_between(p: &crate::recognise::Prism, q: &crate::recognise::Prism, o: V3, d: V3, eps: f64) -> Option<f64> {
    let close = |x: f64, y: f64| (x - y).abs() <= eps;
    if p.adds != q.adds
        || !same_taper(p, q)
        || !same_draft(p, q)
        || p.to.is_none() && (p.towards - q.towards).abs() > 1e-9
        || !p.islands.is_empty()
        || !q.islands.is_empty()
        || p.outer.segs.len() != q.outer.segs.len()
    {
        return None;
    }
    // The normals' parts across the axis, and the turn from one to the other.
    let across = |n: V3| geom::sub(n, geom::scale(d, geom::dot(n, d)));
    let (a, b) = (across(p.frame.normal), across(q.frame.normal));
    if geom::norm(a) < 0.1 || !close(geom::dot(p.frame.normal, d), geom::dot(q.frame.normal, d)) {
        return None;
    }
    let angle = geom::dot(geom::cross(a, b), d).atan2(geom::dot(a, b));
    let turn = |x: V3| crate::evaluate::rotate(x, o, d, angle);
    if geom::dot(crate::evaluate::rotate(p.frame.normal, [0.0; 3], d, angle), q.frame.normal) < 1.0 - 1e-6 {
        return None;
    }
    // Its levels, turned, along the other's normal.
    let level = |h: f64| geom::dot(turn(p.frame.to3([0.0, 0.0], h)), q.frame.normal);
    let levels = close(level(p.sketch), q.sketch)
        && match (p.to, q.to) {
            (Some(x), Some(y)) => close(level(x), y),
            (None, None) => true,
            _ => false,
        };
    if !levels {
        return None;
    }
    let m = |v: [f64; 2]| q.frame.to2(turn(p.frame.to3(v, p.sketch)));
    let turned = Loop {
        segs: p
            .outer
            .segs
            .iter()
            .map(|s| match s {
                Seg::Line { a, b } => Seg::Line { a: m(*a), b: m(*b) },
                Seg::Arc { c, r, a, b, ccw } => Seg::Arc { c: m(*c), r: *r, a: m(*a), b: m(*b), ccw: *ccw },
                Seg::Circle { c, r } => Seg::Circle { c: m(*c), r: *r },
            })
            .collect(),
    };
    same_loop(&turned, &q.outer, eps).then_some(angle)
}

/// Equal branches evenly round a full turn of one of `lines` (a point and a unit direction), tried
/// in order: the members, `seed` first, and the axis (decision 235). `None` when no line has two.
fn branch_ring(seed: (usize, &crate::recognise::Prism), others: &[(usize, &crate::recognise::Prism)], lines: &[(V3, V3)], eps: f64) -> Option<(Vec<usize>, program::Axis)> {
    let ids: Vec<usize> = others.iter().map(|&(j, _)| j).collect();
    let prism = |j: usize| others.iter().find(|(k, _)| *k == j).map(|&(_, q)| q);
    ring_of(seed.0, Some(seed.1.frame.normal), &ids, lines, &|j, o, d| {
        // One opposite another may be drawn on the same plane's other side, going the other way.
        let q = prism(j)?;
        // And one may be drawn from its other end, inwards where the seed goes outwards: the same
        // solid, unless its sides lean (decision 7-p4a.1).
        let ends = q.to.is_some() && q.taper == 0.0 && q.draft.is_none();
        turn_between(seed.1, q, o, d, eps)
            .or_else(|| turn_between(seed.1, &from_behind(q), o, d, eps))
            .or_else(|| ends.then(|| flipped(q)).and_then(|q| turn_between(seed.1, &q, o, d, eps).or_else(|| turn_between(seed.1, &from_behind(&q), o, d, eps))))
    })
}

/// Prism `p` seen from its other side: the same solid, its frame's normal and y turned round.
fn flipped(p: &crate::recognise::Prism) -> crate::recognise::Prism {
    let m = |q: [f64; 2]| [q[0], -q[1]];
    let outer = Loop {
        segs: p
            .outer
            .segs
            .iter()
            .map(|s| match s {
                Seg::Line { a, b } => Seg::Line { a: m(*a), b: m(*b) },
                Seg::Arc { c, r, a, b, ccw } => Seg::Arc { c: m(*c), r: *r, a: m(*a), b: m(*b), ccw: !*ccw },
                Seg::Circle { c, r } => Seg::Circle { c: m(*c), r: *r },
            })
            .collect(),
    };
    let f = &p.frame;
    crate::recognise::Prism {
        frame: crate::recognise::Frame { normal: geom::scale(f.normal, -1.0), x: f.x, y: geom::scale(f.y, -1.0) },
        outer,
        islands: p.islands.clone(),
        sketch: p.to.map_or(-p.sketch, |t| -t),
        to: p.to.map(|_| -p.sketch),
        // Only a through-all prism's side matters (its `to` is `None`).
        towards: if p.to.is_some() { p.towards } else { -p.towards },
        adds: p.adds,
        face_point: p.face_point,
        taper: p.taper,
        draft: p.draft.clone(),
    }
}

/// Prism `p` on the same sketch plane with its frame's normal turned round: the same solid, drawn
/// and cut from the same side.
fn from_behind(p: &crate::recognise::Prism) -> crate::recognise::Prism {
    crate::recognise::Prism { sketch: -p.sketch, to: p.to.map(|t| -t), ..flipped(p) }
}

/// [`branch_ring`] for any kind of branch: `turn(j, o, d)` is the turn about the line through
/// `o` along `d` that makes the seed (its direction `dir`) into `others`' `j`, where one does.
fn ring_of(seed: usize, dir: Option<V3>, others: &[usize], lines: &[(V3, V3)], turn: &dyn Fn(usize, V3, V3) -> Option<f64>) -> Option<(Vec<usize>, program::Axis)> {
    for &(o, d) in lines {
        // A branch along the line is no branch round it.
        if dir.is_some_and(|x| geom::dot(x, d).abs() > BRANCH_COS) {
            continue;
        }
        let mut ring: Vec<(f64, usize)> = vec![(0.0, seed)];
        ring.extend(others.iter().filter_map(|&j| turn(j, o, d).map(|a| (a.rem_euclid(std::f64::consts::TAU), j))));
        if ring.len() < 2 {
            continue;
        }
        ring.sort_by(|a, b| a.0.total_cmp(&b.0));
        let step = std::f64::consts::TAU / ring.len() as f64;
        if ring.iter().enumerate().all(|(k, (a, _))| (a - step * k as f64).abs() < 1e-3) {
            return Some((ring.into_iter().map(|(_, j)| j).collect(), program::Axis { origin: o.map(round6), dir: d.map(round6) }));
        }
    }
    None
}

/// Whether `r` is a cut turned all the way about an axis of its own.
fn bores(r: &crate::recognise::revolve::RevolveShape) -> bool {
    !r.adds && !r.branch && r.angle.is_none()
}

/// The turn about the line through `o` along unit `d` that makes revolved branch `a` into `b`
/// (decision 238): the same profile about an axis turned onto `b`'s, compared through the world,
/// as each branch's sketch has its own origin and its own radial direction.
fn revolve_turn(a: &crate::recognise::revolve::RevolveShape, b: &crate::recognise::revolve::RevolveShape, o: V3, d: V3, eps: f64) -> Option<f64> {
    if !(a.branch && b.branch || bores(a) && bores(b)) || a.angle.is_some() || b.angle.is_some() || a.adds != b.adds || a.loops.len() != b.loops.len() {
        return None;
    }
    let (Plane::Frame { origin: oa, x_dir: xa, y_dir: ya }, Plane::Frame { origin: ob, .. }) = (&a.plane, &b.plane) else { return None };
    let across = |n: V3| geom::sub(n, geom::scale(d, geom::dot(n, d)));
    let (mut u, mut v) = (across(a.dir), across(b.dir));
    if bores(a) && geom::norm(u) < 1e-3 {
        // Along the line: turned by where they stand round it.
        (u, v) = (across(geom::sub(a.origin, o)), across(geom::sub(b.origin, o)));
    }
    if geom::norm(u) < 0.1 || (geom::dot(a.dir, d) - geom::dot(b.dir, d)).abs() > 1e-6 {
        return None;
    }
    let angle = geom::dot(geom::cross(u, v), d).atan2(geom::dot(u, v));
    let turn = |x: V3| crate::evaluate::rotate(x, o, d, angle);
    // The axis turned must be `b`'s.
    let dir = crate::evaluate::rotate(a.dir, [0.0; 3], d, angle);
    let off_b = |w: V3| {
        let r = geom::sub(w, *ob);
        geom::norm(geom::sub(r, geom::scale(b.dir, geom::dot(r, b.dir))))
    };
    if geom::dot(dir, b.dir).abs() < 1.0 - 1e-6 || off_b(turn(a.origin)) > eps {
        return None;
    }
    // A profile point of `a`, turned, in `b`'s (radius, height).
    let m = |q: [f64; 2]| {
        let w = turn(geom::add(*oa, geom::add(geom::scale(*xa, q[0]), geom::scale(*ya, q[1]))));
        [off_b(w), geom::dot(geom::sub(w, *ob), b.dir)]
    };
    let same = a.loops.iter().zip(&b.loops).all(|(la, lb)| {
        let turned = Loop {
            segs: la
                .segs
                .iter()
                .map(|s| match s {
                    Seg::Line { a, b } => Seg::Line { a: m(*a), b: m(*b) },
                    Seg::Arc { c, r, a, b, ccw } => Seg::Arc { c: m(*c), r: *r, a: m(*a), b: m(*b), ccw: *ccw },
                    Seg::Circle { c, r } => Seg::Circle { c: m(*c), r: *r },
                })
                .collect(),
        };
        same_loop(&turned, lb, eps)
    });
    same.then_some(angle)
}

/// A prism's reference point in the world: its profile's mean corner (or centre) at its sketch.
fn reference(p: &crate::recognise::Prism) -> V3 {
    let pts: Vec<[f64; 2]> = p.outer.segs.iter().map(|s| match s {
        Seg::Circle { c, .. } => *c,
        other => other.start(),
    }).collect();
    let n = pts.len().max(1) as f64;
    let m = [pts.iter().map(|q| q[0]).sum::<f64>() / n, pts.iter().map(|q| q[1]).sum::<f64>() / n];
    p.frame.to3(m, p.sketch)
}

/// The prism's profile turned by `angle` about `axis` (as seen in its frame).
fn turned(p: &crate::recognise::Prism, axis: &program::Axis, angle: f64) -> Option<Loop> {
    let c = p.frame.to2(axis.origin);
    let sign = if geom::dot(axis.dir, p.frame.normal) >= 0.0 { 1.0 } else { -1.0 };
    let (s, co) = (sign * angle).sin_cos();
    let rot = |q: [f64; 2]| {
        let (x, y) = (q[0] - c[0], q[1] - c[1]);
        [c[0] + co * x - s * y, c[1] + s * x + co * y]
    };
    Some(Loop {
        segs: p
            .outer
            .segs
            .iter()
            .map(|seg| match seg {
                Seg::Line { a, b } => Seg::Line { a: rot(*a), b: rot(*b) },
                Seg::Arc { c, r, a, b, ccw } => Seg::Arc { c: rot(*c), r: *r, a: rot(*a), b: rot(*b), ccw: *ccw },
                Seg::Circle { c, r } => Seg::Circle { c: rot(*c), r: *r },
            })
            .collect(),
    })
}

/// `l` moved by `d`.
fn shifted(l: &Loop, d: [f64; 2]) -> Loop {
    let m = |q: [f64; 2]| [q[0] + d[0], q[1] + d[1]];
    Loop {
        segs: l
            .segs
            .iter()
            .map(|s| match s {
                Seg::Line { a, b } => Seg::Line { a: m(*a), b: m(*b) },
                Seg::Arc { c, r, a, b, ccw } => Seg::Arc { c: m(*c), r: *r, a: m(*a), b: m(*b), ccw: *ccw },
                Seg::Circle { c, r } => Seg::Circle { c: m(*c), r: *r },
            })
            .collect(),
    }
}

/// Whether two loops have the same curves, in any order, their ends and centres within `eps`.
fn same_loop(a: &Loop, b: &Loop, eps: f64) -> bool {
    let near = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).abs() <= eps && (p[1] - q[1]).abs() <= eps;
    let same = |x: &Seg, y: &Seg| match (x, y) {
        (Seg::Line { a, b }, Seg::Line { a: c, b: d }) => (near(*a, *c) && near(*b, *d)) || (near(*a, *d) && near(*b, *c)),
        (Seg::Arc { c, r, .. }, Seg::Arc { c: d, r: s, .. }) => near(*c, *d) && (r - s).abs() <= eps && near(x.start(), y.start()) | near(x.start(), y.end()),
        (Seg::Circle { c, r }, Seg::Circle { c: d, r: s }) => near(*c, *d) && (r - s).abs() <= eps,
        _ => false,
    };
    a.segs.len() == b.segs.len() && a.segs.iter().all(|x| b.segs.iter().any(|y| same(x, y)))
}

/// A pattern from [`pattern_of`] with its spacings as numbers (named when it is emitted).
fn named_pattern(p: Pattern, spacing: &[(String, f64)]) -> Pattern {
    let value = |sz: &Size| match sz {
        Size::Expr(e) => spacing.iter().find(|(n, _)| n == e).map_or(Size::Expr(e.clone()), |(_, v)| Size::Number(*v)),
        n => n.clone(),
    };
    match p {
        Pattern::Grid { dir1, count1, spacing1, dir2, count2, spacing2, counted, centred, skip } => Pattern::Grid { dir1, count1, spacing1: value(&spacing1), dir2, count2, spacing2: spacing2.as_ref().map(value), counted, centred, skip },
        Pattern::Circular { axis, count, counted, angle } => Pattern::Circular { axis, count, counted, angle: angle.as_ref().map(value) },
    }
}

/// `h` with the circle its pattern goes round named, where that is a round number (decision
/// 442-p3.1).
fn on_circle(mut h: Hole, key: &str, params: &mut Vec<Parameter>) -> Hole {
    if let [at] = h.at[..]
        && let Some((middle, _)) = h.on_circle(at)
    {
        let across = 2.0 * geom::norm(geom::sub(at, middle));
        if outline::is_round(across) {
            h.circle = Some(Size::Expr(add_param(params, format!("{key}_circle_diameter"), (across * 100.0).round() / 100.0, "pattern.circle", Unit::Mm)));
        }
    }
    h
}

/// Holes at `points` drilled along `into` as one Hole feature: their seeds and a pattern when
/// they make a row, a grid or a full circle, evenly spaced; else all the points.
fn pattern_of(points: &[V3], into: V3, tol: f64, alike: f64, grid: bool, name: &mut dyn FnMut(&str, f64) -> String) -> (Vec<V3>, Option<Pattern>) {
    let n = points.len();
    // Two are drilled from one sketch: a pattern needs three (decision 189).
    if n < 3 {
        return (points.to_vec(), None);
    }
    let eq = |a: f64, b: f64| (a - b).abs() <= alike;
    let frame = crate::recognise::Frame::along(into);
    let flat: Vec<[f64; 2]> = points.iter().map(|p| frame.to2(*p)).collect();
    // Distinct values along each sketch axis.
    let distinct = |k: usize| {
        let mut v: Vec<f64> = flat.iter().map(|q| q[k]).collect();
        v.sort_by(f64::total_cmp);
        v.dedup_by(|a, b| eq(*a, *b));
        v
    };
    let even = |v: &[f64]| v.len() >= 2 && v.windows(2).all(|w| eq(w[1] - w[0], v[1] - v[0]));
    let (xs, ys) = (distinct(0), distinct(1));
    if grid && xs.len() * ys.len() == n && (xs.len() == 1 || even(&xs)) && (ys.len() == 1 || even(&ys)) {
        let corner = flat.iter().position(|q| eq(q[0], xs[0]) && eq(q[1], ys[0])).unwrap_or(0);
        let seed = points[corner];
        let mut pat = None;
        if xs.len() >= 2 {
            let s1 = name("spacing", snap(xs[1] - xs[0], tol));
            pat = Some(Pattern::Grid { dir1: frame.x, count1: xs.len() as u32, spacing1: Size::Expr(s1), dir2: None, count2: None, spacing2: None, counted: [None, None], centred: false, skip: Vec::new() });
        }
        if ys.len() >= 2 {
            let s2 = name("spacing2", snap(ys[1] - ys[0], tol));
            pat = match pat {
                Some(Pattern::Grid { dir1, count1, spacing1, .. }) => Some(Pattern::Grid { dir1, count1, spacing1, dir2: Some(frame.y), count2: Some(ys.len() as u32), spacing2: Some(Size::Expr(s2)), counted: [None, None], centred: false, skip: Vec::new() }),
                _ => Some(Pattern::Grid { dir1: frame.y, count1: ys.len() as u32, spacing1: Size::Expr(s2), dir2: None, count2: None, spacing2: None, counted: [None, None], centred: false, skip: Vec::new() }),
            };
        }
        return (vec![seed], pat);
    }
    // A full circle, evenly spaced.
    if n >= 3 {
        let c = [flat.iter().map(|q| q[0]).sum::<f64>() / n as f64, flat.iter().map(|q| q[1]).sum::<f64>() / n as f64];
        let r0 = ((flat[0][0] - c[0]).powi(2) + (flat[0][1] - c[1]).powi(2)).sqrt();
        let mut angles: Vec<f64> = flat.iter().map(|q| (q[1] - c[1]).atan2(q[0] - c[0])).collect();
        angles.sort_by(f64::total_cmp);
        let step = std::f64::consts::TAU / n as f64;
        let round = flat.iter().all(|q| eq(((q[0] - c[0]).powi(2) + (q[1] - c[1]).powi(2)).sqrt(), r0)) && (0..n).all(|k| ((angles[(k + 1) % n] - angles[k]).rem_euclid(std::f64::consts::TAU) - step).abs() < 0.1 * alike);
        if round && r0 > 1e-6 {
            let level = geom::dot(points[0], frame.normal);
            let origin = frame.to3(c, level).map(round6);
            // The one that lies along a sketch axis, whichever the mesh lists first: its places are
            // round numbers, where another's are each rounded by themselves (decision 402-p1.1).
            let seed = flat.iter().position(|q| eq(q[0], c[0]) || eq(q[1], c[1])).unwrap_or(0);
            return (vec![points[seed]], Some(Pattern::Circular { axis: program::Axis { origin, dir: into.map(round6) }, count: n as u32, angle: None, counted: None }));
        }
        // Part of a circle: evenly spaced from the first to the last, which the pattern's angle
        // spans (decision 198).
        if let Some((c, r)) = circle_through(&flat) {
            let mut order: Vec<(f64, usize)> = flat.iter().enumerate().map(|(k, q)| ((q[1] - c[1]).atan2(q[0] - c[0]), k)).collect();
            order.sort_by(|a, b| a.0.total_cmp(&b.0));
            // Start after the widest gap, so the run doesn't wrap.
            let gaps: Vec<f64> = (0..n).map(|k| (order[(k + 1) % n].0 - order[k].0).rem_euclid(std::f64::consts::TAU)).collect();
            let widest = (0..n).max_by(|&a, &b| gaps[a].total_cmp(&gaps[b])).unwrap_or(0);
            let run: Vec<usize> = (1..=n).map(|k| (widest + k) % n).collect();
            let steps: Vec<f64> = run.windows(2).map(|w| gaps[w[0]]).collect();
            let step = steps[0];
            let on = flat.iter().all(|q| eq(((q[0] - c[0]).powi(2) + (q[1] - c[1]).powi(2)).sqrt(), r));
            if on && r > 1e-6 && step > 1e-3 && steps.iter().all(|x| (x - step).abs() < 0.1 * alike) {
                let level = geom::dot(points[0], frame.normal);
                let origin = frame.to3(c, level).map(round6);
                let spread = profile::snap_steps((step * (n - 1) as f64).to_degrees(), 0.01, &[1.0, 0.5]);
                let angle = name("angle", spread);
                let seed = points[order[run[0]].1];
                // Counterclockwise in the frame: about its normal.
                return (vec![seed], Some(Pattern::Circular { axis: program::Axis { origin, dir: frame.normal.map(round6) }, count: n as u32, angle: Some(Size::Expr(angle)), counted: None }));
            }
        }
    }
    if grid && let Some(l) = crate::lattice::lattice(&flat, 2.0 * alike) {
        return rows(&points[l.seed], &l, &frame, tol, name);
    }
    (points.to_vec(), None)
}

/// The pattern of a [`crate::lattice::Lattice`] from `seed`, its steps as a person types them where
/// that moves its last copy by no more than [`LAST_COPY`]. Equal steps are one size.
fn rows(seed: &V3, l: &crate::lattice::Lattice, frame: &crate::recognise::Frame, tol: f64, name: &mut dyn FnMut(&str, f64) -> String) -> (Vec<V3>, Option<Pattern>) {
    let typed = |k: usize| {
        let [x, y] = l.steps[k];
        let (long, turn, last) = (x.hypot(y), y.atan2(x).to_degrees(), f64::from(l.counts[k]) - 1.0);
        let size = profile::typed(long, tol);
        let size = if (size - long).abs() * last <= LAST_COPY { size } else { long };
        let angle = profile::snap_steps(turn, 0.05, &[15.0, 1.0, 0.5]);
        let angle = if (angle - turn).abs().to_radians() * long * last <= LAST_COPY { angle } else { turn };
        let (sin, cos) = angle.to_radians().sin_cos();
        (size, geom::add(geom::scale(frame.x, cos), geom::scale(frame.y, sin)).map(round6))
    };
    let [(s1, dir1), (s2, dir2)] = [typed(0), typed(1)];
    let spacing1 = name("spacing", s1);
    let spacing2 = if (s1 - s2).abs() <= 1e-6 { spacing1.clone() } else { name("spacing2", s2) };
    let pattern = Pattern::Grid { dir1, count1: l.counts[0], spacing1: Size::Expr(spacing1), dir2: Some(dir2), count2: Some(l.counts[1]), spacing2: Some(Size::Expr(spacing2)), counted: [None, None], centred: l.centred, skip: l.skip.clone() };
    (vec![*seed], Some(pattern))
}

/// How far, in mm, a pattern's typed step may move its last copy.
const LAST_COPY: f64 = 5e-3;

/// A hole feature's diameter (its parameter), depth, counterbore and countersink.
type HoleSizes = (String, Option<Size>, Option<program::Counterbore>, Option<program::Countersink>);

/// A group of equal holes that makes no one pattern, as a group for each ring in it and one for
/// the rest (issue #16); any other group as it is.
fn by_ring(all: &[Candidate], grp: Vec<usize>, tol: f64, alike: f64) -> Vec<Vec<usize>> {
    let holes: Vec<(V3, V3)> = grp.iter().filter_map(|&i| if let Shape::Hole(h) = &all[i].shape { Some((h.at.map(round6), h.into)) } else { None }).collect();
    let points: Vec<V3> = holes.iter().map(|h| h.0).collect();
    let Some(&(_, into)) = holes.first() else { return vec![grp] };
    if pattern_of(&points, into, tol, alike, true, &mut |n, _| n.to_string()).1.is_some() {
        return vec![grp];
    }
    let frame = crate::recognise::Frame::along(into);
    let flat: Vec<[f64; 2]> = points.iter().map(|p| frame.to2(*p)).collect();
    let Some(split) = crate::rings::split(&flat, alike) else { return vec![grp] };
    split.rings.iter().chain(Some(&split.rest).filter(|r| !r.is_empty())).map(|g| g.iter().map(|&k| grp[k]).collect()).collect()
}

/// The circle through `pts` (a least-squares fit), when there are three or more.
fn circle_through(pts: &[[f64; 2]]) -> Option<([f64; 2], f64)> {
    let n = pts.len();
    if n < 3 {
        return None;
    }
    // About the mean, solve for the centre: [Σuu Σuv; Σuv Σvv] c = ½ [Σu(uu+vv); Σv(uu+vv)].
    let m = [pts.iter().map(|q| q[0]).sum::<f64>() / n as f64, pts.iter().map(|q| q[1]).sum::<f64>() / n as f64];
    let (mut suu, mut suv, mut svv, mut a, mut b) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for q in pts {
        let (u, v) = (q[0] - m[0], q[1] - m[1]);
        suu += u * u;
        suv += u * v;
        svv += v * v;
        a += 0.5 * u * (u * u + v * v);
        b += 0.5 * v * (u * u + v * v);
    }
    let det = suu * svv - suv * suv;
    if det.abs() < 1e-12 {
        return None;
    }
    let c = [(a * svv - b * suv) / det, (suu * b - suv * a) / det];
    let centre = [c[0] + m[0], c[1] + m[1]];
    let r = pts.iter().map(|q| ((q[0] - centre[0]).powi(2) + (q[1] - centre[1]).powi(2)).sqrt()).sum::<f64>() / n as f64;
    Some((centre, r))
}

/// `faces` in connected regions, each with its area, kinds and place.
fn regions(part: &Part, faces: &[u32]) -> Vec<Gap> {
    let mut left: Vec<u32> = faces.to_vec();
    let mut out = Vec::new();
    while let Some(seed) = left.pop() {
        let mut group = vec![seed];
        let mut k = 0;
        while let Some(&f) = group.get(k) {
            k += 1;
            let around: Vec<u32> = part.model.loops.get(f as usize).map(|ls| ls.iter().flat_map(|l| l.edges.iter().map(|e| e.other)).collect()).unwrap_or_default();
            for o in around {
                if let Some(pos) = left.iter().position(|&x| x == o) {
                    left.remove(pos);
                    group.push(o);
                }
            }
        }
        let area: f64 = group.iter().map(|&f| part.area(f)).sum();
        let mut kinds: Vec<String> = group.iter().map(|&f| part.model.faces[f as usize].kind().to_string()).collect();
        kinds.sort();
        kinds.dedup();
        let pts: Vec<V3> = group.iter().flat_map(|&f| part.verts[f as usize].iter().copied()).collect();
        let (min, max) = geom::bounds(pts).unwrap_or(([0.0; 3], [0.0; 3]));
        group.sort_unstable();
        out.push(Gap { faces: group, area, kinds, centre: geom::scale(geom::add(min, max), 0.5), min, max, why: None });
    }
    out.sort_by(|a, b| b.area.total_cmp(&a.area));
    out
}

/// The whole pipeline on a mesh, for the plugin and the examples: faces (with `budget`), blends,
/// sharp model, candidates and the tree.
pub fn tree(mesh: &crate::mesh::Mesh, tol: f64, budget: u64, body_name: &str) -> (Tree, crate::faces::FaceModel, usize) {
    let (t, model, cands) = tree_and_candidates(mesh, tol, budget, body_name);
    (t, model, cands.len())
}

/// [`tree`], with the candidates it chose from.
pub fn tree_and_candidates(mesh: &crate::mesh::Mesh, tol: f64, budget: u64, body_name: &str) -> (Tree, crate::faces::FaceModel, Vec<Candidate>) {
    let (t, model, cands, _) = chosen_tree(mesh, tol, budget, None, body_name);
    (t, model, cands)
}

/// [`tree_and_candidates`], with the tree chosen by the beam search ([`search::search`]) within
/// `work` when it is given, else by [`assemble`]; with the search's, how far off its tree is and
/// the tester's work it took. The search starts from the same part: the threads pressed to their
/// nominal cylinders first, so it neither fits their helices again nor misses them (decision 7-p2c.1).
pub fn chosen_tree(mesh: &crate::mesh::Mesh, tol: f64, budget: u64, work: Option<u64>, body_name: &str) -> (Tree, crate::faces::FaceModel, Vec<Candidate>, Option<(f64, u64)>) {
    let read = Reading::new(mesh, tol, budget);
    let (tree, searched) = read.tree(work, body_name, &[]);
    (tree, read.model, read.candidates, searched)
}

/// An STL read as far as the candidates: a tree can be chosen from them more than once, without
/// those SolidCraft refused (decision 7-p3a.1).
pub struct Reading {
    /// The mesh the tree is read from: the STL's, its threads and knurl pressed to plain cylinders.
    pub mesh: crate::mesh::Mesh,
    threads: Vec<crate::thread::Thread>,
    knurl: Option<crate::knurl::Knurl>,
    tracks: Vec<crate::helix::Track>,
    /// The whole part is this one spring: nothing else is read of it.
    spring: Option<crate::helix::Spring>,
    /// The outline that turns on its way up, which `mesh` has straight.
    twist: Option<crate::helix::Twist>,
    /// The mesh before its tracks were filled and its twist was turned back, to compare trees with.
    as_is: Option<crate::mesh::Mesh>,
    tol: f64,
    blends: crate::blends::Blends,
    sharp: crate::sharp::SharpModel,
    lettering: Vec<crate::recognise::lettering::Lettering>,
    pub model: crate::faces::FaceModel,
    pub candidates: Vec<Candidate>,
    /// The STL's triangle that each of `mesh`'s is a piece of, where some were cut (else empty), and
    /// how many the STL has.
    pieces: (Vec<u32>, usize),
    /// What choosing a tree from all the candidates makes once, and asking for its rival needs too.
    once: Once,
    /// The part's own frame, where it isn't the world's: everything here is in it, and the trees and
    /// gaps given are placed in the world.
    pub frame: Option<crate::frame::Frame>,
}

impl Reading {
    /// `budget`: the face model's work.
    pub fn new(mesh: &crate::mesh::Mesh, tol: f64, budget: u64) -> Reading {
        Reading::with(mesh, tol, budget, true)
    }

    /// The same STL read with its knurl left out, for when SolidCraft refused to cut it; `None` where
    /// this reading has no knurl to cut (decision 9-p20.13).
    pub fn without_knurl(&self, mesh: &crate::mesh::Mesh, budget: u64) -> Option<Reading> {
        self.knurl.as_ref()?.grooves.as_ref()?;
        Some(Reading::with(mesh, self.tol, budget, false))
    }

    /// `cut`: whether a knurl whose grooves are read is a feature.
    fn with(mesh: &crate::mesh::Mesh, tol: f64, budget: u64, cut: bool) -> Reading {
        // Threads first (decision 9-p5b.1): the tree is read from the plain shafts and holes they
        // are cut into, and each thread then follows as a feature on its cylinder.
        let step = |stage, name| crate::time_up::at(stage, name);
        // Points a little off their surfaces are put back on them first, but not where that bends
        // what is wound round an axis, which has no such surfaces (decision 440-p2.2).
        let wound = |m: &crate::mesh::Mesh| usize::from(crate::helix::spring(m, tol).is_some()) + crate::helix::tracks(m, tol).len() + usize::from(crate::helix::twist(m, tol).is_some());
        let settled = crate::settle::settled(mesh, tol).filter(|s| {
            let found = wound(mesh);
            found == 0 || wound(s) >= found
        });
        let mesh = settled.as_ref().unwrap_or(mesh);
        let frame = crate::frame::Frame::of(mesh);
        let own = frame.as_ref().map(|f| f.read(mesh));
        let mesh = own.as_ref().unwrap_or(mesh);
        step(crate::time_up::Stage::Faces, "spring");
        if let Some(spring) = crate::helix::spring(mesh, tol) {
            let area = mesh.stats().area;
            let face = crate::faces::Face { surface: None, triangles: (0..mesh.triangles.len() as u32).collect(), area };
            let model = crate::faces::FaceModel { faces: vec![face], of: vec![0; mesh.triangles.len()], loops: vec![Vec::new()], complete: true, ..Default::default() };
            let blends = crate::blends::Blends::default();
            let sharp = crate::sharp::sharp(&model, &blends, tol);
            let whole = mesh.triangles.len();
            return Reading { mesh: mesh.clone(), threads: Vec::new(), knurl: None, tracks: Vec::new(), spring: Some(spring), twist: None, as_is: None, tol, blends, sharp, lettering: Vec::new(), model, candidates: Vec::new(), pieces: (Vec::new(), whole), once: Once::default(), frame };
        }
        step(crate::time_up::Stage::Faces, "threads");
        let threads = crate::thread::threads(mesh, tol);
        let whole = mesh.triangles.len();
        let (mesh, of) = if threads.is_empty() { (mesh.clone(), Vec::new()) } else { crate::thread::nominal(mesh, &threads, tol) };
        // A knurl too: to the cylinder it is cut into where its grooves are read (decision
        // 9-p20.13), else to its root, as a gap and not a feature (decision 9-p12.1).
        step(crate::time_up::Stage::Faces, "knurl");
        let mut knurl = crate::knurl::knurl(&mesh, tol);
        if let Some(k) = knurl.as_mut().filter(|_| !cut) {
            k.grooves = None;
        }
        let mesh = knurl.as_ref().map_or(mesh.clone(), |k| k.pressed(&mesh));
        // The tracks wound round an axis: read from the plain wall they are cut into, and cut last
        // (decision 440-p2.1).
        step(crate::time_up::Stage::Faces, "tracks");
        let tracks = crate::helix::tracks(&mesh, tol);
        let plain = tracks.is_empty() && threads.is_empty() && knurl.is_none();
        let twist = if plain { crate::helix::twist(&mesh, tol).and_then(|t| t.straight(&mesh, tol)) } else { None };
        let changed = if tracks.is_empty() { None } else { Some(crate::helix::filled(&mesh, &tracks)) };
        let (changed, twist, of) = twist.map_or((changed, None, of), |(m, of, t)| (Some(m), Some(t), of));
        let changed = changed.map(|m| crate::settle::settled(&m, tol).unwrap_or(m));
        let (mesh, as_is) = changed.map_or_else(|| (mesh.clone(), None), |m| (m, Some(mesh.clone())));
        step(crate::time_up::Stage::Faces, "faces");
        let model = crate::faces::faces_within(&mesh, budget);
        step(crate::time_up::Stage::Search, "blends");
        let blends = crate::blends::blends(&mesh, &model);
        step(crate::time_up::Stage::Search, "sharp model");
        let sharp = crate::sharp::sharp(&model, &blends, tol);
        let mut candidates = crate::recognise::candidates(&Part::new(&mesh, &model, &sharp, &blends, tol), 6);
        // A profile that follows a curve has pieces that were set aside as rounds, and with them the
        // rims of the holes there: read again with those pieces as the shape's own.
        let turned = |c: &Candidate| matches!(c.shape, Shape::Revolve(_)) && c.confidence == crate::recognise::drawn::CONFIDENCE;
        let mut own: Vec<u32> = candidates.iter().filter(|c| turned(c)).flat_map(|c| c.faces.iter().copied()).collect();
        // An outline that turns on its way has no rounds or chamfers along it either: they are drawn.
        let twisted = twist.as_ref().map_or_else(Vec::new, |t| t.faces(&model));
        own.extend((0..model.faces.len() as u32).filter(|f| twisted.get(*f as usize) == Some(&true)));
        let again = own.iter().any(|&f| !sharp.kept(f));
        let sharp = if again { crate::sharp::sharp_but(&model, &blends, tol, &own) } else { sharp };
        let part = Part::new(&mesh, &model, &sharp, &blends, tol);
        if again {
            candidates = crate::recognise::candidates(&part, 6);
        }
        if let Some(t) = &twist {
            // And it is drawn square to its axis.
            candidates.retain(|c| match &c.shape {
                Shape::Prism(p) => geom::dot(p.frame.normal, t.motion.dir).abs() > 0.999_999,
                _ => false,
            } || !c.faces.iter().any(|f| twisted[*f as usize]));
        }
        // Lettering is cut last, whatever the tree (decision 9-p16c.2): the search doesn't weigh it.
        step(crate::time_up::Stage::Search, "lettering");
        let lettering = crate::recognise::lettering::lettering(&part, &mut candidates);
        step(crate::time_up::Stage::Search, "drawn outlines");
        for d in crate::recognise::directions(&part).into_iter().take(6) {
            let more = crate::recognise::drawn::along(&part, d, &candidates, &lettering);
            crate::recognise::drawn::drop_traced(&mut candidates, &more);
            candidates.extend(more);
        }
        Reading { mesh, threads, knurl, tracks, spring: None, twist, as_is, tol, blends, sharp, lettering, model, candidates, pieces: (of, whole), once: Once::default(), frame }
    }

    /// The face model by the STL's own triangles, where reading it cut some of them in two (a chamfer
    /// that a wide groove runs through); `None` where [`Reading::model`] has them already. A triangle
    /// cut between two faces is in both, and `of` says the one with more of it.
    pub fn model_on_stl(&self) -> Option<crate::faces::FaceModel> {
        let (of, whole) = &self.pieces;
        if of.is_empty() && self.frame.is_none() {
            return None;
        }
        let mut model = self.model.clone();
        if let Some(f) = &self.frame {
            f.model(&mut model);
        }
        if of.is_empty() {
            return Some(model);
        }
        for f in &mut model.faces {
            f.triangles = f.triangles.iter().filter_map(|&t| of.get(t as usize).copied()).collect();
            f.triangles.sort_unstable();
            f.triangles.dedup();
        }
        let mut most = vec![(-1.0, u32::MAX); *whole];
        for (k, (&t, &face)) in of.iter().zip(&self.model.of).enumerate() {
            let area = self.mesh.normal_area(k).map_or(0.0, |n| n.1);
            if let Some(m) = most.get_mut(t as usize).filter(|m| area > m.0) {
                *m = (area, face);
            }
        }
        model.of = most.into_iter().map(|m| m.1).collect();
        Some(model)
    }

    /// Which of the STL's triangles are those of a knurl left out: its teeth, and those of the ends
    /// that reach out to them. Empty without one.
    pub fn knurl_on_stl(&self) -> Vec<bool> {
        let Some(k) = self.knurl.as_ref().filter(|k| k.grooves.is_none()) else { return Vec::new() };
        let (of, whole) = &self.pieces;
        let mut on = vec![false; *whole];
        for t in k.touching(&self.mesh) {
            let t = if of.is_empty() { t } else { of.get(t).map_or(usize::MAX, |&w| w as usize) };
            if let Some(o) = on.get_mut(t) {
                *o = true;
            }
        }
        on
    }

    /// A point on the knurl's root, where the model's surface is.
    pub fn knurl_at(&self) -> Option<V3> {
        let at = self.knurl.as_ref()?.at(&self.mesh)?;
        Some(self.frame.as_ref().map_or(at, |f| f.point(at)))
    }

    /// The tree chosen from the candidates but those of `without` (their places in
    /// [`Reading::candidates`]): by the search within `work`, or `assemble`'s. With how far off the
    /// search's tree is, and the work it took.
    pub fn tree(&self, work: Option<u64>, body_name: &str, without: &[usize]) -> (Tree, Option<(f64, u64)>) {
        if let Some(s) = &self.spring {
            let mut t = coil::spring_tree(s, body_name, self.tol);
            let off = self.off_read(&t.program);
            self.place(&mut t);
            return (t, work.map(|_| (off, 0)));
        }
        let part = Part::new(&self.mesh, &self.model, &self.sharp, &self.blends, self.tol);
        let places: Vec<usize> = (0..self.candidates.len()).filter(|i| !without.contains(i)).collect();
        let fewer: Vec<Candidate>;
        let all = if without.is_empty() {
            &self.candidates
        } else {
            fewer = places.iter().map(|&i| self.candidates[i].clone()).collect();
            &fewer
        };
        let own = Once::default();
        let once = if without.is_empty() { &self.once } else { &own };
        let (mut t, searched) = match work {
            Some(work) => {
                let (t, off, used) = search::search_once(&part, all, body_name, work, once);
                (t, Some((off, used)))
            }
            None => (assemble_with(&part, all, body_name, once), None),
        };
        for i in &mut t.chosen {
            *i = places[*i];
        }
        self.finish(&mut t);
        self.place(&mut t);
        (t, searched)
    }

    /// Places a tree read in the part's own frame in the world.
    fn place(&self, t: &mut Tree) {
        if let Some(f) = &self.frame {
            f.tree(t);
        }
        t.kinds.extend(crate::thread::start::as_read(&mut t.program, self.tol).into_iter().map(|id| (id, "boss")));
    }

    /// What follows once a tree's features are chosen: where its branches start, the cuts and ends
    /// that follow other features' sizes, the lettering and the threads.
    fn finish(&self, t: &mut Tree) {
        // Each branch from the base's axis, each groove past its lug's end, and each join on into the
        // part, where the tree is no further off the STL for it. By the area and volume it gets wrong,
        // not their shares of what the tester can judge: that changes with the tree (decision 129-p19.2).
        let off = |p: &Program| crate::evaluate::score(p, &self.mesh, self.tol).map_or((f64::INFINITY, f64::INFINITY), |(c, _)| c.wrong());
        let past_ends = |p: &mut Program| open_ends::past_open_ends(p, &|q| self.mesh.contains(q), self.tol);
        let reach = |p: &mut Program| reach::joins_reach(p, &self.mesh, self.tol);
        crate::time_up::at(crate::time_up::Stage::Finish, "following");
        for redraw in [&from_the_axis as &dyn Fn(&mut Program) -> bool, &past_ends, &reach] {
            let mut redrawn = t.program.clone();
            if redraw(&mut redrawn) {
                let (now, then) = (off(&t.program), off(&redrawn));
                if then.0 <= now.0 && then.1 <= now.1 {
                    t.program = redrawn;
                }
            }
        }
        letters::cut_last(&Part::new(&self.mesh, &self.model, &self.sharp, &self.blends, self.tol), t, &self.lettering);
        corners::drawn(t);
        corners::rooms_follow(&mut t.program);
        lips::lips_follow(&mut t.program);
        follow::cuts_follow(&mut t.program);
        cut_from(&mut t.program);
        ends_follow(&mut t.program);
        follow::from_walls(&mut t.program);
        follow::feet_follow(&mut t.program);
        follow::planes_follow(&mut t.program);
        follow::slopes_hold(&mut t.program);
        follow::levels_hold(&mut t.program);
        thread_features(t, &self.threads);
        follow::threads_hold(&mut t.program);
        follow::levels_follow(&mut t.program);
        follow::round_ends_follow(&mut t.program);
        follow::widths_named(&mut t.program);
        follow::ball_ends_follow(&mut t.program);
        follow::sides_radial(&mut t.program);
        follow::sides_touch(&mut t.program);
        // A twisted outline turns as a whole, and a knurl is cut into a plain one.
        if self.twist.is_none() && self.knurl.is_none() {
            teeth::teeth_repeat(t, self.tol);
        }
        follow::counts_named(&mut t.program, &|q| self.mesh.contains(q));
        follow::pairs_named(&mut t.program);
        follow::path_sizes(&mut t.program);
        follow::loft_sizes(&mut t.program);
        coil::track_features(t, &self.tracks, self.tol);
        if let Some(w) = &self.twist {
            coil::twist_features(t, w, &w.faces(&self.model));
        }
        if let Some(k) = &self.knurl {
            match &k.grooves {
                Some(g) => knurl_feature(t, k, g),
                None => knurl_gap(t, k, self.mesh.stats().area),
            }
        }
    }

    /// The next tree when SolidCraft refused `tree`'s features `refused` (in the tree's order):
    /// chosen again without the candidates the first of them was built from, which join those of
    /// `without` left out before. The later ones may be refused only for want of the first (a hole
    /// in the floor it didn't cut), so they stay. `None` where it is no nearer the STL than `tree`
    /// without `refused`, or where none of them comes from a candidate (a blend or a pattern).
    /// With the search's work.
    pub fn again(&self, tree: &Tree, refused: &[String], work: u64, body_name: &str, without: &mut Vec<usize>) -> Option<(Tree, u64)> {
        let from: Vec<usize> = refused.iter().map(|id| self.sources(tree, id)).find(|s| !s.is_empty()).unwrap_or_default().into_iter().filter(|i| !without.contains(i)).collect();
        if from.is_empty() {
            return None;
        }
        without.extend(from);
        let (next, searched) = self.tree(Some(work), body_name, without);
        (self.off(&next, &[]) < self.off(tree, refused) - FITS).then_some((next, searched.map_or(0, |s| s.1)))
    }

    /// `faces` as gaps: in connected regions, the largest first.
    pub fn gaps(&self, faces: &[u32]) -> Vec<Gap> {
        let mut gaps = regions(&Part::new(&self.mesh, &self.model, &self.sharp, &self.blends, self.tol), faces);
        if let Some(f) = &self.frame {
            f.gaps(&mut gaps);
        }
        gaps
    }

    /// How far `tree`, less its features `refused`, is off the STL, by the tester: the larger of
    /// the surface's share and the volume's.
    pub fn off(&self, tree: &Tree, refused: &[String]) -> f64 {
        let mut program = leave_out(&tree.program, refused).0;
        if let Some(f) = &self.frame {
            f.back().program(&mut program);
        }
        self.off_read(&program)
    }

    /// [`Reading::off`], of a Program still in the frame the part is read in.
    fn off_read(&self, program: &Program) -> f64 {
        crate::evaluate::score(program, self.as_is.as_ref().unwrap_or(&self.mesh), self.tol).map_or(f64::INFINITY, |(c, _)| c.surface_share.max(c.volume_share))
    }

    /// The candidates `tree`'s feature `id` was built from: those chosen of its kind whose faces
    /// are all among the ones it explains. None for a blend, a pattern, a draft or a thread.
    pub fn sources(&self, tree: &Tree, id: &str) -> Vec<usize> {
        let Some(kind) = tree.kinds.iter().find(|k| k.0 == id).map(|k| k.1) else { return Vec::new() };
        let Some(of) = tree.program.features.iter().find(|f| f.id == id).and_then(|f| f.explains.as_ref()) else { return Vec::new() };
        let made = |i: &usize| {
            let c = &self.candidates[*i];
            let mut faces = c.faces.iter().copied().chain(c.walls.iter().map(|w| w.face)).peekable();
            c.kind.feature_kind() == kind && faces.peek().is_some() && faces.all(|f| of.faces.contains(&f))
        };
        tree.chosen.iter().copied().filter(made).collect()
    }
}

/// Reports the knurl left out of `t` as a gap; `plain` is the area of the part without it. A tree
/// with no body leaves out everything already.
fn knurl_gap(t: &mut Tree, k: &crate::knurl::Knurl, plain: f64) {
    if t.program.features.is_empty() {
        return;
    }
    let centre = geom::scale(geom::add(k.min, k.max), 0.5);
    let area = (k.area * 100.0).round() / 100.0;
    t.explained *= (1.0 - k.area / plain.max(k.area)).max(0.0);
    t.program.leftovers.push(Leftover { region: t.gaps.len() as u32, kind: format!("knurl, {} teeth", k.teeth), area_mm2: area, faces: Vec::new(), centre: Some(centre.map(round6)) });
    t.gaps.push(Gap { faces: Vec::new(), area: k.area, kinds: vec!["knurl".to_string()], centre, min: k.min, max: k.max, why: Some(k.describe()) });
}

/// Adds the knurl `k` to `t`, its grooves `g` cut into the round outside: last, so that it can be
/// suppressed while the rest is edited. It follows that outside's own diameter and length where the
/// tree names them.
fn knurl_feature(t: &mut Tree, k: &crate::knurl::Knurl, g: &crate::knurl::Grooves) {
    if t.program.features.is_empty() {
        return;
    }
    let held = follow::knurled(&t.program, k, g);
    let params = &mut t.program.parameters;
    let (diameter, across) = held.diameter.unwrap_or_else(|| {
        let v = profile::typed(k.crest, 0.05);
        (add_param(params, "knurl_diameter".to_string(), v, "knurl.diameter", Unit::Mm), v)
    });
    let depth = add_param(params, "knurl_depth".to_string(), profile::typed(0.5 * (across - k.root), 0.05), "knurl.depth", Unit::Mm);
    let lead = add_param(params, "knurl_lead".to_string(), g.lead, "knurl.lead", Unit::Mm);
    // Drawn at the end that stays where it is when the length changes.
    let (end, dir) = if held.turned { (&g.ends[1], geom::scale(k.dir, -1.0)) } else { (&g.ends[0], k.dir) };
    let id = "Knurl 1".to_string();
    let op = Op::Knurl(program::Knurled {
        from: end.from.map(round6),
        dir,
        length: held.length.unwrap_or_else(|| Size::Number(round6(g.length))),
        groove: end.at,
        left_groove: end.left,
        teeth: k.teeth as u32,
        diameter: Size::Expr(diameter),
        depth: Size::Expr(depth),
        lead: Size::Expr(lead),
        hand: g.hand,
    });
    t.program.features.push(Feature { id: id.clone(), name: Some(id.clone()), after: Vec::new(), op, explains: None, confidence: 1.0 });
    t.kinds.push((id, "knurl"));
}

/// Adds `threads` to `t`, each cut into its cylinder.
fn thread_features(t: &mut Tree, threads: &[crate::thread::Thread]) {
    // A thread is cut into a body: none without one.
    let threads = if t.program.features.is_empty() { &[] } else { threads };
    for (k, th) in threads.iter().enumerate() {
        let id = format!("Thread {}", k + 1);
        let [first, last] = th.cut;
        let clearance = (th.clearance > 0.0).then(|| Size::Expr(add_param(&mut t.program.parameters, format!("thread_{}_clearance", k + 1), th.clearance, "thread.clearance", Unit::Mm)));
        let from = geom::add(th.origin, geom::scale(th.dir, first));
        let mid = geom::add(th.origin, geom::scale(th.dir, 0.5 * (th.start + th.end)));
        let (x, _) = geom::frame(th.dir);
        let groove = th.groove.map(|g| {
            // A little past its mouth, so that no edge lies on the wall it is cut from: by less
            // than half the crest between two turns.
            let lean = 0.5 * (g.mouth_width - g.root_width) / (g.mouth - g.root);
            let past = (0.1 * th.pitch).min(0.2 * (th.pitch - g.mouth_width) / lean.abs()) * (g.mouth - g.root).signum();
            let (root, mouth) = (0.5 * g.root_width, 0.5 * g.mouth_width + past * lean);
            let corners = [[g.root, -root], [g.mouth + past, -mouth], [g.mouth + past, mouth], [g.root, root]].map(|q| q.map(round6));
            let outline = (0..4).map(|k| Curve::Line([corners[k], corners[(k + 1) % 4]])).collect();
            let plane = Plane::Frame { origin: geom::add(th.origin, geom::scale(th.dir, g.first)).map(round6), x_dir: g.out, y_dir: th.dir };
            program::Groove { sketch: program::Sketch::new(plane, vec![outline]), turns: round6((g.last - g.first) / th.pitch) }
        });
        t.program.features.push(Feature {
            id: id.clone(),
            name: Some(id.clone()),
            after: Vec::new(),
            op: Op::Thread(program::Threaded {
                face: geom::add(mid, geom::scale(x, 0.5 * th.plain())).map(round6),
                from: from.map(round6),
                dir: geom::scale(th.dir, (last - first).signum()),
                length: round6((last - first).abs()),
                size: th.spec(),
                clearance,
                diameter: th.diameter,
                pitch: th.pitch,
                left: !th.right_hand,
                groove,
                start: th.out.map(|out| program::ThreadStart { out: out.map(round6), lead: th.pitch * f64::from(th.starts), clear: th.clear.map(round6), on_face: false }),
            }),
            explains: None,
            confidence: 1.0,
        });
        t.kinds.push((id, "thread"));
        // The thread names its cylinder's size (decision 9-p5e.1): a diameter of the thread's own
        // is no parameter. The thread can't follow it, 10% larger, to no ISO size.
        let names: Vec<String> = t.program.parameters.iter().filter(|p| p.name.contains("diameter") && (p.value - th.plain()).abs() <= 1e-6).map(|p| p.name.clone()).collect();
        for name in names {
            unname(&mut t.program, &name);
        }
    }
}

/// `program` without the parameter `name`: its value in each size that names it, and each sketch
/// dimension that names it left to auto-constrain.
fn unname(program: &mut Program, name: &str) {
    let Some(at) = program.parameters.iter().position(|p| p.name == name) else { return };
    let value = format!("{}", program.parameters.remove(at).value);
    for f in &mut program.features {
        for size in f.sizes_mut() {
            if let Size::Expr(e) = size {
                *e = program::rename(e, name, &value);
            }
        }
        let sketches: Vec<&mut program::Sketch> = match &mut f.op {
            Op::Extrude { sketch, .. } | Op::Revolve { sketch, .. } => vec![sketch],
            Op::Sweep(sw) => vec![&mut sw.sketch],
            Op::Loft(l) => l.sections.iter_mut().collect(),
            _ => Vec::new(),
        };
        for sk in sketches {
            sk.dimensions.retain(|d| !program::words(&d.name).contains(&name));
        }
    }
}

/// A point of `plane` in the world: `None` where its offset is a parameter.
fn world_of(plane: &program::Plane, q: profile::P2) -> Option<V3> {
    match plane {
        program::Plane::World { world, offset: Size::Number(o) } => {
            let (n, x, y) = world.axes();
            Some(geom::add(geom::scale(n, *o), geom::add(geom::scale(x, q[0]), geom::scale(y, q[1]))))
        }
        program::Plane::Moved { origin, x_dir, y_dir, offset: Size::Number(o) } => {
            let from = geom::add(*origin, geom::scale(geom::cross(*x_dir, *y_dir), *o));
            world_of(&program::Plane::Frame { origin: from, x_dir: *x_dir, y_dir: *y_dir }, q)
        }
        program::Plane::World { .. } | program::Plane::Moved { .. } => None,
        program::Plane::Frame { origin, x_dir, y_dir } => Some(geom::add(*origin, geom::add(geom::scale(*x_dir, q[0]), geom::scale(*y_dir, q[1])))),
    }
}

/// `plane` with its offset as a number: a parameter's by its value.
fn numbered(parameters: &[Parameter], plane: &program::Plane) -> program::Plane {
    let mut out = plane.clone();
    if let program::Plane::World { offset, .. } | program::Plane::Moved { offset, .. } = &mut out
        && let Size::Expr(e) = offset
        && let Ok(v) = crate::evaluate::expression(e, &parameters.iter().map(|p| (p.name.as_str(), p.value)).collect())
    {
        *offset = Size::Number(v);
    }
    out
}

/// A revolve's sizes a later cut is drawn from are no parameters (decision 9-p4c.1): a radius one
/// of the cut's arcs about the revolve's axis lies on, and a length whose line ends where the
/// cut's sketch plane, square to the axis, lies. The cut stays where it was drawn when the size
/// changes: golden end-cap-drain's L-grooves, drawn on its spigot, no longer reached the spigot
/// 10% larger, and the chamfer on the edge they split lost it. A sweep's section the same
/// ([`swept_from`]). A length keeps its name where the cut's plane goes with it ([`on_lengths`]).
pub(crate) fn cut_from(program: &mut Program) {
    let gone_with = on_lengths(program);
    let mut names: Vec<String> = Vec::new();
    for (k, f) in program.features.iter().enumerate() {
        if let Op::Sweep(sw) = &f.op
            && sw.operation != program::Operation::Cut
        {
            names.extend(swept_from(sw, &program.features[k + 1..]));
        }
        let Op::Revolve { sketch: rs, axis, .. } = &f.op else { continue };
        let off = |p: V3| {
            let q = geom::sub(p, axis.origin);
            let t = geom::dot(q, axis.dir);
            (geom::norm(geom::sub(q, geom::scale(axis.dir, t))), t)
        };
        // What the later cuts are drawn from: radii about the axis, and places along it.
        let (mut radii, mut places) = (Vec::new(), Vec::new());
        for (j, g) in program.features.iter().enumerate().skip(k + 1) {
            let Op::Extrude { sketch, operation: program::Operation::Cut, .. } = &g.op else { continue };
            // Where the cut is drawn, its plane's offset by its value when it is a parameter.
            let plane = &numbered(&program.parameters, &sketch.plane);
            if let Some(o) = world_of(plane, [0.0, 0.0])
                && let (Some(x), Some(y)) = (world_of(plane, [1.0, 0.0]), world_of(plane, [0.0, 1.0]))
                && geom::dot(geom::cross(geom::sub(x, o), geom::sub(y, o)), axis.dir).abs() > 1.0 - 1e-9
                && !gone_with.contains(&j)
            {
                places.push(off(o).1);
            }
            for (i, c) in sketch.loops.iter().flatten().enumerate() {
                // One drawn from the wall goes with it ([`follow::cuts_follow`]).
                if let program::Curve::Arc { center, radius, .. } | program::Curve::Circle { center, radius } = c
                    && !sketch.dimensions.iter().any(|d| d.curve == i && d.kind == DimensionKind::Radius)
                    && let Some(w) = world_of(plane, *center)
                    && off(w).0 <= 1e-6
                {
                    radii.push(*radius);
                }
            }
        }
        let curves: Vec<&program::Curve> = rs.loops.iter().flatten().collect();
        let value = |n: &str| program.parameters.iter().find(|p| p.name == n).map(|p| p.value);
        for d in &rs.dimensions {
            let Some(&n) = program::words(&d.name).first() else { continue };
            let Some(v) = value(n) else { continue };
            let on_radius = d.name.ends_with("/ 2") && radii.iter().any(|r| (r - v / 2.0).abs() <= 1e-4);
            let at_place = d.kind == DimensionKind::Length
                && curves.get(d.curve).is_some_and(|c| [c.start(), c.end()].iter().any(|&q| world_of(&rs.plane, q).is_some_and(|w| places.iter().any(|t| (t - off(w).1).abs() <= 1e-4))));
            if (on_radius || at_place) && !names.iter().any(|m| m == n) {
                names.push(n.to_string());
            }
        }
    }
    for n in names {
        unname(program, &n);
    }
}

/// Puts what starts at the end of a turned base on that end (#131 part 6): a cut's world plane, or a
/// hole's, is as far from the origin as the length of the base that runs from the origin to it. A
/// screw's hexagon socket then goes with the top of its head, and the head's height is a size to
/// change. Gives the features moved so.
fn on_lengths(program: &mut Program) -> Vec<usize> {
    // Each length from the origin: along which axis, to where, and its name.
    let Some((Feature { op: Op::Revolve { sketch, axis, angle: None, .. }, .. }, rest)) = program.features.split_first_mut() else { return Vec::new() };
    let curves: Vec<&program::Curve> = sketch.loops.iter().flatten().collect();
    let value = |n: &str| program.parameters.iter().find(|p| p.name == n).map(|p| p.value);
    let mut lengths: Vec<(f64, &str)> = Vec::new();
    for d in sketch.dimensions.iter().filter(|d| d.kind == DimensionKind::Length) {
        let (Some(c), Some(v)) = (curves.get(d.curve), value(&d.name)) else { continue };
        let (Some(a), Some(b)) = (world_of(&sketch.plane, c.start()), world_of(&sketch.plane, c.end())) else { continue };
        let (a, b) = (geom::dot(a, axis.dir), geom::dot(b, axis.dir));
        let (from, to) = if a.abs() < b.abs() { (a, b) } else { (b, a) };
        if from.abs() <= 1e-6 && (to.abs() - v).abs() <= 1e-4 {
            lengths.push((to, &d.name));
        }
    }
    // The size that puts a plane with normal `n` at `v`.
    let at = |n: V3, v: f64| {
        let along = geom::dot(n, axis.dir);
        let (to, name) = lengths.iter().find(|(to, _)| along.abs() > 1.0 - 1e-9 && (to * along - v).abs() <= 1e-4)?;
        Some(Size::Expr(if to * along > 0.0 { (*name).to_string() } else { format!("-{name}") }))
    };
    let mut moved = Vec::new();
    for (k, f) in rest.iter_mut().enumerate() {
        let plane = match &mut f.op {
            Op::Extrude { sketch, operation: program::Operation::Cut, .. } => &mut sketch.plane,
            Op::Hole(h) if h.plane.is_none() && (h.at.len() == 1 || h.pattern.is_some()) => {
                let Some(d) = h.direction else { continue };
                let Some(w) = [WorldPlane::XY, WorldPlane::XZ, WorldPlane::YZ].into_iter().find(|w| geom::dot(w.axes().0, d).abs() > 1.0 - 1e-9) else { continue };
                let v = geom::dot(h.at[0], w.axes().0);
                if h.at.iter().all(|p| (geom::dot(*p, w.axes().0) - v).abs() <= 1e-4)
                    && let Some(offset) = at(w.axes().0, v)
                {
                    h.plane = Some(Plane::World { world: w, offset });
                    moved.push(k + 1);
                }
                continue;
            }
            _ => continue,
        };
        if let Plane::World { world, offset } = plane
            && let Size::Number(v) = offset
            && let Some(by) = at(world.axes().0, *v)
        {
            *offset = by;
            moved.push(k + 1);
        }
    }
    moved
}

/// A round branch starts from the axis of the turned base it stands on, as a designer draws it and
/// as a branch read as a revolve does (decisions 236 and 9-p2f.1). Its walls end on a curve where
/// it leaves the base, so the STL doesn't show where it starts. An end just inside the base's
/// surface is no wall there, but the base's shell offsets it like one, and leaves material behind.
/// One drawn from its outer end inwards is turned round to start there too: which way a branch is
/// drawn depends on the mesh (decision 129-p19.1). Whether any branch was moved.
fn from_the_axis(program: &mut Program) -> bool {
    let Some(Feature { op: Op::Revolve { axis, angle: None, .. }, .. }) = program.features.first() else { return false };
    let axis = axis.clone();
    // The sizes used once: another feature drawn from a branch's length would move with it.
    let mut uses: HashMap<String, usize> = HashMap::new();
    for f in &mut program.features {
        for size in f.sizes_mut() {
            if let Size::Expr(e) = size {
                for w in program::words(e) {
                    *uses.entry(w.to_string()).or_default() += 1;
                }
            }
        }
    }
    let mut moved = false;
    for f in &mut program.features[1..] {
        let Op::Extrude { sketch, extent, operation: Operation::Join } = &mut f.op else { continue };
        let [lp] = sketch.loops.as_mut_slice() else { continue };
        let [Curve::Circle { center, .. }] = lp.as_mut_slice() else { continue };
        let program::Plane::Frame { origin, x_dir, y_dir } = &mut sketch.plane else { continue };
        if sketch.face.is_some() || extent.direction != ExtentDirection::Positive || extent.distance2.is_some() || extent.through_all2 || extent.taper.is_some() {
            continue;
        }
        let out = geom::cross(*x_dir, *y_dir);
        let along = geom::dot(out, axis.dir);
        if along.abs() >= BRANCH_COS {
            continue;
        }
        let from = geom::add(*origin, geom::add(geom::scale(*x_dir, center[0]), geom::scale(*y_dir, center[1])));
        // Where the branch's own axis passes nearest the base's: they have to meet there.
        let w = geom::sub(axis.origin, from);
        let root = (geom::dot(w, out) - geom::dot(w, axis.dir) * along) / (1.0 - along * along);
        let at = geom::sub(geom::add(from, geom::scale(out, root)), axis.origin);
        let apart = geom::norm(geom::sub(at, geom::scale(axis.dir, geom::dot(at, axis.dir))));
        if apart > 0.01 {
            continue;
        }
        let length = match &mut extent.distance {
            Some(Size::Number(v)) => v,
            Some(Size::Expr(e)) if uses.get(e.as_str()) == Some(&1) => match program.parameters.iter_mut().find(|p| p.name == *e) {
                Some(p) => &mut p.value,
                None => continue,
            },
            _ => continue,
        };
        // Its outer end stays where it is.
        if root < -1e-3 {
            let whole = profile::snap(*length - root, 0.01);
            *origin = geom::add(*origin, geom::scale(out, *length - whole)).map(round6);
            *length = whole;
        } else if root > *length + 1e-3 {
            // Drawn from that end, and short of the axis.
            let whole = profile::snap(root, 0.01);
            *origin = geom::add(*origin, geom::scale(out, whole)).map(round6);
            *y_dir = geom::scale(*y_dir, -1.0);
            center[1] = -center[1];
            *length = whole;
        } else {
            continue;
        }
        moved = true;
    }
    moved
}

/// A join's end on a turned wall follows that wall's size (decision 9-p1.4): an arc of its sketch
/// about an earlier revolve's axis, on a radius the revolve's dimensions give, is dimensioned by
/// them (`base_diameter / 2 - base_wall`). Its other arcs about that axis are held where they are.
/// A join that runs out from that axis to the middle of the wall goes as far as the wall's sizes
/// say, in place of a length of its own. Golden funnel-spoked's spokes no longer reached the spout
/// 10% wider.
fn ends_follow(program: &mut Program) {
    let values: HashMap<&str, f64> = program.parameters.iter().map(|p| (p.name.as_str(), p.value)).collect();
    let value = |e: &str| crate::evaluate::expression(e, &values).ok();
    // Each radius a revolve's dimensions give: its axis, value and expression.
    let walls: Vec<Vec<(V3, V3, f64, String)>> = program.features.iter().map(|f| follow::turned_walls(f, &value)).collect();
    // And those of an extruded circle, for what is drawn about the origin of its own sketch.
    let round: Vec<Vec<(V3, V3, f64, String)>> = program.features.iter().map(|f| follow::round_walls(f, &value)).collect();
    // Joins out to the middle of a wall: their length's parameter, and what it is instead.
    let mut lengths: Vec<(usize, String, String)> = Vec::new();
    for (k, f) in program.features.iter().enumerate() {
        let Op::Extrude { sketch, extent, operation: Operation::Join } = &f.op else { continue };
        let (Some(Size::Expr(length)), None, Some(o), Some(x), Some(y)) =
            (&extent.distance, &extent.distance2, world_of(&sketch.plane, [0.0, 0.0]), world_of(&sketch.plane, [1.0, 0.0]), world_of(&sketch.plane, [0.0, 1.0]))
        else {
            continue;
        };
        let Some(v) = value(length).filter(|_| program.parameters.iter().any(|p| p.name == *length)) else { continue };
        let way = if extent.direction == ExtentDirection::Negative { -1.0 } else { 1.0 };
        let out = geom::scale(geom::cross(geom::sub(x, o), geom::sub(y, o)), way);
        for own in &walls[..k] {
            let Some((origin, dir, ..)) = own.first() else { continue };
            // How far from the axis it is drawn, and how far it goes.
            let from = geom::dot(geom::sub(o, *origin), out);
            if geom::dot(*dir, out).abs() > 1e-6 || from < 0.0 {
                continue;
            }
            let mut radii: Vec<&(V3, V3, f64, String)> = own.iter().collect();
            radii.sort_by(|a, b| a.2.total_cmp(&b.2));
            if let Some(w) = radii.windows(2).find(|w| w[1].2 - w[0].2 > 1e-3 && (0.5 * (w[0].2 + w[1].2) - from - v).abs() <= 0.1 * (w[1].2 - w[0].2)) {
                let less = if from > 1e-9 { format!(" - {}", round6(from)) } else { String::new() };
                lengths.push((k, length.clone(), format!("({} + {}) / 2{less}", w[0].3, w[1].3)));
                break;
            }
        }
    }
    for (k, f) in program.features.iter_mut().enumerate() {
        let Op::Extrude { sketch, operation: Operation::Join, .. } = &mut f.op else { continue };
        // Its arcs about each axis: the curve, its radius and the size that gives it.
        let arcs: Vec<(usize, f64, V3, bool)> = sketch
            .loops
            .iter()
            .flatten()
            .enumerate()
            .filter_map(|(i, c)| if let Curve::Arc { center, radius, .. } = c { Some((i, *radius, world_of(&sketch.plane, *center)?, center[0].hypot(center[1]) <= 1e-6)) } else { None })
            .filter(|a| !sketch.dimensions.iter().any(|d| d.curve == a.0))
            .collect();
        let sized = |a: &(usize, f64, V3, bool)| walls[..k].iter().flatten().chain(round[..k].iter().flatten().filter(|_| a.3)).find(|w| same_axis(w.0, w.1, a.2, w.1) && (w.2 - a.1).abs() <= 1e-4).map(|w| w.3.clone());
        let named: Vec<Option<String>> = arcs.iter().map(sized).collect();
        if named.iter().all(Option::is_none) {
            continue;
        }
        for (a, n) in arcs.iter().zip(named) {
            sketch.dimensions.push(Dimension { name: n.unwrap_or_else(|| format!("{}", round6(a.1))), kind: DimensionKind::Radius, curve: a.0, to: None, along: None });
        }
    }
    for (k, length, by) in lengths {
        unname(program, &length);
        if let Op::Extrude { extent, .. } = &mut program.features[k].op {
            extent.distance = Some(Size::Expr(by));
        }
    }
}

/// The sizes of a sweep's section that `later` cuts are drawn from (decision 9-p8c.1): a circle one
/// of a cut's arcs lies on, centred on a leg's line or on the line out of a bend's end. A bore
/// drawn by its tube's wall gives up the wall, and stays where it is; an outside gives up both.
fn swept_from(sw: &program::Swept, later: &[Feature]) -> Vec<String> {
    let axes = follow::leg_axes(sw);
    let on_axis = |p: V3| {
        axes.iter().any(|(o, d)| {
            let q = geom::sub(p, *o);
            geom::norm(geom::sub(q, geom::scale(*d, geom::dot(q, *d)))) <= 1e-4
        })
    };
    let mut radii: Vec<f64> = Vec::new();
    for g in later {
        let Op::Extrude { sketch, operation: Operation::Cut, .. } = &g.op else { continue };
        for c in sketch.loops.iter().flatten() {
            if let Curve::Arc { center, radius, .. } | Curve::Circle { center, radius } = c
                && world_of(&sketch.plane, *center).is_some_and(on_axis)
            {
                radii.push(*radius);
            }
        }
    }
    let circles: Vec<&Curve> = sw.sketch.loops.iter().flatten().collect();
    let mut names: Vec<String> = Vec::new();
    for d in &sw.sketch.dimensions {
        let Some(Curve::Circle { radius, .. }) = circles.get(d.curve) else { continue };
        if !radii.iter().any(|r| (r - radius).abs() <= 1e-4) {
            continue;
        }
        let words = program::words(&d.name);
        let Some(&own) = words.last() else { continue };
        // Every size drawn from this one goes with it.
        let with = sw.sketch.dimensions.iter().filter(|e| program::words(&e.name).contains(&own)).flat_map(|e| program::words(&e.name)).filter(|w| *w == own || words.len() == 1);
        for n in std::iter::once(own).chain(with) {
            if !names.iter().any(|m| m == n) {
                names.push(n.to_string());
            }
        }
    }
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clean_up_never_takes_a_tree_the_tester_cannot_see() {
        // A plate, a block it lacks, and a round far larger than the plate: every point is hidden,
        // with the block or without it (decision 9-p22.4).
        use crate::program::{Curve, Extent, Fillet, Sketch, WorldPlane};
        let mesh = crate::mesh::Mesh::weld(&crate::mesh::tests::box_soup([0.0; 3], [40.0, 20.0, 5.0]), 1e-9);
        let read = Reading::new(&mesh, 0.05, u64::MAX);
        let mut tree = read.tree(None, "Plate", &[]).0;
        assert_eq!(tree.program.features.len(), 1);
        let c = [[0.0, 0.0], [9.0, 0.0], [9.0, 9.0], [0.0, 9.0]];
        let sketch = Sketch::new(Plane::World { world: WorldPlane::XY, offset: 5.0.into() }, vec![(0..4).map(|k| Curve::Line([c[k], c[(k + 1) % 4]])).collect()]);
        let add = |id: &str, op: Op| Feature { id: id.into(), name: None, after: Vec::new(), op, explains: None, confidence: 1.0 };
        tree.program.features.push(add("Block", Op::Extrude { sketch, extent: Extent { distance: Some(9.0.into()), ..Default::default() }, operation: Operation::Join }));
        tree.program.features.push(add("Round", Op::Fillet(Fillet::new(vec![EdgeRef::SharpEdge([[40.0, 20.0, 0.0], [40.0, 20.0, 5.0]])], 90.0.into()))));
        let model = crate::faces::faces_within(&mesh, u64::MAX);
        let blends = crate::blends::blends(&mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let part = Part::new(&mesh, &model, &sharp, &blends, 0.05);
        let pts = crate::sample::points(&mesh, 0.05, 300, 300, 1.5e8);
        let (tree, off) = clean_up(&part, tree, f64::INFINITY, &pts, 4000.0, 2200.0, &mut crate::evaluate::Prefixes::default());
        assert!(off.is_infinite() && tree.program.features.len() == 3, "{off} {:?}", tree.kinds);
    }

    /// Decision 8-p1.1: a cube is as good an extrude along any axis, and is drawn on the ground,
    /// whichever of its faces the STL lists first.
    #[test]
    fn a_cube_is_drawn_on_the_ground() {
        let soup = crate::mesh::tests::box_soup([5.0, 0.0, 2.0], [35.0, 30.0, 32.0]);
        for first in (0..soup.triangles.len()).step_by(2) {
            let mut turned = soup.clone();
            turned.triangles.rotate_left(first);
            let mesh = crate::mesh::Mesh::weld(&turned, 1e-9);
            let t = Reading::new(&mesh, 0.05, u64::MAX).tree(Some(search::WORK), "Cube", &[]).0;
            let [Feature { op: Op::Extrude { sketch, .. }, .. }] = t.program.features.as_slice() else { panic!("{:?}", t.program.features) };
            let n = match &sketch.plane {
                Plane::World { world, .. } => world.axes().0,
                Plane::Frame { x_dir, y_dir, .. } | Plane::Moved { x_dir, y_dir, .. } => geom::cross(*x_dir, *y_dir),
            };
            assert!(n[2].abs() > 1.0 - 1e-9, "listed from triangle {first}: drawn square to {n:?}");
        }
    }

    /// A tube (radii 27.5 and 30) bent a quarter turn about the line through [60, 0, 0] along Z,
    /// from the XY plane's side of it, with flat ends: an elbow's bend alone.
    fn bent_tube() -> crate::mesh::Mesh {
        elbow(false, 1)
    }

    /// [`bent_tube`], with a `spigot` on its end at y 0: 27.3 outside and 24.8 inside, down to
    /// y -16.7, flaring at 45 degrees to the tube's 30.
    /// `fine` times as many facets each way as a coarse STL has.
    fn elbow(spigot: bool, fine: usize) -> crate::mesh::Mesh {
        let (nb, nt) = (24 * fine, 48 * fine);
        let at = |r: f64, i: usize, j: usize| {
            // `i` along the bend (0 to a quarter turn), `j` round the tube.
            let a = std::f64::consts::FRAC_PI_2 * i as f64 / nb as f64;
            let t = std::f64::consts::TAU * j as f64 / nt as f64;
            let rho = 60.0 + r * t.cos();
            [60.0 - rho * a.cos(), rho * a.sin(), r * t.sin()]
        };
        let mut soup = crate::stl::Soup::default();
        // Each triangle facing out of the material, along `out`.
        let mut push = |t: [V3; 3], out: V3| {
            let n = geom::cross(geom::sub(t[1], t[0]), geom::sub(t[2], t[0]));
            soup.triangles.push(if geom::dot(n, out) >= 0.0 { t } else { [t[0], t[2], t[1]] });
        };
        let mid = |t: &[V3; 3]| geom::scale(geom::add(t[0], geom::add(t[1], t[2])), 1.0 / 3.0);
        for i in 0..nb {
            // The tube's centre line here.
            let a = std::f64::consts::FRAC_PI_2 * (i as f64 + 0.5) / nb as f64;
            let centre = [60.0 - 60.0 * a.cos(), 60.0 * a.sin(), 0.0];
            for j in 0..nt {
                let k = (j + 1) % nt;
                for (r, sign) in [(30.0, 1.0), (27.5, -1.0)] {
                    for t in [[at(r, i, j), at(r, i + 1, j), at(r, i + 1, k)], [at(r, i, j), at(r, i + 1, k), at(r, i, k)]] {
                        let out = geom::scale(geom::sub(mid(&t), centre), sign);
                        push(t, out);
                    }
                }
            }
        }
        // The ends face back along the bend at its start and on along it at its end.
        for (i, out) in [(0, [0.0, -1.0, 0.0]), (nb, [1.0, 0.0, 0.0])].into_iter().skip(usize::from(spigot)) {
            for j in 0..nt {
                let k = (j + 1) % nt;
                push([at(27.5, i, j), at(30.0, i, j), at(30.0, i, k)], out);
                push([at(27.5, i, j), at(30.0, i, k), at(27.5, i, k)], out);
            }
        }
        // The spigot, by (radius, y), each strip with the way it faces: out from the axis, along y.
        let rings = [(30.0, 0.0), (27.3, -2.7), (27.3, -16.7), (24.8, -16.7), (24.8, 0.0), (27.5, 0.0)];
        let faces = [(1.0, -1.0), (1.0, 0.0), (0.0, -1.0), (-1.0, 0.0), (0.0, 1.0)];
        for (w, (f, y)) in rings.windows(2).zip(faces).filter(|_| spigot) {
            for j in 0..nt {
                let ring = |(r, y): (f64, f64), j: usize| geom::add(at(r, 0, j % nt), [0.0, y, 0.0]);
                let round = ring((1.0, 0.0), j);
                let out = [f * round[0], y, f * round[2]];
                push([ring(w[0], j), ring(w[1], j), ring(w[1], j + 1)], out);
                push([ring(w[0], j), ring(w[1], j + 1), ring(w[0], j + 1)], out);
            }
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    /// A bayonet ring about Z: a tube (radii 10 and 12, height 10) with three teeth (radius 12 to
    /// 14, height 0 to 4), each 90° wide, from 0°, 120° and 240°: slots 30° wide between them.
    fn bayonet() -> crate::mesh::Mesh {
        let n = 120;
        let step = std::f64::consts::TAU / n as f64;
        let at = |r: f64, i: usize, z: f64| [r * (step * i as f64).cos(), r * (step * i as f64).sin(), z];
        let tooth = |i: usize| (i % 40) < 30;
        let mut soup = crate::stl::Soup::default();
        let mut push = |t: [V3; 3], out: V3| {
            let nrm = geom::cross(geom::sub(t[1], t[0]), geom::sub(t[2], t[0]));
            soup.triangles.push(if geom::dot(nrm, out) >= 0.0 { t } else { [t[0], t[2], t[1]] });
        };
        // A quad between angles i and i + 1 of corners (r0, z0) and (r1, z1) in (radius, height).
        let mut quad = |i: usize, a: [f64; 2], b: [f64; 2], out: &dyn Fn(f64) -> V3| {
            let j = i + 1;
            let mid = step * (i as f64 + 0.5);
            let o = out(mid);
            push([at(a[0], i, a[1]), at(b[0], i, b[1]), at(b[0], j, b[1])], o);
            push([at(a[0], i, a[1]), at(b[0], j, b[1]), at(a[0], j, a[1])], o);
        };
        let radial = |t: f64| [t.cos(), t.sin(), 0.0];
        for i in 0..n {
            quad(i, [10.0, 0.0], [10.0, 10.0], &|t| geom::scale(radial(t), -1.0));
            quad(i, [10.0, 10.0], [12.0, 10.0], &|_| [0.0, 0.0, 1.0]);
            quad(i, [10.0, 0.0], [12.0, 0.0], &|_| [0.0, 0.0, -1.0]);
            quad(i, [12.0, 4.0], [12.0, 10.0], &radial);
            if tooth(i) {
                quad(i, [12.0, 0.0], [14.0, 0.0], &|_| [0.0, 0.0, -1.0]);
                quad(i, [14.0, 0.0], [14.0, 4.0], &radial);
                quad(i, [12.0, 4.0], [14.0, 4.0], &|_| [0.0, 0.0, 1.0]);
            } else {
                quad(i, [12.0, 0.0], [12.0, 4.0], &radial);
            }
        }
        // The teeth's sides: planes through the axis where a tooth starts or ends.
        for i in 0..n {
            let (was, is) = (tooth((i + n - 1) % n), tooth(i));
            if was == is {
                continue;
            }
            let t = step * i as f64;
            let out = if is { [t.sin(), -t.cos(), 0.0] } else { [-t.sin(), t.cos(), 0.0] };
            push([at(12.0, i, 0.0), at(14.0, i, 0.0), at(14.0, i, 4.0)], out);
            push([at(12.0, i, 0.0), at(14.0, i, 4.0), at(12.0, i, 4.0)], out);
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_bayonets_slots_are_cuts_of_its_tooth_between_its_lugs() {
        let mesh = bayonet();
        let (tree, _, cands) = tree_and_candidates(&mesh, 0.05, u64::MAX, "Bayonet");
        // Three cuts of the tooth, each over a slot's 30°.
        let slots: Vec<&crate::recognise::revolve::RevolveShape> = cands
            .iter()
            .filter_map(|c| match &c.shape {
                Shape::Revolve(r) if !r.adds && r.angle.is_some() => Some(r),
                _ => None,
            })
            .collect();
        assert_eq!(slots.len(), 3, "{slots:?}");
        for r in &slots {
            assert!((r.angle.unwrap_or(0.0) - 30.0).abs() < 0.05, "{:?}", r.angle);
            let mut pts: Vec<[f64; 2]> = r.loops[0].segs.iter().map(|s| s.start().map(|v| (v * 1e3).round() / 1e3)).collect();
            pts.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
            assert_eq!(pts, vec![[12.0, 0.0], [12.0, 4.0], [14.0, 0.0], [14.0, 4.0]]);
        }
        // The tree: the tube with its teeth turned all the way round, and the slots cut, fits.
        let (c, _) = crate::evaluate::score(&tree.program, &mesh, 0.05).expect("a score");
        assert!(c.surface_share.max(c.volume_share) <= 1e-3, "{c:?} {:?}", tree.program.features.iter().map(|f| &f.id).collect::<Vec<_>>());
    }

    #[test]
    fn a_bent_tube_is_proposed_as_its_ring_revolved_part_of_a_turn() {
        let (_, _, cands) = tree_and_candidates(&bent_tube(), 0.05, u64::MAX, "Elbow");
        let bend = cands.iter().find_map(|c| match &c.shape {
            Shape::Revolve(r) if r.angle.is_some() => Some(r),
            _ => None,
        });
        let r = bend.expect("a bend");
        assert!((r.angle.unwrap_or(0.0) - 90.0).abs() < 0.5, "{:?}", r.angle);
        assert!(geom::dot(r.dir, [0.0, 0.0, 1.0]).abs() > 1.0 - 1e-6, "{:?}", r.dir);
        // The ring: two circles 60 out from the axis, the tube's outside and its bore.
        let mut radii: Vec<f64> = r.loops.iter().filter_map(|l| match l.segs.as_slice() {
            [Seg::Circle { c, r }] if (c[0] - 60.0).abs() < 0.05 => Some(*r),
            _ => None,
        }).collect();
        radii.sort_by(f64::total_cmp);
        assert_eq!(radii.len(), 2, "{:?}", r.loops);
        assert!((radii[0] - 27.5).abs() < 0.05 && (radii[1] - 30.0).abs() < 0.05, "{radii:?}");
    }

    /// A frame (x 0 to 40, y -5 to 25, z 0 to 10) open over x 10 to 30, the opening's sides
    /// slanting from y 0 and 20 at x 10 to y 2 and 22 at x 30, with a bar across it along x,
    /// flush with the frame's bottom: 8 wide there (y 6 to 14) and 4 wide on top at z 2, its long
    /// sides leaning 45°. Faces split on one grid, so they share their corners.
    fn drafted_bar() -> crate::mesh::Mesh {
        let xs = [0.0, 10.0, 30.0, 40.0];
        // The grid's lines along x: y at `x`.
        let ys = |k: usize, x: f64| {
            let s = (0.1 * (x - 10.0)).clamp(0.0, 2.0);
            [-5.0, s, 6.0, 14.0, 20.0 + s, 25.0][k]
        };
        // Triangles, each with the way out of the material.
        let mut tris: Vec<([V3; 3], V3)> = Vec::new();
        fn quad(tris: &mut Vec<([V3; 3], V3)>, a: V3, b: V3, c: V3, d: V3, out: V3) {
            tris.push(([a, b, c], out));
            tris.push(([a, c, d], out));
        }
        let opening = |i: usize, j: usize| i == 1 && (1..=3).contains(&j);
        for i in 0..3 {
            let (x0, x1) = (xs[i], xs[i + 1]);
            for j in 0..5 {
                let c = |x: f64, k: usize, z: f64| [x, ys(k, x), z];
                if !opening(i, j) {
                    quad(&mut tris, c(x0, j, 10.0), c(x1, j, 10.0), c(x1, j + 1, 10.0), c(x0, j + 1, 10.0), [0.0, 0.0, 1.0]);
                }
                // The bottom has the bar's foot in the opening's middle.
                if !opening(i, j) || j == 2 {
                    quad(&mut tris, c(x0, j, 0.0), c(x1, j, 0.0), c(x1, j + 1, 0.0), c(x0, j + 1, 0.0), [0.0, 0.0, -1.0]);
                }
            }
            for (k, out) in [(0, -1.0), (5, 1.0)] {
                quad(&mut tris, [x0, ys(k, x0), 0.0], [x1, ys(k, x1), 0.0], [x1, ys(k, x1), 10.0], [x0, ys(k, x0), 10.0], [0.0, out, 0.0]);
            }
        }
        // The outside's ends, and the opening's slanted sides.
        for j in 0..5 {
            for (x, out) in [(0.0, -1.0), (40.0, 1.0)] {
                quad(&mut tris, [x, ys(j, x), 0.0], [x, ys(j + 1, x), 0.0], [x, ys(j + 1, x), 10.0], [x, ys(j, x), 10.0], [out, 0.0, 0.0]);
            }
        }
        for (k, out) in [(1, 1.0), (4, -1.0)] {
            quad(&mut tris, [10.0, ys(k, 10.0), 0.0], [30.0, ys(k, 30.0), 0.0], [30.0, ys(k, 30.0), 10.0], [10.0, ys(k, 10.0), 10.0], [-0.1 * out, out, 0.0]);
        }
        // The opening's ends, round the bar's ends.
        for (x, out) in [(10.0, 1.0), (30.0, -1.0)] {
            let at = |(y, z): (f64, f64)| [x, y, z];
            let n = [out, 0.0, 0.0];
            let (lo, hi) = (ys(1, x), ys(4, x));
            quad(&mut tris, at((lo, 0.0)), at((6.0, 0.0)), at((6.0, 10.0)), at((lo, 10.0)), n);
            quad(&mut tris, at((14.0, 0.0)), at((hi, 0.0)), at((hi, 10.0)), at((14.0, 10.0)), n);
            for t in [[(6.0, 0.0), (8.0, 2.0), (6.0, 10.0)], [(8.0, 2.0), (14.0, 10.0), (6.0, 10.0)], [(8.0, 2.0), (12.0, 2.0), (14.0, 10.0)], [(12.0, 2.0), (14.0, 0.0), (14.0, 10.0)]] {
                tris.push((t.map(at), n));
            }
        }
        quad(&mut tris, [10.0, 8.0, 2.0], [30.0, 8.0, 2.0], [30.0, 12.0, 2.0], [10.0, 12.0, 2.0], [0.0, 0.0, 1.0]);
        quad(&mut tris, [10.0, 6.0, 0.0], [30.0, 6.0, 0.0], [30.0, 8.0, 2.0], [10.0, 8.0, 2.0], [0.0, -1.0, 1.0]);
        quad(&mut tris, [10.0, 14.0, 0.0], [30.0, 14.0, 0.0], [30.0, 12.0, 2.0], [10.0, 12.0, 2.0], [0.0, 1.0, 1.0]);
        let mut soup = crate::stl::Soup::default();
        for (t, out) in tris {
            let n = geom::cross(geom::sub(t[1], t[0]), geom::sub(t[2], t[0]));
            soup.triangles.push(if geom::dot(n, out) >= 0.0 { t } else { [t[0], t[2], t[1]] });
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_bar_with_steep_sides_between_walls_is_an_extrude_and_a_draft() {
        let (tree, _, cands) = tree_and_candidates(&drafted_bar(), 0.05, u64::MAX, "Bar");
        let bar = cands.iter().find_map(|c| match &c.shape {
            Shape::Prism(p) if p.draft.is_some() => Some(p),
            _ => None,
        });
        let p = bar.expect("a drafted bar");
        let d = p.draft.as_ref().expect("its draft");
        // Drawn at its foot, 8 wide and 20 long, straight up 2, then its sides drafted 45°.
        assert!((d.angle - 45.0).abs() < 0.01 && p.taper == 0.0, "{} {}", d.angle, p.taper);
        assert!(p.adds && p.sketch.abs() < 1e-6 && p.to.is_some_and(|t| (t - 2.0).abs() < 1e-6), "{} {:?}", p.sketch, p.to);
        assert!((p.outer.area() - 160.0).abs() < 1e-3, "{}", p.outer.area());
        assert_eq!(d.faces.len(), 2);
        assert!(geom::dot(d.pull, [0.0, 0.0, 1.0]) > 1.0 - 1e-9 && d.origin[2].abs() < 1e-6, "{d:?}");
        // On the walls as the extrude makes them, before the draft: y 6 and 14.
        for q in &d.faces {
            assert!((q[1] - 6.0).abs() < 1e-6 || (q[1] - 14.0).abs() < 1e-6, "{q:?}");
        }
        // In the tree: the extrude, then its Draft.
        let ids: Vec<&str> = tree.program.features.iter().map(|f| f.id.as_str()).collect();
        let k = tree.program.features.iter().position(|f| matches!(&f.op, Op::Draft(_))).unwrap_or_else(|| panic!("no draft: {ids:?}"));
        assert!(k > 0 && matches!(&tree.program.features[k - 1].op, Op::Extrude { operation: Operation::Join, .. }), "{ids:?}");
    }

    #[test]
    fn a_flat_is_made_by_a_turned_ring_and_a_drafted_foot_together() {
        // About Y: a ring of radius 12 to 14.5 from y 10 to 20, and a drafted spoke's foot at y 10
        // from x 5 to 12, 6 wide.
        let rect = |p: [[f64; 2]; 4]| Loop { segs: (0..4).map(|k| Seg::Line { a: p[k], b: p[(k + 1) % 4] }).collect() };
        let ring = Shape::Revolve(crate::recognise::revolve::RevolveShape {
            plane: Plane::World { world: WorldPlane::XY, offset: Size::Number(0.0) },
            x: [1.0, 0.0, 0.0],
            y: [0.0, 1.0, 0.0],
            loops: vec![rect([[12.0, 10.0], [14.5, 10.0], [14.5, 20.0], [12.0, 20.0]])],
            origin: [0.0; 3],
            dir: [0.0, 1.0, 0.0],
            up: true,
            angle: None,
            adds: true,
            radial: [1.0, 0.0, 0.0],
            branch: false,
            opening: None,
        });
        let up = [0.0, 1.0, 0.0];
        let frame = crate::recognise::Frame::along(up);
        let corner = |x: f64, z: f64| frame.to2([x, 0.0, z]);
        let draft = Some(crate::recognise::Draft { angle: 45.0, faces: Vec::new(), origin: [0.0, 10.0, 0.0], pull: up });
        let foot = crate::recognise::Prism {
            frame,
            outer: rect([corner(5.0, -3.0), corner(12.0, -3.0), corner(12.0, 3.0), corner(5.0, 3.0)]),
            islands: Vec::new(),
            sketch: 10.0,
            to: Some(12.0),
            towards: 1.0,
            adds: true,
            face_point: None,
            taper: 0.0,
            draft,
        };
        let spoke = Shape::Prism(foot);
        let at = |s: &Shape, q: V3| flat_at(s, up, q, 1e-3);
        // The ring, at any turn: its two flat ends, not its walls or what is between them.
        assert!(at(&ring, [13.0, 10.0, 0.0]) && at(&ring, [0.0, 20.0, -13.0]));
        assert!(!at(&ring, [13.0, 15.0, 0.0]) && !at(&ring, [8.0, 10.0, 0.0]) && !at(&ring, [12.0, 15.0, 0.0]));
        // The spoke: its foot, not its top, which its draft makes narrower.
        assert!(at(&spoke, [8.0, 10.0, 2.9]) && !at(&spoke, [8.0, 10.0, 3.1]) && !at(&spoke, [8.0, 12.0, 2.9]));
        // Run along its length instead, from x 5: its flat side at y 10, between its ends.
        let side = crate::recognise::Frame::along([1.0, 0.0, 0.0]);
        let c = |y: f64, z: f64| side.to2([0.0, y, z]);
        let Shape::Prism(foot) = &spoke else { panic!() };
        let bar = Shape::Prism(crate::recognise::Prism { frame: side, outer: rect([c(10.0, -3.0), c(12.0, -1.0), c(12.0, 1.0), c(10.0, 3.0)]), sketch: 5.0, to: Some(13.0), draft: None, ..foot.clone() });
        assert!(at(&bar, [8.0, 10.0, 2.9]) && at(&bar, [8.0, 12.0, 0.9]) && !at(&bar, [8.0, 12.0, 1.1]));
        assert!(!at(&bar, [4.0, 10.0, 0.0]) && !at(&bar, [8.0, 11.0, 2.0]));
        // The ring draws a face that lies along one line of its profile, not one across a corner.
        let round = |r: f64, y: f64| [0.0, 90.0, 200.0].map(|a: f64| [r * a.to_radians().cos(), y, r * a.to_radians().sin()]);
        let band = |p: [V3; 3], q: [V3; 3]| p.into_iter().chain(q).collect::<Vec<V3>>();
        assert!(draws(&ring, &band(round(14.5, 12.0), round(14.5, 18.0)), 1e-3) && !draws(&ring, &band(round(14.5, 19.0), round(13.5, 20.0)), 1e-3));
        assert!(!draws(&bar, &round(14.5, 12.0), 1e-3) && !draws(&ring, &[], 1e-3));
        // Another way round, neither has an end.
        assert!(!flat_at(&ring, [1.0, 0.0, 0.0], [13.0, 10.0, 0.0], 1e-3));
    }

    /// A box from `x` to `y` to `z`, extruded along z: added, or cut out.
    fn block(x: [f64; 2], y: [f64; 2], z: [f64; 2], adds: bool) -> Candidate {
        let frame = crate::recognise::Frame::along([0.0, 0.0, 1.0]);
        let q = [[x[0], y[0]], [x[1], y[0]], [x[1], y[1]], [x[0], y[1]]].map(|p| frame.to2([p[0], p[1], 0.0]));
        let outer = Loop { segs: (0..4).map(|k| Seg::Line { a: q[k], b: q[(k + 1) % 4] }).collect() };
        Candidate {
            kind: if adds { Kind::Prism } else { Kind::Pocket },
            shape: Shape::Prism(crate::recognise::Prism { frame, outer, islands: Vec::new(), sketch: z[0], to: Some(z[1]), towards: 1.0, adds, face_point: None, taper: 0.0, draft: None }),
            faces: Vec::new(),
            walls: Vec::new(),
            needs: Vec::new(),
            short: Vec::new(),
            confidence: 1.0,
        }
    }

    /// `f` in a tree about any part: these rules look at the candidates alone.
    fn with_ctx(f: impl FnOnce(&Ctx)) {
        crate::recognise::tests::seen(&crate::recognise::tests::extruded(&[[[0.0, 0.0], [40.0, 0.0], [40.0, 40.0], [0.0, 40.0]]], 20.0), |part| {
            f(&Ctx { part, dirs: Vec::new(), total: 1.0, wanted: Vec::new(), meets: Default::default() });
        });
    }

    #[test]
    fn a_cut_of_what_the_other_cuts_took_does_nothing() {
        let all = [
            block([0.0, 40.0], [0.0, 40.0], [0.0, 20.0], true),
            block([10.0, 30.0], [-1.0, 41.0], [5.0, 21.0], false),
            // Inside that channel and over the block; the same, and down into its floor.
            block([12.0, 28.0], [10.0, 20.0], [5.0, 30.0], false),
            block([12.0, 28.0], [10.0, 20.0], [3.0, 30.0], false),
        ];
        with_ctx(|ctx| {
            assert!(cuts_nothing(ctx, &all, &[0, 1], 2));
            assert!(!cuts_nothing(ctx, &all, &[0, 1], 3));
            // Without the channel it does cut.
            assert!(!cuts_nothing(ctx, &all, &[0], 2));
        });
    }

    #[test]
    fn a_cut_in_what_stands_on_a_pockets_floor_does_something() {
        let mut all = [
            block([0.0, 40.0], [0.0, 40.0], [0.0, 20.0], true),
            block([5.0, 35.0], [5.0, 35.0], [15.0, 20.0], false),
            // A letter on that pocket's floor, as high as its rim, and the hole in the letter.
            block([10.0, 30.0], [10.0, 30.0], [15.0, 20.0], true),
            block([15.0, 25.0], [15.0, 25.0], [15.0, 20.0], false),
        ];
        all[1].faces = vec![7];
        all[2].needs = vec![7];
        with_ctx(|ctx| {
            assert!(cuts_nothing(ctx, &all, &[0, 1], 3));
            assert!(!cuts_nothing(ctx, &all, &[0, 1, 2], 3));
        });
    }

    #[test]
    fn what_a_feature_that_stays_explains_is_no_gap() {
        let mut program = Program::new("Block");
        for faces in [vec![1, 2], vec![2, 5]] {
            program.features.push(Feature {
                id: format!("Step {}", faces[0]),
                name: None,
                after: Vec::new(),
                op: Op::Pattern(crate::program::Copies { features: Vec::new(), pattern: crate::program::Pattern::Grid { dir1: [1.0, 0.0, 0.0], count1: 1, spacing1: 1.0.into(), dir2: None, count2: None, spacing2: None, counted: [None, None], centred: false, skip: Vec::new() } }),
                explains: Some(crate::program::Explains { faces, area_mm2: 0.0, sharp_edges: Vec::new() }),
                confidence: 1.0,
            });
        }
        let mut faces = vec![0, 2, 4, 5];
        unexplained(&program, &mut faces);
        assert_eq!(faces, [0, 4]);
    }

    #[test]
    fn a_post_that_rises_from_the_bases_foot_joins_it() {
        let all = [
            block([0.0, 40.0], [0.0, 40.0], [0.0, 20.0], true),
            block([-3.0, 4.0], [10.0, 20.0], [0.0, 50.0], true),
            // From above its foot, no higher than it, and beside it.
            block([-3.0, 4.0], [10.0, 20.0], [5.0, 50.0], true),
            block([-3.0, 4.0], [10.0, 20.0], [0.0, 20.0], true),
            block([50.0, 60.0], [10.0, 20.0], [0.0, 50.0], true),
        ];
        with_ctx(|ctx| {
            let joins: Vec<bool> = (1..5).map(|i| rises_from(ctx, &all, &[0], i)).collect();
            assert_eq!(joins, [true, false, false, false]);
        });
    }

    #[test]
    fn a_round_that_runs_into_one_the_other_way_is_an_s() {
        let round = |face: u32, supports: [u32; 2], convex: bool| crate::blends::Blend { face, kind: BlendKind::Fillet { r: 3.0 }, supports, sharp_edge: Vec::new(), convex };
        // Faces 2 and 3 are hollow rounds, 2 as deep as its step. 4 runs into 2, 5 into 3, 6 into
        // neither, and 7 into 4, which goes its own way.
        let blends = crate::blends::Blends {
            blends: vec![round(3, [0, 1], false), round(4, [0, 2], true), round(5, [1, 3], true), round(6, [0, 1], true), round(7, [1, 4], true)],
            deep: vec![round(2, [0, 1], false)],
            ..Default::default()
        };
        assert_eq!((0..5).map(|b| s_curve(&blends, b)).collect::<Vec<_>>(), [false, true, true, false, false]);
        // Into a hollow round of another size, which has its own fillet.
        let mut other = blends.clone();
        other.blends[2].kind = BlendKind::Fillet { r: 1.0 };
        assert!(!s_curve(&other, 2));
    }

    /// A turned socket about Z: a tube (radii 10 and 12, height 10) on a flange (radius 14, height
    /// 3), its mouth a 45° cone out to the tube's edge, and three lugs 30° wide in the bore (in to
    /// radius 8, from height 4) whose tops carry the cone on.
    fn lugged_socket() -> crate::mesh::Mesh {
        const N: usize = 120;
        let at = |i: usize, q: [f64; 2]| {
            let t = std::f64::consts::TAU * (i % N) as f64 / N as f64;
            [q[0] * t.cos(), q[0] * t.sin(), q[1]]
        };
        let plain: &[[f64; 2]] = &[[10.0, 0.0], [14.0, 0.0], [14.0, 3.0], [12.0, 3.0], [12.0, 10.0], [10.0, 8.0], [10.0, 4.0], [10.0, 0.0]];
        let lug: &[[f64; 2]] = &[[10.0, 0.0], [14.0, 0.0], [14.0, 3.0], [12.0, 3.0], [12.0, 10.0], [10.0, 8.0], [8.0, 6.0], [8.0, 4.0], [10.0, 4.0], [10.0, 0.0]];
        let mut soup = crate::stl::Soup::default();
        for i in 0..N {
            for w in (if i % 40 < 10 { lug } else { plain }).windows(2) {
                let (p, q, r, s) = (at(i, w[0]), at(i + 1, w[0]), at(i + 1, w[1]), at(i, w[1]));
                soup.triangles.extend([[p, q, r], [p, r, s]]);
            }
        }
        for i in [0, 40, 80] {
            let side = |k: usize| [[8.0, 4.0], [10.0, 4.0], [10.0, 8.0], [8.0, 6.0]].map(|q| at(k, q));
            let ([a, b, c, d], [e, f, g, h]) = (side(i), side(i + 10));
            soup.triangles.extend([[a, b, c], [a, c, d], [e, g, f], [e, h, g]]);
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_cone_a_socket_and_its_lugs_make_together_is_no_gap() {
        let mesh = lugged_socket();
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (tree, _, _) = tree_and_candidates(&mesh, 0.05, u64::MAX, "Socket");
        let (c, _) = crate::evaluate::score(&tree.program, &mesh, 0.05).expect("a score");
        assert!(c.surface_share.max(c.volume_share) <= 1e-3, "{c:?} {:?}", tree.program.features.iter().map(|f| &f.id).collect::<Vec<_>>());
        assert!(tree.gaps.is_empty() && tree.explained > 0.999, "{} explained, gaps {:?}", tree.explained, tree.gaps);
    }

    /// A tube about Z (radii 20 and 23, height 30) with a shoulder in its bore (in to 17, from 10 to
    /// 13), and three lugs 20° wide on the shoulder and the wall (in to 17.5, up to 15).
    fn lugs_on_a_shoulder() -> crate::mesh::Mesh {
        const N: usize = 180;
        let at = |i: usize, q: [f64; 2]| {
            let t = std::f64::consts::TAU * (i % N) as f64 / N as f64;
            [q[0] * t.cos(), q[0] * t.sin(), q[1]]
        };
        let plain: &[[f64; 2]] = &[[20.0, 0.0], [23.0, 0.0], [23.0, 30.0], [20.0, 30.0], [20.0, 15.0], [20.0, 13.0], [17.5, 13.0], [17.0, 13.0], [17.0, 10.0], [20.0, 10.0], [20.0, 0.0]];
        let lug: &[[f64; 2]] = &[[20.0, 0.0], [23.0, 0.0], [23.0, 30.0], [20.0, 30.0], [20.0, 15.0], [17.5, 15.0], [17.5, 13.0], [17.0, 13.0], [17.0, 10.0], [20.0, 10.0], [20.0, 0.0]];
        let mut soup = crate::stl::Soup::default();
        for i in 0..N {
            for w in (if i % 60 < 10 { lug } else { plain }).windows(2) {
                let (p, q, r, s) = (at(i, w[0]), at(i + 1, w[0]), at(i + 1, w[1]), at(i, w[1]));
                soup.triangles.extend([[p, q, r], [p, r, s]]);
            }
        }
        for i in [0, 60, 120] {
            let side = |k: usize| [[17.5, 13.0], [20.0, 13.0], [20.0, 15.0], [17.5, 15.0]].map(|q| at(k, q));
            let ([a, b, c, d], [e, f, g, h]) = (side(i), side(i + 10));
            soup.triangles.extend([[a, b, c], [a, c, d], [e, g, f], [e, h, g]]);
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn rounds_of_one_size_at_two_places_are_two_groups_of_one_size() {
        let place = |blend, after| places::Place { blend, after, picked: false };
        let groups = in_places(vec![(Stage::Last, 0, vec![4, 5, 6, 7]), (Stage::After(30), 2, vec![8])], &[place(5, 0), places::Place { picked: true, ..place(6, 0) }, place(7, 2)], &[30, 31, 32, 33]);
        let told: Vec<_> = groups.iter().map(|g| (g.stage, g.members.clone(), g.skip.clone(), g.of)).collect();
        // The one no place was found for stays at the end; the chamfer keeps its own.
        assert_eq!(told, [(Stage::After(30), vec![5, 6], Some(vec![6]), 0), (Stage::After(32), vec![7], Some(vec![]), 0), (Stage::Last, vec![4], Some(vec![]), 0), (Stage::After(30), vec![8], None, 1)]);
    }

    #[test]
    fn lugs_on_a_shoulder_are_lugs_and_not_what_a_cut_of_the_bore_leaves() {
        let mesh = lugs_on_a_shoulder();
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (tree, _, cands) = tree_and_candidates(&mesh, 0.05, u64::MAX, "Socket");
        // No boss in the empty sector between the axis and a lug.
        let wedge = |c: &Candidate| matches!(&c.shape, Shape::Prism(p) if c.kind == Kind::Boss && inside_prism(p, [5.0 * 10f64.to_radians().cos(), 5.0 * 10f64.to_radians().sin(), 14.0]));
        assert!(!cands.iter().any(wedge));
        assert_eq!(tree.program.features.iter().map(|f| f.id.as_str()).collect::<Vec<_>>(), ["Base", "Lug 1", "Lug 1 pattern"]);
        assert!(tree.gaps.is_empty(), "{:?}", tree.gaps);
    }

    #[test]
    fn a_cut_inside_a_tubes_bore_meets_only_the_lug_in_it() {
        use crate::recognise::revolve::RevolveShape;
        let z = [0.0, 0.0, 1.0];
        let boxed = |r: [f64; 2], h: [f64; 2]| {
            let c = [[r[0], h[0]], [r[1], h[0]], [r[1], h[1]], [r[0], h[1]]];
            Loop { segs: (0..4).map(|k| Seg::Line { a: c[k], b: c[(k + 1) % 4] }).collect() }
        };
        let turn = |x: V3, angle: Option<f64>, lp: Loop| RevolveShape { plane: Plane::Frame { origin: [0.0; 3], x_dir: x, y_dir: z }, x, y: z, loops: vec![lp], origin: [0.0; 3], dir: z, up: true, angle, adds: true, radial: x, branch: false, opening: None };
        let tube = turn([1.0, 0.0, 0.0], None, boxed([10.0, 12.0], [0.0, 20.0]));
        // A lug 30° wide about Y.
        let lug = turn([0.0, 1.0, 0.0], Some(30.0), boxed([8.0, 10.0], [5.0, 8.0]));
        assert!(inside_revolve(&tube, [0.0, 11.0, 10.0], 0.02) && !inside_revolve(&tube, [0.0, 9.0, 6.0], 0.02));
        assert!(inside_revolve(&lug, [0.0, 9.0, 6.0], 0.02) && !inside_revolve(&lug, [9.0, 0.0, 6.0], 0.02) && !inside_revolve(&lug, [0.0, -9.0, 6.0], 0.02));
        let mut disc = port(0.0, 10.0);
        disc.frame = crate::recognise::Frame { normal: z, x: [1.0, 0.0, 0.0], y: [0.0, 1.0, 0.0] };
        (disc.sketch, disc.to, disc.adds) = (0.0, Some(20.0), false);
        disc.outer = Loop { segs: vec![Seg::Circle { c: [0.0, 0.0], r: 10.01 }] };
        assert!(!meets(&disc, &|q| inside_revolve(&tube, q, 0.02)));
        assert!(meets(&disc, &|q| inside_revolve(&lug, q, 0.02)));
        // A drafted boss counts between its two ends, however wide its sketch: a cut beside it
        // may meet its sloped side, one that ends where it starts doesn't.
        let mut boss = port(0.0, 1.0);
        boss.frame = disc.frame;
        (boss.sketch, boss.to) = (20.0, Some(25.0));
        assert!(!meets(&disc, &|q| between_ends(&boss, q)));
        disc.to = Some(21.0);
        assert!(meets(&disc, &|q| between_ends(&boss, q)));
    }

    #[test]
    fn a_part_turns_wall_ends_where_its_turn_does() {
        // A lug about Z, 30° either side of X, of radius 8 to 10 with a sloped top.
        let pts = [[8.0, 4.0], [10.0, 4.0], [10.0, 8.0], [8.0, 6.0]];
        let lug = |angle: Option<f64>, adds: bool| {
            Shape::Revolve(crate::recognise::revolve::RevolveShape {
                plane: Plane::Frame { origin: [0.0; 3], x_dir: [1.0, 0.0, 0.0], y_dir: [0.0, 0.0, 1.0] },
                x: [1.0, 0.0, 0.0],
                y: [0.0, 0.0, 1.0],
                loops: vec![Loop { segs: (0..4).map(|k| Seg::Line { a: pts[k], b: pts[(k + 1) % 4] }).collect() }],
                origin: [0.0; 3],
                dir: [0.0, 0.0, 1.0],
                up: true,
                angle,
                adds,
                radial: [1.0, 0.0, 0.0],
                branch: false,
                opening: None,
            })
        };
        let at = |deg: f64, r: f64, z: f64| [r * deg.to_radians().cos(), r * deg.to_radians().sin(), z];
        let part = lug(Some(60.0), true);
        // On its sloped top and its inner wall within the turn, at its very end, and not past it.
        assert!([-30.0, -12.0, 29.0].iter().all(|&d| wall_at(&part, at(d, 9.0, 7.0), 1e-3) && wall_at(&part, at(d, 8.0, 5.0), 1e-3)));
        assert!([-31.0, 31.0, 180.0].iter().all(|&d| !wall_at(&part, at(d, 9.0, 7.0), 1e-3)));
        // Not inside it, nor off its walls. A whole turn has them all round, a cut has none.
        assert!(!wall_at(&part, at(0.0, 9.0, 5.0), 1e-3) && !wall_at(&part, at(0.0, 9.0, 7.1), 1e-3));
        assert!(wall_at(&lug(None, true), at(180.0, 9.0, 7.0), 1e-3) && !wall_at(&lug(Some(60.0), false), at(0.0, 9.0, 7.0), 1e-3));
    }

    #[test]
    fn a_block_between_two_unlike_rectangles_is_one_loft() {
        let (tree, _, _) = tree_and_candidates(&crate::recognise::loft::tests::lofted_block(), 0.05, u64::MAX, "Transition");
        let f = &tree.program.features;
        assert_eq!(f.len(), 1, "{:#?}", f.iter().map(|x| &x.id).collect::<Vec<_>>());
        let Op::Loft(l) = &f[0].op else { panic!("{:?}", f[0].op) };
        assert_eq!(l.operation, Operation::New);
        let level = |sk: &program::Sketch| match &sk.plane {
            Plane::World { world: WorldPlane::XY, offset: Size::Number(v) } => *v,
            // The height is named.
            Plane::World { world: WorldPlane::XY, offset: Size::Expr(e) } => tree.program.parameters.iter().find(|p| p.name == *e).map(|p| p.value).unwrap(),
            p => panic!("{p:?}"),
        };
        assert_eq!((level(&l.sections[0]), level(&l.sections[1])), (0.0, 25.0));
        assert!(l.sections.iter().all(|sk| sk.loops.len() == 1 && sk.loops[0].len() == 4));
        assert!(tree.gaps.is_empty() && tree.explained > 0.999, "{} explained", tree.explained);
        // Each section's width and height are named, and the loft's height.
        assert_eq!(tree.program.parameters.len(), 5, "{:?}", tree.program.parameters);
    }

    /// A tree of a revolved tube (radius 27.5 to 30, height 0 to 150, about Y on the XY plane),
    /// with a shell open at one point when `shelled`.
    fn tube_tree(shelled: bool) -> Tree {
        let pts = [[27.5, 0.0], [30.0, 0.0], [30.0, 150.0], [27.5, 150.0]];
        let curves: Vec<Curve> = (0..4).map(|i| Curve::Line([pts[i], pts[(i + 1) % 4]])).collect();
        let sketch = program::Sketch::new(Plane::World { world: WorldPlane::XY, offset: Size::Number(0.0) }, vec![curves]);
        let mut prog = Program::new("Tube");
        let feat = |id: &str, op: Op| Feature { id: id.into(), name: None, after: Vec::new(), op, explains: None, confidence: 1.0 };
        prog.features.push(feat("Base", Op::Revolve { sketch, axis: program::Axis { origin: [0.0; 3], dir: [0.0, 1.0, 0.0] }, angle: None, symmetric: false, operation: Operation::New }));
        if shelled {
            prog.features.push(feat("Shell", Op::Shell(program::Shelled { faces: vec![[40.0, 75.0, 0.0]], thickness: Size::Number(2.5) })));
        }
        Tree { program: prog, gaps: Vec::new(), explained: 1.0, kinds: Vec::new(), chosen: Vec::new() }
    }

    /// A round port of radius `r` on a tube about Y, rising at 45° and turned `deg` about Y, its
    /// sketch 50 mm out along its own axis and its end at 113.
    fn port(deg: f64, r: f64) -> crate::recognise::Prism {
        let normal = crate::evaluate::rotate([0.0, 0.5f64.sqrt(), 0.5f64.sqrt()], [0.0; 3], [0.0, 1.0, 0.0], deg.to_radians());
        crate::recognise::Prism {
            frame: crate::recognise::Frame::along(normal),
            outer: Loop { segs: vec![Seg::Circle { c: [0.0, 0.0], r }] },
            islands: Vec::new(),
            sketch: 50.0,
            to: Some(113.0),
            towards: 1.0,
            adds: true,
            face_point: None,
            taper: 0.0,
            draft: None,
        }
    }

    const Y_AXIS: [(V3, V3); 1] = [([0.0; 3], [0.0, 1.0, 0.0])];

    /// A solid revolved branch of radius `r`, rising at 45 degrees from a point 25 up the Y axis
    /// and turned `deg` about it, its sketch on its own frame plane from the point of its axis
    /// nearest the world origin.
    fn revolved(deg: f64, r: f64) -> crate::recognise::revolve::RevolveShape {
        let turn = |v: V3| crate::evaluate::rotate(v, [0.0; 3], [0.0, 1.0, 0.0], deg.to_radians());
        let d = turn([0.5f64.sqrt(), 0.5f64.sqrt(), 0.0]);
        let at = [0.0, 25.0, 0.0];
        let o = geom::sub(at, geom::scale(d, geom::dot(at, d)));
        let (x, _) = geom::frame(d);
        // From the root (where the axis meets Y) to 90 along it.
        let h0 = geom::dot(geom::sub(at, o), d);
        let pts = [[0.0, h0], [r, h0], [r, h0 + 90.0], [0.0, h0 + 90.0]];
        crate::recognise::revolve::RevolveShape {
            plane: Plane::Frame { origin: o, x_dir: x, y_dir: d },
            x,
            y: d,
            loops: vec![Loop { segs: (0..4).map(|k| Seg::Line { a: pts[k], b: pts[(k + 1) % 4] }).collect() }],
            origin: o,
            dir: d,
            up: true,
            angle: None,
            adds: true,
            radial: x,
            branch: true,
            opening: None,
        }
    }

    #[test]
    fn a_sketch_typed_a_hair_off_its_face_still_picks_the_face() {
        // A slope's normal; a point of the slope at level 37.9473 along it.
        let n = [1.0 / 10f64.sqrt(), 0.0, 3.0 / 10f64.sqrt()];
        let q = [30.0, 20.0, 30.0];
        let level = geom::dot(q, n);
        assert!((level - 37.9473).abs() < 1e-4);
        // Typed to 37.95: the pick stays on the face.
        let p = face_pick(q, n, 37.95, 0.025);
        assert!(geom::norm(geom::sub(p, q)) < 1e-6, "{p:?}");
        // A sketch on another level (a step's, sketched past the edge) picks on its own plane.
        let p = face_pick(q, n, 40.0, 0.025);
        assert!((geom::dot(p, n) - 40.0).abs() < 1e-5, "{p:?}");
    }

    #[test]
    fn an_axis_is_the_same_from_any_point_on_it_either_way_round() {
        let (o, d) = ([0.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        assert!(same_axis(o, d, [0.0, 40.0, 0.0], [0.0, -1.0, 0.0]));
        assert!(!same_axis(o, d, [0.5, 40.0, 0.0], d), "a parallel axis");
        assert!(!same_axis(o, d, o, [1.0, 0.0, 0.0]), "a crossing axis");
    }

    #[test]
    fn equal_revolved_branches_are_turned_copies() {
        let (a, b) = (revolved(0.0, 25.0), revolved(120.0, 25.0));
        let t = revolve_turn(&a, &b, [0.0; 3], [0.0, 1.0, 0.0], 1e-3).expect("a turn");
        assert!((t - 120f64.to_radians()).abs() < 1e-9, "{t}");
        // A wider branch, or the same one about another line, is no copy.
        assert!(revolve_turn(&a, &revolved(120.0, 27.5), [0.0; 3], [0.0, 1.0, 0.0], 1e-3).is_none());
        assert!(revolve_turn(&a, &b, [5.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1e-3).is_none());
        // Three of them evenly round Y are one ring.
        let c = revolved(240.0, 25.0);
        let all = [&a, &b, &c];
        let turn = |j: usize, o: V3, d: V3| revolve_turn(&a, all[j], o, d, 1e-3);
        let (members, _) = ring_of(0, Some(a.dir), &[1, 2], &Y_AXIS, &turn).expect("a ring");
        assert_eq!(members, vec![0, 1, 2]);
    }

    #[test]
    fn equal_turned_bores_round_a_line_are_one_ring() {
        // Bores of 5 along Y, 30 from it.
        let bore = |deg: f64, r: f64| {
            let (x, y) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
            let origin = crate::evaluate::rotate([30.0, 0.0, 0.0], [0.0; 3], y, f64::to_radians(deg));
            let q = [[0.0, 0.0], [r, 0.0], [r, 9.0], [0.0, 9.0]];
            let loops = vec![Loop { segs: (0..4).map(|k| Seg::Line { a: q[k], b: q[(k + 1) % 4] }).collect() }];
            crate::recognise::revolve::RevolveShape { plane: Plane::Frame { origin, x_dir: x, y_dir: y }, x, y, loops, origin, dir: y, up: true, angle: None, adds: false, radial: x, branch: false, opening: None }
        };
        let all = [bore(0.0, 2.5), bore(120.0, 2.5), bore(240.0, 2.5), bore(240.0, 3.0)];
        let turn = |j: usize, o: V3, d: V3| revolve_turn(&all[0], &all[j], o, d, 1e-3);
        assert_eq!(ring_of(0, None, &[1, 2], &Y_AXIS, &turn).expect("a ring").0, vec![0, 1, 2]);
        assert!(ring_of(0, None, &[1, 3], &Y_AXIS, &turn).is_none(), "one is wider");
    }

    /// A slot cut 2 mm either side of a radial plane turned `deg` about Y: a 42 by 7 rectangle
    /// out from the axis, its normal square to that plane, seen from one side or the other.
    fn slot(deg: f64, other_side: bool) -> crate::recognise::Prism {
        let turn = |v: V3| crate::evaluate::rotate(v, [0.0; 3], [0.0, 1.0, 0.0], deg.to_radians());
        let radial = turn([1.0, 0.0, 0.0]);
        let n = turn([0.0, 0.0, if other_side { -1.0 } else { 1.0 }]);
        let frame = crate::recognise::Frame::along(n);
        let corners: Vec<[f64; 2]> = [[20.0, 8.0], [27.0, 8.0], [27.0, 50.0], [20.0, 50.0]]
            .iter()
            .map(|q| frame.to2(geom::add(geom::scale(radial, q[0]), [0.0, q[1], 0.0])))
            .collect();
        crate::recognise::Prism {
            frame,
            outer: Loop { segs: (0..4).map(|k| Seg::Line { a: corners[k], b: corners[(k + 1) % 4] }).collect() },
            islands: Vec::new(),
            sketch: -2.0,
            to: Some(2.0),
            towards: 1.0,
            adds: false,
            face_point: None,
            taper: 0.0,
            draft: None,
        }
    }

    #[test]
    fn a_cut_seen_from_its_other_side_is_still_the_seed_turned() {
        // At 30 degrees: a world axis's frame is the same either way round (`Frame::along`).
        let (a, b) = (slot(0.0, false), slot(30.0, true));
        let y = ([0.0; 3], [0.0, 1.0, 0.0]);
        // As found, the copy faces the other way round: no turn makes one into the other.
        assert!(turn_between(&a, &b, y.0, y.1, 1e-3).is_none());
        // Seen from its other side, it is the seed turned 30 degrees.
        let t = turn_between(&a, &flipped(&b), y.0, y.1, 1e-3).expect("a turn");
        assert!((t.abs() - 30f64.to_radians()).abs() < 1e-9, "{t}");
    }

    #[test]
    fn equal_ribs_one_behind_another_are_a_rib_and_a_row() {
        let rib = |from: f64, back: bool| {
            let mut p = slot(0.0, false);
            (p.adds, p.sketch, p.to) = (true, from, Some(from + 4.0));
            if back { flipped(&p) } else { p }
        };
        let row = |ribs: &[crate::recognise::Prism], i: usize| row_behind(i, &ribs.iter().enumerate().collect::<Vec<_>>(), 1e-3);
        // At 8, 48 and 28, the last drawn from its other end.
        let ribs = [rib(8.0, false), rib(48.0, false), rib(28.0, true)];
        let (members, dir, step) = row(&ribs, 0).expect("a row");
        assert_eq!(members, [0, 2, 1]);
        assert!((step - 20.0).abs() < 1e-9 && geom::dot(dir, ribs[0].frame.normal) > 0.999);
        // From the far end the row runs back; from the middle there is none.
        assert!(row(&ribs, 1).is_some_and(|(m, d, _)| m == [1, 2, 0] && geom::dot(d, ribs[0].frame.normal) < -0.999));
        assert!(row(&ribs, 2).is_none());
        // Uneven, only two, or one of another thickness: no row.
        assert!(row(&[rib(8.0, false), rib(48.0, false), rib(20.0, false)], 0).is_none());
        assert!(row(&ribs[..2], 0).is_none());
        let mut thick = rib(28.0, false);
        thick.to = Some(33.0);
        assert!(row(&[rib(8.0, false), rib(48.0, false), thick], 0).is_none());
    }

    #[test]
    fn equal_branches_evenly_round_an_axis_are_one_ring() {
        let ports: Vec<_> = [0.0, 90.0, 180.0, 270.0].iter().map(|&a| port(a, 20.0)).collect();
        let others: Vec<_> = (1..4).map(|k| (k, &ports[k])).collect();
        let (members, axis) = branch_ring((0, &ports[0]), &others, &Y_AXIS, 1e-3).expect("a ring");
        assert_eq!(members.len(), 4);
        assert_eq!(members[0], 0);
        assert_eq!(axis.dir, [0.0, 1.0, 0.0]);
    }

    #[test]
    fn a_ring_may_mix_branches_drawn_from_either_end() {
        // Bounded, and half of them drawn from the outer end inwards.
        let bounded = |a: f64| crate::recognise::Prism { to: Some(port(a, 20.0).sketch + 5.0), ..port(a, 20.0) };
        let ribs: Vec<_> = [(0.0, false), (90.0, true), (180.0, false), (270.0, true)].iter().map(|&(a, back)| if back { flipped(&bounded(a)) } else { bounded(a) }).collect();
        let ring = |ribs: &[crate::recognise::Prism]| branch_ring((0, &ribs[0]), &(1..4).map(|k| (k, &ribs[k])).collect::<Vec<_>>(), &Y_AXIS, 1e-3);
        assert_eq!(ring(&ribs).expect("a ring").0.len(), 4);
        // Tapered, the two ends differ: only the two drawn as the seed is are its ring.
        let leaning: Vec<_> = ribs.iter().map(|r| crate::recognise::Prism { taper: 5.0, ..r.clone() }).collect();
        assert_eq!(ring(&leaning).expect("a ring").0, [0, 2]);
    }

    #[test]
    fn uneven_or_unequal_branches_are_no_ring() {
        // Four turned unevenly, then three of one size and one wider.
        let uneven: Vec<_> = [0.0, 90.0, 150.0, 270.0].iter().map(|&a| port(a, 20.0)).collect();
        let others: Vec<_> = (1..4).map(|k| (k, &uneven[k])).collect();
        assert!(branch_ring((0, &uneven[0]), &others, &Y_AXIS, 1e-3).is_none());
        let sizes: Vec<_> = [(0.0, 20.0), (90.0, 20.0), (180.0, 20.0), (270.0, 25.0)].iter().map(|&(a, r)| port(a, r)).collect();
        let others: Vec<_> = (1..4).map(|k| (k, &sizes[k])).collect();
        assert!(branch_ring((0, &sizes[0]), &others, &Y_AXIS, 1e-3).is_none());
        // A port along the axis is no branch round it.
        let along = crate::recognise::Prism { frame: crate::recognise::Frame::along([0.0, 1.0, 0.0]), ..port(0.0, 20.0) };
        assert!(branch_ring((0, &along), &[], &Y_AXIS, 1e-3).is_none());
    }

    #[test]
    fn a_pattern_a_hair_off_the_bases_axis_turns_about_it() {
        let feat = |id: &str, op: Op| Feature { id: id.into(), name: None, after: Vec::new(), op, explains: None, confidence: 1.0 };
        let ring = |x: f64| Pattern::Circular { axis: program::Axis { origin: [x, 0.0, 57.25], dir: [0.0, 0.0, 1.0] }, count: 3, angle: None, counted: None };
        let turned = |base: Op, x: f64| {
            let mut p = tube_tree(false).program;
            p.features.truncate(1);
            p.features[0].op = base;
            p.features.push(feat("Bosses", Op::Pattern(program::Copies { features: vec!["Boss".into()], pattern: ring(x) })));
            turn_about_earlier_axes(&mut p, 0.01);
            let Op::Pattern(program::Copies { pattern: Pattern::Circular { axis, .. }, .. }) = &p.features[1].op else { panic!() };
            axis.origin
        };
        let circle = |x: f64| Op::Extrude {
            sketch: program::Sketch::new(Plane::World { world: WorldPlane::XY, offset: Size::Number(5.0) }, vec![vec![Curve::Circle { center: [x, 0.0], radius: 30.0 }]]),
            extent: Extent { distance: Some(Size::Number(20.0)), ..Default::default() },
            operation: Operation::New,
        };
        assert_eq!(turned(circle(0.0), 8e-6), [0.0, 0.0, 57.25]);
        assert_eq!(turned(circle(12.5), 12.499), [12.5, 0.0, 57.25]);
        // A ring about another place stays where it is.
        assert_eq!(turned(circle(0.0), 0.5), [0.5, 0.0, 57.25]);
        let revolve = tube_tree(false).program.features[0].op.clone();
        let Op::Revolve { axis, .. } = &revolve else { panic!() };
        assert_eq!(turned(revolve.clone(), 8e-6), if axis.dir[2].abs() > 0.5 { [0.0, 0.0, 57.25] } else { [8e-6, 0.0, 57.25] });
    }

    #[test]
    fn a_lug_in_a_patterned_branch_turns_about_that_copys_axis() {
        let feat = |id: &str, op: Op| Feature { id: id.into(), name: None, after: Vec::new(), op, explains: None, confidence: 1.0 };
        let mut p = tube_tree(false).program;
        p.features.truncate(1);
        let circle = |plane: Plane| Op::Extrude {
            sketch: program::Sketch::new(plane, vec![vec![Curve::Circle { center: [0.0, 0.0], radius: 30.0 }]]),
            extent: Extent { distance: Some(Size::Number(50.0)), ..Default::default() },
            operation: Operation::Join,
        };
        p.features[0].op = circle(Plane::World { world: WorldPlane::XY, offset: Size::Number(0.0) });
        // A branch along X, and its copies a third of a turn on.
        p.features.push(feat("Branch", circle(Plane::Frame { origin: [0.0; 3], x_dir: [0.0, 1.0, 0.0], y_dir: [0.0, 0.0, 1.0] })));
        p.features.push(feat("Branches", Op::Pattern(program::Copies { features: vec!["Branch".into()], pattern: Pattern::Circular { axis: program::Axis { origin: [0.0; 3], dir: [0.0, 0.0, 1.0] }, count: 3, angle: None, counted: None } })));
        let d = [-0.5, 0.75f64.sqrt(), 0.0];
        let lug = |z: f64| {
            let sketch = program::Sketch::new(Plane::Frame { origin: [0.0, 0.0, z], x_dir: [0.0, 0.0, 1.0], y_dir: d }, vec![vec![Curve::Line([[30.0, 40.0], [26.0, 40.0]]), Curve::Line([[26.0, 40.0], [30.0, 45.0]]), Curve::Line([[30.0, 45.0], [30.0, 40.0]])]]);
            Op::Revolve { sketch, axis: program::Axis { origin: [0.0, 0.0, z], dir: d }, angle: None, symmetric: false, operation: Operation::Join }
        };
        p.features.push(feat("Lug", lug(0.0025)));
        p.features.push(feat("Other", lug(0.5)));
        turn_about_earlier_axes(&mut p, 0.01);
        let at = |k: usize| {
            let Op::Revolve { axis, sketch, .. } = &p.features[k].op else { panic!() };
            let Plane::Frame { origin, .. } = &sketch.plane else { panic!() };
            assert_eq!(*origin, axis.origin);
            origin[2]
        };
        assert!(at(3).abs() < 1e-12, "on the copy's axis");
        assert_eq!(at(4), 0.5, "about another place it stays");
    }

    #[test]
    fn a_shelled_tube_is_also_read_with_a_solid_base_open_at_both_ends() {
        let solid = solid_base(&tube_tree(true)).expect("a solid-base reading");
        let Op::Revolve { sketch, .. } = &solid.program.features[0].op else { panic!() };
        let pts: Vec<[f64; 2]> = sketch.loops[0].iter().map(Curve::start).collect();
        // The outer wall, then the top cap and the axis, then the bottom cap: no bore.
        assert!(pts.contains(&[0.0, 150.0]) && pts.contains(&[0.0, 0.0]), "{pts:?}");
        assert!(!pts.iter().any(|p| (p[0] - 27.5).abs() < 1e-9), "{pts:?}");
        let Op::Shell(sh) = &solid.program.features[1].op else { panic!() };
        assert_eq!(sh.faces.len(), 3);
        assert!(sh.faces.contains(&[28.75, 0.0, 0.0]) && sh.faces.contains(&[28.75, 150.0, 0.0]), "{:?}", sh.faces);
    }

    #[test]
    fn an_unshelled_tube_has_no_solid_base_reading() {
        assert!(solid_base(&tube_tree(false)).is_none());
    }

    fn poly(pts: &[[f64; 2]]) -> Loop {
        Loop { segs: (0..pts.len()).map(|k| Seg::Line { a: pts[k], b: pts[(k + 1) % pts.len()] }).collect() }
    }

    #[test]
    fn an_ls_sizes_are_its_length_height_and_two_thicknesses() {
        // An L: 50 long, 45 tall, 6 thick both ways.
        let l = poly(&[[0.0, 0.0], [50.0, 0.0], [50.0, 6.0], [6.0, 6.0], [6.0, 45.0], [0.0, 45.0]]);
        let sizes = profile_sizes(&l, true);
        let mut values: Vec<f64> = sizes.iter().map(|s| s.4).collect();
        values.sort_by(f64::total_cmp);
        assert_eq!(values, vec![6.0, 6.0, 45.0, 50.0]);
        assert!(sizes.iter().any(|s| s.0 == "length" && s.4 == 50.0));
        assert!(sizes.iter().any(|s| s.0 == "height" && s.4 == 45.0));
    }

    #[test]
    fn slanted_profiles_are_left_to_auto_constrain() {
        let pts: Vec<[f64; 2]> = (0..6).map(|k| {
            let a = std::f64::consts::PI / 3.0 * k as f64;
            [10.0 * a.cos(), 10.0 * a.sin()]
        }).collect();
        assert!(profile_sizes(&poly(&pts), false).is_empty());
    }

    #[test]
    fn a_slots_round_ends_are_sized_by_their_diameter_once() {
        let slot = Loop {
            segs: vec![
                Seg::Line { a: [0.0, -3.0], b: [10.0, -3.0] },
                Seg::Arc { c: [10.0, 0.0], r: 3.0, a: [10.0, -3.0], b: [10.0, 3.0], ccw: true },
                Seg::Line { a: [10.0, 3.0], b: [0.0, 3.0] },
                Seg::Arc { c: [0.0, 0.0], r: 3.0, a: [0.0, 3.0], b: [0.0, -3.0], ccw: true },
            ],
        };
        let sizes = profile_sizes(&slot, false);
        assert_eq!(sizes.len(), 2);
        assert!(sizes.iter().any(|s| s.0 == "width" && s.1 == DimensionKind::Diameter && s.4 == 6.0));
        assert!(sizes.iter().any(|s| s.0 == "length" && s.4 == 10.0));
    }

    #[test]
    fn a_stepped_shafts_sizes_are_its_diameters_and_lengths() {
        // Golden stepped-shaft: 20 for 30, 16 for 40, 12 for 25, about the sketch's y axis.
        let shaft = poly(&[[0.0, 0.0], [10.0, 0.0], [10.0, 30.0], [8.0, 30.0], [8.0, 70.0], [6.0, 70.0], [6.0, 95.0], [0.0, 95.0]]);
        let sizes = turned_sizes(&shaft, [0.0, 0.0], [0.0, 1.0]).unwrap();
        let got: Vec<(&str, usize, f64, bool)> = sizes.iter().map(|s| (s.0.as_str(), s.2, s.3, s.4)).collect();
        // The diameters, halved from the axis; then the overall length and the shortest steps
        // (the longest step follows from the others).
        assert_eq!(got, vec![("diameter", 1, 20.0, true), ("diameter_2", 3, 16.0, true), ("diameter_3", 5, 12.0, true),
                             ("length", 7, 95.0, false), ("length_2", 5, 25.0, false), ("length_3", 1, 30.0, false)]);
        assert!(sizes[..3].iter().all(|s| s.1 == DimensionKind::Distance));
    }

    #[test]
    fn a_corner_a_little_off_the_others_is_drawn_with_their_radius() {
        let line = |a, b| Seg::Line { a, b };
        let arc = |c, r, a, b| Seg::Arc { c, r, a, b, ccw: true };
        let outline = |r: f64| {
            let (x, y) = (r - 40.0, r - 25.0);
            Loop {
                segs: vec![
                    line([x, -25.0], [34.0, -25.0]),
                    arc([34.0, -19.0], 6.0, [34.0, -25.0], [40.0, -19.0]),
                    line([40.0, -19.0], [40.0, 19.0]),
                    arc([34.0, 19.0], 6.0, [40.0, 19.0], [34.0, 25.0]),
                    line([34.0, 25.0], [-34.0, 25.0]),
                    arc([-34.0, 19.0], 6.0, [-34.0, 25.0], [-40.0, 19.0]),
                    line([-40.0, 19.0], [-40.0, y]),
                    arc([x, y], r, [-40.0, y], [x, -25.0]),
                ],
            }
        };
        let one = rounded_rectangle(&outline(5.99), 0.01).expect("one radius");
        assert_eq!((one.sizes, one.centred), ([80.0, 50.0, 6.0], [true, true]));
        let near = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).abs() < 1e-9 && (p[1] - q[1]).abs() < 1e-9;
        assert!(one.exact.segs.iter().zip(&outline(6.0).segs).all(|(s, t)| near(s.start(), t.start()) && near(s.end(), t.end())), "{:?}", one.exact);
        assert!(rounded_rectangle(&outline(5.0), 0.01).is_none(), "two radii");
    }

    #[test]
    fn a_taper_differs_by_what_it_moves_the_far_end() {
        let post = |taper: f64, high: f64| crate::recognise::Prism {
            frame: crate::recognise::Frame::along([0.0, 0.0, 1.0]),
            outer: Loop { segs: vec![Seg::Circle { c: [0.0, 0.0], r: 4.0 }] },
            islands: Vec::new(),
            sketch: 0.0,
            to: Some(high),
            towards: 1.0,
            adds: true,
            face_point: None,
            taper,
            draft: None,
        };
        assert!(same_taper(&post(-1.0, 15.0), &post(-1.0001, 15.0)));
        assert!(!same_taper(&post(-1.0, 15.0), &post(-1.1, 15.0)));
    }

    /// (name, curve, value, along) of each size, the value to 0.001.
    fn sized(sizes: &[TurnedSize]) -> Vec<(&str, usize, f64, Option<SketchAxis>)> {
        sizes.iter().map(|s| (s.0.as_str(), s.2, (s.3 * 1e3).round() / 1e3, s.5.1)).collect()
    }

    #[test]
    fn a_v_pulleys_groove_is_named_by_its_depth_and_its_angle() {
        // Golden v-pulley's half: bore 8, rim 50 with a 40° groove 34 across at the bottom, hub 20.
        let pulley = poly(&[[4.0, 0.0], [25.0, 0.0], [25.0, 2.0], [17.0, 4.912], [17.0, 9.088], [25.0, 12.0], [25.0, 14.0], [10.0, 14.0], [10.0, 22.0], [4.0, 22.0]]);
        let sizes = turned_sizes(&pulley, [0.0, 0.0], [0.0, 1.0]).unwrap();
        let x = Some(SketchAxis::XAxis);
        // Both flanks share one angle from across the axis; the groove's flat (4.176) follows.
        assert_eq!(sized(&sizes), vec![("diameter", 1, 50.0, None), ("diameter", 5, 50.0, None), ("diameter_2", 3, 34.0, None), ("diameter_3", 7, 20.0, None), ("diameter_4", 9, 8.0, None),
                                       ("angle", 2, 20.0, x), ("angle", 4, 20.0, x), ("length", 9, 22.0, None), ("length_2", 1, 2.0, None), ("length_3", 5, 2.0, None), ("length_4", 7, 8.0, None)]);
        assert!(sizes.iter().filter(|s| s.0 == "angle").all(|s| s.1 == DimensionKind::Angle && !s.4));
        // The flanks' far ends move onto 20°, the bottom's ends 0.00024 mm along the axis.
        let typed = turned_profile(&pulley, [0.0, 0.0], [0.0, 1.0], true).unwrap().1;
        let rise = |k: usize| typed.segs[k].end()[1] - typed.segs[k].start()[1];
        assert!((rise(2) - 8.0 * 20f64.to_radians().tan()).abs() < 1e-9 && (rise(4) - 8.0 * 20f64.to_radians().tan()).abs() < 1e-9, "{typed:?}");
        assert!(typed.segs.iter().zip(&pulley.segs).all(|(a, b)| (a.start()[0] - b.start()[0]).abs() < 1e-12 && (a.start()[1] - b.start()[1]).abs() < 3e-4));
    }

    #[test]
    fn a_domed_knobs_dome_is_named_by_its_radius_and_its_top_follows() {
        // Golden domed-knob: a 16 stem 6 long, a 30 grip 12 long, a dome of radius 20 centred on the axis.
        let mut knob = poly(&[[0.0, 0.0], [8.0, 0.0], [8.0, 6.0], [15.0, 6.0], [15.0, 18.0], [0.0, 24.771243]]);
        knob.segs[4] = Seg::Arc { c: [0.0, 4.771243], r: 20.0, a: [15.0, 18.0], b: [0.0, 24.771243], ccw: true };
        let sizes = turned_sizes(&knob, [0.0, 0.0], [0.0, 1.0]).unwrap();
        assert_eq!(sized(&sizes), vec![("diameter", 3, 30.0, None), ("diameter_2", 1, 16.0, None), ("radius", 4, 20.0, None), ("length", 3, 12.0, None), ("length_2", 1, 6.0, None)]);
        // An arc centred off the axis (a round left drawn) leaves the profile as it was.
        knob.segs[4] = Seg::Arc { c: [5.0, 18.0], r: 10.0, a: [15.0, 18.0], b: [0.0, 24.771243], ccw: true };
        assert!(turned_sizes(&knob, [0.0, 0.0], [0.0, 1.0]).is_none());
    }

    #[test]
    fn a_funnels_mouth_is_a_diameter_at_a_point_and_its_cone_a_run_along_the_axis() {
        // Golden funnel: a spout 12 across, 20 long, a 2 mm wall and a cone 30 long to a 60 mouth.
        let funnel = poly(&[[4.0, 20.0], [4.0, 0.0], [6.0, 0.0], [6.0, 20.0], [30.0, 50.0], [28.0, 50.0]]);
        let sizes = turned_sizes(&funnel, [0.0, 0.0], [0.0, 1.0]).unwrap();
        assert_eq!(sized(&sizes), vec![("diameter", 2, 12.0, None), ("diameter_2", 0, 8.0, None), ("length", 2, 20.0, None), ("length_2", 0, 20.0, None),
                                       ("diameter_3", 3, 60.0, Some(SketchAxis::XAxis)), ("wall", 4, 2.0, None), ("length_3", 3, 30.0, Some(SketchAxis::YAxis))]);
        // The mouth from the sketch's origin to the cone's end, halved; the cone from its start.
        assert!(sizes[4].4 && sizes[4].5.0.is_none());
        assert_eq!(sizes[6].5.0, Some(2));
    }

    #[test]
    fn a_thin_walls_bore_is_left_and_the_wall_named() {
        // Golden reducer-coupler's socket: a 60 mm tube 40 long with a 2.5 mm wall and a 45°
        // chamfer inside its mouth. The 55 bore can't grow 10% in it; the wall is named instead.
        let tube = poly(&[[27.5, 0.0], [30.0, 0.0], [30.0, 40.0], [28.5, 40.0], [27.5, 39.0]]);
        let sizes = turned_sizes(&tube, [0.0, 0.0], [0.0, 1.0]).unwrap();
        assert!(sizes.iter().all(|s| !(s.4 && (s.3 - 55.0).abs() < 1e-9)), "{:?}", sized(&sizes));
        assert!(sizes.iter().any(|s| s.0.starts_with("wall") && (s.3 - 2.5).abs() < 1e-9), "{:?}", sized(&sizes));
    }

    #[test]
    fn a_spigot_a_slope_joins_to_its_tube_is_left_and_the_walls_named() {
        // Golden strainer's socket: a 54.6 spigot under a 60 tube, a 45° shoulder between them. The
        // spigot 10% larger is past the tube, and the shoulder can't turn round. Each bore is named
        // by its 2.5 mm wall to the line it faces, the spigot's too.
        let p = poly(&[[27.5, 20.0], [27.5, 16.7], [24.8, 14.0], [24.8, 0.0], [27.3, 0.0], [27.3, 14.0], [30.0, 16.7], [30.0, 50.0], [27.5, 50.0], [27.5, 22.0],
                       [18.0, 22.0], [18.0, 30.0], [16.0, 30.0], [16.0, 22.0], [1.75, 22.0], [1.75, 20.0]]);
        let sizes = turned_sizes(&p, [0.0, 0.0], [0.0, 1.0]).unwrap();
        assert!(sizes.iter().all(|s| !(s.4 && (s.3 - 54.6).abs() < 1e-9)), "{:?}", sized(&sizes));
        assert!(sizes.iter().any(|s| s.0 == "wall" && s.2 == 2 && s.5.0 == Some(4) && (s.3 - 2.5).abs() < 1e-9), "{:?}", sized(&sizes));
        // Nothing is held: every point's radius is named or follows. The shoulder inside is level
        // with the one outside, so the 28 mm bore follows from the other lengths.
        assert_eq!(sizes.iter().filter(|s| s.0.parse::<f64>().is_ok()).map(|s| (s.2, s.3, s.5.0)).collect::<Vec<_>>(), [(0, 0.0, Some(5))], "{:?}", sized(&sizes));
        assert!(sizes.iter().all(|s| (s.3 - 28.0).abs() > 1e-9), "{:?}", sized(&sizes));
        let (mut sk, mut params) = (program::Sketch::new(Plane::World { world: program::WorldPlane::XY, offset: Size::Number(0.0) }, vec![curves(&p)]), Vec::new());
        assert!(name_turned(&mut sk, &p, ([0.0, 0.0], [0.0, 1.0]), "base", 0.01, &mut params, &mut Vec::new(), ([0.0; 3], [0.0, 0.0, 1.0])));
        assert!(sk.constraints.contains(&Constraint::Level { ends: [0, 5], along: SketchAxis::YAxis }) && sk.dimensions.iter().all(|d| d.name != "0"));
    }

    #[test]
    fn inner_shoulders_are_measured_from_the_ones_round_them() {
        // Golden reducer-coupler: a 60 tube down to a 40 one through a 45° cone, and a step in the
        // 40 one's end. The bore's own lengths, 10% longer, took it out through the cone.
        let p = poly(&[[30.0, 35.0], [30.0, 70.0], [27.5, 70.0], [27.5, 37.5], [17.5, 27.5], [17.5, 17.0], [15.0, 14.5], [15.0, 0.0], [17.3, 0.0], [17.3, 14.0], [20.0, 16.7], [20.0, 25.0]]);
        let sizes = turned_sizes(&p, [0.0, 0.0], [0.0, 1.0]).unwrap();
        let from: Vec<_> = sizes.iter().filter(|s| s.0.starts_with("shoulder")).map(|s| (s.0.as_str(), s.2, (s.3 * 1e6).round() / 1e6, s.5.0)).collect();
        assert_eq!(from, [("shoulder", 2, 2.5, Some(11)), ("shoulder_2", 4, 0.3, Some(9))], "{:?}", sized(&sizes));
        assert!(sizes.iter().all(|s| s.1 != DimensionKind::Length || ![32.5, 10.5].contains(&((s.3 * 1e6).round() / 1e6))), "{:?}", sized(&sizes));
    }

    #[test]
    fn an_inside_that_10_percent_more_takes_through_its_rim_is_named_by_the_rim() {
        // Golden dish-hole-rings: a 64 dish 16 high, 60 inside, a 3 mm floor with a 6 mm hole.
        let dish = |inside: f64| poly(&[[32.0, 0.0], [32.0, 16.0], [inside, 16.0], [inside, 3.0], [3.0, 3.0], [3.0, 0.0]]);
        let names = |inside: f64| turned_sizes(&dish(inside), [0.0, 0.0], [0.0, 1.0]).unwrap().iter().map(|s| (s.0.clone(), s.3, s.5.0)).collect::<Vec<_>>();
        let n = |s: &str, v: f64, to: Option<usize>| (s.to_string(), v, to);
        assert_eq!(names(30.0)[..3], [n("diameter", 64.0, None), n("wall", 2.0, Some(0)), n("diameter_2", 6.0, None)]);
        // A 4 mm rim takes 10% more.
        assert_eq!(names(28.0)[..3], [n("diameter", 64.0, None), n("diameter_2", 56.0, None), n("diameter_3", 6.0, None)]);
    }

    #[test]
    fn a_cones_wall_has_its_angle_on_both_sides() {
        // The owner's HYDRO_4: a tube with a spigot, and a cone at 40° inside it, down to a 24 mm pipe.
        let (tan, y) = (40f64.to_radians().tan(), 32.730960905);
        let p = poly(&[[37.5, 54.25], [35.0, 51.75], [35.0, 37.0], [32.0, 37.0], [32.0, 34.0], [66.0 - y, y], [10.0, y - (56.0 - y) / tan], [10.0, 0.0], [12.0, 0.0], [12.0, 31.311345285 - 22.688654715 / tan],
                       [34.688654715, 31.311345285], [35.0, 31.0], [35.0, 14.25], [29.75, 9.0], [29.75, 0.0], [34.75, 0.0], [34.75, 4.0], [32.25, 6.5], [32.25, 9.0], [37.5, 14.25]]);
        let sizes = turned_sizes(&p, [0.0, 0.0], [0.0, 1.0]).unwrap();
        let of = |i: usize| sizes.iter().filter(|s| s.2 == i).map(|s| s.0.as_str()).collect::<Vec<_>>();
        assert!(of(5).contains(&"angle_2") && of(9).contains(&"angle_2"), "{:?}", sized(&sizes));
        // The pipe inside then ends where the cone does: 5 mm long, and no size.
        assert!(!sizes.iter().any(|s| s.2 == 6 && s.1 == DimensionKind::Length), "{:?}", sized(&sizes));
    }

    #[test]
    fn a_spigot_keeps_its_step_when_every_length_is_round() {
        // The owner's 3-Way: a 115 tube 120 long, a 106 spigot 12 long, a 45° shoulder of 4.5.
        let p = poly(&[[53.0, 0.0], [53.0, -12.0], [57.5, -16.5], [57.5, -136.5], [0.0, -136.5], [0.0, 0.0]]);
        let sizes = turned_sizes(&p, [0.0, 0.0], [0.0, 1.0]).unwrap();
        assert_eq!(sized(&sizes), vec![("diameter", 2, 115.0, None), ("length", 4, 136.5, None), ("length_2", 0, 12.0, None), ("length_3", 1, 4.5, Some(SketchAxis::XAxis)), ("angle", 1, 45.0, Some(SketchAxis::YAxis))]);
    }

    #[test]
    fn a_chamfers_end_follows_the_flange_it_is_cut_from() {
        // Golden end-cap-drain: a 66 mm flange whose top edge has a 2 mm 45° chamfer up to 62 mm, and
        // a barbed 12 mm spout above it. The 62 named, 10% larger it was past the flange. The
        // chamfer's run and its angle set it instead.
        let cap = poly(&[[3.5, 20.0], [24.8, 20.0], [24.8, 0.0], [27.3, 0.0], [27.3, 14.0], [33.0, 14.0], [33.0, 20.0], [33.0, 21.0], [31.0, 23.0], [6.0, 23.0], [6.0, 30.0],
                         [7.5, 30.0], [6.0, 36.0], [7.5, 36.0], [6.0, 42.0], [6.0, 45.0], [3.5, 45.0]]);
        let sizes = turned_sizes(&cap, [0.0, 0.0], [0.0, 1.0]).unwrap();
        assert!(sizes.iter().any(|s| s.4 && (s.3 - 66.0).abs() < 1e-9), "{:?}", sized(&sizes));
        assert!(sizes.iter().all(|s| !(s.4 && (s.3 - 62.0).abs() < 1e-9)), "{:?}", sized(&sizes));
        assert!(sizes.iter().any(|s| s.1 == DimensionKind::Angle && s.2 == 6 && (s.3 - 45.0).abs() < 1e-9), "{:?}", sized(&sizes));
        assert!(sizes.iter().any(|s| s.2 == 6 && s.5.1 == Some(SketchAxis::XAxis) && (s.3 - 2.0).abs() < 1e-9), "{:?}", sized(&sizes));
        // Nothing is held: every point's radius is named or follows.
        assert!(sizes.iter().all(|s| s.0.parse::<f64>().is_err()), "{:?}", sized(&sizes));
    }

    #[test]
    fn a_shoulder_at_45_degrees_is_measured_by_its_step() {
        // A 75 mm tube on a 64.5 mm spigot. By its height, 10% more angle gave the spigot another
        // radius, and the lugs on it came loose (decision 131-p4h.1).
        let tube = poly(&[[29.75, 0.0], [32.25, 0.0], [32.25, 9.0], [37.5, 14.25], [37.5, 40.0], [35.0, 40.0], [35.0, 14.25], [29.75, 9.0]]);
        let sizes = turned_sizes(&tube, [0.0, 0.0], [0.0, 1.0]).unwrap();
        assert!(sizes.iter().any(|s| s.2 == 2 && (s.3 - 5.25).abs() < 1e-9 && s.5.1 == Some(SketchAxis::XAxis)), "{:?}", sized(&sizes));
    }

    #[test]
    fn a_line_split_at_a_point_is_one_line() {
        // A 45° cone from 20 mm to 36 mm across, split at 28 mm where a slot's edge crosses it.
        let split = poly(&[[10.0, 0.0], [10.0, 10.0], [14.0, 14.0], [18.0, 18.0], [18.0, 40.0], [0.0, 40.0], [0.0, 0.0]]);
        let (sizes, lp) = turned_profile(&split, [0.0, 0.0], [0.0, 1.0], true).unwrap();
        assert_eq!(lp.segs.len(), 6);
        assert!(sizes.iter().all(|s| (s.3 - 28.0).abs() > 1e-6), "{:?}", sized(&sizes));
        // Started at the split point, the last line and the first are the one line.
        let turned = poly(&[[14.0, 14.0], [18.0, 18.0], [18.0, 40.0], [0.0, 40.0], [0.0, 0.0], [10.0, 0.0], [10.0, 10.0]]);
        assert_eq!(straightened(&turned).segs.len(), 6);
        // A line run back on itself stays as it is.
        let back = poly(&[[0.0, 0.0], [10.0, 0.0], [4.0, 0.0], [4.0, 5.0], [0.0, 5.0]]);
        assert_eq!(straightened(&back).segs.len(), 5);
    }

    #[test]
    fn a_hubs_bottom_is_held_in_line_with_its_rings() {
        // A hub joined to its ring by a cone above them, both standing on one level. Through a
        // chain of sizes the hub's bottom came out 0.0000002 mm off the ring's.
        let wheel = poly(&[[8.0, 0.0], [10.0, 0.0], [10.0, 5.0], [24.0, 20.0], [24.0, 0.0], [30.0, 0.0], [30.0, 26.0], [8.0, 7.0]]);
        assert_eq!(level_lines(&wheel, [0.0, 0.0], [0.0, 1.0]), vec![[0, 4]]);
        let mut sk = program::Sketch::new(Plane::World { world: program::WorldPlane::XY, offset: Size::Number(0.0) }, vec![curves(&wheel)]);
        assert!(name_turned(&mut sk, &wheel, ([0.0, 0.0], [0.0, 1.0]), "base", 0.01, &mut Vec::new(), &mut Vec::new(), ([0.0; 3], [0.0, 1.0, 0.0])));
        assert_eq!(sk.constraints, vec![Constraint::Collinear([0, 4])]);
        // A square profile's levels follow from its lengths.
        assert!(level_lines(&poly(&[[0.0, 0.0], [10.0, 0.0], [10.0, 5.0], [6.0, 5.0], [6.0, 9.0], [4.0, 9.0], [4.0, 5.0], [0.0, 5.0]]), [0.0, 0.0], [0.0, 1.0]).is_empty());
    }

    #[test]
    fn a_chamfers_end_nothing_names_is_held_from_its_edge() {
        // An 80 mm tube, 68 inside, whose bore turns out 45° by 1.273 into a cone to 24 mm. That
        // corner has no round size: it is held 1.273 from the bore, and follows it.
        let cup = poly(&[[40.0, 0.0], [40.0, 50.0], [34.0, 50.0], [34.0, 30.0], [35.273, 28.727], [12.0, 6.1], [12.0, 0.0]]);
        let sizes = turned_sizes(&cup, [0.0, 0.0], [0.0, 1.0]).unwrap();
        let held: Vec<_> = sizes.iter().filter(|s| s.0.parse::<f64>().is_ok()).map(|s| (s.0.as_str(), s.2, s.5)).collect();
        assert_eq!(held, vec![("1.273", 3, (Some(2), Some(SketchAxis::XAxis)))], "{:?}", sized(&sizes));
        assert!(sizes.iter().any(|s| s.1 == DimensionKind::Angle && s.2 == 3 && (s.3 - 45.0).abs() < 1e-9), "{:?}", sized(&sizes));
    }

    #[test]
    fn a_point_nothing_names_is_held_where_it_is() {
        // Golden net-cup: the cup's inner side follows no size. Each of its points is held by its
        // radius, so the 66 mm flange grown 10% doesn't drag the inner rim through the 1.6 mm wall.
        let cup = poly(&[[30.0, 58.0], [33.0, 58.0], [33.0, 60.0], [28.660714025, 60.0], [27.281403636, 50.0], [21.488299563, 8.0], [20.605540973, 1.6],
                         [4.0, 1.6], [4.0, 0.0], [22.0, 0.0], [23.103448496, 8.0], [28.896551803, 50.0]]);
        let sizes = turned_sizes(&cup, [0.0, 0.0], [0.0, 1.0]).unwrap();
        let held: Vec<(usize, f64)> = sizes.iter().filter(|s| s.0.parse::<f64>().is_ok()).map(|s| (s.2, s.3)).collect();
        // The ends of curves 2 and 3: the inner rim, and the foot of the inner side (each side, split
        // where slots cross it, is one line).
        assert_eq!(held.iter().map(|h| h.0).collect::<Vec<_>>(), vec![2, 3], "{:?}", sized(&sizes));
        assert!(held.iter().all(|h| sizes.iter().any(|s| s.2 == h.0 && s.5.1 == Some(SketchAxis::XAxis) && !s.4)));
        assert!((held[0].1 - 28.660714025).abs() < 1e-9);
    }

    #[test]
    fn a_slopes_run_waits_for_both_its_radii() {
        // Golden net-cup's wall: two sloped sides of no round angle, whose radii nothing names. Naming
        // their runs along the axis left auto-constrain their lengths, and a run 10% longer than its
        // slope couldn't solve.
        let cup = poly(&[[30.0, 58.0], [33.0, 58.0], [33.0, 60.0], [28.660714025, 60.0], [27.281403636, 50.0], [21.488299563, 8.0], [20.605540973, 1.6],
                         [4.0, 1.6], [4.0, 0.0], [22.0, 0.0], [23.103448496, 8.0], [28.896551803, 50.0]]);
        let sizes = turned_sizes(&cup, [0.0, 0.0], [0.0, 1.0]).unwrap();
        // The inner side (curve 3) has neither radius set, and no run; the outer one (7) has both.
        let runs: Vec<usize> = sizes.iter().filter(|s| s.5.1 == Some(SketchAxis::YAxis)).map(|s| s.2).collect();
        assert_eq!(runs, vec![7], "{:?}", sized(&sizes));
    }

    #[test]
    fn a_shaft_on_both_sides_of_a_groove_shares_its_diameter() {
        // A 10 mm shaft with a circlip groove 9 mm across, 1.3 wide.
        let shaft = poly(&[[0.0, 0.0], [5.0, 0.0], [5.0, 45.0], [4.5, 45.0], [4.5, 46.3], [5.0, 46.3], [5.0, 60.0], [0.0, 60.0]]);
        let sizes = turned_sizes(&shaft, [0.0, 0.0], [0.0, 1.0]).unwrap();
        let diameters: Vec<(&str, usize, f64)> = sizes.iter().filter(|s| s.4).map(|s| (s.0.as_str(), s.2, s.3)).collect();
        assert_eq!(diameters, vec![("diameter", 1, 10.0), ("diameter", 5, 10.0), ("diameter_2", 3, 9.0)]);
        // The overall length, the groove's width and the shaft past it; the shaft before it follows.
        let lengths: Vec<(usize, f64)> = sizes.iter().filter(|s| !s.4).map(|s| (s.2, s.3)).collect();
        let want = [(7, 60.0), (3, 1.3), (5, 13.7)];
        assert_eq!(lengths.len(), want.len());
        assert!(lengths.iter().zip(want).all(|(l, w)| l.0 == w.0 && (l.1 - w.1).abs() < 1e-9), "{lengths:?}");
    }

    #[test]
    fn a_threads_diameter_is_no_parameter() {
        // The rod's 8 mm as an M8 thread's: the parameter goes, and the dimension with it.
        let mut p = Program::from_json(crate::program::BENT_ROD).unwrap();
        unname(&mut p, "rod_diameter");
        assert!(p.parameters.is_empty());
        let Op::Sweep(sw) = &p.features[0].op else { panic!() };
        assert!(sw.sketch.dimensions.is_empty());
        assert_eq!(p.check(), Ok(()));
    }

    #[test]
    fn a_round_branch_starts_from_the_axis_of_its_base() {
        // A 60 mm rod 100 long about Y, and a 20 mm branch square to it, 25 long from x = 15.
        let json = r#"{"schema": "stl-rebuild.program/1", "body_name": "tee", "parameters": [{"name": "h", "value": 25}],
          "features": [{"id": "Base", "kind": "revolve", "operation": "new", "axis": {"origin": [0, 0, 0], "dir": [0, 1, 0]},
            "sketch": {"plane": {"world": "XY", "offset": 0},
                       "loops": [[{"line": [[0, 0], [30, 0]]}, {"line": [[30, 0], [30, 100]]}, {"line": [[30, 100], [0, 100]]}, {"line": [[0, 100], [0, 0]]}]]}},
           {"id": "Branch 1", "kind": "extrude", "operation": "join",
            "sketch": {"plane": {"origin": [15, 0, 0], "x_dir": [0, 1, 0], "y_dir": [0, 0, 1]}, "loops": [[{"circle": {"center": [40, 0], "radius": 10}}]]},
            "extent": {"distance": "h", "direction": "positive"}}]}"#;
        let mut p = Program::from_json(json).unwrap();
        assert!(from_the_axis(&mut p));
        assert_eq!(p.parameters[0].value, 40.0);
        let Op::Extrude { sketch, .. } = &p.features[1].op else { panic!("an extrude") };
        assert_eq!(world_of(&sketch.plane, [40.0, 0.0]), Some([0.0, 40.0, 0.0]));
        // The same branch drawn from its outer end, at x = 40, inwards to x = 15.
        let inwards = json.replace("\"origin\": [15, 0, 0]", "\"origin\": [40, 0, 0]").replace("\"y_dir\": [0, 0, 1]}, \"loops\"", "\"y_dir\": [0, 0, -1]}, \"loops\"");
        let mut turned = Program::from_json(&inwards).unwrap();
        assert!(inwards != json && from_the_axis(&mut turned));
        let Op::Extrude { sketch: t, .. } = &turned.features[1].op else { panic!("an extrude") };
        assert_eq!((turned.parameters[0].value, &t.plane, &t.loops), (40.0, &sketch.plane, &sketch.loops));
        // It starts there already; it passes the axis by; its length is another feature's too.
        assert!(!from_the_axis(&mut p));
        let aside = json.replace("[40, 0], \"radius\"", "[40, 5], \"radius\"");
        assert!(aside != json && !from_the_axis(&mut Program::from_json(&aside).unwrap()));
        let mut shared = Program::from_json(json).unwrap();
        let mut second = shared.features[1].clone();
        second.id = "Branch 2".to_string();
        shared.features.push(second);
        assert!(!from_the_axis(&mut shared));
    }

    #[test]
    fn a_revolves_sizes_a_later_cut_is_drawn_from_are_no_parameters() {
        // A 20 mm rod 30 long about Y, and a cut drawn on its end (y 0) with an arc on its surface.
        let json = r#"{"schema": "stl-rebuild.program/1", "body_name": "rod",
          "parameters": [{"name": "d", "value": 20}, {"name": "h", "value": 30}, {"name": "e", "value": 10}],
          "features": [{"id": "Base", "kind": "revolve", "operation": "new", "axis": {"origin": [0, 0, 0], "dir": [0, 1, 0]},
            "sketch": {"plane": {"world": "XY", "offset": 0},
                       "loops": [[{"line": [[0, 0], [10, 0]]}, {"line": [[10, 0], [10, 30]]}, {"line": [[10, 30], [0, 30]]}, {"line": [[0, 30], [0, 0]]}]],
                       "dimensions": [{"name": "d / 2", "type": "distance", "curve": 1}, {"name": "h", "type": "length", "curve": 1}, {"name": "e", "type": "length", "curve": 2}]}},
           {"id": "Groove", "kind": "extrude", "operation": "cut",
            "sketch": {"plane": {"world": "XZ", "offset": 0},
                       "loops": [[{"arc": {"center": [0, 0], "radius": 10, "start": [10, 0], "end": [0, -10], "ccw": false}}, {"line": [[0, -10], [0, -8]]},
                                  {"arc": {"center": [0, 0], "radius": 8, "start": [0, -8], "end": [8, 0], "ccw": true}}, {"line": [[8, 0], [10, 0]]}]]},
            "extent": {"distance": 2, "direction": "positive"}}]}"#;
        let mut p = Program::from_json(json).unwrap();
        cut_from(&mut p);
        // The diameter its arc lies on and the length ending on its plane go; the cap's width stays.
        assert_eq!(p.parameters.iter().map(|q| q.name.as_str()).collect::<Vec<_>>(), vec!["e"]);
        assert_eq!(p.check(), Ok(()));
        // The same where the cut's plane is at a parameter: here one of no length.
        let mut at = Program::from_json(&json.replace(r#"{"world": "XZ", "offset": 0}"#, r#"{"world": "XZ", "offset": "z"}"#).replace(r#"{"name": "e", "value": 10}"#, r#"{"name": "e", "value": 10}, {"name": "z", "value": 0}"#)).unwrap();
        cut_from(&mut at);
        assert_eq!(at.parameters.iter().map(|q| q.name.as_str()).collect::<Vec<_>>(), vec!["e", "z"]);
    }

    #[test]
    fn a_cut_and_a_hole_at_a_revolves_end_go_with_its_length() {
        // A screw along Z: a head 8 high, up from the origin, on a shank down to -25. A socket and a hole
        // in the head's top, and a slot drawn on the shank's end.
        let json = r#"{"schema": "stl-rebuild.program/1", "body_name": "screw",
          "parameters": [{"name": "all", "value": 33}, {"name": "head", "value": 8}, {"name": "shank", "value": 25}],
          "features": [{"id": "Base", "kind": "revolve", "operation": "new", "axis": {"origin": [0, 0, 0], "dir": [0, 0, 1]},
            "sketch": {"plane": {"world": "XZ", "offset": 0},
                       "loops": [[{"line": [[0, -8], [0, 25]]}, {"line": [[0, 25], [4, 25]]}, {"line": [[4, 25], [4, 0]]}, {"line": [[4, 0], [6, 0]]}, {"line": [[6, 0], [6, -8]]}, {"line": [[6, -8], [0, -8]]}]],
                       "dimensions": [{"name": "all", "type": "length", "curve": 0}, {"name": "head", "type": "length", "curve": 4}, {"name": "shank", "type": "length", "curve": 2}]}},
           {"id": "Socket", "kind": "extrude", "operation": "cut",
            "sketch": {"plane": {"world": "XY", "offset": 8}, "loops": [[{"circle": {"center": [0, 0], "radius": 3}}]]},
            "extent": {"distance": 4, "direction": "negative"}},
           {"id": "Hole", "kind": "hole", "at": [[0, 0, 8]], "direction": [0, 0, -1], "diameter": 2, "depth": 6},
           {"id": "Slot", "kind": "extrude", "operation": "cut",
            "sketch": {"plane": {"world": "XY", "offset": -25}, "loops": [[{"circle": {"center": [0, 0], "radius": 1}}]]},
            "extent": {"distance": 1, "direction": "positive"}}]}"#;
        let mut p = Program::from_json(json).unwrap();
        cut_from(&mut p);
        let offset = |k: usize| match &p.features[k].op {
            Op::Extrude { sketch: program::Sketch { plane: Plane::World { offset, .. }, .. }, .. } | Op::Hole(program::Hole { plane: Some(Plane::World { offset, .. }), .. }) => offset.clone(),
            _ => panic!("a world plane"),
        };
        assert_eq!([1, 2, 3].map(offset), ["head", "head", "-shank"].map(|e| Size::Expr(e.to_string())));
        assert_eq!(p.parameters.len(), 3);
        assert_eq!(p.check(), Ok(()));
        // A head that doesn't start at the origin has no length to go with, and its sizes lose their names.
        let mut off = Program::from_json(&json.replace("[4, 0]", "[4, 1]").replace("[6, 0]", "[6, 1]").replace(r#""value": 8}"#, r#""value": 9}"#).replace(r#""value": 25}"#, r#""value": 24}"#)).unwrap();
        cut_from(&mut off);
        assert!(off.parameters.is_empty(), "{:?}", off.parameters);
    }

    #[test]
    fn a_tray_inside_a_tube_is_named_by_its_gap_to_the_tube() {
        // A tube 60 across with a 2.5 wall, and a tray (an L) from radius 8 to `r` inside it.
        let named = |r: f64| {
            let tube = poly(&[[27.5, 0.0], [30.0, 0.0], [30.0, 40.0], [27.5, 40.0]]);
            let tray = poly(&[[8.0, 0.0], [r, 0.0], [r, 20.0], [r - 2.0, 20.0], [r - 2.0, 4.0], [8.0, 4.0]]);
            let mut sk = program::Sketch::new(program::Plane::World { world: program::WorldPlane::XY, offset: Size::Number(0.0) }, vec![curves(&tube), curves(&tray)]);
            let (mut params, mut diameters, axis) = (Vec::new(), Vec::new(), ([0.0; 3], [0.0, 1.0, 0.0]));
            let on = ([0.0, 0.0], [0.0, 1.0]);
            assert!(name_turned(&mut sk, &tube, on, "base", 0.01, &mut params, &mut diameters, axis));
            name_inner(&mut sk, 1, &tray, on, 0.01, &mut params, &mut diameters, axis);
            let of_tray: Vec<(String, usize, Option<usize>)> = sk.dimensions.iter().filter(|d| d.curve >= 4).map(|d| (d.name.clone(), d.curve, d.to)).collect();
            (of_tray, params.into_iter().map(|p| (p.name, p.value)).collect::<Vec<_>>())
        };
        // 2 mm inside the tube's bore (its curve 3): the gap, on the tray's outside (its curve 1).
        let (dims, params) = named(25.5);
        assert!(dims.contains(&("base_2_gap".to_string(), 5, Some(3))), "{dims:?}");
        assert!(params.contains(&("base_2_gap".to_string(), 2.0)), "{params:?}");
        assert!(!params.iter().any(|p| (p.1 - 51.0).abs() < 1e-6), "{params:?}");
        // Far inside it: a diameter of its own.
        let (dims, params) = named(18.0);
        assert!(dims.contains(&("base_2_diameter / 2".to_string(), 5, None)), "{dims:?}");
        assert!(params.contains(&("base_2_diameter".to_string(), 36.0)), "{params:?}");
    }

    #[test]
    fn a_turned_profile_about_an_axis_off_the_origin_is_not_named_by_diameters() {
        let shaft = poly(&[[5.0, 0.0], [15.0, 0.0], [15.0, 30.0], [5.0, 30.0]]);
        assert!(turned_sizes(&shaft, [5.0, 0.0], [0.0, 1.0]).is_none());
        // About the sketch's x axis, the same.
        let along_x = poly(&[[0.0, 0.0], [30.0, 0.0], [30.0, 10.0], [0.0, 10.0]]);
        let sizes = turned_sizes(&along_x, [0.0, 0.0], [1.0, 0.0]).unwrap();
        assert_eq!(sizes.iter().map(|s| (s.0.as_str(), s.3)).collect::<Vec<_>>(), vec![("diameter", 20.0), ("length", 30.0)]);
    }

    #[test]
    fn a_cut_back_from_a_floor_starts_at_the_floors_depth() {
        // A slot 5 deep, and cuts back from 5 (under its lip), from 7, and on from 5.
        let cut = |id: &str, at: f64, by: &str, way: &str| {
            format!(r#"{{"id": "{id}", "kind": "extrude", "operation": "cut", "extent": {{"distance": "{by}", "direction": "{way}"}},
              "sketch": {{"plane": {{"world": "XY", "offset": {at}}}, "loops": [[{{"circle": {{"center": [0, 0], "radius": 2}}}}]]}}}}"#)
        };
        let json = format!(r#"{{"schema": "stl-rebuild.program/1", "body_name": "b",
          "parameters": [{{"name": "h", "value": 20}}, {{"name": "deep", "value": 5}}, {{"name": "under", "value": 2}}],
          "features": [{{"id": "Base", "kind": "extrude", "operation": "new", "extent": {{"distance": "h", "direction": "positive"}},
            "sketch": {{"plane": {{"world": "XY", "offset": 0}}, "loops": [[{{"circle": {{"center": [0, 0], "radius": 10}}}}]]}}}},
            {}, {}, {}, {}]}}"#, cut("Slot", 0.0, "deep", "positive"), cut("Under", 5.0, "under", "negative"), cut("Other", 7.0, "under", "negative"), cut("On", 5.0, "under", "positive"));
        let mut p = Program::from_json(&json).unwrap();
        share_floors(&mut p);
        let at = |k: usize| match &p.features[k].op {
            Op::Extrude { sketch, .. } => match &sketch.plane {
                Plane::World { offset, .. } => offset.clone(),
                _ => panic!(),
            },
            _ => panic!(),
        };
        assert_eq!([at(1), at(2), at(3), at(4)], [Size::Number(0.0), Size::Expr("deep".into()), Size::Number(7.0), Size::Number(5.0)]);
        assert_eq!(p.check(), Ok(()));
    }

    /// A plate 60 x 60 x 5 with a boss 20 across up to z 15, its rim chamfered 1 mm, and two
    /// opposite slots 40 degrees wide in the boss's side: from radius 7 out, from the top down to z 8.
    fn slotted_boss() -> crate::mesh::Mesh {
        let full: &[[f64; 2]] = &[[0.0, 0.0], [30.0, 0.0], [30.0, 5.0], [10.0, 5.0], [10.0, 8.0], [10.0, 14.0], [9.0, 15.0], [7.0, 15.0], [0.0, 15.0]];
        let cut: &[[f64; 2]] = &[[0.0, 0.0], [30.0, 0.0], [30.0, 5.0], [10.0, 5.0], [10.0, 8.0], [7.0, 8.0], [7.0, 15.0], [0.0, 15.0]];
        let side = [[7.0, 8.0], [10.0, 8.0], [10.0, 14.0], [9.0, 15.0], [7.0, 15.0]];
        let at = |j: usize, q: [f64; 2]| {
            let a = std::f64::consts::TAU * (j % 72) as f64 / 72.0;
            // The plate's edge is square, the rest round.
            let r = if q[0] == 30.0 { 30.0 / a.cos().abs().max(a.sin().abs()) } else { q[0] };
            [r * a.cos(), r * a.sin(), q[1]]
        };
        let mut soup = crate::stl::Soup::default();
        for j in 0..72 {
            for w in (if j % 36 < 8 { cut } else { full }).windows(2) {
                let (p, q) = (w[0], w[1]);
                if p[0] > 0.0 {
                    soup.triangles.push([at(j, p), at(j + 1, p), at(j + 1, q)]);
                }
                if q[0] > 0.0 {
                    soup.triangles.push([at(j, p), at(j + 1, q), at(j, q)]);
                }
            }
        }
        for (j, k) in [0, 36].into_iter().flat_map(|j| (1..4).map(move |k| (j, k))) {
            soup.triangles.push([at(j + 8, side[0]), at(j + 8, side[k]), at(j + 8, side[k + 1])]);
            soup.triangles.push([at(j, side[0]), at(j, side[k + 1]), at(j, side[k])]);
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_spigot_on_a_bends_end_is_a_turned_piece_that_carries_on() {
        let mesh = elbow(true, 1);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (tree, _, cands) = tree_and_candidates(&mesh, 0.05, u64::MAX, "Elbow");
        let spigot = cands.iter().find_map(|c| if let Shape::Revolve(r) = &c.shape { (r.branch && r.angle.is_none()).then_some(r) } else { None }).expect("a spigot");
        // Its own section, ending where the bend starts, with its bore.
        assert_eq!(spigot.loops.len(), 1);
        assert!((spigot.loops[0].area() - (2.5 * 16.7 + 0.5 * 2.7 * 2.7)).abs() < 1e-2, "{}", spigot.loops[0].area());
        // The tree is the bend and the spigot, both turned, and it is the part.
        let kinds: Vec<&str> = tree.kinds.iter().map(|k| k.1).collect();
        assert_eq!(kinds, ["revolve", "revolve"]);
        // Against finer facets: a few of the tester's volume points fall between a coarse facet and
        // the round wall it stands for.
        let (score, _) = crate::evaluate::score(&tree.program, &elbow(true, 4), 0.05).expect("a score");
        assert!(score.surface_share.max(score.volume_share) <= 2e-3, "{score:?}");
    }

    #[test]
    fn a_bosss_rim_is_chamfered_before_slots_split_it() {
        let mesh = slotted_boss();
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (tree, _, _) = tree_and_candidates(&mesh, 0.05, u64::MAX, "Knob");
        let ids: Vec<&str> = tree.program.features.iter().map(|f| f.id.as_str()).collect();
        assert_eq!(ids[..4], ["Base", "Boss 1", "Chamfer 1", "Step 1"], "{ids:?}");
        assert_eq!(ids.iter().filter(|i| i.starts_with("Chamfer")).count(), 1, "{ids:?}");
        let Op::Chamfer(ch) = &tree.program.features[2].op else { panic!("a chamfer") };
        assert_eq!(ch.edges.len(), 1);
    }

    /// A tube 20 across, 15 high and 5 thick with its outer top edge chamfered, and two opposite slits
    /// 40 degrees wide right through its wall, from the top down to z 8.
    fn slit_tube() -> crate::mesh::Mesh {
        let full: &[[f64; 2]] = &[[5.0, 0.0], [10.0, 0.0], [10.0, 8.0], [10.0, 14.0], [9.0, 15.0], [5.0, 15.0], [5.0, 8.0], [5.0, 0.0]];
        let cut: &[[f64; 2]] = &[[5.0, 0.0], [10.0, 0.0], [10.0, 8.0], [5.0, 8.0], [5.0, 0.0]];
        let at = |j: usize, q: [f64; 2]| {
            let a = std::f64::consts::TAU * (j % 72) as f64 / 72.0;
            [q[0] * a.cos(), q[0] * a.sin(), q[1]]
        };
        let mut soup = crate::stl::Soup::default();
        for j in 0..72 {
            for w in (if j % 36 < 8 { cut } else { full }).windows(2) {
                soup.triangles.extend([[at(j, w[0]), at(j + 1, w[0]), at(j + 1, w[1])], [at(j, w[0]), at(j + 1, w[1]), at(j, w[1])]]);
            }
        }
        let side = [[5.0, 8.0], [10.0, 8.0], [10.0, 14.0], [9.0, 15.0], [5.0, 15.0]];
        for (j, k) in [0, 36].into_iter().flat_map(|j| (1..4).map(move |k| (j, k))) {
            soup.triangles.push([at(j + 8, side[0]), at(j + 8, side[k]), at(j + 8, side[k + 1])]);
            soup.triangles.push([at(j, side[0]), at(j, side[k + 1]), at(j, side[k])]);
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_tubes_rim_is_chamfered_before_slits_cut_its_end_in_pieces() {
        // The slits leave the tube's end as two faces, and its outside as one.
        let mesh = slit_tube();
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (tree, _, _) = tree_and_candidates(&mesh, 0.05, u64::MAX, "Adapter");
        let ids: Vec<&str> = tree.program.features.iter().map(|f| f.id.as_str()).collect();
        assert_eq!(ids[..2], ["Base", "Chamfer 1"], "{ids:?}");
        let Op::Chamfer(ch) = &tree.program.features[1].op else { panic!("a chamfer") };
        assert!(ch.edges.len() == 1 && !ids.contains(&"Chamfer 2"), "{ids:?}");
    }

    /// A plate 60 x 40 x 4 with 5 mm rounds at its corners, and with `boss` a block 3 high on it, 4 mm
    /// inside its edges.
    fn rounded_plate(boss: bool) -> crate::mesh::Mesh {
        // Each corner's round, as points (x, y), and the block's corner beside it.
        let ring: Vec<([f64; 2], [f64; 2])> = [(1.0, 1.0, 0.0), (-1.0, 1.0, 0.25), (-1.0, -1.0, 0.5), (1.0, -1.0, 0.75)].iter().flat_map(|&(x, y, turn)| {
            (0..=12).map(move |k| {
                let a = std::f64::consts::TAU * (turn + k as f64 / 48.0);
                ([x * 25.0 + 5.0 * a.cos(), y * 15.0 + 5.0 * a.sin()], [x * 26.0, y * 16.0])
            })
        }).collect();
        let at = |q: [f64; 2], z: f64| [q[0], q[1], z];
        let mut soup = crate::stl::Soup::default();
        let mut quad = |p: V3, q: V3, r: V3, s: V3| soup.triangles.extend([[p, q, r], [p, r, s]].into_iter().filter(|t| t[0] != t[1] && t[1] != t[2] && t[2] != t[0]));
        for j in 0..ring.len() {
            let ((a, c), (b, d)) = (ring[j], ring[(j + 1) % ring.len()]);
            quad(at(a, 0.0), at(b, 0.0), at(b, 4.0), at(a, 4.0));
            quad([0.0; 3], at(b, 0.0), at(a, 0.0), [0.0; 3]);
            let top = if boss { 7.0 } else { 4.0 };
            quad(at(a, 4.0), at(b, 4.0), at(d, 4.0), at(c, 4.0));
            quad(at(c, 4.0), at(d, 4.0), at(d, top), at(c, top));
            quad([0.0, 0.0, top], at(c, top), at(d, top), [0.0, 0.0, top]);
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_plates_corners_are_rounded_before_a_boss_goes_on_it() {
        let ids = |boss: bool| {
            let mesh = rounded_plate(boss);
            assert!(mesh.stats().closed(), "{:?}", mesh.stats());
            tree(&mesh, 0.05, u64::MAX, "Lid").0.program.features.iter().map(|f| f.id.clone()).collect::<Vec<_>>()
        };
        assert_eq!(ids(true), ["Base", "Fillet 1", "Boss 1"]);
        assert_eq!(ids(false), ["Base", "Fillet 1"]);
    }

    #[test]
    fn a_rooms_corners_are_finished_before_the_doorway_beside_them() {
        // A 20 mm block with a room 10 square, two of its corners cut off by 1 mm, and a doorway 9 mm
        // wide through its +x wall that takes the middle of one of them.
        let across = [-10.0, -5.0, -4.0, 4.0, 5.0, 10.0];
        let mut mesh = crate::recognise::extrude::walled_tests::cells(&across, &across, &[0.0, 4.0, 5.0, 10.0, 16.0], &|i, j, k| {
            let ring = |i: i32| (0..5).contains(&i);
            let room = (1..4).contains(&i) && (1..4).contains(&j) && !matches!((i, j), (1, 1) | (3, 3));
            let doorway = i >= 3 && (2..4).contains(&j) && k == 2;
            ring(i) && ring(j) && (0..4).contains(&k) && (k == 0 || !room && !doorway)
        });
        for v in &mut mesh.vertices {
            if v[0] == v[1] && v[0].abs() == 4.0 && v[2] >= 4.0 {
                *v = [v[0] * 1.125, v[1] * 1.125, v[2]];
            }
        }
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (tree, _, _) = tree_and_candidates(&mesh, 0.05, u64::MAX, "Room");
        let ids: Vec<&str> = tree.program.features.iter().map(|f| f.id.as_str()).collect();
        assert_eq!((&ids[..3], ids.len()), (&["Base", "Pocket 1", "Chamfer 1"][..], 4), "{ids:?}");
    }

    #[test]
    fn pieces_of_one_rim_are_between_the_same_two_faces() {
        let piece = |supports: [u32; 2]| crate::blends::Blend { face: 9, kind: BlendKind::Chamfer { d1: 1.0, d2: 1.0 }, supports, sharp_edge: Vec::new(), convex: true };
        assert!(same_rim(&piece([1, 2]), &piece([1, 2])) && same_rim(&piece([1, 2]), &piece([2, 1])));
        assert!(!same_rim(&piece([1, 2]), &piece([1, 3])));
    }

    #[test]
    fn a_spokes_end_on_a_turned_wall_follows_its_size() {
        // A tube 24 inside with a 3 wall, and a spoke 6 wide from radius 6 to its inside.
        let (x, w) = (27f64.sqrt(), 135f64.sqrt());
        let json = format!(
            r#"{{"schema": "stl-rebuild.program/1", "body_name": "tube", "parameters": [{{"name": "d", "value": 30}}, {{"name": "wall", "value": 3}}], "features": [
            {{"id": "Base", "kind": "revolve", "operation": "new", "axis": {{"origin": [0, 0, 0], "dir": [0, 1, 0]}},
              "sketch": {{"plane": {{"world": "XY", "offset": 0}},
                "loops": [[{{"line": [[15, 0], [15, 20]]}}, {{"line": [[15, 20], [12, 20]]}}, {{"line": [[12, 20], [12, 0]]}}, {{"line": [[12, 0], [15, 0]]}}]],
                "dimensions": [{{"name": "d / 2", "type": "distance", "curve": 0}}, {{"name": "wall", "type": "distance", "curve": 2, "to": 0}}]}}}},
            {{"id": "Spoke", "kind": "extrude", "operation": "join", "extent": {{"distance": 2, "direction": "positive"}},
              "sketch": {{"plane": {{"world": "XZ", "offset": 0}}, "loops": [[{{"line": [[{x}, -3], [{w}, -3]]}},
                {{"arc": {{"center": [0, 0], "radius": 12, "start": [{w}, -3], "end": [{w}, 3], "ccw": true}}}}, {{"line": [[{w}, 3], [{x}, 3]]}},
                {{"arc": {{"center": [0, 0], "radius": 6, "start": [{x}, 3], "end": [{x}, -3], "ccw": false}}}}]]}}}}]}}"#
        );
        let ends = |json: &str| {
            let mut p = Program::from_json(json).unwrap();
            ends_follow(&mut p);
            assert_eq!(p.check(), Ok(()));
            let Op::Extrude { sketch, .. } = &p.features[1].op else { panic!() };
            sketch.dimensions.iter().map(|d| (d.curve, d.kind, d.name.clone())).collect::<Vec<_>>()
        };
        // The end on the tube's inside by the tube's sizes; the other held.
        assert_eq!(ends(&json), [(1, DimensionKind::Radius, "d / 2 - wall".to_string()), (3, DimensionKind::Radius, "6".to_string())]);
        // A cut keeps what it had, and so does a join no named wall ends.
        assert!(ends(&json.replace(r#""operation": "join""#, r#""operation": "cut""#)).is_empty());
        assert!(ends(&json.replace(r#""radius": 12"#, r#""radius": 12.5"#)).is_empty());
        // Drawn 5 from the axis and run out to the middle of the tube's wall: as far as its sizes
        // say, either way out. A length that ends elsewhere stays a parameter.
        let whole = &json;
        let along = |offset: f64, way: &str, by: f64| {
            let json = format!(
                r#"{{"world": "YZ", "offset": {offset}}}, "loops": [[{{"line": [[0, -3], [2, -1]]}}, {{"line": [[2, -1], [2, 1]]}}, {{"line": [[2, 1], [0, 3]]}}, {{"line": [[0, 3], [0, -3]]}}]]}}}}]}}"#
            );
            let base = whole.split(r#"{"id": "Spoke""#).next().unwrap().replace(r#"{"name": "wall", "value": 3}"#, &format!(r#"{{"name": "wall", "value": 3}}, {{"name": "l", "value": {by}}}"#));
            let mut p = Program::from_json(&format!(r#"{base}{{"id": "Spoke", "kind": "extrude", "operation": "join", "extent": {{"distance": "l", "direction": "{way}"}}, "sketch": {{"plane": {json}"#)).unwrap();
            ends_follow(&mut p);
            assert_eq!(p.check(), Ok(()));
            let Op::Extrude { extent, .. } = &p.features[1].op else { panic!() };
            (extent.distance.clone().unwrap(), p.parameters.iter().any(|q| q.name == "l"))
        };
        let by_wall = Size::Expr("(d / 2 - wall + d / 2) / 2 - 5".to_string());
        assert_eq!(along(5.0, "positive", 8.5), (by_wall.clone(), false));
        assert_eq!(along(-5.0, "negative", 8.5), (by_wall, false));
        assert_eq!(along(5.0, "positive", 6.0), (Size::Expr("l".to_string()), true));
    }

    #[test]
    fn holes_over_part_of_a_circle_are_a_pattern_spanning_first_to_last() {
        // Five holes from 0° to 120° on a 40 mm radius, out of order.
        let pts: Vec<V3> = [60.0, 0.0, 120.0, 30.0, 90.0].iter().map(|d: &f64| [40.0 * d.to_radians().cos(), 40.0 * d.to_radians().sin(), 10.0]).collect();
        let mut named = Vec::new();
        let (seed, pattern) = pattern_of(&pts, [0.0, 0.0, -1.0], 0.01, 1e-3, true, &mut |n, v| {
            named.push((n.to_string(), v));
            n.to_string()
        });
        assert_eq!(seed.len(), 1);
        assert!((seed[0][0] - 40.0).abs() < 1e-9 && seed[0][1].abs() < 1e-9, "the seed is the first counterclockwise");
        let Some(Pattern::Circular { count, angle: Some(Size::Expr(a)), axis, .. }) = pattern else { panic!("a partial circular pattern") };
        assert_eq!(count, 5);
        assert_eq!(a, "angle");
        assert_eq!(named, vec![("angle".to_string(), 120.0)]);
        assert_eq!(axis.dir, [0.0, 0.0, 1.0]);
        assert!(geom::norm(axis.origin).abs() < 1e-5 || (axis.origin[0].abs() < 1e-5 && axis.origin[1].abs() < 1e-5));
    }

    #[test]
    fn a_ring_is_drawn_from_the_copy_on_an_axis() {
        // Six round the origin, listed from the one at 60 degrees; and three with none on an axis.
        let ring = |from: f64, step: f64, n: u32| -> Vec<V3> { (0..n).map(|k| (from + step * f64::from(k)).to_radians()).map(|a| [24.0 * a.cos(), 24.0 * a.sin(), 5.0]).collect() };
        let six = ring(60.0, 60.0, 6);
        let (seed, pattern) = pattern_of(&six, [0.0, 0.0, 1.0], 0.01, 1e-3, false, &mut |n, _| n.to_string());
        assert!(matches!(pattern, Some(Pattern::Circular { count: 6, .. })) && seed == [six[2]], "{seed:?}");
        let three = ring(20.0, 120.0, 3);
        assert_eq!(pattern_of(&three, [0.0, 0.0, 1.0], 0.01, 1e-3, false, &mut |n, _| n.to_string()).0, [three[0]]);
    }

    #[test]
    fn a_ring_of_holes_has_its_circles_diameter_where_that_is_round() {
        // Golden flange-oring-groove: six holes on a circle of 66, not at the origin.
        let ring = |across: f64| Hole {
            at: vec![[5.0 + 0.5 * across, 0.0, 12.0]],
            direction: Some([0.0, 0.0, -1.0]),
            diameter: 9.0.into(),
            depth: None,
            counterbore: None,
            countersink: None,
            tip_angle: None,
            pattern: Some(Pattern::Circular { axis: program::Axis { origin: [5.0, 0.0, 0.0], dir: [0.0, 0.0, -1.0] }, count: 6, angle: None, counted: None }),
            circle: None, spacing: None,
            plane: None,
            face: None,
        };
        let mut params = Vec::new();
        let h = on_circle(ring(66.0), "hole_1", &mut params);
        assert_eq!(h.circle, Some(Size::Expr("hole_1_circle_diameter".into())));
        assert_eq!(params[0].value, 66.0);
        // Seen from the middle, at the holes' own level.
        assert_eq!(h.on_circle(h.at[0]), Some(([5.0, 0.0, 12.0], [1.0, 0.0, 0.0])));
        assert_eq!(on_circle(ring(66.123_4), "hole_2", &mut params).circle, None);
        assert_eq!(on_circle(Hole { pattern: None, ..ring(66.0) }, "hole_3", &mut params).circle, None);
        assert_eq!(params.len(), 1);
    }

    #[test]
    fn staggered_holes_have_one_spacing() {
        let pts: Vec<V3> = (0..4).flat_map(|r| (0..5).map(move |i| [8.0 * f64::from(i) + 4.0 * f64::from(r % 2), f64::from(r) * 48f64.sqrt(), 3.0])).collect();
        let mut sizes = Vec::new();
        let (seed, pattern) = pattern_of(&pts, [0.0, 0.0, 1.0], 0.01, 1e-3, true, &mut |n, v| {
            sizes.push(v);
            n.to_string()
        });
        let Some(Pattern::Grid { dir1, dir2: Some(dir2), spacing1, spacing2: Some(spacing2), .. }) = &pattern else { panic!("{pattern:?}") };
        assert_eq!((seed.len(), &sizes[..], spacing1), (1, &[8.0][..], spacing2));
        assert!((geom::dot(*dir1, *dir2).abs() - 0.5).abs() < 1e-5, "60 degrees: {dir1:?} {dir2:?}");
        // Not where the copies aren't the first one moved.
        assert!(pattern_of(&pts, [0.0, 0.0, 1.0], 0.01, 1e-3, false, &mut |n, _| n.to_string()).1.is_none());
    }

    #[test]
    fn uneven_holes_on_an_arc_are_no_pattern() {
        let pts: Vec<V3> = [0.0, 30.0, 70.0].iter().map(|d: &f64| [40.0 * d.to_radians().cos(), 40.0 * d.to_radians().sin(), 0.0]).collect();
        let (seed, pattern) = pattern_of(&pts, [0.0, 0.0, 1.0], 0.01, 1e-3, true, &mut |n, _| n.to_string());
        assert!(pattern.is_none());
        assert_eq!(seed.len(), 3);
    }

    #[test]
    fn two_steps_a_groove_parts_are_one_outline() {
        // 100 x 14 x 32 with a V groove 4 deep up the middle of its front, and a step 3 x 3 along the
        // top of that front, which the groove parts in two.
        let mut soup = crate::stl::Soup::default();
        // Each a fan from its first corner, turned to face `out`.
        let mut fan = |out: V3, ring: &[V3]| {
            for w in ring[1..].windows(2) {
                let t = [ring[0], w[0], w[1]];
                let n = geom::cross(geom::sub(t[1], t[0]), geom::sub(t[2], t[0]));
                if geom::norm(n) > 1e-9 {
                    soup.triangles.push(if geom::dot(n, out) > 0.0 { t } else { [t[0], t[2], t[1]] });
                }
            }
        };
        fan([0.0, 0.0, -1.0], &[[0.0, 4.0, 0.0], [4.0, 0.0, 0.0], [50.0, 0.0, 0.0], [50.0, 14.0, 0.0], [-50.0, 14.0, 0.0], [-50.0, 0.0, 0.0], [-4.0, 0.0, 0.0]]);
        fan([0.0, 0.0, 1.0], &[[0.0, 4.0, 32.0], [1.0, 3.0, 32.0], [50.0, 3.0, 32.0], [50.0, 14.0, 32.0], [-50.0, 14.0, 32.0], [-50.0, 3.0, 32.0], [-1.0, 3.0, 32.0]]);
        fan([0.0, 1.0, 0.0], &[[-50.0, 14.0, 0.0], [50.0, 14.0, 0.0], [50.0, 14.0, 32.0], [-50.0, 14.0, 32.0]]);
        for x in [1.0, -1.0] {
            fan([0.0, 0.0, 1.0], &[[x, 3.0, 29.0], [4.0 * x, 0.0, 29.0], [50.0 * x, 0.0, 29.0], [50.0 * x, 3.0, 29.0]]);
            fan([0.0, -1.0, 0.0], &[[4.0 * x, 0.0, 0.0], [50.0 * x, 0.0, 0.0], [50.0 * x, 0.0, 29.0], [4.0 * x, 0.0, 29.0]]);
            fan([0.0, -1.0, 0.0], &[[x, 3.0, 29.0], [50.0 * x, 3.0, 29.0], [50.0 * x, 3.0, 32.0], [x, 3.0, 32.0]]);
            fan([x, 0.0, 0.0], &[[50.0 * x, 3.0, 29.0], [50.0 * x, 0.0, 29.0], [50.0 * x, 0.0, 0.0], [50.0 * x, 14.0, 0.0], [50.0 * x, 14.0, 32.0], [50.0 * x, 3.0, 32.0]]);
            fan([-x, -1.0, 0.0], &[[x, 3.0, 29.0], [4.0 * x, 0.0, 29.0], [4.0 * x, 0.0, 0.0], [0.0, 4.0, 0.0], [0.0, 4.0, 32.0], [x, 3.0, 32.0]]);
        }
        let mesh = crate::mesh::Mesh::weld(&soup, 1e-9);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let read = Reading::new(&mesh, 0.05, u64::MAX);
        let part = Part::new(&read.mesh, &read.model, &read.sharp, &read.blends, read.tol);
        // The whole outline from the foot, and the two halves of the step.
        let upright = |c: &Candidate| matches!(&c.shape, Shape::Prism(p) if p.frame.normal[2].abs() > 0.999);
        let base = read.candidates.iter().position(|c| c.kind == Kind::Prism && upright(c)).expect("a base");
        let steps = (0..read.candidates.len()).filter(|&i| read.candidates[i].kind == Kind::Step && upright(&read.candidates[i]));
        let t = build(&part, &read.candidates, "Jaw", std::iter::once(base).chain(steps).collect());
        let loops: Vec<usize> = t.program.features.iter().filter_map(|f| match &f.op {
            Op::Extrude { sketch, operation: Operation::Cut, .. } => Some(sketch.loops.len()),
            _ => None,
        }).collect();
        assert!(loops == [1], "{loops:?} {:?}", read.candidates.iter().map(|c| c.kind).collect::<Vec<_>>());
    }

    #[test]
    fn only_a_marked_cut_is_a_wider_form() {
        let step = |wide: f64, confidence: f64| Candidate { kind: Kind::Step, confidence, ..block([0.0, wide], [0.0, 4.0], [0.0, 5.0], false) };
        // The same floor and depth over a larger outline is a cut of its own (Nut3).
        assert!(wider_forms(&[step(10.0, 0.9), step(14.0, 0.9)]).is_empty());
        assert_eq!(wider_forms(&[step(10.0, 0.9), step(14.0, WIDER)]), HashMap::from([(0, 1)]));
    }

    #[test]
    fn a_blocks_chamfer_comes_before_the_rib_that_meets_it() {
        // 40 x 30 x 20, its top front edge chamfered by 3, and a rib 10 wide on its front whose top
        // meets the chamfer (decision 9-p15.2).
        let block = [[30.0, 0.0], [30.0, 20.0], [3.0, 20.0], [0.0, 17.0], [0.0, 5.0], [0.0, 0.0]];
        let ribbed = [[30.0, 0.0], [30.0, 20.0], [3.0, 20.0], [0.0, 17.0], [-5.0, 17.0], [-5.0, 5.0], [0.0, 5.0], [0.0, 0.0]];
        let mut soup = crate::stl::Soup::default();
        for (x0, x1, ring) in [(0.0, 15.0, &block[..]), (15.0, 25.0, &ribbed[..]), (25.0, 40.0, &block[..])] {
            for (i, a) in ring.iter().enumerate() {
                let b = ring[(i + 1) % ring.len()];
                let at = |x: f64, q: [f64; 2]| [x, q[0], q[1]];
                soup.triangles.extend([[at(x0, *a), at(x1, b), at(x1, *a)], [at(x0, *a), at(x0, b), at(x1, b)]]);
            }
        }
        let rib = [[-5.0, 5.0], [0.0, 5.0], [0.0, 17.0], [-5.0, 17.0]];
        for (low, high, ring) in [(0.0, 40.0, &block[..]), (15.0, 25.0, &rib[..])] {
            for w in ring[1..].windows(2) {
                let tri = |x: f64| [ring[0], w[0], w[1]].map(|q| [x, q[0], q[1]]);
                let [a, b, c] = tri(low);
                soup.triangles.extend([tri(high), [a, c, b]]);
            }
        }
        let mesh = crate::mesh::Mesh::weld(&soup, 1e-9);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let t = Reading::new(&mesh, 0.05, u64::MAX).tree(Some(search::WORK), "Block", &[]).0;
        assert!(t.gaps.is_empty(), "{:?}", t.gaps);
        assert_eq!(t.kinds.iter().map(|k| k.1).nth(1), Some("chamfer"), "{:?}", t.kinds);
    }
}
