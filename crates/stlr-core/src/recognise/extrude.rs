//! Extrusion features along one direction (DESIGN.md §4.4). Caps are planes square to it, walls
//! are planes and cylinders along it. From each cap's loops:
//!
//! - **Prisms**: a cap's outer loop, its walls' traces, extruded into the material to where its
//!   walls end. Where every wall ends at an opposite cap it is a solid prism (the base); where
//!   walls end on a face, concave, it is a boss standing on that face. Runs of the loop that are
//!   concave (something stands on the cap there) are bridged by the traces either side, so a plate
//!   with an upright flush at its edge is still a plate. Each cap gives the prism to its walls'
//!   nearest end and to their farthest (a block, cut down later by the steps that make the rest).
//! - **Cuts down to a floor**: a cap with concave runs in its outer loop is the floor of a
//!   pocket (all concave) or a step or slot (open to the side, sketched past the part's edge).
//!   The cut goes from the mouth, where the floor's walls end, down to the floor; islands that
//!   rise to the mouth stay in its sketch.
//! - **Through cuts**: an inner loop of convex runs whose walls reach an opposite cap with the
//!   same loop.

use crate::faces::EdgeKind;
use crate::geom::{self, V3};
use crate::profile::{Loop, P2, Seg};
use crate::sharp::SharpLoop;
use crate::surface::Surface;

use super::trace::{Run, Trace, trace_loop};
use super::full_round::{corners, full_round};
use super::{Candidate, Draft, Frame, Kind, Part, Prism, Shape, WallSpan};

/// How far a step's sketch goes past the part's edge.
pub(super) fn past(part: &Part) -> f64 {
    if part.size >= 40.0 { 1.0 } else { (0.025 * part.size).max(0.01) }
}

/// A point inside face `f` (the middle of its largest triangle).
pub fn inside_point(part: &Part, f: u32) -> Option<V3> {
    let face = part.model.faces.get(f as usize)?;
    let t = face.triangles.iter().copied().max_by(|a, b| {
        let area = |t: u32| part.mesh.normal_area(t as usize).map_or(0.0, |x| x.1);
        area(*a).total_cmp(&area(*b))
    })?;
    let c = part.mesh.corners(t as usize)?;
    Some(geom::scale(geom::add(geom::add(c[0], c[1]), c[2]), 1.0 / 3.0))
}

/// Whether face `f` lies inside `lp` seen along the frame (its inside point does), or in a corner of
/// it that a round fills.
fn within(part: &Part, frame: &Frame, f: u32, lp: &Loop) -> bool {
    inside_point(part, f).map(|p| frame.to2(p)).is_some_and(|q| lp.contains(q) || filled_corner(part, frame, lp, q))
}

/// Whether `q` lies in what a round in an inside corner of `lp`, along the frame's normal, fills: the
/// outline has the corner sharp, and the caps go on over the round (decision 9-p22.7).
fn filled_corner(part: &Part, frame: &Frame, lp: &Loop, q: P2) -> bool {
    part.blends.blends.iter().filter(|b| !b.convex).any(|b| {
        let (Some(Surface::Cylinder { origin, axis, radius }), Some(at)) = (part.surface(b.face), b.sharp_edge.first()) else { return false };
        let (c, v) = (frame.to2(*origin), frame.to2(*at));
        if geom::dot(*axis, frame.normal).abs() < super::CAP_COS || lp.boundary_distance(v) > part.tol {
            return false;
        }
        // Along the way from the round's middle to the corner, and across it.
        let (cv, cq) = ([v[0] - c[0], v[1] - c[1]], [q[0] - c[0], q[1] - c[1]]);
        let far = cv[0].hypot(cv[1]);
        let (along, across) = ((cv[0] * cq[0] + cv[1] * cq[1]) / far, (cv[0] * cq[1] - cv[1] * cq[0]).abs() / far);
        // The walls touch the circle at an angle from that way whose cosine is radius / far: `q` is
        // outside the circle, between the two touching points, and inside both walls.
        let cos = radius / far;
        let sin = (1.0 - cos * cos).max(0.0).sqrt();
        let d = along.hypot(across);
        d >= radius - part.tol && along >= d * cos && along * cos + across * sin <= radius + part.tol
    })
}

/// Whether most of face `f` lies inside `lp` seen along the frame, by its facets' middles. A
/// straight bridge can leave a thin slice of a face that ends on a round wall outside.
fn mostly_within(part: &Part, frame: &Frame, f: u32, lp: &Loop) -> bool {
    let Some(face) = part.model.faces.get(f as usize) else { return false };
    let (mut inside, mut all) = (0.0, 0.0);
    for &t in &face.triangles {
        if let (Some(c), Some((_, a))) = (part.mesh.corners(t as usize), part.mesh.normal_area(t as usize)) {
            all += a;
            if lp.contains(frame.to2(geom::scale(geom::add(geom::add(c[0], c[1]), c[2]), 1.0 / 3.0))) {
                inside += a;
            }
        }
    }
    inside > 0.5 * all
}

/// Whether face `f` lies wholly inside `lp` seen along the frame: every vertex inside it or on its
/// edge (within `tol`). A prism's own bottom does; a larger face it stands flush with does not
/// (decision 240).
fn wholly_within(part: &Part, frame: &Frame, f: u32, lp: &Loop, tol: f64) -> bool {
    part.verts.get(f as usize).is_some_and(|vs| {
        vs.iter().all(|p| {
            let q = frame.to2(*p);
            lp.contains(q) || lp.boundary_distance(q) <= tol
        })
    })
}

/// The runs of `l` (a loop of the cap at level `cap`) to trace in `frame` at level `at`, the walls
/// they lie on, and the lean those walls share (radians; 0 for walls along the frame's normal):
/// `None` when a run's face is not a wall or the walls lean by different angles. `keep(kind)`:
/// whether a run of that kind is traced (the others are bridged); `push(kind)`: how far it is
/// pushed out. Leaning walls' points are moved onto their traces at `at`.
#[allow(clippy::too_many_arguments)]
pub(super) fn runs(part: &Part, frame: &Frame, l: &SharpLoop, keep: &dyn Fn(EdgeKind) -> bool, push: &dyn Fn(EdgeKind) -> f64, cap: f64, at: f64) -> Option<(Vec<Run>, Vec<u32>, f64)> {
    runs_with(part, frame, l, keep, push, cap, at, (false, false, false))
}

/// The most a drafted side may lean (radians), where a Draft makes it (decision 6-p8b.1).
const STEEP: f64 = std::f64::consts::FRAC_PI_3;

/// How sure the wider form of a step's cut is (decision 235-p32.1). No other candidate has this
/// value: the search tells the wider forms by it.
pub const WIDER: f64 = 0.65;

/// As `runs`; with `ends`, the concave runs are on walls the feature meets (a spoke's ends on
/// the rings it spans): they keep their own lean, up to a draft's, and the others' shared lean
/// may be steep, up to `STEEP`. With `across`, an end that is a full round has its outermost
/// line in the outline: a plate's, never a cut's (decision 9-p18.1).
#[allow(clippy::too_many_arguments)]
fn runs_with(part: &Part, frame: &Frame, l: &SharpLoop, keep: &dyn Fn(EdgeKind) -> bool, push: &dyn Fn(EdgeKind) -> f64, cap: f64, at: f64, (ends, across, balls): (bool, bool, bool)) -> Option<(Vec<Run>, Vec<u32>, f64)> {
    let mut out = Vec::new();
    let mut walls = Vec::new();
    let mut lean: Option<f64> = None;
    for (i, e) in l.edges.iter().enumerate() {
        if !keep(e.kind) {
            continue;
        }
        if e.other == u32::MAX || !part.sharp.kept(e.other) {
            return None;
        }
        // A plate's end rounded over its whole thickness: its outermost line, and the outline's
        // corner rounds either side of it (decision 9-p18.1).
        if across
            && e.kind == EdgeKind::Tangent
            && let Some(round) = full_round(part, e.other, frame.normal)
        {
            let line = round.trace(frame)?;
            let (from, to) = (frame.to2(*e.points.first()?), frame.to2(*e.points.last()?));
            let [before, after] = corners(part, l, i, frame.normal);
            let corner = |w: u32, start: P2| -> Option<Run> {
                let mut points: Vec<P2> = part.verts.get(w as usize)?.iter().map(|p| frame.to2(*p)).collect();
                let far = |q: &P2| (q[0] - start[0]).hypot(q[1] - start[1]);
                points.sort_by(|a, b| far(a).total_cmp(&far(b)));
                Some(Run { trace: Trace::at(part.surface(w)?, frame, at)?, points, own: false, push: 0.0 })
            };
            if let Some(w) = before {
                out.push(corner(w, from)?);
            }
            out.push(Run { trace: line, points: vec![line.foot(from), line.foot(to)], own: false, push: 0.0 });
            if let Some(w) = after {
                let mut run = corner(w, to)?;
                run.points.reverse();
                out.push(run);
            }
            continue;
        }
        let met = ends && e.kind == EdgeKind::Concave;
        // With `balls`, a ball it meets, as a scoop's handle does, ends it where the cap does (decision 617-p4.5).
        if balls
            && e.kind == EdgeKind::Concave
            && let Some(crate::surface::Surface::Sphere { centre, radius }) = part.surface(e.other)
        {
            let trace = Trace::Circle { c: frame.to2(*centre), r: (radius * radius - (cap - frame.level(*centre)).powi(2)).max(0.0).sqrt() };
            out.push(Run { trace, points: e.points.iter().map(|p| frame.to2(*p)).collect(), own: !e.restored, push: push(e.kind) });
            walls.push(e.other);
            continue;
        }
        let a = if !ends || met { part.lean(e.other, frame.normal)? } else { part.lean_within(e.other, frame.normal, STEEP)? };
        match lean {
            _ if met => {}
            None => lean = Some(a),
            Some(b) if (a - b).abs() > 1e-3 => return None,
            _ => {}
        }
        let trace = Trace::at(part.surface(e.other)?, frame, at)?;
        let moved = a > 0.0 && (at - cap).abs() > 1e-9;
        let points: Vec<P2> = e.points.iter().map(|p| if moved { trace.foot(frame.to2(*p)) } else { frame.to2(*p) }).collect();
        out.push(Run { trace, points, own: !e.restored, push: push(e.kind) });
        if !walls.contains(&e.other) {
            walls.push(e.other);
        }
    }
    (!out.is_empty()).then_some((out, walls, lean.unwrap_or(0.0)))
}

/// The taper of an extrude whose walls lean by `lean` (radians), from profile `near` at its
/// sketch to `far` at its end: degrees, positive when the far end is the wider.
fn taper(lean: f64, near: &Loop, far: &Loop) -> f64 {
    if lean <= 0.0 {
        return 0.0;
    }
    let deg = lean.to_degrees();
    if far.area() > near.area() { deg } else { -deg }
}

/// How far a corner may be from the mesh's: a round taken out moves it by up to its radius.
pub(super) fn reach(part: &Part) -> f64 {
    (0.25 * part.size).max(10.0 * part.tol)
}

/// The candidates along `d`.
pub fn along(part: &Part, d: V3) -> Vec<Candidate> {
    let frame = Frame::along(d);
    let e = frame.normal;
    let mut out = super::rib::ribs(part, d);
    let mut whole: Vec<(Candidate, Vec<u32>)> = Vec::new();
    let tol = part.tol.max(1e-3);
    for c in 0..part.model.faces.len() as u32 {
        if !part.sharp.kept(c) {
            continue;
        }
        let Some(s) = part.cap_side(c, e) else { continue };
        let Some(loops) = part.sharp.loops.get(c as usize) else { continue };
        let Some(outer) = loops.iter().find(|l| l.outer) else { continue };
        let h = part.level(c, e);
        let concave = outer.edges.iter().filter(|x| x.kind == EdgeKind::Concave).count();
        if concave < outer.edges.len() {
            out.extend(prisms(part, &frame, c, s, h, outer, concave > 0, tol));
        }
        if concave > 0 {
            out.extend(floor_cut(part, &frame, c, s, h, outer, loops, false, tol));
            out.extend(floor_cut(part, &frame, c, s, h, outer, loops, true, tol));
        }
        for inner in loops.iter().filter(|l| !l.outer) {
            out.extend(through_cut(part, &frame, c, s, h, inner, tol));
        }
        for inner in loops.iter().filter(|l| !l.outer) {
            out.extend(mouth_cut(part, &frame, c, s, h, inner, tol));
        }
        for foot in loops.iter().filter(|l| !l.outer) {
            whole.extend(notched_boss(part, &frame, c, s, h, foot, tol));
        }
    }
    // A groove closed at both ends is read from either: once, from its lower end, is enough.
    let mut closed: Vec<Vec<u32>> = Vec::new();
    out.sort_by_key(|c| c.kind == Kind::Step && c.faces.len() > 1 && matches!(&c.shape, Shape::Prism(p) if p.to.is_some_and(|t| t < p.sketch)));
    out.retain(|c| {
        if c.kind != Kind::Step || c.faces.len() < 2 {
            return true;
        }
        let mut ends = c.faces.clone();
        ends.sort_unstable();
        let new = !closed.contains(&ends);
        closed.push(ends);
        new
    });
    // The same boss with the notches in its outline, over a disc as high as their floors, is an
    // extrude for each level (DESIGN.md §2, rule 1).
    let replaced = |c: &Candidate| c.kind == Kind::Boss && whole.iter().any(|(w, notches)| c.faces.first().is_some_and(|f| w.faces.contains(f)) && c.walls.iter().any(|x| notches.contains(&x.face)));
    out.retain(|c| !replaced(c));
    out.extend(whole.into_iter().map(|w| w.0));
    out
}

/// A wall's end going away from a cap whose outside is `s`: into the material (`into`) or out.
fn far_end(part: &Part, w: u32, e: V3, s: f64, into: bool) -> f64 {
    let (lo, hi) = part.sharp_span(w, e);
    if (s > 0.0) == into { lo } else { hi }
}

/// Where the round wall `w` of a prism ends along `e`, at its low end (`low`) or its high one: the
/// flat cap that closes it there, where hardly any of the wall lies past that cap. A bar's side
/// that meets a post as thick as the bar keeps a few points of the post's, a little past the bar's
/// own end (golden arch-rack's rails, 0.18 mm).
fn capped_end(part: &Part, w: u32, e: V3, low: bool) -> Option<f64> {
    let Some(crate::surface::Surface::Cylinder { radius, .. }) = part.surface(w) else { return None };
    let (lo, hi) = part.sharp_span(w, e);
    let (end, out) = if low { (lo, -1.0) } else { (hi, 1.0) };
    let past = |l: f64| if low { l - end } else { end - l };
    let cap = part.sharp.neighbours(w).into_iter().filter(|(g, _)| part.cap_side(*g, e) == Some(out)).map(|(g, _)| part.level(g, e)).filter(|&l| past(l) > part.same_level() && past(l) < 0.1 * radius).min_by(|a, b| past(*b).total_cmp(&past(*a)))?;
    let beyond: f64 = part.model.faces[w as usize]
        .triangles
        .iter()
        .filter(|&&t| {
            part.mesh.corners(t as usize).is_some_and(|c| {
                let mid = c.iter().map(|p| geom::dot(*p, e)).sum::<f64>() / 3.0;
                if low { mid < cap } else { mid > cap }
            })
        })
        .filter_map(|&t| part.mesh.normal_area(t as usize).map(|x| x.1))
        .sum();
    (beyond <= 0.005 * part.area(w)).then_some(cap)
}

/// The faces that carry the flat wall `w` on, into the material from its end at `far`: on its plane,
/// across the same breadth, each beginning where the last one ends. Round posts as thick as a
/// channel's sides touch both edges of each side's top, and so cut it into pieces (golden
/// arch-rack). With where the last piece ends.
fn carried_on(part: &Part, w: u32, e: V3, s: f64, far: f64) -> (Vec<u32>, f64) {
    let Some(crate::surface::Surface::Plane { point, normal }) = part.surface(w) else { return (Vec::new(), far) };
    let (n, same) = (*normal, part.same_level());
    let t = geom::cross(n, e);
    let across = part.span(w, t);
    let like: Vec<u32> = (0..part.model.faces.len() as u32)
        .filter(|&g| g != w && part.sharp.kept(g) && geom::dot(part.outward[g as usize], part.outward[w as usize]) > 1.0 - 1e-6)
        .filter(|&g| matches!(part.surface(g), Some(crate::surface::Surface::Plane { point: q, .. }) if geom::dot(geom::sub(*q, *point), n).abs() <= same))
        .filter(|&g| {
            let b = part.span(g, t);
            (b.0 - across.0).abs() <= same && (b.1 - across.1).abs() <= same
        })
        .collect();
    let (mut on, mut end) = (Vec::new(), far);
    while let Some(g) = like.iter().copied().find(|&g| !on.contains(&g) && (far_end(part, g, e, s, false) - end).abs() <= same) {
        on.push(g);
        end = far_end(part, g, e, s, true);
    }
    (on, end)
}

/// The Draft that leans `walls` by `lean` (radians) from an extrude standing at level `foot`
/// and rising to `to`: a point on each wall as the extrude makes it, straight up from the
/// wall's foot (decision 6-p8b.1).
fn drafted(part: &Part, frame: &Frame, walls: &[u32], lean: f64, foot: f64, to: f64) -> Option<Draft> {
    let e = frame.normal;
    let mid = 0.5 * (foot + to);
    let mut faces = Vec::new();
    for &w in walls {
        let p = inside_point(part, w)?;
        let n = *part.outward.get(w as usize)?;
        let across = geom::unit(geom::sub(n, geom::scale(e, geom::dot(n, e))))?;
        let q = geom::add(p, geom::scale(across, (geom::dot(p, e) - foot).abs() * lean.tan()));
        faces.push(geom::add(q, geom::scale(e, mid - geom::dot(q, e))));
    }
    let pull = geom::scale(e, (to - foot).signum());
    Some(Draft { angle: lean.to_degrees(), faces, origin: frame.to3([0.0, 0.0], foot), pull })
}

