//! Posts a wall climbs to (T6, decision 9-p22.9): a wall whose top is a full round (decision
//! 9-p22.2) rises to a post on it along an inside round. The post then has no end where the wall
//! runs into it, only the slope, and the slope is all edge rounds: the crest's own round goes up it
//! as a piece of a torus. That torus says where the slope is: its axis is the slope's, and the
//! crest line on it has the slope's radius.

use crate::faces::EdgeKind;
use crate::geom::{self, V3};
use crate::profile::{Loop, P2, Seg};
use crate::surface::Surface;

use super::extrude::past;
use super::full_round::full_round;
use super::trace::{dist, valid};
use super::{CAP_COS, Candidate, Frame, Kind, Part, Prism, Shape, WALL_SIN, WallSpan};

/// A slope up to a post: the plane square to `axis` shows it as an arc of `radius` about `centre`,
/// from the crest at level `from` to the post's top at `to`.
#[derive(Debug, Clone, Copy)]
struct Slope {
    centre: V3,
    axis: V3,
    /// Along the wall, towards the post.
    way: V3,
    /// Out of the body, square to both.
    up: V3,
    radius: f64,
    from: f64,
    to: f64,
    /// The post's top.
    cap: u32,
}

/// The slope that the torus `f` runs up, from the crest of the body `p`.
fn slope(part: &Part, f: u32, p: &Prism) -> Option<Slope> {
    let Surface::Torus { centre, axis, major, minor } = part.surface(f)? else { return None };
    if geom::dot(*axis, p.frame.normal).abs() > WALL_SIN {
        return None;
    }
    // The crest it leaves: a full round of its own radius, along the wall.
    let crest = part.model.loops.get(f as usize)?.iter().flat_map(|l| &l.edges).filter(|e| e.kind == EdgeKind::Tangent).find_map(|e| full_round(part, e.other, *axis).filter(|r| (r.radius - minor).abs() <= part.tol))?;
    // Square to the body's own directions: a short round's axis is a little off.
    let sign = geom::dot(p.frame.normal, crest.out);
    if sign.abs() < CAP_COS {
        return None;
    }
    let (up, radius) = (geom::scale(p.frame.normal, sign.signum()), major - minor);
    let axis = &Frame::along(geom::unit(geom::sub(*axis, geom::scale(up, geom::dot(*axis, up))))?).normal;
    let top = geom::dot(crest.origin, up) + crest.radius;
    // The body's outer end is at the crest, and its outline holds the slope's foot.
    let from = [Some(p.sketch), p.to].into_iter().flatten().map(|l| l * sign.signum()).max_by(f64::total_cmp)?;
    if radius <= part.tol || (top - from).abs() > part.tol || (geom::dot(*centre, up) - radius - from).abs() > part.tol || !p.outer.contains(p.frame.to2(*centre)) {
        return None;
    }
    let centre = &geom::add(*centre, geom::scale(up, from + radius - geom::dot(*centre, up)));
    let vs = part.verts.get(f as usize)?;
    let along = geom::unit(geom::cross(*axis, up))?;
    let side: f64 = vs.iter().map(|q| geom::dot(geom::sub(*q, *centre), along)).sum();
    let way = if side < 0.0 { geom::scale(along, -1.0) } else { along };
    // The post's top: the cap nearest over the slope's end.
    let foot = geom::dot(*centre, way);
    let reach = |l: f64| foot + (radius * radius - (radius - (l - from).min(radius)).powi(2)).max(0.0).sqrt();
    let (cap, to) = (0..part.model.faces.len() as u32)
        .filter(|&g| part.sharp.kept(g) && part.cap_side(g, up) == Some(1.0) && part.level(g, up) > from + part.tol)
        .map(|g| (g, part.level(g, up)))
        .filter(|&(g, l)| {
            let ((a, b), (lo, hi), (s, t)) = (part.span(g, way), part.span(f, *axis), part.span(g, *axis));
            (a - reach(l)).abs() <= minor + part.tol && b > a && lo < t && hi > s
        })
        .min_by(|x, y| x.1.total_cmp(&y.1))?;
    Some(Slope { centre: *centre, axis: *axis, way, up, radius, from, to, cap })
}

/// Where the post's two sides are along the slope's axis, and its far end along the wall: the flats
/// nearest its top's edges, a round's width out at most.
fn sides(part: &Part, s: &Slope) -> Option<((f64, f64), f64)> {
    let side = |d: V3, across: V3| {
        let (edge, over) = (part.span(s.cap, d).1, part.span(s.cap, across));
        (0..part.model.faces.len() as u32)
            .filter(|&g| part.sharp.kept(g) && part.cap_side(g, d) == Some(1.0))
            .filter(|&g| {
                let ((a, b), (lo, hi)) = (part.span(g, across), part.span(g, s.up));
                a < over.1 - part.tol && b > over.0 + part.tol && lo < s.to && hi > s.from + part.tol
            })
            .map(|g| part.level(g, d))
            .filter(|l| (-part.tol..=(s.to - s.from).min(s.radius) + part.tol).contains(&(l - edge)))
            .min_by(f64::total_cmp)
    };
    let (hi, lo) = (side(s.axis, s.way)?, side(geom::scale(s.axis, -1.0), s.way)?);
    Some(((-lo, hi), side(s.way, s.axis)?))
}

