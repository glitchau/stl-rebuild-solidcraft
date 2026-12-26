//! Grooves that other cuts split (decision 235-p16.1): a V, a corner or a half round cut along the
//! part, seen by its own hollow walls. Where another groove crosses it, each wall is several faces,
//! and where a slot goes through its end, so is the end. A cut read from an end then holds only the
//! piece of the section that end face has, and one read from a wall ends at the crossing. Here the
//! pieces of each wall are taken together: they give the section and how far the groove goes.

use crate::faces::EdgeKind;
use crate::geom::{self, V3};
use crate::profile::{Loop, P2, Seg};
use crate::surface::Surface;

use super::extrude::past;
use super::hole::{MIN_TURN_DEG, concave, turn};
use super::trace::{Trace, dist, meet, valid};
use super::{Candidate, Frame, Kind, Part, Prism, Shape, WallSpan};

/// The most walls a groove has side by side: two sides, a floor and two leans.
const MOST_WALLS: usize = 5;

/// Every split groove that no cut in `known` makes whole, each once.
pub fn grooves(part: &Part, known: &[Candidate]) -> Vec<Candidate> {
    let mut out: Vec<Candidate> = Vec::new();
    for f in 0..part.model.faces.len() as u32 {
        for e in ways(part, f) {
            let Some(c) = groove(part, f, e) else { continue };
            if !known.iter().chain(&out).any(|o| makes(o, &c)) && !in_stretches(part, known, &c) {
                out.push(c);
            }
        }
    }
    out
}

/// Whether the cut `o` is the groove `c` or holds it: along the same way, with all its walls, and as
/// large.
fn makes(o: &Candidate, c: &Candidate) -> bool {
    let (Shape::Prism(p), Shape::Prism(q)) = (&o.shape, &c.shape) else { return false };
    let long = |p: &Prism| p.to.map_or(f64::INFINITY, |t| (t - p.sketch).abs());
    !p.adds
        && geom::dot(p.frame.normal, q.frame.normal).abs() >= super::CAP_COS
        && c.walls.iter().all(|w| o.walls.iter().any(|x| x.face == w.face))
        && p.outer.area() >= 0.9 * q.outer.area()
        && long(p) >= 0.9 * long(q)
}

/// Whether the groove `c` is several, one behind the other, that cuts in `known` make one by one: two
/// slits opposite each other through a collar lie on the same planes, and are still two of a ring.
fn in_stretches(part: &Part, known: &[Candidate], c: &Candidate) -> bool {
    let mut spans: Vec<&WallSpan> = c.walls.iter().collect();
    spans.sort_by(|a, b| a.lo.total_cmp(&b.lo));
    let mut stretches: Vec<(f64, Vec<u32>)> = Vec::new();
    for w in spans {
        match stretches.last_mut() {
            Some((hi, faces)) if w.lo <= *hi + part.tol => {
                *hi = hi.max(w.hi);
                faces.push(w.face);
            }
            _ => stretches.push((w.hi, vec![w.face])),
        }
    }
    let whole = |faces: &[u32]| {
        known.iter().any(|o| matches!(&o.shape, Shape::Prism(p) if !p.adds) && faces.iter().all(|f| o.faces.contains(f) || o.walls.iter().any(|w| w.face == *f)))
    };
    stretches.len() > 1 && stretches.iter().all(|(_, faces)| whole(faces))
}

/// A hollow wall along `e`: a plane, or a cylinder the empty side of which its axis is on.
fn hollow(part: &Part, f: u32, e: V3) -> bool {
    part.sharp.kept(f)
        && part.is_wall(f, e)
        && match part.surface(f) {
            Some(Surface::Cylinder { origin, axis, .. }) => concave(part, f, *origin, *axis) && turn(part, f, *origin, *axis) < MIN_TURN_DEG,
            Some(Surface::Plane { .. }) => true,
            _ => false,
        }
}

/// The ways a groove with the wall `f` can run: a hollow cylinder's axis, or along an edge where the
/// plane meets another in a hollow corner.
fn ways(part: &Part, f: u32) -> Vec<V3> {
    if !part.sharp.kept(f) {
        return Vec::new();
    }
    let along = |d: V3| Frame::along(d).normal;
    match part.surface(f) {
        Some(Surface::Cylinder { axis, .. }) => vec![along(*axis)],
        Some(Surface::Plane { normal, .. }) => {
            let mut out: Vec<V3> = Vec::new();
            for (g, k) in part.sharp.neighbours(f) {
                let Some(Surface::Plane { normal: m, .. }) = part.surface(g) else { continue };
                // Each pair once, from its lower face.
                if k == EdgeKind::Concave
                    && g > f
                    && let Some(d) = geom::unit(geom::cross(*normal, *m))
                    && !out.iter().any(|o| geom::dot(*o, d).abs() >= super::CAP_COS)
                {
                    out.push(along(d));
                }
            }
            out
        }
        _ => Vec::new(),
    }
}