/// Rounds the corner of `lp` between two lines that a circle about `c` of radius `r` touches both
/// of: `false`, and nothing changed, where there is none.
fn round_corner(lp: &mut Loop, c: P2, r: f64, tol: f64) -> bool {
    let foot = |a: P2, b: P2| -> Option<P2> {
        let d = [b[0] - a[0], b[1] - a[1]];
        let t = ((c[0] - a[0]) * d[0] + (c[1] - a[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1]);
        let q = [a[0] + t * d[0], a[1] + t * d[1]];
        (t > 0.0 && t < 1.0 && ((c[0] - q[0]).hypot(c[1] - q[1]) - r).abs() <= tol).then_some(q)
    };
    let n = lp.segs.len();
    for i in 0..n {
        let j = (i + 1) % n;
        let (Seg::Line { a, b }, Seg::Line { a: p, b: q }) = (lp.segs[i].clone(), lp.segs[j].clone()) else { continue };
        let (Some(from), Some(to)) = (foot(a, b), foot(p, q)) else { continue };
        // The corner between them, not the far side of a slot's two parallel lines.
        let turn = (b[0] - a[0]) * (q[1] - p[1]) - (b[1] - a[1]) * (q[0] - p[0]);
        if n < 3 || (b[0] - c[0]).hypot(b[1] - c[1]) <= r || turn.abs() < 1e-9 {
            continue;
        }
        lp.segs[i] = Seg::Line { a, b: from };
        lp.segs[j] = Seg::Line { a: to, b: q };
        lp.segs.insert(i + 1, Seg::Arc { c, r, a: from, b: to, ccw: turn > 0.0 });
        return true;
    }
    false
}

/// The flat end at the mouth `hm` of a groove along `frame` that slopes from the groove's floor out
/// to its open side: the level of its foot, the Draft that leans an upright end so, and its face.
/// `walls`: the groove's own. Its floor is the one the end leans away from.
fn sloped_end(part: &Part, frame: &Frame, (s, hm): (f64, f64), walls: &[u32]) -> Option<(f64, Draft, u32)> {
    let e = frame.normal;
    let same = part.same_level();
    let flat = |w: u32| matches!(part.surface(w), Some(crate::surface::Surface::Plane { .. }));
    (0..part.model.faces.len() as u32).filter(|&g| part.sharp.kept(g) && flat(g) && !walls.contains(&g)).find_map(|g| {
        let n = *part.outward.get(g as usize)?;
        // It faces the far end, and leans.
        let faces_in = -s * geom::dot(n, e);
        let lean = faces_in.clamp(-1.0, 1.0).acos();
        if !(1f64.to_radians()..=STEEP).contains(&lean) || (far_end(part, g, e, s, false) - hm).abs() > same {
            return None;
        }
        let beside: Vec<u32> = part.sharp.neighbours(g).iter().filter(|(w, k)| *k == EdgeKind::Concave && walls.contains(w)).map(|(w, _)| *w).collect();
        let out = geom::unit(geom::sub(n, geom::scale(e, geom::dot(n, e))))?;
        let floor = *beside.iter().find(|&&w| flat(w) && geom::dot(part.outward[w as usize], out) > 1.0 - 1e-6)?;
        let foot = far_end(part, floor, e, s, false);
        // A side of the groove holds it as well: open at both, its outline along that side has it.
        if beside.len() < 2 || (foot - hm).abs() <= same || (far_end(part, g, e, s, true) - foot).abs() > same {
            return None;
        }
        let q = inside_point(part, g)?;
        let on_end = geom::add(q, geom::scale(e, foot - geom::dot(q, e)));
        Some((foot, Draft { angle: lean.to_degrees(), faces: vec![on_end], origin: inside_point(part, floor)?, pull: out }, g))
    })
}

/// Replaces `lp`'s arc `i`, between two lines, by the line where `out` is `off`: `false`, and
/// nothing changed, where the lines beside it don't cross that line.
fn cut_to(lp: &mut Loop, i: usize, out: P2, off: f64) -> bool {
    let n = lp.segs.len();
    let (before, after) = ((i + n - 1) % n, (i + 1) % n);
    let (Seg::Line { a: start, b: a }, Seg::Line { a: b, b: end }) = (lp.segs[before].clone(), lp.segs[after].clone()) else { return false };
    let dot = |p: P2| out[0] * p[0] + out[1] * p[1];
    let cross = |p: P2, q: P2| {
        let along = dot(q) - dot(p);
        (along.abs() > 1e-9).then(|| (off - dot(p)) / along).filter(|t| (0.0..=1.0).contains(t)).map(|t| [p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])])
    };
    let (Some(p), Some(q)) = (cross(start, a), cross(b, end)) else { return false };
    lp.segs[before] = Seg::Line { a: start, b: p };
    lp.segs[i] = Seg::Line { a: p, b: q };
    lp.segs[after] = Seg::Line { a: q, b: end };
    true
}

/// `lp`, a spoke's foot, with each end on a round wall made straight where the part shows it is
/// (decision 9-p1.3): flat faces beside the wall, upright and in one line across the spoke, that
/// line within the wall between its ends. With those faces. `levels`: the spoke's lowest and
/// highest.
fn straight_ends(part: &Part, frame: &Frame, mut lp: Loop, levels: (f64, f64), tol: f64) -> (Loop, Vec<usize>, Vec<u32>) {
    let dot = |a: P2, b: P2| a[0] * b[0] + a[1] * b[1];
    let same = part.same_level();
    let n = lp.segs.len();
    let (mut ends, mut shown) = (Vec::new(), Vec::new());
    for i in 0..n {
        let (before, after) = ((i + n - 1) % n, (i + 1) % n);
        let Seg::Arc { c, r, a, b, .. } = lp.segs[i].clone() else { continue };
        if n < 4 || !matches!((&lp.segs[before], &lp.segs[after]), (Seg::Line { .. }, Seg::Line { .. })) {
            continue;
        }
        // A flat beside the arc: its way out (towards the wall) and its place along it.
        let flat = |g: u32| -> Option<(P2, f64)> {
            if !matches!(part.surface(g), Some(crate::surface::Surface::Plane { .. })) || part.lean(g, frame.normal)? > 1e-6 {
                return None;
            }
            let out = frame.to2(*part.outward.get(g as usize)?);
            let pts = part.verts.get(g as usize)?;
            let off = dot(out, frame.to2(*pts.first()?));
            let beside = pts.iter().all(|p| {
                let (q, l) = (frame.to2(*p), frame.level(*p));
                l >= levels.0 - same && l <= levels.1 + same && geom::norm([q[0] - c[0], q[1] - c[1], 0.0]) >= r - tol && (lp.contains(q) || lp.boundary_distance(q) <= tol)
            });
            // Towards the arc's centre, and between its ends and its middle.
            (beside && dot(out, c) > off && dot(out, c) - r < off && dot(out, a) >= off - tol && dot(out, b) >= off - tol).then_some((out, off))
        };
        let flats: Vec<(u32, P2, f64)> = (0..part.model.faces.len() as u32).filter_map(|g| flat(g).map(|(o, f)| (g, o, f))).collect();
        let Some(&(_, out, off)) = flats.first() else { continue };
        if !flats.iter().all(|(_, o, f)| dot(*o, out) > 1.0 - 1e-6 && (f - off).abs() <= tol) {
            continue;
        }
        if !cut_to(&mut lp, i, out, off) {
            continue;
        }
        ends.push(i);
        shown.extend(flats.iter().map(|x| x.0));
    }
    (lp, ends, shown)
}

/// The spoke with foot `lp` and sides leaning in by `lean` (radians) from level `foot` to `top`,
/// as its section drawn at its straight end `i` and run along its length, to the middle of the
/// wall at its other end (decision 9-p1.3). `None` where its sides aren't square to that end or
/// it doesn't end inside a round wall. `wall`: how thick the part is from a point, along a direction.
fn lengthwise(frame: &Frame, lp: &Loop, i: usize, lean: f64, (foot, top): (f64, f64), tol: f64, wall: &dyn Fn(V3, V3) -> Option<f64>) -> Option<Prism> {
    let [Seg::Line { a: p, b: q }, Seg::Line { b: far, .. }, Seg::Arc { c, r, .. }, Seg::Line { a: near, .. }] = [0, 1, 2, 3].map(|k| lp.segs.get((i + k) % lp.segs.len()).cloned()).map(|s| s.unwrap_or(Seg::Circle { c: [0.0; 2], r: 0.0 })) else { return None };
    if lp.segs.len() != 4 {
        return None;
    }
    let to = |a: P2, b: P2| {
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = d[0].hypot(d[1]);
        (l > 1e-6).then(|| ([d[0] / l, d[1] / l], l))
    };
    let dot = |a: P2, b: P2| a[0] * b[0] + a[1] * b[1];
    let ((across, width), (along, _), (other, _)) = (to(p, q)?, to(q, far)?, to(p, near)?);
    let inset = (top - foot).abs() * lean.tan();
    if dot(along, across).abs() > 1e-4 || dot(along, other) < 1.0 - 1e-6 || width - 2.0 * inset <= tol {
        return None;
    }
    // The wall's middle, past the ends of the sides: it is a bore the spoke runs out to.
    let bore = dot(along, c) + r;
    if bore <= dot(along, far).max(dot(along, near)) {
        return None;
    }
    let dir = frame.to3(along, 0.0);
    let mid = [0.5 * (p[0] + q[0]), 0.5 * (p[1] + q[1])];
    let start = frame.to3([mid[0] + along[0] * (bore - dot(along, mid)), mid[1] + along[1] * (bore - dot(along, mid))], 0.5 * (foot + top));
    let thick = wall(start, dir)?;
    let g = Frame::along(dir);
    let at = |q: P2, by: f64, level: f64| g.to2(frame.to3([q[0] + by * across[0], q[1] + by * across[1]], level));
    let corners = [at(p, 0.0, foot), at(q, 0.0, foot), at(q, -inset, top), at(p, inset, top)];
    let mut outer = Loop { segs: (0..4).map(|k| Seg::Line { a: corners[k], b: corners[(k + 1) % 4] }).collect() };
    if outer.signed_area() < 0.0 {
        outer = outer.reversed();
    }
    let sketch = g.level(frame.to3(p, foot));
    let end = g.level(start) + 0.5 * thick * geom::dot(g.normal, dir);
    Some(Prism { frame: g, outer, islands: Vec::new(), sketch, to: Some(end), towards: 1.0, adds: true, face_point: None, taper: 0.0, draft: None })
}

/// The full rounds that wall `w` ends in on its side `s` along `e`: where each leaves the wall, and
/// its crest.
fn crests(part: &Part, w: u32, e: V3, s: f64) -> Vec<(f64, f64)> {
    if !matches!(part.surface(w), Some(crate::surface::Surface::Plane { .. })) {
        return Vec::new();
    }
    let rounds = part.sharp.neighbours(w).into_iter().filter(|x| x.1 == EdgeKind::Tangent).filter_map(|(g, _)| full_round(part, g, part.outward[w as usize]));
    rounds.filter(|r| s * geom::dot(r.out, e) > super::CAP_COS).map(|r| (geom::dot(r.origin, e), geom::dot(r.origin, e) + s * r.radius)).collect()
}

#[allow(clippy::too_many_arguments)]
fn prisms(part: &Part, frame: &Frame, c: u32, s: f64, h: f64, outer: &SharpLoop, bridged: bool, tol: f64) -> Vec<Candidate> {
    let e = frame.normal;
    let reach_b = if bridged { part.size } else { reach(part) };
    let bridge = |at: f64| runs_with(part, frame, outer, &|k| k != EdgeKind::Concave, &|_| 0.0, h, at, (false, true, false)).and_then(|(rs, walls, lean)| trace_loop(&rs, tol, reach_b).map(|p| (p, walls, lean)));
    // Bridged, the profile still holds the cap: sides that lean apart towards a wall it stands on
    // meet on the far side of it (decision 9-p21.10).
    let bridged_at_cap = bridge(h);
    let beside = bridged && bridged_at_cap.as_ref().is_some_and(|x| !mostly_within(part, frame, c, &x.0));
    // A rib between two walls: its concave runs along them can't be bridged, so they are its
    // profile's ends (the walls it meets, not its own).
    // With `steep`, its sides may lean further than a taper's, and a Draft makes them.
    let spanning = |at: f64, steep: bool| {
        if !bridged {
            return None;
        }
        let (rs, mut walls, lean) = runs_with(part, frame, outer, &|_| true, &|_| 0.0, h, at, (steep, false, true))?;
        let profile = trace_loop(&rs, tol, reach(part))?;
        let met: Vec<u32> = outer.edges.iter().filter(|x| x.kind == EdgeKind::Concave).map(|x| x.other).collect();
        walls.retain(|w| !met.contains(w));
        (!walls.is_empty()).then_some((profile, walls, lean))
    };
    let (found, span, steep) = match bridged_at_cap.filter(|_| !beside) {
        Some(x) => (Some(x), false, false),
        None => match spanning(h, false) {
            Some(x) => (Some(x), true, false),
            None => (spanning(h, true).filter(|x| x.2 > 15f64.to_radians() + 1e-6), true, true),
        },
    };
    let Some((profile, walls, lean)) = found else { return Vec::new() };
    // The profile at another level (a drafted prism's changes with it).
    let at = |lvl: f64| if span { spanning(lvl, steep) } else { bridge(lvl) }.map(|x| x.0);
    if profile.area() < 1e-9 || (bridged && super::slit::slit_floor(part, frame, &walls, &profile, tol)) {
        return Vec::new();
    }
    // The cap is on the prism's end: a wall's own opening, whose sides are its only edges that turn
    // out, bridges into the hole's outline instead (decision 9-p20.5).
    if bridged && !within(part, frame, c, &profile) {
        return Vec::new();
    }
    let same = part.same_level();
    let ended: Vec<(Vec<u32>, f64)> = walls.iter().map(|&w| carried_on(part, w, e, s, capped_end(part, w, e, s > 0.0).unwrap_or_else(|| far_end(part, w, e, s, true)))).collect();
    // A wall that ends in a full round is as high as the round's crest (decision 9-p22.2).
    let crests: Vec<(f64, f64)> = walls.iter().flat_map(|&w| crests(part, w, e, -s)).collect();
    let crest = |f: f64| crests.iter().find(|(from, to)| (f - from) * (f - to) <= 0.0 || (f - from).abs() <= tol).map_or(f, |c| c.1);
    let fars: Vec<f64> = ended.iter().map(|x| crest(x.1)).collect();
    // Nearest and farthest ends, into the material (−s).
    let deeper = |a: f64, b: f64| if s > 0.0 { a < b } else { a > b };
    let nearest = fars.iter().copied().fold(f64::NAN, |m, x| if m.is_nan() || deeper(m, x) { x } else { m });
    let farthest = fars.iter().copied().fold(f64::NAN, |m, x| if m.is_nan() || deeper(x, m) { x } else { m });
    // Such a lug whose walls end at different levels is no extrude, but a turned one with a slanted
    // top. So is one that stands on a round wall.
    let on_round = || outer.edges.iter().any(|x| x.kind == EdgeKind::Concave && part.sharp.kept(x.other) && !matches!(part.surface(x.other), Some(crate::surface::Surface::Plane { .. })));
    if beside && ((farthest - nearest).abs() > same || on_round()) {
        return Vec::new();
    }
    let mut ends = vec![nearest];
    if (farthest - nearest).abs() > same {
        ends.push(farthest);
    }
    // A plate with a full round is as thick as the round.
    let thick: Vec<f64> = outer.edges.iter().filter(|x| x.kind == EdgeKind::Tangent).filter_map(|x| full_round(part, x.other, e)).map(|r| 2.0 * r.radius).collect();
    let mut out = Vec::new();
    for he in ends {
        if (he - h).abs() <= same || !he.is_finite() || thick.iter().any(|t| ((he - h).abs() - t).abs() > tol) {
            continue;
        }
        let ids = 0..part.model.faces.len() as u32;
        // Caps at the far end facing out the other way, inside the profile: the prism's bottom.
        // A drafted spoke flush with the part's bottom: that bottom, wider than the spoke, is not its own.
        let bottoms: Vec<u32> = ids
            .clone()
            .filter(|&g| part.sharp.kept(g) && part.cap_side(g, e) == Some(-s) && (part.level(g, e) - he).abs() <= same && within(part, frame, g, &profile))
            .filter(|&g| !steep || part.area(g) <= 1.5 * profile.area())
            .collect();
        // Faces at the far end the walls meet concave, facing out this cap's way: stood on.
        let stood: Vec<u32> = ids
            .clone()
            .filter(|&g| part.sharp.kept(g) && part.cap_side(g, e) == Some(s) && (part.level(g, e) - he).abs() <= same)
            .filter(|&g| part.sharp.neighbours(g).iter().any(|(o, k)| *k == EdgeKind::Concave && walls.contains(o)))
            .collect();
        // A wall standing on a round or sloping face, and split, has pieces that end at different
        // levels. Nothing is at the nearest one: a prism that ended there would leave a gap under it
        // (decision 9-p3d.3). Walls of their own may well end there: a base with more under it.
        let on = |l: f64| walls.iter().zip(&fars).filter(move |(_, f)| (**f - l).abs() <= same).map(|(w, _)| *w);
        let split = on(he).all(|w| on(farthest).any(|x| part.one_surface(w, x)));
        if !span && (farthest - he).abs() > same && split && bottoms.is_empty() && stood.is_empty() {
            continue;
        }
        // Caps level with this one, facing the same way, inside the profile: its top too.
        let mut faces = vec![c];
        faces.extend(ids.filter(|&g| g != c && part.sharp.kept(g) && part.cap_side(g, e) == Some(s) && (part.level(g, e) - h).abs() <= same && within(part, frame, g, &profile)));
        faces.extend(bottoms.iter().copied());
        let (lo, hi) = (h.min(he), h.max(he));
        let spans: Vec<WallSpan> = walls
            .iter()
            .chain(ended.iter().flat_map(|x| &x.0))
            .map(|&w| {
                let (a, b) = part.sharp_span(w, e);
                // What little lies past a cap that ends the wall is explained with it.
                let ends = |low: bool, at: f64| capped_end(part, w, e, low).is_some_and(|c| (c - at).abs() <= same);
                WallSpan { face: w, dir: e, lo: if ends(true, lo) { a } else { a.max(lo) }, hi: if ends(false, hi) { b } else { b.min(hi) } }
            })
            .chain((0..outer.edges.len()).filter(|&i| full_round(part, outer.edges[i].other, e).is_some()).flat_map(|i| corners(part, outer, i, e)).flatten().map(|w| {
                let (a, b) = part.sharp_span(w, e);
                WallSpan { face: w, dir: e, lo: a.max(lo), hi: b.min(hi) }
            }))
            .filter(|x| x.hi > x.lo)
            .collect();
        let short: Vec<(u32, f64)> = walls.iter().zip(&fars).filter(|(_, f)| deeper(he, **f) && (**f - he).abs() > same).map(|(w, f)| (*w, *f)).collect();
        // A rib or spoke spanning between walls of the part joins it there, even where it stands
        // on nothing (a spoke flush with the part's bottom, between two rings).
        let met: Vec<u32> = if span { outer.edges.iter().filter(|x| x.kind == EdgeKind::Concave && part.sharp.kept(x.other)).map(|x| x.other).collect() } else { Vec::new() };
        // Its own bottom lies wholly inside its profile: a larger face it is flush with (a rib
        // flush with the flange it stands on) doesn't make it a solid of its own (decision 240).
        // Nor does a lug's whose sides lean apart towards the wall it stands on: it joins that wall
        // (decision 9-p21.10).
        let own_bottom = !beside && bottoms.iter().any(|&g| wholly_within(part, frame, g, &profile, tol));
        let spans_walls = stood.is_empty() && !own_bottom && !met.is_empty();
        let boss = (!stood.is_empty() && !own_bottom) || spans_walls;
        let stood = if spans_walls { met } else { stood };
        let (sketch, to, face_point) = if spans_walls {
            (he, h, None)
        } else if boss {
            (he, h, stood.first().and_then(|&g| inside_point(part, g)))
        } else {
            // A solid: sketched at its low end along the frame, going up.
            (lo, hi, None)
        };
        // Steep sides: the profile at its foot, straight up, and its sides drafted from there.
        let mut draft = None;
        let (drawn, tp) = if steep {
            let Some(foot) = at(sketch) else { continue };
            draft = drafted(part, frame, &walls, lean, sketch, to);
            if draft.is_none() {
                continue;
            }
            (foot, 0.0)
        } else if lean > 0.0 {
            let (Some(near), Some(far)) = (at(sketch), at(to)) else { continue };
            let tp = taper(lean, &near, &far);
            (near, tp)
        } else {
            (profile.clone(), 0.0)
        };
        // Ends that show beside a round wall it meets are straight, inside that wall.
        let mut prism = Prism { frame: *frame, outer: drawn, islands: Vec::new(), sketch, to: Some(to), towards: 1.0, adds: true, face_point, taper: tp, draft };
        if spans_walls && tp == 0.0 {
            let (straight, ends, shown) = straight_ends(part, frame, prism.outer.clone(), (lo, hi), tol);
            // SolidCraft can't draft sides beside a sliver of an end that narrows to nothing.
            let wall = |p: V3, d: V3| super::hole::first_crossing(part, p, d, 0.0, 10.0 * part.tol);
            let along = if steep { ends.first().and_then(|&i| lengthwise(frame, &straight, i, lean, (sketch, to), tol, &wall)) } else { None };
            if let Some(p) = along {
                prism = p;
                faces.extend(shown);
            } else if !steep {
                prism.outer = straight;
                faces.extend(shown);
            }
        }
        out.push(Candidate {
            kind: if boss { Kind::Boss } else { Kind::Prism },
            shape: Shape::Prism(prism),
            faces,
            walls: spans,
            needs: if boss { stood } else { Vec::new() },
            // A join spanning between walls is no block cut down later.
            short: if spans_walls { Vec::new() } else { short },
            confidence: if bridged { 0.8 } else { 1.0 },
        });
    }
    out
}