/// The post of `s`, drawn from its side: its top, its far end and the slope. Its foot is `sunk` into
/// the wall, below the crest's round. `across`: where its two sides are, along the slope's axis.
fn post(part: &Part, s: &Slope, sunk: f64, across: (f64, f64), end: f64) -> Option<Candidate> {
    let frame = Frame::along(s.axis);
    let base = geom::scale(s.axis, geom::dot(s.centre, s.axis));
    let at = |w: f64, l: f64| frame.to2(geom::add(base, geom::add(geom::scale(s.way, w), geom::scale(s.up, l))));
    let foot = geom::dot(s.centre, s.way);
    let rise = (s.to - s.from).min(s.radius);
    let top = foot + (s.radius * s.radius - (s.radius - rise).powi(2)).max(0.0).sqrt();
    if end <= top + part.tol {
        return None;
    }
    let c = frame.to2(s.centre);
    let (a, b) = (at(foot, s.from), at(top, s.from + rise));
    let turn = (a[0] - c[0]) * (b[1] - c[1]) - (a[1] - c[1]) * (b[0] - c[0]);
    let q = [b, at(top, s.to), at(end, s.to), at(end, s.from - sunk), at(foot, s.from - sunk), a];
    let mut segs = vec![Seg::Arc { c, r: s.radius, a, b, ccw: turn > 0.0 }];
    segs.extend(q.windows(2).filter(|w| dist(w[0], w[1]) > part.tol).map(|w| Seg::Line { a: w[0], b: w[1] }));
    let outer = Loop { segs };
    if !valid(&outer, part.tol) {
        return None;
    }
    // Its sides and its far end, over its height; the ends it has of its own are whole.
    let faces: Vec<u32> = (0..part.model.faces.len() as u32).filter(|&g| part.sharp.kept(g)).collect();
    let level = |g: u32, d: V3| part.level(g, d);
    let inside = |g: u32| {
        let ((a, b), (lo, hi)) = (part.span(g, s.way), part.span(g, s.up));
        a < end - part.tol && b > top && lo < s.to && hi > s.from + part.tol
    };
    let sides = faces.iter().copied().filter(|&g| part.cap_side(g, s.axis).is_some_and(|k| (level(g, s.axis) - if k > 0.0 { across.1 } else { across.0 }).abs() <= part.tol) && inside(g));
    let far = faces.iter().copied().filter(|&g| part.cap_side(g, s.way) == Some(1.0) && (level(g, s.way) - end).abs() <= part.tol);
    let walls = sides.chain(far).map(|g| {
        let (lo, hi) = part.sharp_span(g, s.up);
        WallSpan { face: g, dir: s.up, lo: lo.max(s.from), hi: hi.min(s.to) }
    });
    Some(Candidate {
        kind: Kind::Boss,
        walls: walls.filter(|w| w.hi > w.lo).collect(),
        shape: Shape::Prism(Prism { frame, outer, islands: Vec::new(), sketch: across.0, to: Some(across.1), towards: 1.0, adds: true, face_point: None, taper: 0.0, draft: None }),
        faces: vec![s.cap],
        needs: Vec::new(),
        short: Vec::new(),
        confidence: 0.9,
    })
}

/// Points along `g`, between its ends.
fn inner_points(g: &Seg) -> impl Iterator<Item = P2> + '_ {
    (1..32).map(|k| f64::from(k) / 32.0).map(move |t| match g {
        Seg::Line { a, b } => [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])],
        Seg::Arc { c, r, a, .. } => {
            let turn = (a[1] - c[1]).atan2(a[0] - c[0]) + t * g.sweep();
            [c[0] + r * turn.cos(), c[1] + r * turn.sin()]
        }
        Seg::Circle { c, r } => {
            let turn = t * std::f64::consts::TAU;
            [c[0] + r * turn.cos(), c[1] + r * turn.sin()]
        }
    })
}