/// The walls beside each other from mouth to mouth, `f` among them; `None` when they go round or fork.
fn chain(part: &Part, f: u32, e: V3) -> Option<Vec<u32>> {
    let next = |g: u32| -> Vec<u32> {
        part.sharp.neighbours(g).into_iter().filter(|(h, k)| matches!(k, EdgeKind::Concave | EdgeKind::Tangent) && hollow(part, *h, e)).map(|x| x.0).collect()
    };
    let mut walls = vec![f];
    let mut i = 0;
    while i < walls.len() {
        let near = next(walls[i]);
        if near.len() > 2 || walls.len() > MOST_WALLS {
            return None;
        }
        for g in near {
            if !walls.contains(&g) {
                walls.push(g);
            }
        }
        i += 1;
    }
    // In order, from one of the two that have a mouth beside them.
    let mut path = vec![walls.iter().copied().find(|&g| next(g).len() < 2)?];
    while let Some(g) = next(path[path.len() - 1]).into_iter().find(|g| !path.contains(g)) {
        path.push(g);
    }
    (path.len() == walls.len()).then_some(path)
}

/// The groove along `e` that the wall `f` belongs to, if anything splits it.
fn groove(part: &Part, f: u32, e: V3) -> Option<Candidate> {
    if !hollow(part, f, e) {
        return None;
    }
    let frame = Frame::along(e);
    let path = chain(part, f, e)?;
    let flat = |g: u32| -> Vec<P2> { part.verts.get(g as usize).map(|vs| vs.iter().map(|p| frame.to2(*p)).collect()).unwrap_or_default() };
    let traces: Vec<Trace> = path.iter().map(|&g| Trace::of(part.surface(g)?, &frame)).collect::<Option<_>>()?;
    // The corners between the walls, and the mouth's two edges: the points of the end walls farthest
    // from their neighbours.
    let mut points: Vec<P2> = Vec::new();
    for i in 1..path.len() {
        let near = flat(path[i - 1]).into_iter().min_by(|a, b| traces[i].distance(*a).total_cmp(&traces[i].distance(*b)))?;
        points.push(meet(&traces[i - 1], &traces[i], near, part.tol)?);
    }
    if path.len() == 1 {
        // One round wall: its two edges are the farthest apart of its points.
        let ps = flat(path[0]);
        let far = |q: P2| ps.iter().copied().max_by(|a, b| dist(*a, q).total_cmp(&dist(*b, q)));
        if !matches!(traces[0], Trace::Circle { .. }) || turn_past_half(part, f) {
            return None;
        }
        let a = far(*ps.first()?)?;
        points = vec![a, far(a)?];
    } else {
        let far = |g: u32, q: P2| flat(g).into_iter().max_by(|a, b| dist(*a, q).total_cmp(&dist(*b, q)));
        let first = far(path[0], points[0])?;
        let last = far(path[path.len() - 1], points[points.len() - 1])?;
        points.insert(0, traces[0].foot(first));
        points.push(traces[traces.len() - 1].foot(last));
    }
    let mut segs: Vec<Seg> = Vec::new();
    for (i, t) in traces.iter().enumerate() {
        let (a, b) = (points[i], points[i + 1]);
        if dist(a, b) <= part.tol {
            return None;
        }
        segs.push(match t {
            Trace::Line { .. } => Seg::Line { a, b },
            Trace::Circle { c, r } => {
                // Over the side the wall's own points are on.
                let ps = flat(path[i]);
                let m = ps.iter().fold([0.0; 2], |m, p| [m[0] + (p[0] - c[0]) / ps.len() as f64, m[1] + (p[1] - c[1]) / ps.len() as f64]);
                let angle = |q: [f64; 2]| q[1].atan2(q[0]);
                let from = angle([a[0] - c[0], a[1] - c[1]]);
                let turned = |q: [f64; 2]| (angle(q) - from).rem_euclid(std::f64::consts::TAU);
                Seg::Arc { c: *c, r: *r, a, b, ccw: turned(m) < turned([b[0] - c[0], b[1] - c[1]]) }
            }
        });
    }
    // Out of the mouth: straight on past the part's surface, or on along both walls of a square corner.
    let (a, b) = (points[0], points[points.len() - 1]);
    let gap = past(part);
    let width = dist(a, b);
    if width <= part.tol {
        return None;
    }
    let mut out = [(b[1] - a[1]) / width, (a[0] - b[0]) / width];
    let inside = segs.iter().map(middle).chain(points.iter().copied()).max_by(|p, q| off(*p, a, out).abs().total_cmp(&off(*q, a, out).abs()))?;
    if off(inside, a, out) > 0.0 {
        out = [-out[0], -out[1]];
    }
    if off(inside, a, out) > -part.tol {
        return None;
    }
    let on = |q: P2, w: [f64; 2]| [q[0] + gap * w[0], q[1] + gap * w[1]];
    let (a2, b2) = match (&traces[..], &points[..]) {
        ([Trace::Line { .. }, Trace::Line { .. }], [a, c, b]) => {
            let way = |p: &P2| [(p[0] - c[0]) / dist(*p, *c), (p[1] - c[1]) / dist(*p, *c)];
            let (u, v) = (way(a), way(b));
            if (u[0] * v[0] + u[1] * v[1]).abs() <= super::WALL_SIN {
                let (a2, b2) = (on(*a, u), on(*b, v));
                (a2, b2)
            } else {
                (on(*a, out), on(*b, out))
            }
        }
        _ => (on(a, out), on(b, out)),
    };
    let square = path.len() == 2 && dist(a2, b2) > width + 0.5 * gap;
    if square {
        // The corner's two walls go on, and the outline closes across from the corner.
        let (l, c) = (segs.len(), points[1]);
        segs[0] = Seg::Line { a: a2, b: c };
        segs[l - 1] = Seg::Line { a: c, b: b2 };
        let d = [a2[0] + b2[0] - c[0], a2[1] + b2[1] - c[1]];
        segs.extend([Seg::Line { a: b2, b: d }, Seg::Line { a: d, b: a2 }]);
    } else {
        segs.extend([Seg::Line { a: b, b: b2 }, Seg::Line { a: b2, b: a2 }, Seg::Line { a: a2, b: a }]);
    }
    let outer = Loop { segs };
    if !valid(&outer, part.tol) {
        return None;
    }
    // The other pieces of each wall: on its surface, within its part of the section, looking the same way.
    let n = part.model.faces.len() as u32;
    let mut pieces: Vec<u32> = path.clone();
    for (i, &w) in path.iter().enumerate() {
        let (p, q) = (points[i], points[i + 1]);
        let within = |g: u32| {
            flat(g).iter().all(|v| match &traces[i] {
                Trace::Line { .. } => {
                    let l = dist(p, q);
                    let t = ((v[0] - p[0]) * (q[0] - p[0]) + (v[1] - p[1]) * (q[1] - p[1])) / l;
                    (-part.tol..=l + part.tol).contains(&t)
                }
                Trace::Circle { .. } => off(*v, a, out) <= part.tol,
            })
        };
        pieces.extend((0..n).filter(|&g| !path.contains(&g) && hollow(part, g, e) && part.one_surface(w, g) && (path.len() == 1 || geom::dot(part.outward[g as usize], part.outward[w as usize]) > 0.0) && within(g)));
    }
    pieces.sort_unstable();
    pieces.dedup();
    // How far they go, and what is at each end: faces across the section that look into the groove,
    // or the open.
    let spans = |fs: &[u32]| fs.iter().map(|&g| part.sharp_span(g, e)).fold((f64::INFINITY, f64::NEG_INFINITY), |a, b| (a.0.min(b.0), a.1.max(b.1)));
    let (lo, hi) = spans(&pieces);
    let ends = |at: f64, s: f64| -> Vec<u32> {
        let looks = |g: &u32| part.sharp.kept(*g) && part.cap_side(*g, e) == Some(s) && (part.level(*g, e) - at).abs() <= part.same_level() && part.sharp.neighbours(*g).iter().any(|(h, k)| *k == EdgeKind::Concave && pieces.contains(h));
        (0..n).filter(looks).collect()
    };
    let (first, last) = (ends(lo, 1.0), ends(hi, -1.0));
    // Only what something splits: the plain ones are read by their ends and floors.
    if pieces.len() == path.len() && first.len() < 2 && last.len() < 2 {
        return None;
    }
    let (from, to) = (if first.is_empty() { lo - gap } else { lo }, if last.is_empty() { hi + gap } else { hi });
    // The mesh's facets cut the corners of a round wall: what lies that near a wall is not judged.
    let away = |q: P2| traces.iter().all(|t| t.distance(q) > 2.0 * part.tol + 0.02 * width);
    if !clear(part, &frame, &outer, &away, (from, to)) {
        return None;
    }
    let faces: Vec<u32> = first.into_iter().chain(last).filter(|&g| flat(g).iter().all(|v| off(*v, a, out) <= part.tol)).collect();
    Some(Candidate {
        kind: Kind::Step,
        shape: Shape::Prism(Prism { frame, outer, islands: Vec::new(), sketch: from, to: Some(to), towards: 1.0, adds: false, face_point: None, taper: 0.0, draft: None }),
        faces,
        walls: pieces.iter().map(|&w| { let (a, b) = part.sharp_span(w, e); WallSpan { face: w, dir: e, lo: a, hi: b } }).collect(),
        needs: Vec::new(),
        short: Vec::new(),
        confidence: 0.9,
    })
}