/// The walls of the notches in the outline `l` of a boss's top: runs of convex edges on walls that
/// are not among `walls`, the boss's own from its foot up, between two runs on one of them. That
/// wall goes on past the notch, as a round collar's does past a slot. A step at a corner, between
/// two different walls, is no notch: the boss may as well be two blocks.
fn notches(l: &SharpLoop, walls: &[u32]) -> Vec<u32> {
    let n = l.edges.len();
    let mut out = Vec::new();
    for i in 0..n {
        let from = &l.edges[i];
        if !walls.contains(&from.other) {
            continue;
        }
        let run: Vec<&crate::sharp::SharpEdge> = (1..n).map(|k| &l.edges[(i + k) % n]).take_while(|x| !walls.contains(&x.other)).collect();
        let next = &l.edges[(i + run.len() + 1) % n];
        if next.other == from.other && run.iter().all(|x| x.kind == EdgeKind::Convex) {
            out.extend(run.iter().map(|x| x.other));
        }
    }
    out
}

/// A boss whose top is notched from its sides, read from its foot (decision 9-p5f.1): a spanner
/// collar's slots break its cap's outline, but not the loop where its walls meet the face `c` it
/// stands on. That loop is its profile, up to the cap its walls reach. The notches are cuts of
/// their own: their walls come with it. A cap no notch breaks gives the same boss from its own
/// outline ([`prisms`]).
fn notched_boss(part: &Part, frame: &Frame, c: u32, s: f64, h: f64, foot: &SharpLoop, tol: f64) -> Option<(Candidate, Vec<u32>)> {
    let e = frame.normal;
    if !foot.edges.iter().all(|x| x.kind == EdgeKind::Concave) {
        return None;
    }
    let (rs, walls, lean) = runs(part, frame, foot, &|_| true, &|_| 0.0, h, h)?;
    if lean > 0.0 {
        return None;
    }
    let same = part.same_level();
    let fars: Vec<f64> = walls.iter().map(|&w| far_end(part, w, e, s, false)).collect();
    let top = fars.iter().copied().fold(h, |m, x| if s * x > s * m { x } else { m });
    if (top - h).abs() <= same {
        return None;
    }
    let profile = trace_loop(&rs, tol, reach(part))?;
    let caps: Vec<u32> = (0..part.model.faces.len() as u32)
        .filter(|&g| part.sharp.kept(g) && part.cap_side(g, e) == Some(s) && (part.level(g, e) - top).abs() <= same && within(part, frame, g, &profile))
        .collect();
    let cut: Vec<u32> = caps.iter().filter_map(|&g| part.sharp.loops.get(g as usize)).flatten().filter(|l| l.outer).flat_map(|l| notches(l, &walls)).collect();
    if cut.is_empty() {
        return None;
    }
    let (lo, hi) = (h.min(top), h.max(top));
    let spans = walls
        .iter()
        .map(|&w| {
            let (a, b) = part.sharp_span(w, e);
            WallSpan { face: w, dir: e, lo: a.max(lo), hi: b.min(hi) }
        })
        .collect();
    let short = walls.iter().zip(&fars).filter(|(_, f)| (**f - top).abs() > same).map(|(w, f)| (*w, *f)).collect();
    let boss = Candidate {
        kind: Kind::Boss,
        shape: Shape::Prism(Prism { frame: *frame, outer: profile, islands: Vec::new(), sketch: h, to: Some(top), towards: 1.0, adds: true, face_point: inside_point(part, c), taper: 0.0, draft: None }),
        faces: caps,
        walls: spans,
        needs: vec![c],
        short,
        confidence: 0.9,
    };
    Some((boss, cut))
}

/// The outline of a cut to floor `f` without what lies under a lip (decision 9-p2a.1): a cap
/// between the floor and the mouth that looks back at the floor. The cut from the mouth would take
/// the lip away; what is under it is a cut of its own, up from the floor. `levels`: the floor's
/// outward side, its level and the mouth's. The walls in `spans` that stand only under the lip go,
/// and the lip's own edge comes.
#[allow(clippy::too_many_arguments)]
fn clear_of_lips(part: &Part, frame: &Frame, f: u32, (s, h, hm): (f64, f64, f64), profile: Loop, floor: &SharpLoop, spans: &mut Vec<WallSpan>, tol: f64) -> Loop {
    let e = frame.normal;
    let same = part.same_level();
    let (lo, hi) = (h.min(hm) + same, h.max(hm) - same);
    // Where the floor runs out of the part: there the lip does too.
    let open: Vec<u32> = floor.edges.iter().filter(|x| x.kind != EdgeKind::Concave).map(|x| x.other).collect();
    let walls: Vec<u32> = floor.edges.iter().filter(|x| x.kind == EdgeKind::Concave).map(|x| x.other).collect();
    let mut out = profile;
    for g in 0..part.model.faces.len() as u32 {
        if g == f || !part.sharp.kept(g) || part.cap_side(g, e) != Some(-s) || !(lo..=hi).contains(&part.level(g, e)) || !within(part, frame, g, &out) {
            continue;
        }
        let Some(rim) = part.sharp.loops.get(g as usize).and_then(|ls| ls.iter().find(|l| l.outer)) else { continue };
        // Under the lip of this cut, not a face of something standing in it: they share a wall.
        let under: Vec<u32> = rim.edges.iter().filter(|x| x.kind == EdgeKind::Concave).map(|x| x.other).collect();
        if !under.iter().any(|w| walls.contains(w)) {
            continue;
        }
        // Past the part where it is open, as the floor's outline goes; up to the lip's edge elsewhere.
        let mut edged = rim.clone();
        for x in &mut edged.edges {
            x.kind = if open.contains(&x.other) { EdgeKind::Convex } else { EdgeKind::Concave };
        }
        let gap = past(part);
        let level = part.level(g, e);
        let Some((rs, _, lean)) = runs(part, frame, &edged, &|_| true, &|k| if k == EdgeKind::Concave { 0.0 } else { gap }, level, level) else { continue };
        let Some(lip) = trace_loop(&rs, tol, reach(part)).filter(|_| lean == 0.0) else { continue };
        let Some(rest) = crate::union::difference(std::slice::from_ref(&out), &[lip], 1e-7) else { continue };
        // One outline still, or the cut stays as it was.
        let rest = crate::union::tidy(&rest, 0.5 * tol);
        let [one] = rest.as_slice() else { continue };
        out = one.clone();
        // A wall that goes on past the lip to the mouth is this cut's still.
        spans.retain(|x| !under.contains(&x.face) || (if s > 0.0 { x.hi } else { x.lo } - hm).abs() <= same);
        spans.extend(rim.edges.iter().filter(|x| x.kind != EdgeKind::Concave && !open.contains(&x.other) && x.other != u32::MAX).map(|x| {
            let (a, b) = part.sharp_span(x.other, e);
            WallSpan { face: x.other, dir: e, lo: a.max(h.min(hm)), hi: b.min(h.max(hm)) }
        }).filter(|x| x.hi > x.lo));
    }
    out
}

/// The box round `lp`, with its arcs' whole circles.
fn bounds(lp: &Loop) -> (P2, P2) {
    let corners = lp.segs.iter().flat_map(|s| match s {
        Seg::Line { a, b } => [*a, *b],
        Seg::Arc { c, r, .. } | Seg::Circle { c, r } => [[c[0] - r, c[1] - r], [c[0] + r, c[1] + r]],
    });
    corners.fold(([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]), |(a, b), p| ([a[0].min(p[0]), a[1].min(p[1])], [b[0].max(p[0]), b[1].max(p[1])]))
}

/// The outline `profile` of a cut with its floor on `outer`, from level `h` up to `hm`, drawn
/// further past the part where it is open, or `None` where [`past`] is enough. What stands beside
/// the cut may reach further out than that: a snap hook's barb over the lip it grows from. The
/// piece is often one solid through the cut, so a cut that stopped short left a sliver of it.
/// Only through empty space.
///
/// With `far`, what reaches the last of those widths and goes on past it, as a hinge's knuckles do
/// over its leaf, is followed to its end and one width more; `None` where it has no end near by.
#[allow(clippy::too_many_arguments)]
fn wide_enough(part: &Part, frame: &Frame, outer: &SharpLoop, (h, hm): (f64, f64), profile: &Loop, far: bool, tol: f64) -> Option<Loop> {
    let gap = past(part);
    let same = part.same_level();
    let (lo, hi) = (h.min(hm) + same, h.max(hm) - same);
    let drawn = |wide: f64, all: bool| {
        let (rs, ..) = runs(part, frame, outer, &|_| true, &|k| if k == EdgeKind::Concave && !all { 0.0 } else { wide }, h, h)?;
        trace_loop(&rs, tol, reach(part))
    };
    // Something beside the cut that ends between one width and the next: the mesh's points past the
    // first width and within the last, few of a large mesh's.
    let (first, last) = (drawn(gap, true)?.outline(), drawn(4.0 * gap, true)?);
    let ((a, b), last) = (bounds(&last), last.outline());
    let beside: Vec<[f64; 2]> = part.mesh.vertices.iter().filter(|v| (lo..=hi).contains(&frame.level(**v))).map(|v| frame.to2(*v))
        .filter(|q| (0..2).all(|k| (a[k]..=b[k]).contains(&q[k])) && last.contains(*q) && !first.contains(*q)).collect();
    if beside.is_empty() {
        return None;
    }
    let (two, three) = (drawn(2.0 * gap, true)?.outline(), drawn(3.0 * gap, true)?.outline());
    let wide = if beside.iter().any(|q| !three.contains(*q)) { 4.0 } else if beside.iter().any(|q| !two.contains(*q)) { 3.0 } else { 2.0 };
    let clear = |lp: &Loop| only_through_space(part, frame, (h, hm), profile, lp);
    if !far {
        return drawn(wide * gap, false).filter(clear);
    }
    let mut end = wide;
    if wide == 4.0 {
        for n in 5..=16 {
            let n = f64::from(n);
            let (Some(was), Some(now)) = (drawn((n - 1.0) * gap + tol, true), drawn(n * gap + tol, true)) else { break };
            let ((a, b), was, now) = (bounds(&now), was.outline(), now.outline());
            if n - end > 4.0 {
                break;
            }
            let more = part.mesh.vertices.iter().filter(|v| (lo..=hi).contains(&frame.level(**v))).map(|v| frame.to2(*v))
                .any(|q| (0..2).all(|k| (a[k]..=b[k]).contains(&q[k])) && now.contains(q) && !was.contains(q));
            if more {
                end = n;
            }
        }
    }
    if end > wide && end <= 12.0 { drawn((end + 1.0) * gap, false).filter(clear) } else { None }
}

/// Whether what `wider` has over `profile` is empty space all the way from level `h` to `hm`.
fn only_through_space(part: &Part, frame: &Frame, (h, hm): (f64, f64), profile: &Loop, wider: &Loop) -> bool {
    let ((a, b), drawn_past, within) = (bounds(wider), wider.outline(), profile.outline());
    // The facets over the drawn box, in the sketch's axes: one line up a column finds all it crosses,
    // and going round every facet for every point took a minute on a large mesh.
    let stats = part.mesh.stats();
    if stats.open_edges != 0 || stats.nonmanifold_edges != 0 {
        return false;
    }
    let facets: Vec<[V3; 3]> = (0..part.mesh.triangles.len())
        .filter_map(|t| part.mesh.corners(t))
        .map(|t| t.map(|p| { let q = frame.to2(p); [q[0], q[1], frame.level(p)] }))
        .filter(|t| (0..2).all(|k| t.iter().any(|p| p[k] >= a[k]) && t.iter().any(|p| p[k] <= b[k])))
        .collect();
    (0..40).all(|i| {
        (0..40).all(|j| {
            // Off the middle of its cell, where an edge of the mesh may well run.
            let q = [a[0] + (b[0] - a[0]) * (f64::from(i) + 0.437) / 40.0, a[1] + (b[1] - a[1]) * (f64::from(j) + 0.561) / 40.0];
            if !drawn_past.contains(q) || within.contains(q) {
                return true;
            }
            let crossed = crate::sample::column_crossings(&facets, q[0], q[1]);
            [0.02, 0.35, 0.65, 0.98].iter().all(|w| crossed.iter().filter(|c| c.0 > h + w * (hm - h)).map(|c| c.1).sum::<i32>() == 0)
        })
    })
}