/// The cuts that take off the post what stands out past the outline of the body `p` it is on, as
/// where that outline turns from the post's side to the thinner wall's.
fn trims(part: &Part, s: &Slope, body: &Candidate, p: &Prism, sunk: f64, across: (f64, f64), end: f64) -> Vec<Candidate> {
    let f = &p.frame;
    let (w, x) = (f.to2(s.way), f.to2(s.axis));
    let (foot, gap) = (geom::dot(s.centre, s.way), past(part));
    // A point of the outline as (along the wall, across it).
    let of = |q: P2| (q[0] * w[0] + q[1] * w[1], q[0] * x[0] + q[1] * x[1]);
    let back = |a: f64, b: f64| -> P2 { [a * w[0] + b * x[0], a * w[1] + b * x[1]] };
    let within = |q: P2| {
        let (a, b) = of(q);
        a > foot + part.tol && a < end - part.tol && b > across.0 + part.tol && b < across.1 - part.tol
    };
    let n = p.outer.segs.len();
    let crosses: Vec<bool> = p.outer.segs.iter().map(|g| inner_points(g).any(within)).collect();
    let mut out = Vec::new();
    for i in (0..n).filter(|&i| crosses[i] && !crosses[(i + n - 1) % n]) {
        let run: Vec<Seg> = (0..n).map(|k| (i + k) % n).take_while(|&k| crosses[k]).map(|k| p.outer.segs[k].clone()).collect();
        let (Some(a), Some(b)) = (run.first().map(Seg::start), run.last().map(Seg::end)) else { continue };
        // One end is on the post's side, or past it: the cut is closed out there.
        let ((wa, xa), (wb, xb)) = (of(a), of(b));
        let Some(side) = [across.0, across.1].into_iter().find(|v| (xa - v).abs() <= part.tol || (xb - v).abs() <= part.tol) else { continue };
        let off = if side == across.1 { side + gap } else { side - gap };
        let mut segs = run.clone();
        let q = [b, back(wb, off), back(wa, off), a];
        segs.extend(q.windows(2).map(|v| Seg::Line { a: v[0], b: v[1] }));
        let outer = Loop { segs };
        let (low, high) = (s.from - sunk, s.to);
        // Nothing of the part may stand where the cut goes.
        let taken = part.mesh.vertices.iter().any(|v| {
            let l = geom::dot(*v, s.up);
            l > low + part.tol && l <= high && outer.contains(f.to2(*v)) && outer.boundary_distance(f.to2(*v)) > part.tol
        });
        if taken || !valid(&outer, part.tol) {
            continue;
        }
        let sign = geom::dot(f.normal, s.up).signum();
        let line = Loop { segs: run.clone() };
        let on = |w: &&WallSpan| part.verts.get(w.face as usize).is_some_and(|vs| vs.iter().all(|v| line.boundary_distance(f.to2(*v)) <= part.tol));
        let walls = body.walls.iter().filter(on).map(|w| WallSpan { face: w.face, dir: s.up, lo: s.from, hi: part.span(w.face, s.up).1 }).filter(|w| w.hi > w.lo + part.tol).collect();
        out.push(Candidate {
            kind: Kind::Step,
            shape: Shape::Prism(Prism { frame: *f, outer, islands: Vec::new(), sketch: sign * high, to: Some(sign * low), towards: -sign, adds: false, face_point: None, taper: 0.0, draft: None }),
            faces: Vec::new(),
            walls,
            needs: Vec::new(),
            short: Vec::new(),
            confidence: 0.9,
        });
    }
    out
}

/// The posts that walls of `bodies` climb to, and what is cut off them.
pub fn posts(part: &Part, bodies: &[Candidate]) -> Vec<Candidate> {
    let mut out = Vec::new();
    for f in 0..part.model.faces.len() as u32 {
        // The largest such body: a wall's own piece ends where the wall turns.
        let found = bodies.iter().filter_map(|c| {
            let Shape::Prism(p) = &c.shape else { return None };
            slope(part, f, p).filter(|_| p.adds).map(|s| (c, p, s))
        });
        let found = found.max_by(|a, b| a.1.outer.area().abs().total_cmp(&b.1.outer.area().abs()));
        let Some((body, p, s)) = found else { continue };
        let Some(Surface::Torus { minor, .. }) = part.surface(f) else { continue };
        let Some((across, end)) = sides(part, &s) else { continue };
        let Some(post) = post(part, &s, *minor, across, end) else { continue };
        out.push(post);
        out.extend(trims(part, &s, body, p, *minor, across, end));
    }
    out
}

/// Whether `c` is one of the `posts` read without its slope: a prism along the wall to the same far
/// end, as wide and as high at most.
pub fn without_slope(c: &Candidate, posts: &[Candidate], tol: f64) -> bool {
    let Shape::Prism(p) = &c.shape else { return false };
    let Some(to) = p.to.filter(|_| p.adds) else { return false };
    let bounds = |mut points: Vec<P2>, k: usize| {
        points.sort_by(|a, b| a[k].total_cmp(&b[k]));
        Some((points.first()?[k], points.last()?[k]))
    };
    posts.iter().filter(|q| q.adds()).any(|q| {
        let Shape::Prism(q) = &q.shape else { return false };
        let ends = [Some(q.sketch), q.to];
        let corners: Vec<V3> = q.outer.segs.iter().flat_map(|g| ends.into_iter().flatten().map(move |l| (g.start(), l))).map(|(a, l)| q.frame.to3(a, l)).collect();
        let level = |v: &V3| p.frame.level(*v);
        let (lo, hi) = corners.iter().map(level).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), l| (a.min(l), b.max(l)));
        let same_end = [p.sketch, to].iter().any(|l| (l - lo).abs() <= tol || (l - hi).abs() <= tol);
        let within = (0..2).all(|k| {
            let of = |v: Vec<P2>| bounds(v, k);
            let (Some(a), Some(b)) = (of(p.outer.segs.iter().map(Seg::start).collect()), of(corners.iter().map(|v| p.frame.to2(*v)).collect())) else { return false };
            a.0 >= b.0 - tol && a.1 <= b.1 + tol
        });
        same_end && within
    })
}