/// How far `q` is from `a` along `out`.
fn off(q: P2, a: P2, out: [f64; 2]) -> f64 {
    (q[0] - a[0]) * out[0] + (q[1] - a[1]) * out[1]
}

/// Whether the round wall `f` covers more than half a turn: its mouth is narrower than it is.
fn turn_past_half(part: &Part, f: u32) -> bool {
    matches!(part.surface(f), Some(Surface::Cylinder { origin, axis, .. }) if turn(part, f, *origin, *axis) > 181.0)
}

fn middle(s: &Seg) -> P2 {
    match s {
        Seg::Line { a, b } => [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])],
        Seg::Arc { c, r, a, b, ccw } => {
            let (p, q) = ((a[1] - c[1]).atan2(a[0] - c[0]), (b[1] - c[1]).atan2(b[0] - c[0]));
            let turn = if *ccw { (q - p).rem_euclid(std::f64::consts::TAU) } else { -(p - q).rem_euclid(std::f64::consts::TAU) };
            [c[0] + r * (p + 0.5 * turn).cos(), c[1] + r * (p + 0.5 * turn).sin()]
        }
        Seg::Circle { c, .. } => *c,
    }
}

/// Whether the part has no material anywhere in the groove, by a grid of points in it.
fn clear(part: &Part, frame: &Frame, outer: &Loop, away: &dyn Fn(P2) -> bool, (from, to): (f64, f64)) -> bool {
    let poly = outer.polygon();
    let (lo, hi) = poly.iter().fold(([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]), |(l, h), q| ([l[0].min(q[0]), l[1].min(q[1])], [h[0].max(q[0]), h[1].max(q[1])]));
    const N: usize = 9;
    let at = |i: usize, k: usize| lo[k] + (i as f64 + 0.5) / N as f64 * (hi[k] - lo[k]);
    let points: Vec<P2> = (0..N * N).map(|i| [at(i / N, 0), at(i % N, 1)]).filter(|q| outer.contains(*q) && away(*q)).collect();
    !points.is_empty() && !points.iter().any(|q| (0..N).any(|i| part.mesh.contains(frame.to3(*q, from + (i as f64 + 0.5) / N as f64 * (to - from)))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recognise::tests::{bounds, seen};

    #[test]
    fn a_groove_crossed_by_a_deeper_one_is_one_cut() {
        // A block 50 x 60 x 20 with a groove along x, 10 wide and 8 deep, and one across it, 14 deep.
        let solid = |[i, j, k]: [usize; 3]| !(j == 1 && k == 2 || i == 1 && k >= 1);
        let mesh = crate::mesh::tests::cells([&[0.0, 20.0, 30.0, 50.0], &[0.0, 25.0, 35.0, 60.0], &[0.0, 6.0, 12.0, 20.0]], &solid, &|p| p);
        let cuts = seen(&mesh, |part| grooves(part, &[]));
        let along_x: Vec<&Candidate> = cuts.iter().filter(|c| matches!(&c.shape, Shape::Prism(p) if p.frame.normal[0].abs() > 0.99)).collect();
        assert_eq!(along_x.len(), 1, "{cuts:?}");
        let Shape::Prism(p) = &along_x[0].shape else { panic!() };
        // Its floor and both walls, each in two pieces, from past one side to past the other.
        assert_eq!(along_x[0].walls.len(), 6);
        assert!(p.sketch < 0.0 && p.to.is_some_and(|t| t > 50.0));
        let b = bounds(&p.outer);
        assert!((b[0] - 25.0).abs() < 1e-6 && (b[1] - 35.0).abs() < 1e-6 && (b[2] - 12.0).abs() < 1e-6 && b[3] > 20.0, "{b:?}");
    }

    #[test]
    fn a_groove_nothing_splits_is_left_to_the_others() {
        let solid = |[_, j, k]: [usize; 3]| !(j == 1 && k == 1);
        let mesh = crate::mesh::tests::cells([&[0.0, 50.0], &[0.0, 25.0, 35.0, 60.0], &[0.0, 12.0, 20.0]], &solid, &|p| p);
        assert!(seen(&mesh, |part| grooves(part, &[])).is_empty());
    }
}