/// With `far`, the cut that also clears what goes on well past it, and `None` where nothing does
/// (decision 235-p32.1).
#[allow(clippy::too_many_arguments)]
fn floor_cut(part: &Part, frame: &Frame, f: u32, s: f64, h: f64, outer: &SharpLoop, loops: &[SharpLoop], far: bool, tol: f64) -> Option<Candidate> {
    let e = frame.normal;
    let gap = past(part);
    let (rs, walls, lean) = runs(part, frame, outer, &|_| true, &|k| if k == EdgeKind::Concave { 0.0 } else { gap }, h, h)?;
    // A round floor alone is a hole's; one round a post that stands on it is a ring groove
    // (decision 9-p2d.1).
    let ring = || loops.iter().any(|l| !l.outer && l.edges.iter().all(|x| x.kind == EdgeKind::Concave));
    if rs.len() == 1 && matches!(rs[0].trace, Trace::Circle { .. }) && !ring() {
        return None;
    }
    let concave: Vec<u32> = outer.edges.iter().filter(|x| x.kind == EdgeKind::Concave).map(|x| x.other).collect();
    let same = part.same_level();
    // The mouth: where the floor's walls end, out of the material (+s).
    let outward = |a: f64, b: f64| if s > 0.0 { a > b } else { a < b };
    let hm = concave.iter().map(|&w| far_end(part, w, e, s, false)).fold(f64::NAN, |m, x| if m.is_nan() || outward(x, m) { x } else { m });
    if !hm.is_finite() || (hm - h).abs() <= same {
        return None;
    }
    let floor_profile = trace_loop(&rs, tol, reach(part))?;
    // Drafted walls: the profile at the mouth, where the sketch is, tapering to the floor.
    let (profile, tp) = if lean > 0.0 {
        let (rm, _, _) = runs(part, frame, outer, &|_| true, &|k| if k == EdgeKind::Concave { 0.0 } else { gap }, h, hm)?;
        let mouth = trace_loop(&rm, tol, reach(part))?;
        let tp = taper(lean, &mouth, &floor_profile);
        (mouth, tp)
    } else {
        (floor_profile, 0.0)
    };
    let (lo, hi) = (h.min(hm), h.max(hm));
    let span = |w: u32| {
        let (a, b) = part.sharp_span(w, e);
        WallSpan { face: w, dir: e, lo: a.max(lo), hi: b.min(hi) }
    };
    let mut spans: Vec<WallSpan> = concave.iter().map(|&w| span(w)).filter(|x| x.hi > x.lo).collect();
    let _ = walls;
    let profile = match if lean > 0.0 { None } else { wide_enough(part, frame, outer, (h, hm), &profile, far, tol) } {
        Some(wide) => wide,
        None if far => return None,
        None => profile,
    };
    let profile = if lean > 0.0 { profile } else { clear_of_lips(part, frame, f, (s, h, hm), profile, outer, &mut spans, tol) };
    // Islands rising to the mouth stay; lower ones are bosses of their own.
    let mut islands = Vec::new();
    for l in loops.iter().filter(|l| !l.outer) {
        if !l.edges.iter().all(|x| x.kind == EdgeKind::Concave) {
            continue;
        }
        let Some((irs, iwalls, il)) = runs(part, frame, l, &|_| true, &|_| 0.0, h, hm) else { continue };
        if (il - lean).abs() > 1e-3 {
            continue;
        }
        if !iwalls.iter().all(|&w| !outward(hm, far_end(part, w, e, s, false) + if s > 0.0 { same } else { -same })) {
            continue;
        }
        if let Some(lp) = trace_loop(&irs, tol, reach(part)) {
            islands.push(lp);
            spans.extend(iwalls.iter().map(|&w| span(w)).filter(|x| x.hi > x.lo));
        }
    }
    // The face at the mouth to sketch on: a cap level with it, beside the floor's walls.
    let mouth = (0..part.model.faces.len() as u32)
        .filter(|&g| part.sharp.kept(g) && part.cap_side(g, e) == Some(s) && (part.level(g, e) - hm).abs() <= same)
        .find(|&g| part.sharp.neighbours(g).iter().any(|(o, k)| *k == EdgeKind::Convex && concave.contains(o)));
    let open = outer.edges.iter().any(|x| x.kind != EdgeKind::Concave);
    // An end that slopes up to the mouth is drafted: the cut starts at its foot (decision 9-p21.15).
    let slope = if tp == 0.0 && islands.is_empty() { sloped_end(part, frame, (s, hm), &concave) } else { None };
    let (start, draft, end) = slope.map_or((hm, None, None), |(foot, d, g)| (foot, Some(d), Some(g)));
    let face_point = if draft.is_some() { None } else { mouth.and_then(|g| inside_point(part, g)) };
    // A groove along the direction, closed at the mouth's end too: that end faces the floor over
    // the same outline, and the one cut makes both (decision 9-p21.1).
    let mut faces = vec![f];
    faces.extend(end);
    // A piece of the floor on its own: the top of what stands in a deeper cut (the inside of a
    // sunk 4, decision 435-p3.1).
    faces.extend((0..part.model.faces.len() as u32).filter(|&g| {
        g != f && part.sharp.kept(g) && part.cap_side(g, e) == Some(s) && (part.level(g, e) - h).abs() <= same && wholly_within(part, frame, g, &profile, tol) && part.sharp.loops[g as usize].iter().flat_map(|l| &l.edges).all(|x| x.kind == EdgeKind::Convex)
    }));
    faces.extend((0..part.model.faces.len() as u32).filter(|&g| {
        part.sharp.kept(g) && part.cap_side(g, e) == Some(-s) && (part.level(g, e) - hm).abs() <= same && wholly_within(part, frame, g, &profile, tol) && part.sharp.neighbours(g).iter().any(|(o, k)| *k == EdgeKind::Concave && concave.contains(o))
    }));
    Some(Candidate {
        kind: if open { Kind::Step } else { Kind::Pocket },
        shape: Shape::Prism(Prism { frame: *frame, outer: profile, islands, sketch: start, to: Some(h), towards: -s, adds: false, face_point, taper: tp, draft }),
        faces,
        walls: spans,
        needs: Vec::new(),
        short: Vec::new(),
        confidence: if far { WIDER } else if open { 0.9 } else { 1.0 },
    })
}

/// A pocket whose floor other cuts go through (decision 9-p21.6): the floor's own outline is
/// broken where they do, but the mouth, the inner loop `inner` of cap `c`, is whole. The cut goes
/// from the mouth down to the floor: a cap facing the same way that a wall of the loop stands on.
/// Or the floor is in pieces, one in each corner, round what a drill left of it ([`floor_pieces`]).
fn mouth_cut(part: &Part, frame: &Frame, c: u32, s: f64, h: f64, inner: &SharpLoop, tol: f64) -> Option<Candidate> {
    let e = frame.normal;
    if !inner.edges.iter().all(|x| x.kind == EdgeKind::Convex) {
        return None;
    }
    let (rs, walls, lean) = runs(part, frame, inner, &|_| true, &|_| 0.0, h, h)?;
    if lean > 0.0 || rs.len() < 3 {
        return None;
    }
    let same = part.same_level();
    let depth = |level: f64| s * (h - level);
    let floor = (0..part.model.faces.len() as u32).filter(|&g| part.sharp.kept(g) && part.cap_side(g, e) == Some(s) && depth(part.level(g, e)) > same).filter(|&g| {
        let next = part.sharp.neighbours(g);
        let on = |k: EdgeKind| next.iter().any(|(o, x)| *x == k && (k != EdgeKind::Concave || walls.contains(o)));
        // Cut through straight down: a bar with slanted sides across an opening is no floor.
        on(EdgeKind::Concave) && on(EdgeKind::Convex) && next.iter().all(|(o, x)| *x != EdgeKind::Convex || part.is_wall(*o, e))
    }).min_by(|&a, &b| depth(part.level(a, e)).total_cmp(&depth(part.level(b, e))));
    let floors = floor.map(|f| vec![f]).or_else(|| floor_pieces(part, &walls, e, s))?;
    let floor = floors[0];
    let to = part.level(floor, e);
    let ends = |w: u32| depth(far_end(part, w, e, s, true));
    if walls.iter().any(|&w| ends(w) < depth(to) - same) {
        return None;
    }
    let profile = trace_loop(&rs, tol, reach(part))?;
    if !floors.iter().all(|&f| within(part, frame, f, &profile)) {
        return None;
    }
    // A corner's round that goes on past the floor is an end of the cut through it too: no fillet
    // can end on it, so it is drawn (decision 9-p21.16).
    let (mut profile, mut faces) = (profile, floors);
    for b in part.blends.blends.iter().filter(|b| !b.convex && b.supports.iter().all(|w| walls.contains(w)) && ends(b.face) > depth(to) + same) {
        if let Some(crate::surface::Surface::Cylinder { origin, axis, radius }) = part.surface(b.face)
            && geom::dot(*axis, e).abs() > 1.0 - 1e-6
            && round_corner(&mut profile, frame.to2(*origin), *radius, tol)
        {
            faces.push(b.face);
        }
    }
    Some(Candidate {
        kind: Kind::Pocket,
        shape: Shape::Prism(Prism { frame: *frame, outer: profile, islands: Vec::new(), sketch: h, to: Some(to), towards: -s, adds: false, face_point: inside_point(part, c), taper: 0.0, draft: None }),
        faces,
        walls: walls.iter().map(|&w| WallSpan { face: w, dir: e, lo: h.min(to), hi: h.max(to) }).collect(),
        needs: Vec::new(),
        short: Vec::new(),
        confidence: 0.9,
    })
}

/// The floor of a pocket with the walls `walls`, all flat, where a drill as wide as the pocket went
/// down first: a piece in each corner, all at the level where the walls end (decision 438-p1.1).
/// `None` unless every corner has its piece.
fn floor_pieces(part: &Part, walls: &[u32], e: V3, s: f64) -> Option<Vec<u32>> {
    let same = part.same_level();
    let level = far_end(part, *walls.first()?, e, s, true);
    if walls.len() < 3 || walls.iter().any(|&w| !matches!(part.surface(w), Some(crate::surface::Surface::Plane { .. })) || (far_end(part, w, e, s, true) - level).abs() > same) {
        return None;
    }
    let corner = |g: u32| part.sharp.neighbours(g).iter().filter(|(o, k)| *k == EdgeKind::Concave && walls.contains(o)).count() == 2;
    let pieces: Vec<u32> = (0..part.model.faces.len() as u32).filter(|&g| part.sharp.kept(g) && part.cap_side(g, e) == Some(s) && (part.level(g, e) - level).abs() <= same && corner(g)).collect();
    (pieces.len() == walls.len()).then_some(pieces)
}

fn through_cut(part: &Part, frame: &Frame, c: u32, s: f64, h: f64, inner: &SharpLoop, tol: f64) -> Option<Candidate> {
    let e = frame.normal;
    if !inner.edges.iter().all(|x| x.kind == EdgeKind::Convex) {
        return None;
    }
    let (rs, walls, lean) = runs(part, frame, inner, &|_| true, &|_| 0.0, h, h)?;
    if lean > 0.0 {
        return None;
    }
    // A round hole is a hole's.
    if rs.len() == 1 && matches!(rs[0].trace, Trace::Circle { .. }) {
        return None;
    }
    let same = part.same_level();
    let fars: Vec<f64> = walls.iter().map(|&w| far_end(part, w, e, s, true)).collect();
    let hf = *fars.first()?;
    if fars.iter().any(|f| (f - hf).abs() > same) {
        return None;
    }
    // The opposite cap with the same loop round a hole in it.
    let mut ws = walls.clone();
    ws.sort_unstable();
    let opposite = (0..part.model.faces.len() as u32).filter(|&g| part.sharp.kept(g) && part.cap_side(g, e) == Some(-s) && (part.level(g, e) - hf).abs() <= same).any(|g| {
        part.sharp.loops.get(g as usize).is_some_and(|ls| {
            ls.iter().filter(|l| !l.outer).any(|l| {
                let mut o: Vec<u32> = l.edges.iter().map(|x| x.other).collect();
                o.sort_unstable();
                o.dedup();
                o == ws
            })
        })
    });
    // Or the walls end where walls that lean go on from them: the straight mouth of a duct or a
    // funnel, cut down to there. The rest of the opening is another feature's.
    let goes_on = |w: u32| part.sharp.neighbours(w).iter().any(|&(g, _)| part.cap_side(g, e).is_none() && !part.is_wall(g, e) && (part.sharp_span(g, e).0 - hf).abs().min((part.sharp_span(g, e).1 - hf).abs()) <= same);
    // A cut right through is proposed once, from its upper end.
    if opposite && s < 0.0 || !opposite && !walls.iter().all(|&w| goes_on(w)) {
        return None;
    }
    let profile = trace_loop(&rs, tol, reach(part))?;
    // Through all when nothing lies beyond the far cap; else to it and a little past.
    let (lo, hi) = part.extent(e);
    let beyond = if s > 0.0 { hf - lo } else { hi - hf };
    let to = if !opposite { Some(hf) } else if beyond <= same { None } else { Some(hf - s * past(part).min(0.5 * beyond)) };
    let spans: Vec<WallSpan> = walls
        .iter()
        .map(|&w| {
            let (a, b) = part.sharp_span(w, e);
            WallSpan { face: w, dir: e, lo: a, hi: b }
        })
        .collect();
    Some(Candidate {
        kind: Kind::Through,
        shape: Shape::Prism(Prism { frame: *frame, outer: profile, islands: Vec::new(), sketch: h, to, towards: -s, adds: false, face_point: inside_point(part, c), taper: 0.0, draft: None }),
        faces: Vec::new(),
        walls: spans,
        needs: Vec::new(),
        short: Vec::new(),
        confidence: 1.0,
    })
}

/// Cuts through a curved wall (decision 9-p3c.1): a window in a turned body's wall. An inner loop
/// of convex runs on a cylinder or cone, whose walls are planes that all contain one direction
/// `d` and that make an inner loop on another face too (the wall's other side), is a cut along
/// `d`. Its walls have no cap square to `d`, so [`along`] never sees it, and `d` is no plane's
/// normal or cylinder's axis, so it is not among the directions. The sketch is on a plane square
/// to `d` a little past the curved wall's outside, and the cut goes in to a little past where the
/// planes end.
pub fn wall_cuts(part: &Part) -> Vec<Candidate> {
    let tol = part.tol.max(1e-3);
    let mut out = Vec::new();
    let mut seen: Vec<Vec<u32>> = Vec::new();
    for c in 0..part.model.faces.len() as u32 {
        if !part.sharp.kept(c) {
            continue;
        }
        let (o, axis) = match part.surface(c) {
            Some(crate::surface::Surface::Cylinder { origin, axis, .. }) => (*origin, *axis),
            Some(crate::surface::Surface::Cone { apex, axis, .. }) => (*apex, *axis),
            _ => continue,
        };
        let Some(loops) = part.sharp.loops.get(c as usize) else { continue };
        // Any loop: a curved face's loops are not told apart as outer and inner reliably (a
        // tube's wall has two rims), and a rim's walls are caps, which no direction lies in.
        for l in loops.iter().filter(|l| l.edges.iter().all(|e| e.kind == EdgeKind::Convex)) {
            let mut walls: Vec<u32> = l.edges.iter().map(|e| e.other).collect();
            walls.sort_unstable();
            walls.dedup();
            if walls.len() < 3 || seen.contains(&walls) || walls.iter().any(|&w| w == u32::MAX || !part.sharp.kept(w)) {
                continue;
            }
            // The walls' normals: all planes, all square to one direction.
            let normals: Option<Vec<V3>> = walls.iter().map(|&w| match part.surface(w) {
                Some(crate::surface::Surface::Plane { normal, .. }) => Some(*normal),
                _ => None,
            }).collect();
            let Some(normals) = normals else { continue };
            let Some(d) = normals.iter().flat_map(|a| normals.iter().map(move |b| geom::cross(*a, *b))).filter(|x| geom::norm(*x) > 0.1).find_map(geom::unit) else { continue };
            if normals.iter().any(|n| geom::dot(*n, d).abs() > super::WALL_SIN) {
                continue;
            }
            // Out of the curved face: away from its axis at the loop.
            let pts: Vec<V3> = l.edges.iter().flat_map(|e| e.points.iter().copied()).collect();
            let mid = geom::scale(pts.iter().fold([0.0; 3], |s, p| geom::add(s, *p)), 1.0 / pts.len().max(1) as f64);
            let w = geom::sub(mid, o);
            let radial = geom::sub(w, geom::scale(axis, geom::dot(w, axis)));
            let d = if geom::dot(d, radial) < 0.0 { geom::scale(d, -1.0) } else { d };
            // Through the wall: the same walls round a hole in another face.
            let through = (0..part.model.faces.len() as u32).any(|g| {
                g != c && part.sharp.loops.get(g as usize).is_some_and(|ls| ls.iter().any(|x| {
                    let mut o: Vec<u32> = x.edges.iter().map(|e| e.other).collect();
                    o.sort_unstable();
                    o.dedup();
                    o == walls
                }))
            });
            if !through {
                continue;
            }
            seen.push(walls.clone());
            // One way round for a direction and its opposite, as `directions` has them: the cover
            // keeps the walls' spans by the direction, and took a window opposite another for one
            // it couldn't explain. Square to the axis exactly where it is within the wall angle,
            // and then at its typed angle: the windows' slanted sides give it, a little off.
            let lean = geom::dot(d, axis);
            let square = if lean.abs() <= super::WALL_SIN { geom::unit(geom::sub(d, geom::scale(axis, lean))).map_or(d, super::typed_way) } else { d };
            let k = (0..3).max_by(|&a, &b| square[a].abs().total_cmp(&square[b].abs())).unwrap_or(0);
            let frame = Frame::along(if square[k] < 0.0 { geom::scale(square, -1.0) } else { square });
            let e = frame.normal;
            let (lo, hi) = walls.iter().map(|&w| part.sharp_span(w, e)).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), (x, y)| (a.min(x), b.max(y)));
            let Some((rs, _, lean)) = runs(part, &frame, l, &|_| true, &|_| 0.0, hi, hi) else { continue };
            if lean > 0.0 {
                continue;
            }
            let Some(profile) = trace_loop(&rs, tol, reach(part)) else { continue };
            // The cut along -e, or e for a window on the other side.
            let (out_end, end, inward) = if geom::dot(e, d) > 0.0 { (hi, lo, -1.0) } else { (lo, hi, 1.0) };
            // The curved wall reaches further out than its window's walls where the mesh has no
            // corner in the window's middle: each point of the loop, turned round the axis to face
            // the cut. A cut from the walls' end leaves a film there (decision 130-p1.1).
            let across = geom::norm(geom::sub(e, geom::scale(axis, geom::dot(e, axis))));
            let crest = pts.iter().map(|&p| {
                let foot = geom::add(o, geom::scale(axis, geom::dot(geom::sub(p, o), axis)));
                geom::dot(foot, e) - inward * across * geom::norm(geom::sub(p, foot))
            });
            let clear = 0.5 * past(part);
            let sketch = crest.fold(out_end, |a, b| if inward < 0.0 { a.max(b) } else { a.min(b) }) - inward * clear;
            let spans: Vec<WallSpan> = walls.iter().map(|&w| {
                let (a, b) = part.sharp_span(w, e);
                WallSpan { face: w, dir: e, lo: a, hi: b }
            }).collect();
            out.push(Candidate {
                kind: Kind::Through,
                shape: Shape::Prism(Prism { frame, outer: profile, islands: Vec::new(), sketch, to: Some(end + inward * clear), towards: inward, adds: false, face_point: None, taper: 0.0, draft: None }),
                faces: Vec::new(),
                walls: spans,
                needs: Vec::new(),
                short: Vec::new(),
                confidence: 1.0,
            });
        }
    }
    out
}

