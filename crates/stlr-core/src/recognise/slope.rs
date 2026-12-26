//! Posts a wall climbs to (T6, decision 9-p22.9): a wall whose top is a full round (decision
//! 9-p22.2) rises to a post on it along an inside round. The post then has no end where the wall
//! runs into it, only the slope, and the slope is all edge rounds: the crest's own round goes up it
//! as a piece of a torus. That torus says where the slope is: its axis is the slope's, and the
//! crest line on it has the slope's radius.

use crate::faces::EdgeKind;
use crate::geom::{self, V3};
use crate::profile::{self, Loop, P2, Seg};
use crate::surface::Surface;

use super::extrude::past;
use super::full_round::full_round;
use super::trace::{dist, valid};
use super::{CAP_COS, Candidate, Frame, Kind, Part, Prism, Shape, WALL_SIN, WallSpan, slope_round};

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
        // The outline's arc is within the tolerance of the wall's surface, and the wall's own points are too.
        let on = |w: &&WallSpan| part.verts.get(w.face as usize).is_some_and(|vs| vs.iter().all(|v| line.boundary_distance(f.to2(*v)) <= 2.0 * part.tol));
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
        // To where the wall's sides, a round's width below the crest, reach the post's top: past the
        // crest's own end, whose corners would stay as two teeth there (decision 9-p16j.1).
        let (tol, turn) = (part.tol.max(1e-3), ((s.radius - (s.to - s.from).min(s.radius)) / (s.radius + minor)).acos().to_degrees());
        let edge = slope_round::Edge { centre: s.centre, axis: s.axis, down: geom::scale(s.up, -1.0), along: s.way, crest: profile::snap(s.radius, tol), round: profile::snap(*minor, tol), turn, cap: s.cap };
        out.extend(slope_round::rounds(part, f, &edge));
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Mesh;
    use crate::stl::Soup;

    /// A wall 4 wide and 10 high, its top a full round, that climbs along a radius of 15 to a post
    /// 18 high which goes on to x 70.
    fn climbing_wall() -> Mesh {
        const N: usize = 24;
        const K: usize = 40;
        // Lines along the wall, from one side over the round to the other, each to the post's top.
        let line = |i: usize| -> Vec<V3> {
            let t = std::f64::consts::PI * i as f64 / N as f64;
            let (y, r) = (2.0 * t.cos(), 17.0 - 2.0 * t.sin());
            let end = (7.0 / r).acos();
            let flat = (0..8).map(|k| [5.0 * k as f64, y, 25.0 - r]);
            flat.chain((0..=K).map(|k| end * k as f64 / K as f64).map(|a| [40.0 + r * a.sin(), y, 25.0 - r * a.cos()])).collect()
        };
        let lines: Vec<Vec<V3>> = (0..=N).map(line).collect();
        let foot = |l: &[V3]| -> Vec<V3> { l.iter().map(|q| [q[0], q[1], 0.0]).chain([[70.0, l[0][1], 0.0]]).collect() };
        let mut soup = Soup::default();
        let mut quad = |a: V3, b: V3, c: V3, d: V3| {
            for t in [[a, c, b], [a, d, c]] {
                if geom::norm(geom::cross(geom::sub(t[1], t[0]), geom::sub(t[2], t[0]))) > 1e-9 {
                    soup.triangles.push(t);
                }
            }
        };
        for w in lines.windows(2) {
            for k in 0..w[0].len() - 1 {
                quad(w[0][k], w[0][k + 1], w[1][k + 1], w[1][k]);
            }
        }
        let (left, right) = (&lines[0], &lines[N]);
        let (below_left, below_right) = (foot(left), foot(right));
        for k in 0..left.len() - 1 {
            quad(below_left[k], below_left[k + 1], left[k + 1], left[k]);
            quad(below_right[k + 1], below_right[k], right[k], right[k + 1]);
        }
        for k in 0..left.len() {
            quad(below_left[k + 1], below_left[k], below_right[k], below_right[k + 1]);
        }
        let (e, m) = (left.len() - 1, below_left.len() - 1);
        let (a, b) = ([70.0, 2.0, 18.0], [70.0, -2.0, 18.0]);
        // The post's sides past the round, its top and its end; the wall's end.
        quad(below_left[e], below_left[m], a, left[e]);
        quad(below_right[m], below_right[e], right[e], b);
        quad(below_left[m], below_right[m], b, a);
        let ends: Vec<V3> = lines.iter().map(|l| l[e]).collect();
        for w in ends.windows(2) {
            quad(w[0], a, w[1], w[1]);
        }
        quad(ends[N], a, b, b);
        for w in lines.windows(2) {
            quad(below_left[0], w[0][0], w[1][0], w[1][0]);
        }
        quad(below_left[0], right[0], below_right[0], below_right[0]);
        Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_wall_that_climbs_to_a_post_is_the_wall_and_the_post() {
        let mesh = climbing_wall();
        assert!(mesh.stats().closed() && mesh.stats().volume > 0.0, "{:?}", mesh.stats());
        // Its faces as they are: the torus's facets are read as many small pieces.
        let plane = |point: V3, normal: V3| Surface::Plane { point, normal };
        let mut faces = vec![
            (Surface::Torus { centre: [40.0, 0.0, 25.0], axis: [0.0, 1.0, 0.0], major: 17.0, minor: 2.0 }, Vec::new()),
            (Surface::Cylinder { origin: [0.0, 0.0, 8.0], axis: [1.0, 0.0, 0.0], radius: 2.0 }, Vec::new()),
            (plane([0.0, 2.0, 0.0], [0.0, 1.0, 0.0]), Vec::new()),
            (plane([0.0, -2.0, 0.0], [0.0, 1.0, 0.0]), Vec::new()),
            (plane([0.0; 3], [0.0, 0.0, 1.0]), Vec::new()),
            (plane([0.0, 0.0, 18.0], [0.0, 0.0, 1.0]), Vec::new()),
            (plane([0.0; 3], [1.0, 0.0, 0.0]), Vec::new()),
            (plane([70.0, 0.0, 0.0], [1.0, 0.0, 0.0]), Vec::new()),
        ];
        for (t, ids) in mesh.triangles.iter().enumerate() {
            let q = ids.map(|v| mesh.vertices[v as usize]);
            let all = |k: usize, at: f64| q.iter().all(|v| (v[k] - at).abs() < 1e-6);
            let flat = [(1, 2.0), (1, -2.0), (2, 0.0), (2, 18.0), (0, 0.0), (0, 70.0)].iter().position(|&(k, at)| all(k, at));
            let round = usize::from(q.iter().all(|v| v[0] < 40.0 + 1e-6));
            faces[flat.map_or(round, |i| i + 2)].1.push(t as u32);
        }
        let model = crate::faces::known_faces(&mesh, faces);
        let blends = crate::blends::Blends::default();
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let part = Part::new(&mesh, &model, &sharp, &blends, 0.05);
        let line = |a: P2, b: P2| Seg::Line { a, b };
        let c = [[0.0, -2.0], [70.0, -2.0], [70.0, 2.0], [0.0, 2.0]];
        let outer = Loop { segs: (0..4).map(|k| line(c[k], c[(k + 1) % 4])).collect() };
        let wall = Candidate {
            kind: Kind::Prism,
            shape: Shape::Prism(Prism { frame: Frame::along([0.0, 0.0, 1.0]), outer, islands: Vec::new(), sketch: 0.0, to: Some(10.0), towards: 1.0, adds: true, face_point: None, taper: 0.0, draft: None }),
            faces: Vec::new(),
            walls: Vec::new(),
            needs: Vec::new(),
            short: Vec::new(),
            confidence: 1.0,
        };
        let found = posts(&part, std::slice::from_ref(&wall));
        // The post, and one cut that rounds both edges of its slope, until its sides are at the post's top: 66 degrees, the
        // crest itself 62.
        assert_eq!(found.len(), 2);
        let Shape::Revolve(r) = &found[1].shape else { panic!("a turned cut") };
        assert!(!r.adds && r.loops.len() == 2 && (r.angle.unwrap() - 65.68).abs() < 0.12, "{r:?}");
        assert!(slope_round::rounded(&found[1]).eq([0, 0]) && slope_round::rounded(&found[0]).next().is_none());
        // Each loop is the corner outside a quarter round of 2.
        assert!(r.loops[0].contains([15.1, -1.9]) && r.loops[1].contains([15.1, 1.9]) && !r.loops.iter().any(|l| l.contains([16.0, 0.0])), "{:?}", r.loops);
        let Shape::Prism(p) = &found[0].shape else { panic!("a prism") };
        assert!(p.adds && (p.sketch + 2.0).abs() < 1e-6 && (p.to.unwrap() - 2.0).abs() < 1e-6, "{p:?}");
        // From the side: the slope, the top, the far end, the foot 2 below the crest.
        let run = (15.0_f64 * 15.0 - 49.0).sqrt();
        let expected = 30.0 * 2.0 + (30.0 - run) * 8.0 + (run * 15.0 - 0.5 * run * 7.0 - 15.0 * 15.0 * 0.5 * (run / 15.0).asin());
        assert!((p.outer.area() - expected).abs() < 0.05, "{} {expected}", p.outer.area());
        // The post without its slope is no post of its own.
        let c = [[-2.0, -18.0], [2.0, -18.0], [2.0, -10.0], [-2.0, -10.0]];
        let mut plain = wall.clone();
        let frame = Frame::along([1.0, 0.0, 0.0]);
        let c = c.map(|q| frame.to2([0.0, q[0], -q[1]]));
        plain.shape = Shape::Prism(Prism { frame, outer: Loop { segs: (0..4).map(|k| line(c[k], c[(k + 1) % 4])).collect() }, sketch: 56.0, to: Some(70.0), ..p.clone() });
        assert!(without_slope(&plain, &found, 0.05) && !without_slope(&wall, &found, 0.05));
    }

    #[test]
    fn a_post_is_cut_back_to_the_outline_of_its_wall() {
        // The outline is 8 wide from x 60 on and 4 wide before; the post is 8 wide from x 40.
        let mesh = Mesh::weld(&crate::mesh::tests::box_soup([60.0, 0.0, 0.0], [70.0, 8.0, 18.0]), 1e-9);
        let model = crate::faces::faces_within(&mesh, u64::MAX);
        let blends = crate::blends::blends(&mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let part = Part::new(&mesh, &model, &sharp, &blends, 0.05);
        let c = [[0.0, 0.0], [70.0, 0.0], [70.0, 8.0], [60.0, 8.0], [60.0, 4.0], [0.0, 4.0]];
        let outer = Loop { segs: (0..6).map(|k| Seg::Line { a: c[k], b: c[(k + 1) % 6] }).collect() };
        let prism = Prism { frame: Frame::along([0.0, 0.0, 1.0]), outer, islands: Vec::new(), sketch: 0.0, to: Some(10.0), towards: 1.0, adds: true, face_point: None, taper: 0.0, draft: None };
        let body = Candidate { kind: Kind::Prism, shape: Shape::Prism(prism.clone()), faces: Vec::new(), walls: Vec::new(), needs: Vec::new(), short: Vec::new(), confidence: 1.0 };
        let s = Slope { centre: [40.0, 4.0, 25.0], axis: [0.0, 1.0, 0.0], way: [1.0, 0.0, 0.0], up: [0.0, 0.0, 1.0], radius: 15.0, from: 10.0, to: 18.0, cap: 0 };
        let cuts = trims(&part, &s, &body, &prism, 2.0, (0.0, 8.0), 70.0);
        assert_eq!(cuts.len(), 1);
        let Shape::Prism(p) = &cuts[0].shape else { panic!("a prism") };
        assert!(!p.adds && p.outer.contains([50.0, 6.0]) && !p.outer.contains([50.0, 2.0]) && !p.outer.contains([65.0, 6.0]), "{p:?}");
        assert_eq!((p.sketch, p.to), (18.0, Some(8.0)));
    }
}
