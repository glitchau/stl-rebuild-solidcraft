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

use crate::blends::BlendKind;
use crate::faces::EdgeKind;
use crate::geom::{self, V3};
use crate::profile::{self, Loop, Seg};
use crate::program::{
    self, Chamfer, Curve, Dimension, DimensionKind, EdgeRef, Explains, Extent, ExtentDirection, Feature, Fillet, Hole, Leftover, Op, Operation, Parameter, Pattern, Plane, Program, Size, Unit,
    WorldPlane,
};
use crate::recognise::{Candidate, Kind, Part, Shape};

/// A region of faces no feature explains.
#[derive(Debug, Clone)]
pub struct Gap {
    pub faces: Vec<u32>,
    pub area: f64,
    /// The kinds of surface in it (plane, cylinder, freeform...).
    pub kinds: Vec<String>,
    pub centre: V3,
    pub min: V3,
    pub max: V3,
}

#[derive(Debug, Clone)]
pub struct Tree {
    pub program: Program,
    pub gaps: Vec<Gap>,
    /// The share of the part's area its features explain.
    pub explained: f64,
    /// For each Program feature (by id), the candidate kind it came from.
    pub kinds: Vec<(String, &'static str)>,
}

/// What a set of candidates explains.
#[derive(Clone, Default)]
struct Cover {
    whole: Vec<bool>,
    /// Per face, per direction: covered intervals.
    spans: HashMap<(u32, usize), Vec<(f64, f64)>>,
}

struct Ctx<'a> {
    part: &'a Part<'a>,
    dirs: Vec<V3>,
    total: f64,
    /// Faces to explain: the sharp model's faces.
    wanted: Vec<bool>,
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

impl Cover {
    fn new(n: usize) -> Cover {
        Cover { whole: vec![false; n], spans: HashMap::new() }
    }