/// A convex prism read from its walls (T6, decision 9-p5c.1): the planar walls along `d` that the
/// whole part lies behind, as a hex nut's six flats are, cut each other into a convex polygon,
/// extruded over the walls' span. Its caps need not show that outline: a nut's corners chamfered
/// both ways leave each cap a circle. Proposed only where a corner is missing at both ends, as a
/// cap gives the same prism otherwise.
pub fn walled(part: &Part, d: V3) -> Option<Candidate> {
    let frame = Frame::along(d);
    let e = frame.normal;
    let tol = part.tol.max(1e-3);
    let at = |p: V3| [geom::dot(p, frame.x), geom::dot(p, frame.y)];
    // Each supporting wall: its face, a point on it and its outward normal, in the sketch plane.
    let mut walls: Vec<(u32, P2, P2)> = Vec::new();
    for (f, face) in part.model.faces.iter().enumerate() {
        let f = f as u32;
        let Some(crate::surface::Surface::Plane { point, normal }) = &face.surface else { continue };
        if !part.sharp.kept(f) || geom::dot(*normal, e).abs() > 1e-3 {
            continue;
        }
        let n2 = at(*normal);
        let len = n2[0].hypot(n2[1]);
        if len < 0.5 {
            continue;
        }
        let n2 = [n2[0] / len, n2[1] / len];
        let q = at(*point);
        let side = |v: &V3| (at(*v)[0] - q[0]) * n2[0] + (at(*v)[1] - q[1]) * n2[1];
        // A round face that meets the wall at a convex edge ends there. On a coarse mesh its own
        // points can still lie a little past it (decision 129-p17.1).
        let ends_at = |g: u32| !matches!(part.surface(g), Some(crate::surface::Surface::Plane { .. }) | None) && part.sharp.neighbours(f).iter().any(|&(o, k)| o == g && k == EdgeKind::Convex);
        let slack: Vec<f64> = (0..part.verts.len() as u32).map(|g| if ends_at(g) { 10.0 * tol } else { tol }).collect();
        let behind = |s: f64| part.verts.iter().zip(&slack).all(|(vs, t)| vs.iter().all(|v| s * side(v) <= *t));
        let n2 = if behind(1.0) {
            n2
        } else if behind(-1.0) {
            [-n2[0], -n2[1]]
        } else {
            continue;
        };
        if !walls.iter().any(|w| w.2[0] * n2[0] + w.2[1] * n2[1] > 1.0 - 1e-6) {
            walls.push((f, q, n2));
        }
    }
    // Five walls or more: four (a rectangle) are as often a turned part's flats and its two ends
    // seen from the side (golden sensor lid), which a turned base explains.
    if walls.len() < 5 {
        return None;
    }
    let poly = clipped(part, &walls.iter().map(|w| (w.1, w.2)).collect::<Vec<_>>())?;
    let (lo, hi) = walls.iter().map(|w| part.sharp_span(w.0, e)).fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), s| (lo.min(s.0), hi.max(s.1)));
    if hi - lo <= tol {
        return None;
    }
    // A corner the caps show: a vertex there at either end of the prism.
    let shown = |p: &P2| {
        part.mesh.vertices.iter().any(|v| {
            let (w, h) = (at(*v), geom::dot(*v, e));
            (w[0] - p[0]).hypot(w[1] - p[1]) <= 10.0 * tol && ((h - lo).abs() <= 10.0 * tol || (h - hi).abs() <= 10.0 * tol)
        })
    };
    if poly.iter().all(shown) {
        return None;
    }
    let segs = (0..poly.len()).map(|i| Seg::Line { a: poly[i], b: poly[(i + 1) % poly.len()] }).collect();
    let outer = Loop { segs };
    // Its two ends are its own too, though the cut corners leave them smaller than its outline: a
    // collar can stand on one (decision 9-p5f.2).
    let same = part.same_level();
    let ends = (0..part.model.faces.len() as u32).filter(|&g| {
        part.sharp.kept(g) && part.cap_side(g, e).is_some_and(|s| (part.level(g, e) - if s > 0.0 { hi } else { lo }).abs() <= same) && within(part, &frame, g, &outer)
    });
    Some(Candidate {
        kind: Kind::Prism,
        shape: Shape::Prism(Prism { frame, outer: outer.clone(), islands: Vec::new(), sketch: lo, to: Some(hi), towards: 1.0, adds: true, face_point: None, taper: 0.0, draft: None }),
        faces: walls.iter().map(|w| w.0).chain(ends).collect(),
        walls: walls.iter().map(|w| WallSpan { face: w.0, dir: e, lo, hi }).collect(),
        needs: Vec::new(),
        short: Vec::new(),
        confidence: 0.8,
    })
}

/// The convex polygon the half-planes of `walls` (a point, an outward normal) leave, where they
/// close one alone and each is a side of it.
pub(super) fn clipped(part: &Part, walls: &[(P2, P2)]) -> Option<Vec<P2>> {
    let big = 4.0 * part.size + 1.0;
    let mut poly: Vec<P2> = vec![[-big, -big], [big, -big], [big, big], [-big, big]];
    for (q, n) in walls {
        let s = |p: P2| (p[0] - q[0]) * n[0] + (p[1] - q[1]) * n[1];
        let mut next = Vec::new();
        for (i, &a) in poly.iter().enumerate() {
            let b = poly[(i + 1) % poly.len()];
            let (sa, sb) = (s(a), s(b));
            if sa <= 0.0 {
                next.push(a);
            }
            if (sa < 0.0) != (sb < 0.0) && (sa - sb).abs() > 1e-12 {
                let t = sa / (sa - sb);
                next.push([a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]);
            }
        }
        poly = next;
    }
    let closed = poly.len() >= 3 && poly.len() == walls.len() && !poly.iter().any(|p| p[0].abs() >= big - 1.0 || p[1].abs() >= big - 1.0);
    closed.then_some(poly)
}

/// A tapered block read from its walls (decision 9-p14.1): planes that all lean from `d` by one
/// angle the same way, with every point of the part between their ends behind them, cut each
/// other into a convex polygon at their foot. Channels down its sides can leave no cap that shows
/// the outline. An end chamfered off is carried on to the part's own flat end beside it.
pub fn tapered(part: &Part, d: V3) -> Vec<Candidate> {
    let frame = Frame::along(d);
    let e = frame.normal;
    let tol = part.tol.max(1e-3);
    let same = part.same_level();
    let at = |p: V3| [geom::dot(p, frame.x), geom::dot(p, frame.y)];
    let kept = || (0..part.model.faces.len() as u32).filter(|&f| part.sharp.kept(f));
    // The leaning planes: the face, a point, the outward normal, and that normal's part along `e`.
    let leaning: Vec<(u32, V3, V3, f64)> = kept()
        .filter_map(|f| match part.surface(f) {
            Some(crate::surface::Surface::Plane { point, normal }) => {
                let n = if geom::dot(*normal, part.outward[f as usize]) < 0.0 { geom::scale(*normal, -1.0) } else { *normal };
                let s = geom::dot(n, e);
                (s.abs() > super::WALL_SIN && s.abs() <= STEEP.sin()).then_some((f, *point, n, s))
            }
            _ => None,
        })
        .collect();
    let mut out = Vec::new();
    let mut done: Vec<f64> = Vec::new();
    for &(_, _, _, s) in &leaning {
        if done.iter().any(|x| (x - s).abs() <= 1e-3) {
            continue;
        }
        done.push(s);
        let group: Vec<&(u32, V3, V3, f64)> = leaning.iter().filter(|w| (w.3 - s).abs() <= 1e-3).collect();
        let (mut lo, mut hi) = group.iter().map(|w| part.sharp_span(w.0, e)).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), x| (a.min(x.0), b.max(x.1)));
        // Behind a wall: every vertex between the walls' ends.
        let behind = |w: &(u32, V3, V3, f64)| part.mesh.vertices.iter().all(|v| !(lo..=hi).contains(&geom::dot(*v, e)) || geom::dot(geom::sub(*v, w.1), w.2) <= tol);
        let walls: Vec<&(u32, V3, V3, f64)> = group.into_iter().filter(|w| behind(w)).collect();
        let mut sides: Vec<&(u32, V3, V3, f64)> = Vec::new();
        for w in &walls {
            if !sides.iter().any(|x| geom::dot(x.2, w.2) > 1.0 - 1e-6) {
                sides.push(w);
            }
        }
        if sides.len() < 3 {
            continue;
        }
        // A cap whose whole outline is these walls gives the same block (`prisms`).
        let shown = |c: u32| {
            let outer = part.sharp.loops.get(c as usize).and_then(|ls| ls.iter().find(|l| l.outer));
            outer.is_some_and(|l| l.edges.iter().all(|x| walls.iter().any(|w| w.0 == x.other)))
        };
        // But only up to the lean of a wall: a steeper block has no other reading (decision 617-p1.1).
        if walls.iter().all(|w| part.lean(w.0, e).is_some()) && kept().any(|c| part.cap_side(c, e).is_some() && shown(c)) {
            continue;
        }
        // The part's own flat end, past a chamfer or round that takes the walls' end off.
        let (from, to) = part.extent(e);
        let reach = 0.1 * (hi - lo);
        for (end, level) in [(&mut lo, from), (&mut hi, to)] {
            let flat = kept().any(|c| part.cap_side(c, e).is_some() && (part.level(c, e) - level).abs() <= same);
            if flat && (*end - level).abs() <= reach {
                *end = level;
            }
        }
        if hi - lo <= tol {
            continue;
        }
        let outline = |level: f64| {
            let half: Vec<(P2, P2)> = sides
                .iter()
                .filter_map(|w| {
                    let n = at(w.2);
                    let len = n[0].hypot(n[1]);
                    // The point of the wall's plane at this level, straight up or down its slope.
                    let k = -(level - geom::dot(w.1, e)) * w.3 / (len * len);
                    let q = at(w.1);
                    (len > 1e-6).then_some(([q[0] + k * n[0], q[1] + k * n[1]], [n[0] / len, n[1] / len]))
                })
                .collect();
            clipped(part, &half).map(|p| Loop { segs: (0..p.len()).map(|i| Seg::Line { a: p[i], b: p[(i + 1) % p.len()] }).collect() })
        };
        // Four sides that lean in to a point or a ridge, whose tip is rounded off: up to where they
        // meet (decision 9-p20.12).
        let up = s > 0.0;
        let (end, part_end, way) = if up { (hi, to, 1.0) } else { (lo, from, -1.0) };
        let flat = kept().any(|c| part.cap_side(c, e) == Some(way) && (part.level(c, e) - part_end).abs() <= same);
        let tip = if sides.len() == 4 && !flat && outline(end).is_some() && outline(end + way * reach).is_none() {
            let (mut open, mut shut) = (end, end + way * reach);
            for _ in 0..50 {
                let m = 0.5 * (open + shut);
                if outline(m).is_some() { open = m } else { shut = m }
            }
            Some(open).filter(|t| (part_end - end) * way > tol && (t - part_end) * way > -tol)
        } else {
            None
        };
        // The outline at the tip has no size: the one a little before it says which way it leans.
        let before = way * 0.01 * (hi - lo);
        match tip {
            Some(t) if up => hi = t,
            Some(t) => lo = t,
            None => {}
        }
        let (at_lo, at_hi) = if tip.is_none() { (lo, hi) } else if up { (lo, hi - before) } else { (lo - before, hi) };
        let (Some(near), Some(far)) = (outline(at_lo), outline(at_hi)) else { continue };
        let caps = kept().filter(|&g| {
            part.cap_side(g, e).is_some_and(|s| {
                let (level, lp) = if s > 0.0 { (hi, &far) } else { (lo, &near) };
                (part.level(g, e) - level).abs() <= same && within(part, &frame, g, lp)
            })
        });
        // Drawn at its foot: never at its tip.
        let (foot, top, towards, near, far) = if tip.is_some() && !up { (hi, lo, -1.0, &far, &near) } else { (lo, hi, 1.0, &near, &far) };
        let tp = taper(s.abs().asin(), near, far);
        out.push(Candidate {
            kind: Kind::Prism,
            shape: Shape::Prism(Prism { frame, outer: near.clone(), islands: Vec::new(), sketch: foot, to: Some(top), towards, adds: true, face_point: None, taper: tp, draft: None }),
            faces: caps.collect(),
            walls: walls.iter().map(|w| WallSpan { face: w.0, dir: e, lo, hi }).collect(),
            needs: Vec::new(),
            short: Vec::new(),
            confidence: 0.8,
        });
    }
    out
}

/// The sloping channels: a flat floor between two facing walls, whose open ends run out over
/// faces that lean too far to be walls along the floor's normal, as one down a tapered block's side
/// does (decision 9-p14.1). `floor_cut` makes those whose ends are walls. The cut is as wide as
/// the walls are apart, as long as they are, and open at both ends and outwards.
pub fn channels(part: &Part) -> Vec<Candidate> {
    let tol = part.tol.max(1e-3);
    let plane = |f: u32| match part.surface(f) {
        Some(crate::surface::Surface::Plane { point, normal }) => Some((*point, *normal)),
        _ => None,
    };
    let channel = |f: u32| -> Option<Candidate> {
        // One way round for a direction and its opposite, as `directions` has them.
        let n = plane(f)?.1;
        let k = (0..3).max_by(|&a, &b| n[a].abs().total_cmp(&n[b].abs())).unwrap_or(0);
        let d = if n[k] < 0.0 { geom::scale(n, -1.0) } else { n };
        let s = part.cap_side(f, d)?;
        let outer = part.sharp.loops.get(f as usize)?.iter().find(|l| l.outer)?;
        let (sides, ends): (Vec<_>, Vec<_>) = outer.edges.iter().partition(|x| x.kind == EdgeKind::Concave);
        let ([a, b], [_, _]) = (&sides[..], &ends[..]) else { return None };
        if outer.edges.iter().any(|x| x.other == u32::MAX) || ends.iter().all(|x| part.lean(x.other, d).is_some()) {
            return None;
        }
        let ((pa, na), (pb, nb)) = (plane(a.other)?, plane(b.other)?);
        if geom::dot(na, nb).abs() < super::CAP_COS || geom::dot(na, d).abs() > super::WALL_SIN {
            return None;
        }
        // `y` across the channel, `x` along it.
        let y = geom::unit(geom::sub(na, geom::scale(d, geom::dot(na, d))))?;
        let frame = Frame { normal: d, x: geom::cross(y, d), y };
        let (ya, yb) = (geom::dot(pa, y), geom::dot(pb, y));
        let spans = |v: V3| {
            let (p, q) = (part.sharp_span(a.other, v), part.sharp_span(b.other, v));
            (p.0.min(q.0), p.1.max(q.1))
        };
        let gap = past(part);
        let along = spans(frame.x);
        let floor = part.sharp_span(f, frame.x);
        let (x0, x1) = (along.0.min(floor.0) - gap, along.1.max(floor.1) + gap);
        let (y0, y1) = (ya.min(yb), ya.max(yb));
        let h = part.level(f, d);
        let deep = spans(d);
        // Open outwards, or closed by a face across from the floor: the cut stops there
        // (decision 9-p19.5).
        let end = if s > 0.0 { deep.1 } else { deep.0 };
        let closed = part.sharp.neighbours(a.other).iter().any(|(g, k)| *k == EdgeKind::Concave && part.cap_side(*g, d) == Some(-s) && (part.level(*g, d) - end).abs() <= part.same_level());
        let mouth = if closed { end } else { end + s * gap };
        if y1 - y0 <= tol || (mouth - h) * s <= tol {
            return None;
        }
        // On a world plane the sketch has that plane's axes, whichever way the channel runs.
        let on = Frame::along(d);
        let q = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]].map(|q| on.to2(frame.to3(q, 0.0)));
        let outer = Loop { segs: (0..4).map(|i| Seg::Line { a: q[i], b: q[(i + 1) % 4] }).collect() };
        Some(Candidate {
            kind: Kind::Step,
            shape: Shape::Prism(Prism { frame: on, outer, islands: Vec::new(), sketch: mouth, to: Some(h), towards: -s, adds: false, face_point: None, taper: 0.0, draft: None }),
            faces: vec![f],
            walls: [a.other, b.other].map(|w| WallSpan { face: w, dir: d, lo: h.min(mouth), hi: h.max(mouth) }).to_vec(),
            needs: Vec::new(),
            short: Vec::new(),
            confidence: 0.9,
        })
    };
    (0..part.model.faces.len() as u32).filter(|&f| part.sharp.kept(f)).filter_map(channel).collect()
}

#[cfg(test)]
pub(crate) mod walled_tests {
    use super::*;

    /// A block 28 square tapering to 18 square, 22 high, with a channel 12 wide down the middle of
    /// each side, its floor sloping in from the bottom edge to 7 from the axis at the top. With
    /// `chamfer`, it goes on down to z -1 as a chamfer round its bottom, 26 square there, and the
    /// channels run out in the chamfer.
    fn channelled(chamfer: bool) -> crate::mesh::Mesh {
        let mut soup = crate::stl::Soup::default();
        // Where the channel's floor ends: from 13.3 at z 0, it meets the chamfer's x = 14 + z.
        let low = if chamfer { -0.7 / (1.0 + 6.3 / 22.0) } else { 0.0 };
        let foot = 14.0 + low;
        for k in 0..4 {
            // The quarter round the +x side, turned round z.
            let at = |p: [f64; 3]| (0..k).fold(p, |[x, y, z], _| [-y, x, z]);
            let mut face = |ps: &[[f64; 3]]| (1..ps.len() - 1).for_each(|i| soup.triangles.push([at(ps[0]), at(ps[i]), at(ps[i + 1])]));
            // The channel's floor, the post's two sides, and the walls of the channels beside it.
            face(&[[foot, -6.0, low], [foot, 6.0, low], [7.0, 6.0, 22.0], [7.0, -6.0, 22.0]]);
            face(&[[14.0, 6.0, 0.0], [14.0, 14.0, 0.0], [9.0, 9.0, 22.0], [9.0, 6.0, 22.0]]);
            face(&[[14.0, 14.0, 0.0], [6.0, 14.0, 0.0], [6.0, 9.0, 22.0], [9.0, 9.0, 22.0]]);
            face(&[[7.0, 6.0, 22.0], [foot, 6.0, low], [14.0, 6.0, 0.0], [9.0, 6.0, 22.0]]);
            face(&[[6.0, 7.0, 22.0], [6.0, 9.0, 22.0], [6.0, 14.0, 0.0], [6.0, foot, low]]);
            // The top, middle and post, and the bottom.
            face(&[[0.0, 0.0, 22.0], [7.0, -6.0, 22.0], [7.0, 6.0, 22.0], [6.0, 7.0, 22.0]]);
            face(&[[7.0, 6.0, 22.0], [9.0, 6.0, 22.0], [9.0, 9.0, 22.0], [6.0, 9.0, 22.0], [6.0, 7.0, 22.0]]);
            if chamfer {
                face(&[[13.0, 13.0, -1.0], [14.0, 14.0, 0.0], [14.0, 6.0, 0.0], [foot, 6.0, low]]);
                face(&[[13.0, -13.0, -1.0], [13.0, 13.0, -1.0], [foot, 6.0, low], [foot, -6.0, low]]);
                face(&[[13.0, -13.0, -1.0], [foot, -6.0, low], [14.0, -6.0, 0.0], [14.0, -14.0, 0.0]]);
                face(&[[0.0, 0.0, -1.0], [13.0, 13.0, -1.0], [13.0, -13.0, -1.0]]);
            } else {
                face(&[[0.0; 3], [6.0, 14.0, 0.0], [14.0, 14.0, 0.0], [14.0, 6.0, 0.0], [14.0, -6.0, 0.0]]);
            }
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_channel_under_a_ceiling_stops_there() {
        // A block 40 x 30 x 20 with a tunnel along it, 10 wide and from 5 to 12 up. One end leans.
        let solid = |[_, j, k]: [usize; 3]| !(j == 1 && k == 1);
        let mesh = crate::mesh::tests::cells([&[0.0, 40.0], &[0.0, 10.0, 20.0, 30.0], &[0.0, 5.0, 12.0, 20.0]], &solid, &|p| [if p[0] > 0.0 { 40.0 - 0.3 * p[2] } else { 0.0 }, p[1], p[2]]);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (_, model, _) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Block");
        let blends = crate::blends::blends(&mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let cuts = channels(&Part::new(&mesh, &model, &sharp, &blends, 0.05));
        assert!(!cuts.is_empty());
        for c in &cuts {
            let Shape::Prism(p) = &c.shape else { panic!("a prism") };
            let (a, b) = (p.sketch.min(p.to.unwrap()), p.sketch.max(p.to.unwrap()));
            assert!((a - 5.0).abs() < 1e-6 && (b - 12.0).abs() < 1e-6, "{a} to {b}");
        }
    }

    #[test]
    fn a_channel_is_cut_where_it_is_whichever_way_it_runs() {
        // Blocks with a channel 10 wide in one side, off the middle, along each axis in turn.
        // One end leans: with two square ends the end face shows the channel, and `channels` leaves it.
        let solid = |[_, j, k]: [usize; 3]| !(j == 1 && k == 1);
        for turn in 0..3 {
            for flip in [false, true] {
                let place = |p: V3| {
                    let p = if flip { [p[0], -p[2], p[1]] } else { p };
                    [p[(3 - turn) % 3], p[(4 - turn) % 3], p[(5 - turn) % 3]]
                };
                let mesh = crate::mesh::tests::cells([&[0.0, 40.0], &[0.0, 4.0, 14.0, 30.0], &[0.0, 12.0, 20.0]], &solid, &|p| place([if p[0] > 0.0 { 40.0 - 0.3 * p[2] } else { 0.0 }, p[1], p[2]]));
                assert!(mesh.stats().closed(), "{:?}", mesh.stats());
                let (_, model, _) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Block");
                let blends = crate::blends::blends(&mesh, &model);
                let sharp = crate::sharp::sharp(&model, &blends, 0.05);
                let cuts = channels(&Part::new(&mesh, &model, &sharp, &blends, 0.05));
                assert!(!cuts.is_empty());
                for c in &cuts {
                    let Shape::Prism(p) = &c.shape else { panic!("a prism") };
                    let world = Frame::along(p.frame.normal);
                    let level = 0.5 * (p.sketch + p.to.unwrap());
                    // On the world plane's own axes, the cut holds the channel's middle and not its mirror's.
                    let (at, other) = (place([20.0, 9.0, 16.0]), place([20.0, 21.0, 16.0]));
                    assert!(p.outer.contains(world.to2(at)) && !p.outer.contains(world.to2(other)), "turn {turn} {flip}: {:?}", p.outer);
                    assert!((world.level(at) - level).abs() < 6.0);
                }
            }
        }
    }

    #[test]
    fn a_tapered_block_with_a_channel_down_each_side_is_one_extrude_and_a_cut_for_each() {
        let mesh = channelled(false);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (t, off, _) = crate::assemble::search::search_tree(&mesh, 0.05, u64::MAX, crate::assemble::search::WORK, "Nut");
        assert!(off < 0.01 && t.gaps.is_empty(), "{off} {:?}", t.gaps);
        assert_eq!(t.kinds.iter().map(|k| k.1).collect::<Vec<_>>(), ["extrude", "cut", "cut", "cut", "cut"], "{:?}", t.kinds);
    }

    #[test]
    fn a_block_that_tapers_at_any_angle_is_one_extrude() {
        for deg in [8.0f64, 14.0, 16.0, 30.0, 45.0] {
            // 24 x 18 at its foot, 8.5 high.
            let d = 8.5 * deg.to_radians().tan();
            let mesh = super::super::loft::tests::stacked(&[(12.0, 9.0, 0.0), (12.0 - d, 9.0 - d, 8.5)]);
            let (t, off, _) = crate::assemble::search::search_tree(&mesh, 0.05, u64::MAX, crate::assemble::search::WORK, "Foot");
            assert!(off < 0.001 && t.kinds.iter().map(|k| k.1).eq(["extrude"]), "{deg}: {off} {:?}", t.kinds);
        }
    }

    #[test]
    fn a_tapered_blocks_chamfer_comes_before_the_channels_down_to_it() {
        let mesh = channelled(true);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (t, _, _) = crate::assemble::search::search_tree(&mesh, 0.05, u64::MAX, crate::assemble::search::WORK, "Nut");
        assert_eq!(t.kinds.iter().map(|k| k.1).collect::<Vec<_>>(), ["extrude", "chamfer", "cut", "cut", "cut", "cut"], "{:?}", t.kinds);
        // From the edge where the leaning side meets the bottom, not where the channel's floor does.
        let mut sizes = ["chamfer_1_distance", "chamfer_1_distance2"].map(|n| t.program.parameters.iter().find(|p| p.name == n).map_or(0.0, |p| p.value));
        sizes.sort_by(f64::total_cmp);
        assert!((sizes[0] - 1.0255).abs() < 0.01 && (sizes[1] - 1.2273).abs() < 0.01, "{sizes:?}");
    }

    /// A block `w` by `d` on a plate, 10 high in all, on it a roof whose sides lean in by 35°, and its tip taken off
    /// `cut` below the point or ridge they meet in: flat there, or blunt.
    fn roofed(w: f64, d: f64, cut: f64, blunt: bool) -> crate::mesh::Mesh {
        let up = 0.5 * w.min(d) / 35f64.to_radians().tan() - cut;
        let inset = up * 35f64.to_radians().tan();
        let ring = |z: f64, by: f64| [[by, by, z], [w - by, by, z], [w - by, d - by, z], [by, d - by, z]];
        let rings = [ring(0.0, -5.0), ring(4.0, -5.0), ring(4.0, 0.0), ring(10.0, 0.0), ring(10.0 + up, inset)];
        let mut soup = crate::stl::Soup::default();
        let mut quad = |a: V3, b: V3, c: V3, d: V3| soup.triangles.extend([[a, b, c], [a, c, d]]);
        let (a, c) = (&rings[0], &rings[4]);
        quad(a[3], a[2], a[1], a[0]);
        if blunt {
            let top = ring(10.0 + up + 0.4 * cut, 0.5 * w.min(d));
            for i in 0..4 {
                let j = (i + 1) % 4;
                quad(c[i], c[j], top[j], top[i]);
            }
        } else {
            quad(c[0], c[1], c[2], c[3]);
        }
        for k in 0..4 {
            for i in 0..4 {
                let j = (i + 1) % 4;
                quad(rings[k][i], rings[k][j], rings[k + 1][j], rings[k + 1][i]);
            }
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_roof_whose_tip_is_rounded_off_is_drawn_to_its_point() {
        let mesh = roofed(20.0, 20.0, 0.2, true);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (_, _, all) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Hut");
        let (tree, off, _) = crate::assemble::search::search_tree(&mesh, 0.05, u64::MAX, crate::assemble::search::WORK, "Hut");
        let point = 10.0 + 10.0 / 35f64.to_radians().tan();
        let to = |c: &Candidate| if let Shape::Prism(p) = &c.shape { (p.taper < 0.0).then_some(p.to).flatten() } else { None };
        assert!(all.iter().filter_map(to).any(|t| (t - point).abs() < 1e-3), "{:?}", all.iter().filter_map(to).collect::<Vec<_>>());
        // Its height follows from its sizes, whichever is the shorter side.
        assert!(off < 0.02, "{off} {:?}", tree.program.features);
        assert!(format!("{:?}", tree.program).contains(") / 2 / tan("), "{:?}", tree.program.features);
        assert!(!tree.program.parameters.iter().any(|p| p.value > 14.0 && p.value < 14.4), "{:?}", tree.program.parameters);
    }

    #[test]
    fn a_roof_with_a_flat_top_stops_there() {
        let mesh = roofed(20.0, 20.0, 0.6, false);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (tree, _, _) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Hut");
        assert!(!format!("{:?}", tree.program).contains("tan("), "{:?}", tree.program.features);
    }

    #[test]
    fn a_doorway_into_a_room_is_never_filled() {
        // A block 20 square and 12 high with a room 12 square and 6 high in it, and a doorway 4 high
        // from outside into the room, on its floor: 4 wide there and 6 at its top, so that its sides
        // meet when they are carried on down.
        let mut mesh = cells(&[-10.0, -6.0, 6.0, 10.0], &[-10.0, -6.0, -2.0, 2.0, 6.0, 10.0], &[0.0, 3.0, 7.0, 9.0, 12.0], &|i, j, k| !((1..3).contains(&k) && i == 1 && (1..4).contains(&j)) && !(k == 1 && i == 2 && j == 2));
        mesh.vertices.iter_mut().filter(|v| v[1].abs() == 2.0 && v[2] == 7.0).for_each(|v| v[1] *= 1.5);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (_, _, all) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Block");
        let fills = |c: &&Candidate| matches!(&c.shape, Shape::Prism(p) if p.adds && p.frame.normal[0].abs() > 0.99 && p.outer.contains([0.0, 5.0]) && p.outer.area() < 60.0);
        assert!(!all.iter().any(|c| fills(&c)), "{:?}", all.iter().find(fills));
    }

    /// The cells of a grid that `solid` keeps, as one closed mesh. `solid` is false outside the grid.
    pub fn cells(xs: &[f64], ys: &[f64], zs: &[f64], solid: &dyn Fn(i32, i32, i32) -> bool) -> crate::mesh::Mesh {
        let count = |v: &[f64]| v.len() as i32 - 1;
        let solid = |i: i32, j: i32, k: i32| (0..count(xs)).contains(&i) && (0..count(ys)).contains(&j) && (0..count(zs)).contains(&k) && solid(i, j, k);
        let mut soup = crate::stl::Soup::default();
        for (i, j, k) in (0..count(xs)).flat_map(|i| (0..count(ys)).flat_map(move |j| (0..count(zs)).map(move |k| (i, j, k)))).filter(|&(i, j, k)| solid(i, j, k)) {
            let p = |a: i32, b: i32, c: i32| [xs[(i + a) as usize], ys[(j + b) as usize], zs[(k + c) as usize]];
            // Each side of the cell with no material beyond it, seen from outside.
            let sides = [
                ((-1, 0, 0), [p(0, 0, 0), p(0, 0, 1), p(0, 1, 1), p(0, 1, 0)]),
                ((1, 0, 0), [p(1, 0, 0), p(1, 1, 0), p(1, 1, 1), p(1, 0, 1)]),
                ((0, -1, 0), [p(0, 0, 0), p(1, 0, 0), p(1, 0, 1), p(0, 0, 1)]),
                ((0, 1, 0), [p(0, 1, 0), p(0, 1, 1), p(1, 1, 1), p(1, 1, 0)]),
                ((0, 0, -1), [p(0, 0, 0), p(0, 1, 0), p(1, 1, 0), p(1, 0, 0)]),
                ((0, 0, 1), [p(0, 0, 1), p(1, 0, 1), p(1, 1, 1), p(0, 1, 1)]),
            ];
            for ((a, b, c), [q0, q1, q2, q3]) in sides {
                if !solid(i + a, j + b, k + c) {
                    soup.triangles.extend([[q0, q1, q2], [q0, q2, q3]]);
                }
            }
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    /// A block 40 x 20 x 20 with an L-shaped groove in its front (y 0 to 8): from x 10 to 20 it is
    /// cut from the top down to z 5, and from x 20 to 30 only up to z 12, under a lip.
    fn lipped_block() -> crate::mesh::Mesh {
        cells(&[0.0, 10.0, 20.0, 30.0, 40.0], &[0.0, 8.0, 20.0], &[0.0, 5.0, 12.0, 20.0], &|i, j, k| !(j == 0 && ((i == 1 && k >= 1) || (i == 2 && k == 1))))
    }

    /// A plate 40 x 40 x 5 with a boss 20 x 20 up to z 15, whose left side has a slot 4 wide and
    /// 4 deep from its top down to z 8.
    fn notched() -> crate::mesh::Mesh {
        cells(&[0.0, 10.0, 14.0, 30.0, 40.0], &[0.0, 10.0, 18.0, 22.0, 30.0, 40.0], &[0.0, 5.0, 8.0, 15.0], &|i, j, k| k == 0 || ((1..3).contains(&i) && (1..4).contains(&j) && !(k == 2 && i == 1 && j == 2)))
    }

    #[test]
    fn a_post_on_a_ridge_goes_down_to_its_lowest_foot() {
        // A post 20 x 20 up to z 15, on a plate whose top is at z 5 with a ridge across it. Two fins
        // stand against the post's front, up to z 20: the front shows between them only from z 6 up,
        // where the ridge slopes, and beside them down to z 5.
        let mut mesh = cells(&[0.0, 10.0, 14.0, 18.0, 22.0, 26.0, 30.0, 40.0], &[0.0, 10.0, 30.0, 40.0], &[0.0, 5.0, 15.0, 20.0], &|i, j, k| {
            k == 0 || (j == 0 && (i == 2 || i == 4)) || (k == 1 && j == 1 && (1..6).contains(&i))
        });
        for v in mesh.vertices.iter_mut().filter(|v| v[2] == 5.0) {
            v[2] += if v[0] == 18.0 { 1.0 } else if v[0] == 22.0 { 3.0 } else { 0.0 };
        }
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (_, _, cands) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Block");
        let feet: Vec<f64> = cands
            .iter()
            .filter_map(|c| match &c.shape {
                Shape::Prism(p) if p.adds && p.frame.normal[2].abs() > 0.999 && (p.outer.area() - 400.0).abs() < 1e-6 => p.to.map(|t| t.abs().min(p.sketch.abs())),
                _ => None,
            })
            .collect();
        assert!(!feet.is_empty() && feet.iter().all(|z| (z - 5.0).abs() < 1e-6), "{feet:?}");
    }

    #[test]
    fn a_boss_notched_at_its_top_is_whole_from_its_foot() {
        let mesh = notched();
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (tree, _, cands) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Block");
        // From the plate's top to the boss's, its whole square.
        let whole = cands.iter().any(|c| matches!(&c.shape, Shape::Prism(p) if c.kind == Kind::Boss && (p.sketch - 5.0).abs() < 1e-6 && p.to.is_some_and(|t| (t - 15.0).abs() < 1e-6) && (p.outer.area() - 400.0).abs() < 1e-6));
        assert!(whole, "{:?}", cands.iter().map(|c| (c.kind, &c.faces, &c.shape)).collect::<Vec<_>>());
        let kinds: Vec<&str> = tree.kinds.iter().map(|k| k.1).collect();
        assert_eq!(kinds, ["extrude", "extrude", "cut"]);
        let (score, _) = crate::evaluate::score(&tree.program, &mesh, 0.05).expect("a score");
        assert!(score.surface_share.max(score.volume_share) <= 2e-3, "{score:?}");
    }

    /// A bar 6 x 60 x 20 with two posts on it up to z 60, each a square on its corner that touches
    /// both edges of the bar's top, so the top is in three pieces.
    fn bar_with_posts() -> crate::mesh::Mesh {
        let mut soup = crate::stl::Soup::default();
        // A flat convex polygon, seen from the side `n` points to.
        let mut flat = |ps: &[V3], n: V3| {
            for k in 1..ps.len() - 1 {
                let (a, b, c) = (ps[0], ps[k], ps[k + 1]);
                let out = geom::dot(geom::cross(geom::sub(b, a), geom::sub(c, a)), n) > 0.0;
                soup.triangles.push(if out { [a, b, c] } else { [a, c, b] });
            }
        };
        for (x, n) in [(0.0, [-1.0, 0.0, 0.0]), (6.0, [1.0, 0.0, 0.0])] {
            // The points where the posts touch its top edge are corners of it too.
            flat(&[[x, 0.0, 0.0], [x, 0.0, 20.0], [x, 20.0, 20.0], [x, 40.0, 20.0], [x, 60.0, 20.0], [x, 60.0, 0.0]], n);
        }
        flat(&[[0.0, 0.0, 0.0], [6.0, 0.0, 0.0], [6.0, 60.0, 0.0], [0.0, 60.0, 0.0]], [0.0, 0.0, -1.0]);
        flat(&[[0.0, 0.0, 0.0], [6.0, 0.0, 0.0], [6.0, 0.0, 20.0], [3.0, 0.0, 20.0], [0.0, 0.0, 20.0]], [0.0, -1.0, 0.0]);
        flat(&[[0.0, 60.0, 0.0], [6.0, 60.0, 0.0], [6.0, 60.0, 20.0], [3.0, 60.0, 20.0], [0.0, 60.0, 20.0]], [0.0, 1.0, 0.0]);
        let up = [0.0, 0.0, 1.0];
        for (y0, y1, near, far) in [(0.0, 20.0, false, true), (20.0, 40.0, true, true), (40.0, 60.0, true, false)] {
            let (a, b) = ([3.0, if near { y0 + 3.0 } else { y0 }, 20.0], [3.0, if far { y1 - 3.0 } else { y1 }, 20.0]);
            for x in [0.0, 6.0] {
                flat(&[[x, y0, 20.0], a, b, [x, y1, 20.0]], up);
            }
        }
        for y in [20.0, 40.0] {
            let foot = [[0.0, y], [3.0, y - 3.0], [6.0, y], [3.0, y + 3.0]];
            for i in 0..4 {
                let (p, q) = (foot[i], foot[(i + 1) % 4]);
                flat(&[[p[0], p[1], 20.0], [q[0], q[1], 20.0], [q[0], q[1], 60.0], [p[0], p[1], 60.0]], [p[0] + q[0] - 6.0, p[1] + q[1] - 2.0 * y, 0.0]);
            }
            flat(&foot.map(|p| [p[0], p[1], 60.0]), up);
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_side_cut_up_by_posts_carries_on_past_them() {
        let mesh = bar_with_posts();
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (tree, _, cands) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Bar");
        // The bar's profile over its whole length: its top's three pieces and three more walls.
        let along = |p: &Prism| p.frame.normal[1].abs() > 0.9 && p.to.is_some_and(|t| ((t - p.sketch).abs() - 60.0).abs() < 1e-6);
        let whole = cands.iter().filter(|c| matches!(&c.shape, Shape::Prism(p) if along(p)) && c.short.is_empty()).map(|c| c.walls.len()).max();
        assert_eq!(whole, Some(6), "{:?}", cands.iter().map(|c| (c.kind, &c.walls, &c.short)).collect::<Vec<_>>());
        // The bar and its posts; no cut of the empty space between the posts.
        assert!(tree.kinds.iter().all(|k| k.1 == "extrude"), "{:?}", tree.kinds);
        let (score, _) = crate::evaluate::score(&tree.program, &mesh, 0.05).expect("a score");
        assert!(score.surface_share.max(score.volume_share) <= 2e-3, "{score:?}");
    }

    fn floors(mesh: &crate::mesh::Mesh, dir: usize) -> Vec<(Candidate, Prism)> {
        super::super::tests::seen(mesh, |part| {
            super::super::candidates(part, 6).into_iter().filter_map(|c| match c.shape.clone() {
                Shape::Prism(p) if !p.adds && p.frame.normal[dir].abs() > 0.9 => Some((c, p)),
                _ => None,
            }).collect()
        })
    }

    #[test]
    fn a_groove_closed_at_both_ends_is_one_cut_that_makes_both() {
        // A groove along y in the block's side, from y 10 to 40.
        let mesh = cells(&[0.0, 4.0, 20.0], &[0.0, 10.0, 40.0, 50.0], &[0.0, 5.0, 10.0, 30.0], &|i, j, k| !(i == 0 && j == 1 && k == 1));
        let along: Vec<Candidate> = super::super::tests::seen(&mesh, |part| super::along(part, [0.0, 1.0, 0.0])).into_iter().filter(|c| !c.adds()).collect();
        assert_eq!(along.len(), 1, "{along:?}");
        assert_eq!(along[0].faces.len(), 2);
        let Shape::Prism(p) = &along[0].shape else { panic!("no prism") };
        assert!((p.sketch - 10.0).abs() < 1e-6 && p.to.is_some_and(|t| (t - 40.0).abs() < 1e-6));
    }

    /// A block 40 x 10 x 20 with a groove in its top, from z 3 up and 5 deep: its floor from x 7 to
    /// 30, an upright end at x 30, and one that slopes from x 7 up to x 2.
    fn ramped_groove() -> crate::mesh::Mesh {
        let mut soup = crate::stl::Soup::default();
        let mut face = |out: V3, tris: &[[V3; 3]]| {
            for t in tris {
                let n = geom::cross(geom::sub(t[1], t[0]), geom::sub(t[2], t[0]));
                soup.triangles.push(if geom::dot(n, out) > 0.0 { *t } else { [t[0], t[2], t[1]] });
            }
        };
        let quad = |a: V3, b: V3, c: V3, d: V3| [[a, b, c], [a, c, d]];
        let at = |z: f64| [[0.0, 0.0, z], [40.0, 0.0, z], [40.0, 10.0, z], [30.0, 10.0, z], [30.0, 5.0, z], [7.0, 5.0, z], [2.0, 10.0, z], [0.0, 10.0, z]];
        let (b, m, [a0, a1, a2, a3, a4, a5, a6, a7]) = (at(0.0), at(3.0), at(20.0));
        face([0.0, 0.0, 1.0], &[[a0, a5, a6], [a0, a6, a7], [a0, a1, a4], [a0, a4, a5], [a1, a2, a4], [a2, a3, a4]]);
        face([0.0, 0.0, 1.0], &quad(m[3], m[4], m[5], m[6]));
        face([0.0, 0.0, -1.0], &quad(b[0], b[1], b[2], b[7]));
        face([0.0, -1.0, 0.0], &quad(b[0], b[1], a1, a0));
        face([-1.0, 0.0, 0.0], &quad(b[0], b[7], a7, a0));
        face([1.0, 0.0, 0.0], &quad(b[1], b[2], a2, a1));
        face([0.0, 1.0, 0.0], &[[b[7], m[6], a7], [a7, m[6], a6], [b[7], b[2], m[3]], [b[7], m[3], m[6]], [b[2], a2, m[3]], [a2, a3, m[3]]]);
        face([-1.0, 0.0, 0.0], &quad(m[3], m[4], a4, a3));
        face([0.0, 1.0, 0.0], &quad(m[4], m[5], a5, a4));
        face([1.0, 1.0, 0.0], &quad(m[5], m[6], a6, a5));
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_grooves_end_that_slopes_up_to_its_mouth_is_drafted() {
        let mesh = ramped_groove();
        let drafted: Vec<_> = floors(&mesh, 0).into_iter().filter(|(_, p)| p.draft.is_some()).collect();
        assert_eq!(drafted.len(), 1, "{drafted:?}");
        let (c, p) = &drafted[0];
        assert!((p.sketch - 7.0).abs() < 1e-6 && p.to.is_some_and(|t| (t - 30.0).abs() < 1e-6) && c.faces.len() == 2, "{c:?}");
        let d = p.draft.as_ref().expect("its draft");
        assert!((d.angle - 45.0).abs() < 1e-6 && (d.origin[1] - 5.0).abs() < 1e-6 && d.pull[1] > 0.999, "{d:?}");
        assert!((d.faces[0][0] - 7.0).abs() < 1e-6 && d.faces[0][1] > 5.0 && d.faces[0][1] < 10.0, "{d:?}");
    }

    #[test]
    fn a_corner_two_lines_make_is_rounded_where_the_circle_touches_both() {
        let c = [[0.0, 0.0], [30.0, 0.0], [30.0, 20.0], [0.0, 20.0]];
        let rect = Loop { segs: (0..4).map(|i| Seg::Line { a: c[i], b: c[(i + 1) % 4] }).collect() };
        // The first corner, where the last line meets the first one, and one inside the loop.
        for (centre, at) in [([5.0, 5.0], 4), ([25.0, 15.0], 2)] {
            let mut lp = rect.clone();
            assert!(round_corner(&mut lp, centre, 5.0, 0.01));
            assert_eq!(lp.segs.len(), 5);
            assert!(matches!(lp.segs[at], Seg::Arc { ccw: true, .. }), "{lp:?}");
            assert!((lp.area() - (600.0 - 25.0 * (1.0 - std::f64::consts::FRAC_PI_4))).abs() < 1e-9, "{}", lp.area());
            assert!((0..5).all(|i| lp.segs[i].end() == lp.segs[(i + 1) % 5].start()), "{lp:?}");
        }
        // It touches one line only, or none.
        let mut lp = rect.clone();
        assert!(!round_corner(&mut lp, [15.0, 5.0], 5.0, 0.01) && !round_corner(&mut lp, [15.0, 10.0], 5.0, 0.01));
        assert_eq!(lp.segs.len(), 4);
    }

    #[test]
    fn a_pocket_whose_floor_is_cut_through_is_read_from_its_mouth() {
        // A pocket x 10 to 50 in the top, down to z 4, and two slots through its floor that reach
        // its ends: only a bar of the floor is left.
        let mesh = cells(&[0.0, 10.0, 20.0, 40.0, 50.0, 60.0], &[0.0, 10.0, 30.0, 40.0], &[0.0, 4.0, 10.0], &|i, j, k| !(j == 1 && (1..4).contains(&i) && (k == 1 || i != 2)));
        let pockets: Vec<_> = floors(&mesh, 2).into_iter().filter(|(c, _)| c.kind == Kind::Pocket).collect();
        assert_eq!(pockets.len(), 1, "{pockets:?}");
        let (c, p) = &pockets[0];
        assert!(c.faces.len() == 1 && (p.sketch - 10.0).abs() < 1e-6 && p.to.is_some_and(|t| (t - 4.0).abs() < 1e-6));
        assert!((p.outer.area() - 800.0).abs() < 1e-3, "{}", p.outer.area());
        // Nor is it cut from its side.
        let own = |c: &Candidate| -> Vec<u32> { c.faces.iter().copied().chain(c.walls.iter().map(|w| w.face)).collect() };
        let all = crate::recognise::tests::seen(&mesh, |part| crate::recognise::candidates(part, 8));
        let pocket = own(all.iter().find(|c| c.kind == Kind::Pocket).expect("the pocket"));
        assert!(!all.iter().any(|c| c.kind == Kind::Step && own(c).iter().all(|f| pocket.contains(f))));
    }

    #[test]
    fn a_lug_whose_sides_lean_apart_towards_its_wall_stands_on_it() {
        // A plate x 0 to 4, 40 wide and 30 high. On it a lug from z 10 to 15, 14 wide at the plate
        // and 4 at its end, x 9.
        let lug = [[4.0, 13.0], [9.0, 18.0], [9.0, 22.0], [4.0, 27.0]];
        let mut soup = crate::stl::Soup::default();
        let mut push = |t: [V3; 3], out: V3| {
            let n = geom::cross(geom::sub(t[1], t[0]), geom::sub(t[2], t[0]));
            soup.triangles.push(if geom::dot(n, out) >= 0.0 { t } else { [t[0], t[2], t[1]] });
        };
        let mut quad = |q: [V3; 4], out: V3| {
            push([q[0], q[1], q[2]], out);
            push([q[0], q[2], q[3]], out);
        };
        let (ys, zs) = ([0.0, 13.0, 27.0, 40.0], [0.0, 10.0, 15.0, 30.0]);
        for j in 0..3 {
            for k in 0..3 {
                let at = |x: f64| [[x, ys[j], zs[k]], [x, ys[j + 1], zs[k]], [x, ys[j + 1], zs[k + 1]], [x, ys[j], zs[k + 1]]];
                quad(at(0.0), [-1.0, 0.0, 0.0]);
                if (j, k) != (1, 1) {
                    quad(at(4.0), [1.0, 0.0, 0.0]);
                }
            }
            for (z, out) in [(0.0, -1.0), (30.0, 1.0)] {
                quad([[0.0, ys[j], z], [4.0, ys[j], z], [4.0, ys[j + 1], z], [0.0, ys[j + 1], z]], [0.0, 0.0, out]);
            }
            for (y, out) in [(0.0, -1.0), (40.0, 1.0)] {
                quad([[0.0, y, zs[j]], [4.0, y, zs[j]], [4.0, y, zs[j + 1]], [0.0, y, zs[j + 1]]], [0.0, out, 0.0]);
            }
        }
        for (z, out) in [(10.0, -1.0), (15.0, 1.0)] {
            quad(lug.map(|q| [q[0], q[1], z]), [0.0, 0.0, out]);
        }
        for (k, out) in [(0, [1.0, -1.0, 0.0]), (1, [1.0, 0.0, 0.0]), (2, [1.0, 1.0, 0.0])] {
            let (a, b) = (lug[k], lug[k + 1]);
            quad([[a[0], a[1], 10.0], [b[0], b[1], 10.0], [b[0], b[1], 15.0], [a[0], a[1], 15.0]], out);
        }
        let mesh = crate::mesh::Mesh::weld(&soup, 1e-9);
        let (tree, _, _) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Plate");
        let ids: Vec<&str> = tree.program.features.iter().map(|f| f.id.as_str()).collect();
        assert_eq!(ids, ["Base", "Boss 1"]);
        assert!(tree.gaps.is_empty(), "{:?}", tree.gaps);
        let (score, _) = crate::evaluate::score(&tree.program, &mesh, 0.05).expect("a score");
        assert!(score.surface_share.max(score.volume_share) <= 1e-3, "{score:?}");
    }

    #[test]
    fn an_outline_holds_most_of_its_face() {
        let mesh = super::super::tests::extruded(&[[[0.0, 0.0], [20.0, 0.0], [14.0, 5.0], [6.0, 5.0]]], 3.0);
        super::super::tests::seen(&mesh, |part| {
            let frame = Frame::along([0.0, 0.0, 1.0]);
            let top = (0..part.model.faces.len() as u32).find(|&f| part.cap_side(f, frame.normal) == Some(1.0)).expect("the top");
            let outline = |q: &[[f64; 2]]| {
                let q: Vec<P2> = q.iter().map(|p| frame.to2([p[0], p[1], 3.0])).collect();
                Loop { segs: (0..q.len()).map(|k| Seg::Line { a: q[k], b: q[(k + 1) % q.len()] }).collect() }
            };
            // Its own outline, and that without a thin slice at its foot.
            assert!(mostly_within(part, &frame, top, &outline(&[[0.0, 0.0], [20.0, 0.0], [14.0, 5.0], [6.0, 5.0]])));
            assert!(mostly_within(part, &frame, top, &outline(&[[0.5, 0.4], [19.5, 0.4], [14.0, 5.0], [6.0, 5.0]])));
            // Where its slanted sides meet, past its short end.
            assert!(!mostly_within(part, &frame, top, &outline(&[[6.0, 5.0], [14.0, 5.0], [10.0, 8.33]])));
        });
    }

    /// How far out in y the cut of a ledge at z 3 is drawn, beside a snap hook from x 20 to 40
    /// whose barb, up at z 8 to 10, stands `barb` out over the ledge's front at y 4.
    fn cut_beside_a_barb(barb: f64) -> f64 {
        let ys: &[f64] = if barb > 3.5 { &[0.0, 4.0, 7.5, 4.0 + barb] } else { &[0.0, 4.0, 4.0 + barb] };
        let mesh = cells(&[0.0, 20.0, 40.0, 60.0], ys, &[0.0, 3.0, 8.0, 10.0], &|i, j, k| if j == 0 { k == 0 || i == 1 } else { i == 1 && k == 2 });
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (_, _, cands) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Hook");
        let ys = cands.iter().filter_map(|c| match &c.shape {
            Shape::Prism(p) if c.kind == Kind::Step && !p.adds && p.frame.normal[2].abs() > 0.9 && (p.sketch.abs() - 10.0).abs() < 1e-6 && p.to.is_some_and(|t| (t.abs() - 3.0).abs() < 1e-6) => Some(p),
            _ => None,
        });
        ys.flat_map(|p| p.outer.segs.iter().map(|s| p.frame.to3(s.start(), 10.0)[1])).fold(f64::NEG_INFINITY, f64::max)
    }

    #[test]
    fn a_steps_cut_goes_past_the_barb_beside_it() {
        // A millimetre past the ledge clears a barb of 0.8, and one of 1.2 takes two.
        assert!((cut_beside_a_barb(0.8) - 5.0).abs() < 1e-6, "{}", cut_beside_a_barb(0.8));
        assert!((cut_beside_a_barb(1.2) - 6.0).abs() < 1e-6, "{}", cut_beside_a_barb(1.2));
        // One that goes on past four is cleared to its end at 9, and a millimetre more.
        assert!((cut_beside_a_barb(5.0) - 10.0).abs() < 1e-6, "{}", cut_beside_a_barb(5.0));
    }

    #[test]
    fn a_cut_to_a_floor_leaves_the_lip_over_it() {
        let mesh = lipped_block();
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (_, model, cands) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Block");
        assert!(!model.faces.is_empty());
        // The cuts down from the top (z 20) to the groove's floor (z 5): only over x 10 to 20.
        let down: Vec<&Prism> = cands.iter().filter_map(|c| match &c.shape {
            Shape::Prism(p) if !p.adds && p.frame.normal[2].abs() > 0.9 && (p.sketch.abs() - 20.0).abs() < 1e-6 && p.to.is_some_and(|t| (t.abs() - 5.0).abs() < 1e-6) => Some(p),
            _ => None,
        }).collect();
        assert_eq!(down.len(), 1, "{}", cands.len());
        let xs: Vec<f64> = down[0].outer.segs.iter().map(|s| down[0].frame.to3(s.start(), 20.0)[0]).collect();
        let (lo, hi) = xs.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &x| (a.min(x), b.max(x)));
        assert!((lo - 10.0).abs() < 1e-6 && (hi - 20.0).abs() < 1e-6, "{xs:?}");
    }
    use crate::stl::Soup;

    /// A hex prism 36 across the flats and 12 high along Z, each corner cut by a small flat at
    /// both ends, so no cap shows a corner of the hexagon.
    fn cut_hex() -> crate::mesh::Mesh {
        let (a, h, c) = (18.0f64, 12.0, 2.0);
        let r = a / (std::f64::consts::PI / 6.0).cos();
        let p: Vec<P2> = (0..6).map(|k| f64::from(k) * std::f64::consts::PI / 3.0 + std::f64::consts::PI / 6.0).map(|t| [r * t.cos(), r * t.sin()]).collect();
        let towards = |k: usize, j: usize| {
            let (s, t) = (p[k], p[j % 6]);
            let l = (t[0] - s[0]).hypot(t[1] - s[1]);
            [s[0] + c * (t[0] - s[0]) / l, s[1] + c * (t[1] - s[1]) / l]
        };
        let v = |q: P2, z: f64| [q[0], q[1], z];
        let mut faces: Vec<Vec<V3>> = Vec::new();
        for z in [0.0, h] {
            faces.push((0..6).flat_map(|k| [v(towards(k, k + 5), z), v(towards(k, k + 1), z)]).collect());
        }
        for k in 0..6 {
            let (j, top, bot) = ((k + 1) % 6, h - c, c);
            for (z, zc) in [(h, top), (0.0, bot)] {
                faces.push(vec![v(towards(k, k + 5), z), v(towards(k, k + 1), z), v(p[k], zc)]);
            }
            faces.push(vec![v(towards(k, k + 1), h), v(towards(j, j + 5), h), v(p[j], top), v(p[j], bot), v(towards(j, j + 5), 0.0), v(towards(k, k + 1), 0.0), v(p[k], bot), v(p[k], top)]);
        }
        let mut soup = Soup::default();
        for f in faces {
            let m = geom::scale(f.iter().fold([0.0; 3], |s, q| geom::add(s, *q)), 1.0 / f.len() as f64);
            for i in 0..f.len() {
                let (b, d) = (f[i], f[(i + 1) % f.len()]);
                let n = geom::cross(geom::sub(b, m), geom::sub(d, m));
                let out = geom::dot(n, geom::sub(m, [0.0, 0.0, 0.5 * h])) > 0.0;
                soup.triangles.push(if out { [m, b, d] } else { [m, d, b] });
            }
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_hex_whose_corners_are_cut_at_both_ends_is_read_from_its_flats() {
        let (_, _, cands) = crate::assemble::tree_and_candidates(&cut_hex(), 0.05, u64::MAX, "Hex");
        let hex = cands.iter().find_map(|c| match &c.shape {
            Shape::Prism(p) if c.kind == Kind::Prism && p.outer.segs.len() == 6 && c.faces.len() == 8 => Some((c, p)),
            _ => None,
        });
        let (c, p) = hex.expect("a hexagonal prism");
        // Its six flats and its two ends.
        assert_eq!(c.faces.len(), 8);
        assert!((p.sketch - 0.0).abs() < 1e-6 && (p.to.unwrap_or(0.0) - 12.0).abs() < 1e-6, "{} {:?}", p.sketch, p.to);
        // Each side of the hexagon 36 / √3 = 20.78 long.
        for s in &p.outer.segs {
            let Seg::Line { a, b } = s else { panic!("{s:?}") };
            assert!(((b[0] - a[0]).hypot(b[1] - a[1]) - 36.0 / 3f64.sqrt()).abs() < 1e-3, "{s:?}");
        }
    }

    /// A hex 36 across its flats and 40 high, both ends cut 30 degrees by a cone, from 26
    /// across at the cap, 36 facets round. On two flats the top cone has a point 0.17 mm past its
    /// edge, as coarse meshes have.
    fn turned_hex(past: bool) -> crate::mesh::Mesh {
        const N: usize = 36;
        let a = |j: f64| std::f64::consts::TAU * j / N as f64;
        let flat = |j: f64| 18.0 / ((a(j) + std::f64::consts::PI / 6.0).rem_euclid(std::f64::consts::PI / 3.0) - std::f64::consts::PI / 6.0).cos();
        let on = |j: f64, r: f64, top: bool| {
            let drop = (r - 13.0) * 30f64.to_radians().tan();
            [r * a(j).cos(), r * a(j).sin(), if top { 40.0 - drop } else { drop }]
        };
        let mut soup = crate::stl::Soup::default();
        for k in 0..N {
            let (j, i) = (k as f64, ((k + 1) % N) as f64);
            let edge = |j: f64, top: bool| on(j, flat(j), top);
            for top in [true, false] {
                let (r, s, e, f) = (on(j, 13.0, top), on(i, 13.0, top), edge(j, top), edge(i, top));
                let mut tri = |x: V3, y: V3, z: V3| soup.triangles.push(if top { [x, y, z] } else { [x, z, y] });
                tri([0.0, 0.0, if top { 40.0 } else { 0.0 }], r, s);
                tri(s, r, f);
                if past && top && (k == 1 || k == 13) {
                    let q = on(j + 0.5, flat(j + 0.5) + 0.17, true);
                    tri(r, e, q);
                    tri(r, q, f);
                    tri(e, f, q);
                } else {
                    tri(r, e, f);
                }
            }
            soup.triangles.extend([[edge(j, false), edge(i, false), edge(i, true)], [edge(j, false), edge(i, true), edge(j, true)]]);
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_cones_points_past_a_flat_leave_the_hex() {
        for past in [false, true] {
            let mesh = turned_hex(past);
            assert!(mesh.stats().closed(), "{:?}", mesh.stats());
            let (_, _, cands) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Hex");
            assert!(cands.iter().any(|c| c.kind == Kind::Prism && matches!(&c.shape, Shape::Prism(p) if p.outer.segs.len() == 6)), "past {past}");
        }
    }

    /// A plate 30 x 30 x 6 with a ring groove in its top: 2 deep, from 16 to 22 mm across; or with
    /// a round pocket 22 across there, without the post.
    fn grooved_plate(post: bool) -> crate::mesh::Mesh {
        const N: usize = 48;
        let a = |j: usize| std::f64::consts::TAU * (j % N) as f64 / N as f64;
        let round = |j: usize, r: f64, z: f64| [r * a(j).cos(), r * a(j).sin(), z];
        let edge = |j: usize, z: f64| {
            let (x, y) = (a(j).cos(), a(j).sin());
            let k = 15.0 / x.abs().max(y.abs());
            [k * x, k * y, z]
        };
        let mut soup = crate::stl::Soup::default();
        for j in 0..N {
            let i = j + 1;
            let mut quad = |p: V3, q: V3, r: V3, s: V3| soup.triangles.extend([[p, q, r], [p, r, s]]);
            quad(edge(j, 0.0), edge(i, 0.0), edge(i, 6.0), edge(j, 6.0));
            // The top round the groove, and the groove's outer wall.
            quad(round(j, 11.0, 6.0), edge(j, 6.0), edge(i, 6.0), round(i, 11.0, 6.0));
            quad(round(j, 11.0, 4.0), round(j, 11.0, 6.0), round(i, 11.0, 6.0), round(i, 11.0, 4.0));
            if post {
                quad(round(j, 8.0, 4.0), round(j, 11.0, 4.0), round(i, 11.0, 4.0), round(i, 8.0, 4.0));
                quad(round(j, 8.0, 4.0), round(i, 8.0, 4.0), round(i, 8.0, 6.0), round(j, 8.0, 6.0));
                soup.triangles.push([[0.0, 0.0, 6.0], round(j, 8.0, 6.0), round(i, 8.0, 6.0)]);
            } else {
                soup.triangles.push([[0.0, 0.0, 4.0], round(j, 11.0, 4.0), round(i, 11.0, 4.0)]);
            }
            soup.triangles.push([[0.0; 3], edge(i, 0.0), edge(j, 0.0)]);
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_ring_groove_is_a_pocket_round_its_post() {
        let pockets = |mesh: &crate::mesh::Mesh| -> (Vec<usize>, crate::assemble::Tree) {
            assert!(mesh.stats().closed(), "{:?}", mesh.stats());
            let (tree, _, cands) = crate::assemble::tree_and_candidates(mesh, 0.05, u64::MAX, "Plate");
            let islands = cands.iter().filter(|c| c.kind == Kind::Pocket).filter_map(|c| if let Shape::Prism(p) = &c.shape { Some(p.islands.len()) } else { None }).collect();
            (islands, tree)
        };
        let mesh = grooved_plate(true);
        let (islands, tree) = pockets(&mesh);
        assert_eq!(islands, vec![1]);
        let kinds: Vec<&str> = tree.kinds.iter().map(|k| k.1).collect();
        assert_eq!(kinds, ["extrude", "cut"]);
        let (score, _) = crate::evaluate::score(&tree.program, &mesh, 0.05).expect("a score");
        assert!(score.surface_share.max(score.volume_share) <= 2e-3, "{score:?}");
        // A round floor with nothing on it is still a hole's.
        assert!(pockets(&grooved_plate(false)).0.is_empty());
    }

    #[test]
    fn a_plain_hex_prism_is_left_to_its_caps() {
        let mut soup = Soup::default();
        let p: Vec<V3> = (0..6).map(|k| f64::from(k) * std::f64::consts::PI / 3.0).map(|t| [20.0 * t.cos(), 20.0 * t.sin(), 0.0]).collect();
        for k in 0..6 {
            let (a, b) = (p[k], p[(k + 1) % 6]);
            let up = |q: V3| [q[0], q[1], 10.0];
            soup.triangles.push([[0.0, 0.0, 0.0], b, a]);
            soup.triangles.push([[0.0, 0.0, 10.0], up(a), up(b)]);
            soup.triangles.push([a, b, up(b)]);
            soup.triangles.push([a, up(b), up(a)]);
        }
        let mesh = crate::mesh::Mesh::weld(&soup, 1e-9);
        let (_, model, _) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Hex");
        let blends = crate::blends::blends(&mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let part = Part::new(&mesh, &model, &sharp, &blends, 0.05);
        assert!(walled(&part, [0.0, 0.0, 1.0]).is_none());
    }

    /// A tube about Z, 40 across, 2 mm thick and 30 high, with four windows through its wall at
    /// z 10 to 20, one on each side: 8 wide, their sides square to the wall's middle there, with
    /// `n` columns of the mesh across each (an odd number has no corner in the middle).
    fn windowed_tube(n: usize) -> crate::mesh::Mesh {
        let (ro, ri, half) = (20.0f64, 18.0f64, 4.0f64);
        // Each quarter's columns, from the middle of one window's left side: `n` across the window,
        // the rest to the next. The bore's stand behind the outside's, so the window's sides are flat.
        let column = |j: usize, r: f64| {
            let (q, k) = ((j / 24) as f64, j % 24);
            let edge = (half / r).asin();
            let a = if k <= n { ((2.0 * k as f64 / n as f64 - 1.0) * half / r).asin() } else { edge + (std::f64::consts::FRAC_PI_2 - 2.0 * edge) * (k - n) as f64 / (24 - n) as f64 };
            q * std::f64::consts::FRAC_PI_2 + a + 0.3
        };
        let at = |j: usize, i: usize, r: f64| {
            let a = column(j % 96, r);
            [r * a.cos(), r * a.sin(), 10.0 * i as f64 / 3.0]
        };
        let open = |j: usize, i: usize| j % 24 < n && (3..6).contains(&i);
        let mut soup = crate::stl::Soup::default();
        let mut quad = |a: V3, b: V3, c: V3, d: V3| soup.triangles.extend([[a, b, c], [a, c, d]]);
        for j in 0..96 {
            for i in 0..9 {
                if !open(j, i) {
                    quad(at(j, i, ro), at(j + 1, i, ro), at(j + 1, i + 1, ro), at(j, i + 1, ro));
                    quad(at(j, i, ri), at(j, i + 1, ri), at(j + 1, i + 1, ri), at(j + 1, i, ri));
                }
            }
            quad(at(j, 0, ri), at(j + 1, 0, ri), at(j + 1, 0, ro), at(j, 0, ro));
            quad(at(j, 9, ro), at(j + 1, 9, ro), at(j + 1, 9, ri), at(j, 9, ri));
            if j % 24 < n {
                // The window's sill and head.
                quad(at(j, 3, ro), at(j + 1, 3, ro), at(j + 1, 3, ri), at(j, 3, ri));
                quad(at(j, 6, ri), at(j + 1, 6, ri), at(j + 1, 6, ro), at(j, 6, ro));
            }
            for i in 3..6 {
                // Its two sides.
                if j.is_multiple_of(24) {
                    quad(at(j, i, ro), at(j, i, ri), at(j, i + 1, ri), at(j, i + 1, ro));
                }
                if j % 24 == n {
                    quad(at(j, i, ri), at(j, i, ro), at(j, i + 1, ro), at(j, i + 1, ri));
                }
            }
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_spokes_end_on_a_round_hub_becomes_the_line_that_shows() {
        // 6 wide, from a hub of radius 6 to a wall of radius 12; its own end is at x 5.5.
        let (x, w) = (27f64.sqrt(), 135f64.sqrt());
        let mut lp = Loop {
            segs: vec![
                Seg::Line { a: [x, -3.0], b: [w, -3.0] },
                Seg::Arc { c: [0.0, 0.0], r: 12.0, a: [w, -3.0], b: [w, 3.0], ccw: true },
                Seg::Line { a: [w, 3.0], b: [x, 3.0] },
                Seg::Arc { c: [0.0, 0.0], r: 6.0, a: [x, 3.0], b: [x, -3.0], ccw: false },
            ],
        };
        let before = lp.clone();
        // A line past the sides' other ends: left as it is.
        assert!(!cut_to(&mut lp, 3, [-1.0, 0.0], -13.0) && lp == before);
        assert!(cut_to(&mut lp, 3, [-1.0, 0.0], -5.5));
        assert_eq!(lp.segs[0], Seg::Line { a: [5.5, -3.0], b: [w, -3.0] });
        assert_eq!(lp.segs[1], before.segs[1]);
        assert_eq!(lp.segs[2], Seg::Line { a: [w, 3.0], b: [5.5, 3.0] });
        assert_eq!(lp.segs[3], Seg::Line { a: [5.5, 3.0], b: [5.5, -3.0] });
        // Its sides lean 45° in over 2 of height: its section, drawn at x 5.5 and run out to the
        // middle of a wall 2.5 thick.
        let frame = Frame::along([0.0, 0.0, 1.0]);
        let at = |lean: f64, thick: Option<f64>| lengthwise(&frame, &lp, 3, lean, (10.0, 12.0), 0.05, &|p, d| {
            assert!(geom::norm(geom::sub(p, [12.0, 0.0, 11.0])) < 1e-9 && geom::dot(d, [1.0, 0.0, 0.0]) > 1.0 - 1e-9, "{p:?} {d:?}");
            thick
        });
        let p = at(45f64.to_radians(), Some(2.5)).expect("a section");
        assert!((p.sketch - 5.5).abs() < 1e-9 && p.to.is_some_and(|t| (t - 13.25).abs() < 1e-9), "{} {:?}", p.sketch, p.to);
        assert!(p.draft.is_none() && p.taper == 0.0 && (p.outer.area() - 8.0).abs() < 1e-9, "{:?}", p.outer);
        for q in [[-3.0, 10.0], [3.0, 10.0], [1.0, 12.0], [-1.0, 12.0]] {
            assert!(p.outer.segs.iter().any(|s| geom::norm([s.start()[0] - q[0], s.start()[1] - q[1], 0.0]) < 1e-9), "{q:?} {:?}", p.outer);
        }
        // No wall there, or sides that meet below its top: no section.
        assert!(at(45f64.to_radians(), None).is_none() && at(60f64.to_radians(), Some(2.5)).is_none());
    }

    #[test]
    fn windows_round_a_tube_are_one_cut_and_a_pattern() {
        let mesh = windowed_tube(6);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (tree, model, _) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Tube");
        let blends = crate::blends::blends(&mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let part = Part::new(&mesh, &model, &sharp, &blends, 0.05);
        // Two pairs, each window opposite another: both of a pair share one direction.
        let cuts = wall_cuts(&part);
        assert_eq!(cuts.len(), 4);
        let dirs: Vec<V3> = cuts.iter().filter_map(|c| if let Shape::Prism(p) = &c.shape { Some(p.frame.normal) } else { None }).collect();
        assert_eq!(dirs.iter().filter(|d| geom::dot(**d, dirs[0]) > 0.999).count(), 2, "{dirs:?}");
        assert!(dirs.iter().all(|d| d[2].abs() < 1e-12), "square to the axis: {dirs:?}");
        // The tree: the tube's outside, one window, four of it round the axis, and the bore.
        let kinds: Vec<&str> = tree.kinds.iter().map(|k| k.1).collect();
        let pattern = tree.program.features.iter().find_map(|f| match &f.op {
            crate::program::Op::Pattern(c) => match &c.pattern {
                crate::program::Pattern::Circular { count, .. } => Some(*count),
                _ => None,
            },
            _ => None,
        });
        assert_eq!(pattern, Some(4), "{kinds:?}");
        assert_eq!(kinds, ["extrude", "cut", "pattern", "hole"]);
        let (score, _) = crate::evaluate::score(&tree.program, &mesh, 0.05).expect("a score");
        assert!(score.surface_share.max(score.volume_share) <= 2e-3, "{score:?}");
    }

    #[test]
    fn a_windows_cut_starts_outside_its_wall() {
        // The tube's outside is 20 from its axis. With 5 columns across a window, its walls end
        // 0.016 short of that, at the corners beside the middle.
        for n in [5, 6] {
            let mesh = windowed_tube(n);
            assert!(mesh.stats().closed(), "{:?}", mesh.stats());
            let (_, model, _) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Tube");
            let blends = crate::blends::blends(&mesh, &model);
            let sharp = crate::sharp::sharp(&model, &blends, 0.05);
            let cuts = wall_cuts(&Part::new(&mesh, &model, &sharp, &blends, 0.05));
            assert_eq!(cuts.len(), 4);
            for c in &cuts {
                let Shape::Prism(p) = &c.shape else { panic!("{c:?}") };
                assert!(p.sketch * -p.towards > 20.01 && p.to.is_some_and(|to| to * -p.towards < 18.0), "{n} columns: from {} to {:?}", p.sketch, p.to);
            }
        }
    }
}