    /// How much of face `f` is explained, 0 to 1.
    fn share(&self, ctx: &Ctx, f: u32) -> f64 {
        if self.whole.get(f as usize).copied().unwrap_or(false) {
            return 1.0;
        }
        let mut best: f64 = 0.0;
        for ((g, k), v) in &self.spans {
            if *g != f {
                continue;
            }
            let (lo, hi) = ctx.part.sharp_span(f, ctx.dirs[*k]);
            let len = (hi - lo).max(1e-12);
            let covered: f64 = v.iter().map(|(a, b)| (b.min(hi) - a.max(lo)).max(0.0)).sum();
            let slack = 2.0 * ctx.part.same_level();
            best = best.max(if covered >= len - slack { 1.0 } else { covered / len });
        }
        best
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

/// The area `c` would newly explain over `cover`.
fn gain(ctx: &mut Ctx, cover: &Cover, c: &Candidate) -> f64 {
    let mut touched: Vec<u32> = c.faces.clone();
    touched.extend(c.walls.iter().map(|w| w.face));
    touched.sort_unstable();
    touched.dedup();
    let before: f64 = touched.iter().filter(|&&f| ctx.wanted[f as usize]).map(|&f| ctx.part.area(f) * cover.share(ctx, f)).sum();
    let mut next = cover.clone();
    next.add(ctx, c);
    let after: f64 = touched.iter().filter(|&&f| ctx.wanted[f as usize]).map(|&f| ctx.part.area(f) * next.share(ctx, f)).sum();
    after - before
}

/// The cover of `chosen`.
fn cover_of(ctx: &mut Ctx, all: &[Candidate], chosen: &[usize]) -> Cover {
    let mut cover = Cover::new(ctx.wanted.len());
    for &i in chosen {
        cover.add(ctx, &all[i]);
    }
    cover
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

/// Greedy cover from `base`.
fn grow(ctx: &mut Ctx, all: &[Candidate], base: usize) -> Vec<usize> {
    let mut chosen = vec![base];
    let mut cover = cover_of(ctx, all, &chosen);
    let floor = 1e-4 * ctx.total;
    loop {
        let mut best: Option<(usize, f64)> = None;
        for (i, c) in all.iter().enumerate() {
            if chosen.contains(&i) || matches!(c.kind, Kind::Prism) && !c.adds() {
                continue;
            }
            // Another solid prism is a second body unless it stands on the part: bases only.
            if c.kind == Kind::Prism {
                continue;
            }
            if !c.needs.iter().all(|&f| cover.whole.get(f as usize).copied().unwrap_or(false) || cover.explained(ctx, f)) {
                continue;
            }
            let g = gain(ctx, &cover, c);
            if g <= floor {
                continue;
            }
            let better = match best {
                None => true,
                Some((j, bg)) => {
                    if (g - bg).abs() <= 0.01 * bg.max(g) {
                        // A tie: cutting from the block wins (decision 172), then a hole.
                        let rank = |k: Kind| match k {
                            Kind::Pocket | Kind::Step | Kind::Through => 0,
                            Kind::Hole => 1,
                            _ => 2,
                        };
                        rank(c.kind) < rank(all[j].kind)
                    } else {
                        g > bg
                    }
                }
            };
            if better {
                best = Some((i, g));
            }
        }
        let Some((i, _)) = best else { break };
        chosen.push(i);
        cover.add(ctx, &all[i]);
    }
    // Drop what the rest explain anyway (the base stays).
    let full = cover_of(ctx, all, &chosen).area(ctx);
    let mut k = chosen.len();
    while k > 1 {
        k -= 1;
        let mut without = chosen.clone();
        let gone = without.remove(k);
        let _ = gone;
        let area = cover_of(ctx, all, &without).area(ctx);
        let needs_ok = without.iter().all(|&i| all[i].needs.iter().all(|&f| without.iter().any(|&j| j != i && (all[j].faces.contains(&f) || all[j].walls.iter().any(|w| w.face == f)))));
        if area >= full - floor && needs_ok {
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

/// A tree's score, least best: unexplained area (in steps), features, area drawn, and cuts
/// (counted down).
type Score = (i64, usize, i64, usize);

/// Blends made by one feature: level, kind, sizes.
type BlendKey = (usize, u8, i64, i64);

/// The best tree of `all` candidates: the indices chosen, base first.
fn choose(ctx: &mut Ctx, all: &[Candidate]) -> Vec<usize> {
    let mut bases: Vec<(usize, f64)> = Vec::new();
    let empty = Cover::new(ctx.wanted.len());
    for (i, c) in all.iter().enumerate() {
        if c.kind == Kind::Prism && c.adds() {
            let g = gain(ctx, &empty, c);
            bases.push((i, g));
        }
    }
    bases.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut best: Option<(Vec<usize>, Score)> = None;
    let bucket = 0.002 * ctx.total;
    // The area a tree's sketches draw, past its base.
    let drawn = |chosen: &[usize]| -> f64 {
        chosen.iter().skip(1).filter_map(|&i| if let Shape::Prism(p) = &all[i].shape { Some(p.outer.area() - p.islands.iter().map(Loop::area).sum::<f64>()) } else { None }).sum()
    };
    for &(b, _) in bases.iter().take(8) {
        let chosen = grow(ctx, all, b);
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
            Shape::Hole(_) => 1.0,
        };
        let score = ((left / bucket.max(1e-12)).round() as i64, chosen.len(), (100.0 * drawn(&chosen) / base_area).round() as i64, usize::MAX - cuts);
        if best.as_ref().is_none_or(|(_, s)| score < *s) {
            best = Some((chosen, score));
        }
    }
    best.map(|(c, _)| c).unwrap_or_default()
}

/// Rounds a level or size the way a designer types it, within `tol`.
fn snap(v: f64, tol: f64) -> f64 {
    profile::snap(v, tol)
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

fn curves(lp: &Loop) -> Vec<Curve> {
    let p = |q: [f64; 2]| [round6(q[0]), round6(q[1])];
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
        if (a[0] - b[0]).abs() > 1e-9 && (a[1] - b[1]).abs() > 1e-9 {
            return None;
        }
        xs.extend([a[0], b[0]]);
        ys.extend([a[1], b[1]]);
    }
    let span = |v: &[f64]| v.iter().copied().fold(f64::NEG_INFINITY, f64::max) - v.iter().copied().fold(f64::INFINITY, f64::min);
    Some((span(&xs), span(&ys)))
}

/// Builds the Program of the tree for `part` from `all` candidates.
pub fn assemble(part: &Part, all: &[Candidate], body_name: &str) -> Tree {
    let n = part.model.faces.len();
    let wanted: Vec<bool> = (0..n as u32).map(|f| part.sharp.kept(f)).collect();
    let total_kept: f64 = (0..n as u32).filter(|&f| wanted[f as usize]).map(|f| part.area(f)).sum();
    let mut ctx = Ctx { part, dirs: Vec::new(), total: total_kept.max(1e-12), wanted };
    let chosen = choose(&mut ctx, all);
    let cover = cover_of(&mut ctx, all, &chosen);
    let snap_tol = (0.2 * part.tol).min(0.01);

    // Designer order: base, bosses (each after the feature that makes its face), cuts, holes.
    let rank = |k: Kind| match k {
        Kind::Prism => 0,
        Kind::Boss => 1,
        Kind::Pocket | Kind::Step | Kind::Through => 2,
        Kind::Hole => 3,
    };
    let mut order: Vec<usize> = chosen.clone();
    if let Some((&base, rest)) = chosen.split_first() {
        let mut rest = rest.to_vec();
        rest.sort_by_key(|&i| rank(all[i].kind));
        order = vec![base];
        // A boss goes after whatever explains the face it stands on.
        let mut pending = rest;
        let mut guard = 0;
        while !pending.is_empty() && guard < 1000 {
            guard += 1;
            let pos = pending.iter().position(|&i| {
                all[i].needs.iter().all(|&f| order.iter().any(|&j| all[j].faces.contains(&f) || all[j].walls.iter().any(|w| w.face == f)))
                    || !pending.iter().any(|&j| j != i && all[i].needs.iter().any(|&f| all[j].faces.contains(&f)))
            });
            let i = pending.remove(pos.unwrap_or(0));
            order.push(i);
        }
    }

    // Equal prisms in a row, a grid or round an axis: the first and a pattern of it.
    let mut pgroups: Vec<(usize, Vec<usize>)> = Vec::new();
    for &i in order.iter().skip(1) {
        let Shape::Prism(p) = &all[i].shape else { continue };
        if pgroups.iter().any(|(_, m)| m.contains(&i)) {
            continue;
        }
        let members: Vec<usize> = order
            .iter()
            .copied()
            .filter(|&j| {
                j == i
                    || (!pgroups.iter().any(|(_, m)| m.contains(&j))
                        && all[j].kind == all[i].kind
                        && matches!(&all[j].shape, Shape::Prism(q) if alike_prisms(p, q)))
            })
            .collect();
        if members.len() >= 2 {
            pgroups.push((i, members));
        }
    }
    // Each group's seed and pattern (a group that makes none is left as it is).
    let mut patterns: Vec<(usize, Vec<usize>, Pattern)> = Vec::new();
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
            same_loop(&shifted(&p0.outer, [geom::dot(d, p0.frame.x), geom::dot(d, p0.frame.y)]), &q.outer)
        });
        let (seed, pattern) = pattern_of(&refs, p0.frame.normal, snap_tol, moved, &mut |name, v| {
            spacing.push((name.to_string(), v));
            name.to_string()
        });
        let Some(pattern) = pattern else { continue };
        let Some(k) = refs.iter().position(|r| geom::norm(geom::sub(*r, seed[0])) < 1e-6) else { continue };
        // A turn copies by rotation: every member must be the seed turned.
        if let Pattern::Circular { axis, count, .. } = &pattern {
            let Shape::Prism(sp) = &all[members[k]].shape else { continue };
            let ok = members.iter().all(|&j| {
                let Shape::Prism(q) = &all[j].shape else { return false };
                (0..*count).any(|step| turned(sp, axis, std::f64::consts::TAU * step as f64 / *count as f64).is_some_and(|t| same_loop(&t, &q.outer)))
            });
            if !ok {
                continue;
            }
        }
        patterns.push((members[k], members.clone(), named_pattern(pattern, &spacing)));
    }

    let mut prog = Program::new(body_name);
    let mut kinds: Vec<(String, &'static str)> = Vec::new();
    let mut counts: HashMap<&'static str, usize> = HashMap::new();
    let mut params: Vec<Parameter> = Vec::new();
    let add_param = |params: &mut Vec<Parameter>, name: String, value: f64, role: &str, unit: Unit| -> String {
        let mut unique = name.clone();
        let mut k = 2;
        while params.iter().any(|p| p.name == unique) {
            unique = format!("{name}_{k}");
            k += 1;
        }
        params.push(Parameter { name: unique.clone(), value: round6(value), role: role.to_string(), comment: String::new(), unit });
        unique
    };
    let explains = |c: &Candidate| -> Explains {
        let mut faces = c.faces.clone();
        faces.extend(c.walls.iter().map(|w| w.face));
        faces.sort_unstable();
        faces.dedup();
        let area = faces.iter().map(|&f| part.area(f)).sum::<f64>();
        Explains { faces, area_mm2: (area * 100.0).round() / 100.0 }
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

    for &i in &order {
        let c = &all[i];
        // A pattern's copies are made by its Pattern feature.
        if patterns.iter().any(|(seed, m, _)| *seed != i && m.contains(&i)) || pairs.iter().any(|&(_, b)| b == i) {
            continue;
        }
        let pair = pairs.iter().find(|&&(a, _)| a == i).map(|&(_, b)| b);
        match &c.shape {
            Shape::Prism(p) => {
                let role = match c.kind {
                    Kind::Prism => "base",
                    Kind::Boss => "boss",
                    Kind::Pocket => "pocket",
                    Kind::Step => "step",
                    _ => "cut",
                };
                let first = prog.features.is_empty();
                let k = counts.entry(role).or_default();
                *k += 1;
                let label = if first { "Base".to_string() } else { format!("{}{} {}", role[..1].to_uppercase(), &role[1..], k) };
                let key = if first { "base".to_string() } else { format!("{role}_{k}") };
                let sketch_level = snap(p.sketch, snap_tol);
                let mut loops = vec![curves(&p.outer)];
                loops.extend(p.islands.iter().map(curves));
                let twin = pair.and_then(|b| if let Shape::Prism(q) = &all[b].shape { Some(q) } else { None });
                if let Some(q) = twin {
                    loops.push(curves(&q.outer));
                }
                let mut sk = program::Sketch::new(plane(p.frame.normal, p.frame.x, p.frame.y, sketch_level), loops);
                sk.name = Some(format!("{label} sketch"));
                sk.face = p.face_point.map(|q| {
                    // On the sketch's plane.
                    let off = sketch_level - geom::dot(q, p.frame.normal);
                    geom::add(q, geom::scale(p.frame.normal, off)).map(round6)
                });
                if c.kind == Kind::Step {
                    // Sketched past the edge: on its plane, not the face (decision 186).
                    sk.face = None;
                }
                if !p.islands.is_empty() || !p.adds {
                    // The region drawn, by a point in it (a face's sketch holds its outline too).
                    if let Some(q) = p.outer.region_point(&p.islands) {
                        sk.regions = vec![[round6(q[0]), round6(q[1])]];
                    }
                    if let Some(q) = twin.and_then(|q| q.outer.region_point(&[])) {
                        sk.regions.push([round6(q[0]), round6(q[1])]);
                    }
                }
                // Named sizes: a rectangle's sides, a circle's diameter.
                if let Some((w, h)) = rectangle(&p.outer) {
                    let (wn, hn) = if first { ("base_length".to_string(), "base_width".to_string()) } else { (format!("{key}_length"), format!("{key}_width")) };
                    let wn = add_param(&mut params, wn, snap(w, snap_tol), "profile.length", Unit::Mm);
                    let hn = add_param(&mut params, hn, snap(h, snap_tol), "profile.width", Unit::Mm);
                    // The first side along x and the first along y.
                    let xi = p.outer.segs.iter().position(|s| matches!(s, Seg::Line { a, b } if (a[1] - b[1]).abs() <= 1e-9)).unwrap_or(0);
                    let yi = p.outer.segs.iter().position(|s| matches!(s, Seg::Line { a, b } if (a[0] - b[0]).abs() <= 1e-9)).unwrap_or(1);
                    sk.dimensions.push(Dimension { name: wn, kind: DimensionKind::Length, curve: xi, to: None });
                    sk.dimensions.push(Dimension { name: hn, kind: DimensionKind::Length, curve: yi, to: None });
                } else if let Some((_, r)) = p.outer.circle() {
                    let dn = add_param(&mut params, if first { "base_diameter".to_string() } else { format!("{key}_diameter") }, snap(2.0 * r, snap_tol), "profile.diameter", Unit::Mm);
                    sk.dimensions.push(Dimension { name: dn, kind: DimensionKind::Diameter, curve: 0, to: None });
                }
                let extent = match p.to {
                    Some(t) => {
                        let t = snap(t, snap_tol);
                        let dist = (t - sketch_level).abs();
                        let what = if first { "base_height".to_string() } else if p.adds { format!("{key}_height") } else { format!("{key}_depth") };
                        let name = add_param(&mut params, what, snap(dist, snap_tol), "extent.distance", Unit::Mm);
                        Extent { distance: Some(Size::Expr(name)), direction: if t > sketch_level { ExtentDirection::Positive } else { ExtentDirection::Negative }, ..Default::default() }
                    }
                    None => Extent { distance: None, direction: if p.towards > 0.0 { ExtentDirection::Positive } else { ExtentDirection::Negative }, ..Default::default() },
                };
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
                    if let Pattern::Grid { spacing1, spacing2, .. } = &mut pattern {
                        for sz in std::iter::once(spacing1).chain(spacing2.as_mut()) {
                            if let Size::Number(v) = sz {
                                *sz = Size::Expr(add_param(&mut params, format!("{key}_spacing"), *v, "pattern.spacing", Unit::Mm));
                            }
                        }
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
                        explains: Some(Explains { faces, area_mm2: (area * 100.0).round() / 100.0 }),
                        confidence: 1.0,
                    });
                    kinds.push((plabel, "pattern"));
                }
            }
            Shape::Hole(_) => {
                // Each group once, at its first hole.
                let Some(grp) = hole_groups.iter().find(|g| g[0] == i) else { continue };
                let holes: Vec<&crate::recognise::HoleShape> = grp.iter().filter_map(|&j| if let Shape::Hole(h) = &all[j].shape { Some(h) } else { None }).collect();
                let h0 = holes[0];
                let k = counts.entry("hole").or_default();
                *k += 1;
                let label = if grp.len() > 1 { format!("Holes {k}") } else { format!("Hole {k}") };
                let key = format!("hole_{k}");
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
                let tip_angle = h0.tip_angle.map(|a| Size::Number(profile::snap_steps(a, 0.5, &[1.0])));
                let points: Vec<V3> = holes.iter().map(|h| h.at.map(round6)).collect();
                let (at, pattern) = pattern_of(&points, h0.into, snap_tol, true, &mut |name, v| add_param(&mut params, format!("{key}_{name}"), v, "pattern.spacing", Unit::Mm));
                let mut faces: Vec<u32> = grp.iter().flat_map(|&j| all[j].faces.iter().copied()).collect();
                faces.sort_unstable();
                faces.dedup();
                let area = faces.iter().map(|&f| part.area(f)).sum::<f64>();
                prog.features.push(Feature {
                    id: label.clone(),
                    name: Some(label.clone()),
                    after: Vec::new(),
                    op: Op::Hole(Hole {
                        at,
                        direction: Some(h0.into.map(round6)),
                        diameter: Size::Expr(dia),
                        depth,
                        counterbore,
                        countersink,
                        tip_angle,
                        pattern: pattern.clone(),
                        plane: None,
                        face: h0.mouth_face.and_then(|g| crate::recognise::extrude::inside_point(part, g)).map(|q| q.map(round6)),
                    }),
                    explains: Some(Explains { faces, area_mm2: (area * 100.0).round() / 100.0 }),
                    confidence: 1.0,
                });
                kinds.push((label.clone(), "hole"));
                if pattern.is_some() {
                    kinds.push((format!("{label} pattern"), "pattern"));
                }
            }
        }
    }

    // Blends whose supports are both explained, as Fillet and Chamfer features: one per kind and
    // size at each level (a blend on another blend's face comes after it).
    let blends = &part.blends.blends;
    let explained_face = |f: u32| cover.explained(&ctx, f);
    // Blends a feature has taken (a countersink found as a chamfer) are that feature's.
    let taken: Vec<u32> = chosen.iter().flat_map(|&i| all[i].faces.iter().copied()).collect();
    let usable: Vec<usize> = (0..blends.len()).filter(|&b| part.sharp.blend_of.get(blends[b].face as usize).copied().flatten() == Some(b) && !taken.contains(&blends[b].face)).filter(|&b| blends[b].sharp_edge.len() >= 2 && blends[b].supports.iter().all(|&s| part.sharp.kept(s) && explained_face(s) || part.sharp.blend_of.get(s as usize).is_some_and(Option::is_some))).collect();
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
    let mut groups: Vec<(BlendKey, Vec<usize>)> = Vec::new();
    for &b in &usable {
        let (k, x, y) = size_key(&blends[b].kind);
        // A variable round is a feature of its own.
        // Of every level: a round running on round another one of its size (a top outline round
        // over a vertical round) is the same pick (the group goes at its members' last level).
        let key = (level_of(b), k, x, if k == 1 { b as i64 } else { y });
        match groups.iter_mut().find(|(g, _)| (g.1, g.2, g.3) == (key.1, key.2, key.3)) {
            Some((g, v)) => {
                g.0 = g.0.max(key.0);
                v.push(b);
            }
            None => groups.push((key, vec![b])),
        }
    }
    groups.sort_by_key(|(k, _)| (k.0, k.1 == 2));
    let mid = |pts: &[V3]| -> V3 {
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
    };
    let mut fillet_k = 0;
    let mut chamfer_k = 0;
    for ((_, kind, _, _), members) in &groups {
        let edges: Vec<EdgeRef> = members.iter().map(|&b| EdgeRef::Point(mid(&blends[b].sharp_edge).map(round6))).collect();
        let mut faces: Vec<u32> = members.iter().map(|&b| blends[b].face).collect();
        // Corner patches beside these blends go with them.
        for (f, &patch) in part.sharp.corner_patch.iter().enumerate() {
            if patch && part.model.loops.get(f).is_some_and(|ls| ls.iter().flat_map(|l| l.edges.iter()).any(|e| faces.contains(&e.other))) && !faces.contains(&(f as u32)) {
                faces.push(f as u32);
            }
        }
        let area = faces.iter().map(|&f| part.area(f)).sum::<f64>();
        let ex = Some(Explains { faces, area_mm2: (area * 100.0).round() / 100.0 });
        let first = &blends[members[0]];
        match (kind, &first.kind) {
            (0, BlendKind::Fillet { r }) => {
                fillet_k += 1;
                let label = format!("Fillet {fillet_k}");
                let name = add_param(&mut params, format!("fillet_{fillet_k}_radius"), snap(*r, snap_tol), "fillet.radius", Unit::Mm);
                let mut fl = Fillet::new(edges, Size::Expr(name));
                fl.tangent_chain = false;
                prog.features.push(Feature { id: label.clone(), name: Some(label.clone()), after: Vec::new(), op: Op::Fillet(fl), explains: ex, confidence: 1.0 });
                kinds.push((label, "fillet"));
            }
            (1, BlendKind::VariableFillet { r1, r2 }) => {
                fillet_k += 1;
                let label = format!("Fillet {fillet_k}");
                let n1 = add_param(&mut params, format!("fillet_{fillet_k}_radius"), snap(*r1, snap_tol), "fillet.radius", Unit::Mm);
                let n2 = add_param(&mut params, format!("fillet_{fillet_k}_radius2"), snap(*r2, snap_tol), "fillet.radius", Unit::Mm);
                let mut fl = Fillet::new(edges, Size::Expr(n1));
                fl.radius2 = Some(Size::Expr(n2));
                fl.start = first.sharp_edge.first().map(|p| p.map(round6));
                fl.tangent_chain = false;
                prog.features.push(Feature { id: label.clone(), name: Some(label.clone()), after: Vec::new(), op: Op::Fillet(fl), explains: ex, confidence: 0.9 });
                kinds.push((label, "fillet"));
            }
            (2, BlendKind::Chamfer { d1, d2 }) => {
                chamfer_k += 1;
                let label = format!("Chamfer {chamfer_k}");
                // `distance` is along the support facing up most.
                let up = |s: u32| part.outward.get(s as usize).map_or(0.0, |n| n[2]);
                let (a, b) = if up(first.supports[0]) >= up(first.supports[1]) { (*d1, *d2) } else { (*d2, *d1) };
                let name = add_param(&mut params, format!("chamfer_{chamfer_k}_distance"), snap(a, snap_tol), "chamfer.distance", Unit::Mm);
                let mut ch = Chamfer::new(edges, Size::Expr(name));
                if (a - b).abs() > snap_tol.max(1e-3) {
                    ch.distance2 = Some(Size::Expr(add_param(&mut params, format!("chamfer_{chamfer_k}_distance2"), snap(b, snap_tol), "chamfer.distance", Unit::Mm)));
                }
                ch.tangent_chain = false;
                prog.features.push(Feature { id: label.clone(), name: Some(label.clone()), after: Vec::new(), op: Op::Chamfer(ch), explains: ex, confidence: 1.0 });
                kinds.push((label, "chamfer"));
            }
            _ => {}
        }
    }
    prog.parameters = params;

    // The gaps: faces nothing explains, in connected regions.
    let mut unexplained: Vec<u32> = (0..n as u32).filter(|&f| part.sharp.kept(f) && !cover.explained(&ctx, f)).collect();
    let blend_faces: Vec<u32> = prog.features.iter().flat_map(|f| f.explains.as_ref().map(|e| e.faces.clone()).unwrap_or_default()).collect();
    unexplained.extend((0..n as u32).filter(|&f| !part.sharp.kept(f) && !blend_faces.contains(&f)));
    if prog.features.is_empty() {
        unexplained = (0..n as u32).collect();
    }
    let gaps = regions(part, &unexplained);
    prog.leftovers = gaps.iter().enumerate().map(|(k, g)| Leftover { region: k as u32, kind: g.kinds.join(", "), area_mm2: (g.area * 100.0).round() / 100.0, faces: g.faces.clone(), centre: Some(g.centre.map(round6)) }).collect();
    let all_area: f64 = part.model.faces.iter().map(|f| f.area).sum::<f64>().max(1e-12);
    let gap_area: f64 = gaps.iter().map(|g| g.area).sum();
    // Faces explained but only in part are part of a gap too: counted by share.
    let partial: f64 = (0..n as u32).filter(|&f| part.sharp.kept(f)).map(|f| part.area(f) * (1.0 - cover.share(&ctx, f))).sum::<f64>() - (0..n as u32).filter(|&f| part.sharp.kept(f) && !cover.explained(&ctx, f)).map(|f| part.area(f) * (1.0 - cover.share(&ctx, f))).sum::<f64>();
    let explained = (1.0 - (gap_area + partial.max(0.0)) / all_area).clamp(0.0, 1.0);
    let _ = EdgeKind::Convex;
    Tree { program: prog, gaps, explained, kinds }
}

/// Whether two prisms are copies of each other: the same kind of feature, levels, extent and
/// profile up to a move or a turn (the same curves, the same sizes).
fn alike_prisms(a: &crate::recognise::Prism, b: &crate::recognise::Prism) -> bool {
    let close = |x: f64, y: f64| (x - y).abs() <= 1e-3;
    geom::dot(a.frame.normal, b.frame.normal) > 1.0 - 1e-9
        && a.adds == b.adds
        && close(a.sketch, b.sketch)
        && match (a.to, b.to) {
            (Some(x), Some(y)) => close(x, y),
            (None, None) => true,
            _ => false,
        }
        && a.islands.is_empty()
        && b.islands.is_empty()
        && a.outer.segs.len() == b.outer.segs.len()
        && close(a.outer.area(), b.outer.area())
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

/// Whether two loops have the same curves, in any order.
fn same_loop(a: &Loop, b: &Loop) -> bool {
    let near = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).abs() <= 1e-3 && (p[1] - q[1]).abs() <= 1e-3;
    let same = |x: &Seg, y: &Seg| match (x, y) {
        (Seg::Line { a, b }, Seg::Line { a: c, b: d }) => (near(*a, *c) && near(*b, *d)) || (near(*a, *d) && near(*b, *c)),
        (Seg::Arc { c, r, .. }, Seg::Arc { c: d, r: s, .. }) => near(*c, *d) && (r - s).abs() <= 1e-3 && near(x.start(), y.start()) | near(x.start(), y.end()),
        (Seg::Circle { c, r }, Seg::Circle { c: d, r: s }) => near(*c, *d) && (r - s).abs() <= 1e-3,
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
        Pattern::Grid { dir1, count1, spacing1, dir2, count2, spacing2 } => Pattern::Grid { dir1, count1, spacing1: value(&spacing1), dir2, count2, spacing2: spacing2.as_ref().map(value) },
        other => other,
    }
}

/// Holes at `points` drilled along `into` as one Hole feature: their seeds and a pattern when
/// they make a row, a grid or a full circle, evenly spaced; else all the points.
fn pattern_of(points: &[V3], into: V3, tol: f64, grid: bool, name: &mut dyn FnMut(&str, f64) -> String) -> (Vec<V3>, Option<Pattern>) {
    let n = points.len();
    // Two are drilled from one sketch: a pattern needs three (decision 189).
    if n < 3 {
        return (points.to_vec(), None);
    }
    let eq = |a: f64, b: f64| (a - b).abs() <= 1e-3;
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
            pat = Some(Pattern::Grid { dir1: frame.x, count1: xs.len() as u32, spacing1: Size::Expr(s1), dir2: None, count2: None, spacing2: None });
        }
        if ys.len() >= 2 {
            let s2 = name("spacing2", snap(ys[1] - ys[0], tol));
            pat = match pat {
                Some(Pattern::Grid { dir1, count1, spacing1, .. }) => Some(Pattern::Grid { dir1, count1, spacing1, dir2: Some(frame.y), count2: Some(ys.len() as u32), spacing2: Some(Size::Expr(s2)) }),
                _ => Some(Pattern::Grid { dir1: frame.y, count1: ys.len() as u32, spacing1: Size::Expr(s2), dir2: None, count2: None, spacing2: None }),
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
        let round = flat.iter().all(|q| eq(((q[0] - c[0]).powi(2) + (q[1] - c[1]).powi(2)).sqrt(), r0)) && (0..n).all(|k| ((angles[(k + 1) % n] - angles[k]).rem_euclid(std::f64::consts::TAU) - step).abs() < 1e-4);
        if round && r0 > 1e-6 {
            let level = geom::dot(points[0], frame.normal);
            let origin = frame.to3(c, level).map(round6);
            return (vec![points[0]], Some(Pattern::Circular { axis: program::Axis { origin, dir: into.map(round6) }, count: n as u32, angle: None }));
        }
    }
    (points.to_vec(), None)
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
        out.push(Gap { faces: group, area, kinds, centre: geom::scale(geom::add(min, max), 0.5), min, max });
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
    let model = crate::faces::faces_within(mesh, budget);
    let blends = crate::blends::blends(mesh, &model);
    let sharp = crate::sharp::sharp(&model, &blends);
    let part = Part::new(mesh, &model, &sharp, &blends, tol);
    let cands = crate::recognise::candidates(&part, 6);
    let t = assemble(&part, &cands, body_name);
    drop(part);
    (t, model, cands)
}
