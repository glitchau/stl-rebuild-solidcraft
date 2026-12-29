//! A tower: storeys one above the other along a direction, each a prism or a tapered block whose
//! top is the next one's bottom, standing on a part whose own top is wider (decision 9-p20.4).
//! None of its ends shows as a cap: a storey hides the one below, and what is cut through them
//! takes the rest. So [`super::extrude::along`] sees none of them.
//!
//! - **Storeys**: the tapered blocks [`super::extrude::tapered`] finds, and under or over one the
//!   straight walls that make the same outline there. Each is joined to the part as a boss.
//! - **The room inside**: walls facing each other all round above a floor, a pocket with no mouth,
//!   and over it a ceiling that comes in from them.
//! - **Doorways**: a run of walls along a horizontal direction round the top and sides of an
//!   opening from outside into the room, open below down to the room's floor.

use crate::faces::EdgeKind;
use crate::geom::{self, V3};
use crate::profile::{Loop, P2, Seg};
use crate::surface::Surface;

use super::extrude::{clipped, inside_point, past, reach};
use super::trace::{Run, Trace, trace_loop};
use super::{Candidate, Frame, Kind, Part, Prism, Shape, WallSpan};

/// A straight wall: its face, and in the sketch plane a point on it and its outward normal.
type Wall = (u32, P2, P2);

/// The closed convex outline that walls facing out (`side` 1) or in (-1) make, as corners.
fn outline(part: &Part, walls: &[Wall], side: f64) -> Option<Vec<P2>> {
    let mut lines: Vec<(P2, P2)> = Vec::new();
    for w in walls {
        let n = [w.2[0] * side, w.2[1] * side];
        if !lines.iter().any(|l| l.1[0] * n[0] + l.1[1] * n[1] > 1.0 - 1e-6) {
            lines.push((w.1, n));
        }
    }
    if lines.len() < 3 { None } else { clipped(part, &lines) }
}

fn polygon(p: &[P2]) -> Loop {
    Loop { segs: (0..p.len()).map(|i| Seg::Line { a: p[i], b: p[(i + 1) % p.len()] }).collect() }
}

/// Whether two polygons have the same corners.
pub(super) fn same(a: &Loop, b: &Loop, tol: f64) -> bool {
    let near = |x: &Loop, y: &Loop| x.segs.iter().all(|s| y.segs.iter().any(|t| (s.start()[0] - t.start()[0]).hypot(s.start()[1] - t.start()[1]) <= 2.0 * tol));
    a.segs.len() == b.segs.len() && near(a, b) && near(b, a)
}

/// The tower along `d`, over the tapered blocks among `found`: those that are storeys become
/// bosses, and its other pieces are returned.
pub fn towers(part: &Part, d: V3, found: &mut [Candidate]) -> Vec<Candidate> {
    let frame = Frame::along(d);
    let e = frame.normal;
    let tol = part.tol.max(1e-3);
    let at = |p: V3| [geom::dot(p, frame.x), geom::dot(p, frame.y)];
    let straight: Vec<Wall> = (0..part.model.faces.len() as u32)
        .filter(|&f| part.sharp.kept(f))
        .filter_map(|f| match part.surface(f) {
            Some(Surface::Plane { point, .. }) if part.is_wall(f, e) => {
                let n = at(part.outward[f as usize]);
                let len = n[0].hypot(n[1]);
                (len > 0.5).then(|| (f, at(*point), [n[0] / len, n[1] / len]))
            }
            _ => None,
        })
        .collect();
    // A tapered block's foot and top: the level and outline of each.
    let ends = |c: &Candidate| match &c.shape {
        Shape::Prism(p) if c.kind == Kind::Prism && p.taper != 0.0 && c.faces.is_empty() && geom::dot(p.frame.normal, e) > super::CAP_COS => {
            let to = p.to?;
            Some([(p.sketch, p.outer.clone()), (to, tapered_to(&p.outer, (to - p.sketch).abs() * p.taper.to_radians().tan())?)])
        }
        _ => None,
    };
    let blocks: Vec<(usize, [(f64, Loop); 2])> = found.iter().enumerate().filter_map(|(i, c)| ends(c).map(|x| (i, x))).collect();
    let mut out = Vec::new();
    for (i, [(foot, near), _]) in &blocks {
        // The straight walls that end at the block's foot, all round it.
        let walls: Vec<Wall> = straight.iter().filter(|w| (part.span(w.0, e).1 - foot).abs() <= 2.0 * tol && on_side(near, w, tol)).copied().collect();
        let Some(outer) = outline(part, &walls, 1.0).map(|p| polygon(&p)).filter(|l| same(l, near, tol)) else { continue };
        let lo = walls.iter().map(|w| part.span(w.0, e).0).fold(f64::INFINITY, f64::min);
        if foot - lo <= tol {
            continue;
        }
        // It stands on the flats its walls meet on the inside of a bend.
        let mut needs: Vec<u32> = walls.iter().flat_map(|w| part.sharp.neighbours(w.0)).filter(|x| x.1 == EdgeKind::Concave && x.0 != u32::MAX && part.sharp.kept(x.0) && part.cap_side(x.0, e) == Some(1.0)).map(|x| x.0).collect();
        needs.sort_unstable();
        needs.dedup();
        if needs.is_empty() {
            continue;
        }
        out.push(boss(frame, outer, (lo, *foot), walls.iter().map(|w| w.0), needs));
        // The blocks above it, each on the one below.
        let mut below = walls[0].0;
        let mut next = Some(*i);
        while let Some(j) = next {
            let Some((_, [_, top])) = blocks.iter().find(|b| b.0 == j) else { break };
            let c = &mut found[j];
            c.kind = Kind::Boss;
            c.needs = vec![below];
            below = c.walls.first().map_or(below, |w| w.face);
            next = blocks.iter().find(|(k, [foot, _])| *k != j && (foot.0 - top.0).abs() <= 2.0 * tol && same(&foot.1, &top.1, tol)).map(|b| b.0);
        }
        if let Some((mut c, floor)) = room(part, &frame, &straight, near, *foot) {
            out.extend(doorways(part, &frame, &walls, floor));
            out.extend(ceiling(part, &frame, &mut c, below));
            out.push(c);
        }
    }
    out
}

/// A polygon with every side moved out by `by`.
pub(super) fn tapered_to(outer: &Loop, by: f64) -> Option<Loop> {
    let ccw = if outer.signed_area() > 0.0 { 1.0 } else { -1.0 };
    let n = outer.segs.len();
    let line = |s: &Seg| {
        let (a, b) = (s.start(), s.end());
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        let t = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
        Trace::Line { p: [a[0] + ccw * by * t[1], a[1] - ccw * by * t[0]], t }
    };
    let corners: Option<Vec<P2>> = (0..n).map(|i| super::trace::meet(&line(&outer.segs[(i + n - 1) % n]), &line(&outer.segs[i]), outer.segs[i].start(), 1e-6)).collect();
    corners.map(|c| polygon(&c))
}

/// Whether wall `w` lies along a side of `lp`, facing out of it.
fn on_side(lp: &Loop, w: &Wall, tol: f64) -> bool {
    let ccw = if lp.signed_area() > 0.0 { 1.0 } else { -1.0 };
    lp.segs.iter().any(|s| {
        let (a, b) = (s.start(), s.end());
        let l = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-9);
        let n = [ccw * (b[1] - a[1]) / l, -ccw * (b[0] - a[0]) / l];
        n[0] * w.2[0] + n[1] * w.2[1] > super::CAP_COS && ((w.1[0] - a[0]) * n[0] + (w.1[1] - a[1]) * n[1]).abs() <= tol
    })
}

fn boss(frame: Frame, outer: Loop, (lo, hi): (f64, f64), walls: impl Iterator<Item = u32>, needs: Vec<u32>) -> Candidate {
    Candidate {
        kind: Kind::Boss,
        shape: Shape::Prism(Prism { frame, outer, islands: Vec::new(), sketch: lo, to: Some(hi), towards: 1.0, adds: true, face_point: None, taper: 0.0, draft: None }),
        faces: Vec::new(),
        walls: walls.map(|face| WallSpan { face, dir: frame.normal, lo, hi }).collect(),
        needs,
        short: Vec::new(),
        confidence: 0.8,
    }
}

/// The room inside the storey `around` that ends at `top`: the pocket, and its floor's level.
fn room(part: &Part, frame: &Frame, straight: &[Wall], around: &Loop, top: f64) -> Option<(Candidate, f64)> {
    let e = frame.normal;
    let tol = part.tol.max(1e-3);
    // Walls facing in, from below the storey's top.
    let walls: Vec<Wall> = straight
        .iter()
        .filter(|w| {
            let lo = part.span(w.0, e).0;
            lo < top - tol && inside_point(part, w.0).map(|p| geom::add(p, geom::scale(part.outward[w.0 as usize], 4.0 * tol))).is_some_and(|p| around.contains(frame.to2(p)) && !part.mesh.contains(p))
        })
        .copied()
        .collect();
    // A doorway's jamb faces the same way as the room's wall, further in: the room's is outermost.
    let out = |w: &Wall| w.1[0] * w.2[0] + w.1[1] * w.2[1];
    let walls: Vec<Wall> = walls.iter().filter(|w| walls.iter().all(|x| x.2[0] * w.2[0] + x.2[1] * w.2[1] < 1.0 - 1e-6 || out(x) >= out(w) - tol)).copied().collect();
    let corners = outline(part, &walls, -1.0)?;
    let outer = polygon(&corners);
    if !corners.iter().all(|&c| around.contains(c)) {
        return None;
    }
    let foot = walls.iter().map(|w| part.span(w.0, e).0).fold(f64::INFINITY, f64::min);
    // The highest floor under them. It can go on out through the doorways: any of its triangles.
    let over = |g: u32| part.model.faces[g as usize].triangles.iter().filter_map(|&t| part.mesh.corners(t as usize)).any(|c| outer.contains(frame.to2(geom::scale(geom::add(geom::add(c[0], c[1]), c[2]), 1.0 / 3.0))));
    let own = |g: u32| inside_point(part, g).is_some_and(|p| outer.contains(frame.to2(p)));
    let floors: Vec<u32> = (0..part.model.faces.len() as u32).filter(|&g| part.sharp.kept(g) && part.cap_side(g, e) == Some(1.0) && part.level(g, e) <= foot + tol && over(g)).collect();
    let floor = floors.iter().map(|&g| part.level(g, e)).fold(f64::NEG_INFINITY, f64::max);
    if !floor.is_finite() {
        return None;
    }
    // Up to where its corners are still open: a point a little in from each, past any round.
    let mid = corners.iter().fold([0.0; 2], |s, c| [s[0] + c[0] / corners.len() as f64, s[1] + c[1] / corners.len() as f64]);
    let open = |h: f64| corners.iter().all(|c| !part.mesh.contains(geom::add(frame.to3([0.9 * c[0] + 0.1 * mid[0], 0.9 * c[1] + 0.1 * mid[1]], 0.0), geom::scale(e, h))));
    // The ceiling's own lowest corner on the walls, where it comes down to them.
    let mut levels: Vec<f64> = walls
        .iter()
        .flat_map(|w| part.sharp.loops.get(w.0 as usize).into_iter().flatten().flat_map(|l| &l.edges))
        .filter(|x| x.kind == EdgeKind::Concave && x.other != u32::MAX && part.sharp.kept(x.other) && !part.is_wall(x.other, e))
        .flat_map(|x| x.points.iter().map(|p| geom::dot(*p, e)))
        .filter(|&h| h > foot + tol)
        .collect();
    levels.sort_by(f64::total_cmp);
    let ceiling = *levels.first()?;
    if !(1..8).all(|k| open(floor + (ceiling - floor) * f64::from(k) / 8.0)) {
        return None;
    }
    let same = part.same_level();
    Some((
        Candidate {
            kind: Kind::Pocket,
            shape: Shape::Prism(Prism { frame: *frame, outer: outer.clone(), islands: Vec::new(), sketch: floor, to: Some(ceiling), towards: 1.0, adds: false, face_point: None, taper: 0.0, draft: None }),
            faces: floors.into_iter().filter(|&g| (part.level(g, e) - floor).abs() <= same && own(g)).collect(),
            walls: walls.iter().map(|w| WallSpan { face: w.0, dir: e, lo: floor, hi: ceiling }).collect(),
            needs: Vec::new(),
            short: Vec::new(),
            confidence: 0.8,
        },
        floor,
    ))
}

/// A pair of facing slopes of a ceiling: how far each comes in for each millimetre up, and the
/// height at which they would meet over the room's middle.
#[derive(Debug, Clone, Copy)]
struct Slopes {
    rate: f64,
    top: f64,
}

/// The facing slopes along unit `u` (in the sketch plane) of the ceiling over `mid`, from its
/// triangles' centres, normals and areas.
fn slopes(ceiling: &[(P2, f64, V3, f64)], frame: &Frame, mid: P2, u: P2, tol: f64) -> Vec<Slopes> {
    // Those that face the middle from one side: each one's angle, height over the middle, area.
    let side = |way: f64| -> Vec<(f64, f64, f64)> {
        let mut on: Vec<(f64, f64, f64)> = ceiling
            .iter()
            .filter_map(|&(q, h, n, area)| {
                let flat = [geom::dot(n, frame.x), geom::dot(n, frame.y)];
                let along = -way * (flat[0] * u[0] + flat[1] * u[1]);
                let down = -geom::dot(n, frame.normal);
                let out = way * ((q[0] - mid[0]) * u[0] + (q[1] - mid[1]) * u[1]);
                (along > 0.1 && down > 0.1 && along >= flat[0].hypot(flat[1]) * 0.9986).then(|| (down.atan2(along), h + out * along / down, area))
            })
            .collect();
        on.sort_by(|a, b| a.0.total_cmp(&b.0));
        // Slopes more than 2° apart are different ones.
        let mut groups: Vec<Vec<(f64, f64, f64)>> = Vec::new();
        for x in on {
            match groups.last_mut() {
                Some(g) if g.last().is_some_and(|y| x.0 - y.0 <= 2f64.to_radians()) => g.push(x),
                _ => groups.push(vec![x]),
            }
        }
        let mean = |g: &[(f64, f64, f64)]| {
            let area = g.iter().map(|x| x.2).sum::<f64>().max(1e-12);
            (g.iter().map(|x| x.0 * x.2).sum::<f64>() / area, g.iter().map(|x| x.1 * x.2).sum::<f64>() / area, area)
        };
        let all = groups.iter().map(|g| mean(g)).collect::<Vec<_>>();
        let most = all.iter().map(|g| g.2).fold(0.0, f64::max);
        all.into_iter().filter(|g| g.2 >= 0.2 * most).collect()
    };
    let other = side(-1.0);
    side(1.0)
        .into_iter()
        .filter_map(|(a, top, _)| {
            let (b, t, _) = *other.iter().find(|(b, t, _)| (a - b).abs() <= 1f64.to_radians() && (top - t).abs() <= 4.0 * tol)?;
            Some(Slopes { rate: (0.5 * (a + b)).tan(), top: 0.5 * (top + t) })
        })
        .collect()
}

/// The hollow over the pocket `room`, under the roof's side `roof`: a hip that comes in from the
/// room's four walls. The room goes up as far as the hip is as wide as it is; from there it is a
/// cut lofted from rectangle to rectangle, in two pieces where one pair of slopes starts lower.
fn ceiling(part: &Part, frame: &Frame, room: &mut Candidate, roof: u32) -> Vec<Candidate> {
    let e = frame.normal;
    let tol = part.tol.max(1e-3);
    let Shape::Prism(Prism { outer, sketch: floor, to: Some(foot), .. }) = room.shape.clone() else { return Vec::new() };
    let c: Vec<P2> = outer.segs.iter().map(Seg::start).collect();
    let [a, b, _, d] = c[..] else { return Vec::new() };
    // The room's middle, its two directions and half its size along each.
    let mid = [0.5 * (b[0] + d[0]), 0.5 * (b[1] + d[1])];
    let toward = |p: P2| {
        let l = (p[0] - a[0]).hypot(p[1] - a[1]).max(1e-9);
        ([(p[0] - a[0]) / l, (p[1] - a[1]) / l], 0.5 * l)
    };
    let ((u, hu), (v, hv)) = (toward(b), toward(d));
    if (u[0] * v[0] + u[1] * v[1]).abs() > super::WALL_SIN {
        return Vec::new();
    }
    // The triangles over the room that look down into it.
    let triangle = |t: u32| -> Option<(P2, f64, V3, f64)> {
        let (n, area) = part.mesh.normal_area(t as usize)?;
        let [p, q, r] = part.mesh.corners(t as usize)?;
        let m = geom::scale(geom::add(geom::add(p, q), r), 1.0 / 3.0);
        (geom::dot(m, e) > foot - tol && outer.contains(frame.to2(m)) && geom::dot(n, e) < -0.1).then(|| (frame.to2(m), geom::dot(m, e), n, area))
    };
    let over: Vec<(P2, f64, V3, f64)> = (0..part.mesh.triangles.len() as u32).filter_map(triangle).collect();
    let (across, along) = (slopes(&over, frame, mid, u, tol), slopes(&over, frame, mid, v, tol));
    let half = |s: &Slopes, h: f64, most: f64| ((s.top - h) * s.rate).min(most);
    let at = |x: f64, y: f64, h: f64| geom::add(frame.to3([mid[0] + x * u[0] + y * v[0], mid[1] + x * u[1] + y * v[1]], 0.0), geom::scale(e, h));
    // The widest hollow that is empty: a hip, of a pair of slopes across with one along; or a cross
    // of two, where a second, narrower slope each way leaves ribs up its corners (decision 9-p20.8).
    // What else fills its corners stays out, a gap (decision 9-p20.6).
    let tip = |s: &Slopes| s.top - 2.0 * tol / s.rate;
    let filled = |[x, y, nx, ny]: [&Slopes; 4], h: f64| {
        let (p, q) = (0.5 * (half(nx, h, hu) + half(x, h, hu)), 0.5 * (half(ny, h, hv) + half(y, h, hv)));
        [(p, q), (-p, q), (p, -q), (-p, -q)].iter().all(|&(p, q)| part.mesh.contains(at(p, q, h)))
    };
    let mut best: Option<(f64, [Slopes; 4])> = None;
    for (x, y) in across.iter().flat_map(|x| along.iter().map(move |y| (x, y))) {
        let end = tip(x).min(tip(y));
        if end <= foot + 10.0 * tol {
            continue;
        }
        let level = |k: i32| foot + (end - foot) * f64::from(k) / 10.0;
        let narrower = |s: &Slopes, w: &Slopes, most: f64| (2..8).all(|k| half(s, level(k), most) < half(w, level(k), most) - 2.0 * tol);
        let pairs = across.iter().filter(|s| narrower(s, x, hu)).flat_map(|s| along.iter().filter(|t| narrower(t, y, hv)).map(move |t| (s, t)));
        let crosses = pairs.filter(|(s, t)| (2..8).all(|k| filled([x, y, s, t], level(k))));
        for (nx, ny) in std::iter::once((x, y)).chain(crosses) {
            let empty = (1..10).all(|k| {
                let h = level(k);
                [(0.93 * half(x, h, hu), 0.7 * half(ny, h, hv)), (0.7 * half(nx, h, hu), 0.93 * half(y, h, hv)), (0.0, 0.0)].iter().all(|&(p, q)| [(p, q), (-p, q), (p, -q), (-p, -q)].iter().all(|&(p, q)| !part.mesh.contains(at(p, q, h))))
            });
            let h = 0.5 * (foot + end);
            let size = half(x, h, hu) * half(ny, h, hv) + half(nx, h, hu) * (half(y, h, hv) - half(ny, h, hv));
            // A cross takes the place of the hip that would cut its ribs away.
            let cross = nx.rate != x.rate;
            if empty && best.as_ref().is_none_or(|(b, [bx, by, ..])| size > *b || cross && bx.rate == x.rate && by.rate == y.rate) {
                best = Some((size, [*x, *y, *nx, *ny]));
            }
        }
    }
    let mut out = Vec::new();
    if let Some((_, [x, y, nx, ny])) = best {
        let end = tip(&x).min(tip(&y));
        let ribs = nx.rate != x.rate;
        // Where each slope leaves the room's wall: up to the lowest, the room itself. A rib starts
        // where it is wide enough to draw.
        let wide = if ribs { 2.0 * tol } else { 0.0 };
        let from = (nx.top - (hu - wide) / nx.rate).min(ny.top - (hv - wide) / ny.rate).max(floor);
        // The ribs can start in the room's own corners, under the lowest place the ceiling shows.
        let low = if ribs && (1..4).all(|k| filled([&x, &y, &nx, &ny], from + (foot - from) * f64::from(k) / 4.0)) { from.min(foot) } else { foot };
        let mut levels = [x.top - hu / x.rate, y.top - hv / y.rate].map(|h| h.clamp(foot, end)).to_vec();
        levels.push(low);
        levels.push(end);
        levels.sort_by(f64::total_cmp);
        levels.dedup_by(|a, b| (*a - *b).abs() <= 2.0 * tol);
        if let Shape::Prism(p) = &mut room.shape {
            p.to = Some(levels[0]);
        }
        room.walls.iter_mut().for_each(|w| w.hi = levels[0]);
        // How far a point over the room is from the hollow's sides.
        let off = |q: P2, h: f64| {
            let r = [q[0] - mid[0], q[1] - mid[1]];
            let (p, q) = ((r[0] * u[0] + r[1] * u[1]).abs(), (r[0] * v[0] + r[1] * v[1]).abs());
            let (hx, hy, rx, ry) = (half(&x, h, hu), half(&y, h, hv), half(&nx, h, hu), half(&ny, h, hv));
            if p > hx + tol || q > hy + tol || (p > rx + tol && q > ry + tol) {
                return f64::INFINITY;
            }
            let sides = [(q <= ry + tol, hx - p), (p <= rx + tol, hy - q), (q >= ry - tol, rx - p), (p >= rx - tol, ry - q)];
            sides.iter().filter(|s| s.0).map(|s| s.1.abs()).fold(f64::INFINITY, f64::min)
        };
        for l in levels.windows(2) {
            let section = |h: f64| {
                let (p, q) = (half(&x, h, hu), half(&y, h, hv));
                let corner = |i: f64, j: f64| [mid[0] + i * p * u[0] + j * q * v[0], mid[1] + i * p * u[1] + j * q * v[1]];
                if !ribs {
                    return polygon(&[corner(-1.0, -1.0), corner(1.0, -1.0), corner(1.0, 1.0), corner(-1.0, 1.0)]);
                }
                let (i, j) = (half(&nx, h, hu) / p, half(&ny, h, hv) / q);
                polygon(&[(1.0, -j), (1.0, j), (i, j), (i, 1.0), (-i, 1.0), (-i, j), (-1.0, j), (-1.0, -j), (-i, -j), (-i, -1.0), (i, -1.0), (i, -j)].map(|(a, b)| corner(a, b)))
            };
            // The ceiling's faces that lie on it, for the most part.
            let faces: Vec<u32> = (0..part.model.faces.len() as u32)
                .filter(|&f| {
                    let (mut on, mut all) = (0.0, 0.0);
                    for &t in &part.model.faces[f as usize].triangles {
                        let area = part.mesh.normal_area(t as usize).map_or(0.0, |x| x.1);
                        all += area;
                        if triangle(t).is_some_and(|(q, h, _, _)| h >= l[0] - tol && h <= l[1] + tol && off(q, h) <= 2.0 * tol) {
                            on += area;
                        }
                    }
                    all > 0.0 && on >= 0.5 * all
                })
                .collect();
            let walls = room.walls.iter().filter(|w| part.span(w.face, e).1 > l[0] + tol).map(|w| WallSpan { lo: l[0], hi: l[1].min(part.span(w.face, e).1), ..*w }).filter(|w| w.hi > w.lo).collect();
            out.push(Candidate {
                kind: Kind::Loft,
                shape: Shape::Loft(super::loft::LoftShape { frame: *frame, levels: vec![l[0], l[1]], loops: vec![section(l[0]), section(l[1])], adds: false }),
                faces,
                walls,
                needs: vec![roof],
                short: Vec::new(),
                confidence: 0.8,
            });
        }
    }
    out
}

/// The doorways through the storey's `walls`, each from outside to the room, down to `floor`.
fn doorways(part: &Part, frame: &Frame, walls: &[Wall], floor: f64) -> Vec<Candidate> {
    let e = frame.normal;
    let tol = part.tol.max(1e-3);
    let mut out = Vec::new();
    let mut sides: Vec<P2> = Vec::new();
    for w in walls {
        if sides.iter().any(|n| n[0] * w.2[0] + n[1] * w.2[1] > 1.0 - 1e-6) {
            continue;
        }
        sides.push(w.2);
        let n = geom::add(geom::scale(frame.x, w.2[0]), geom::scale(frame.y, w.2[1]));
        // Along the axis nearest the wall's normal, one way round (as `directions` has them).
        let k = (0..3).max_by(|&a, &b| n[a].abs().total_cmp(&n[b].abs())).unwrap_or(0);
        let look = Frame::along(if n[k] < 0.0 { geom::scale(n, -1.0) } else { n });
        let out_way = geom::dot(look.normal, n);
        // The faces the storey's wall turns into round the opening: its lintel and jambs.
        let all: Vec<u32> = walls.iter().filter(|x| x.2[0] * w.2[0] + x.2[1] * w.2[1] > 1.0 - 1e-6).map(|x| x.0).collect();
        let mut head: Vec<u32> = all.iter().flat_map(|&f| part.sharp.neighbours(f)).filter(|x| x.1 == EdgeKind::Convex && x.0 != u32::MAX && part.sharp.kept(x.0) && part.is_wall(x.0, look.normal) && !part.is_wall(x.0, e)).map(|x| x.0).collect();
        head.sort_unstable();
        head.dedup();
        if head.is_empty() {
            continue;
        }
        let mut jambs: Vec<u32> = head.iter().flat_map(|&f| part.sharp.neighbours(f)).filter(|x| x.0 != u32::MAX && part.sharp.kept(x.0) && part.is_wall(x.0, look.normal) && part.is_wall(x.0, e)).map(|x| x.0).collect();
        jambs.sort_unstable();
        jambs.dedup();
        // Round the opening by where each face's middle is, seen from its own.
        let level = geom::dot(geom::add(geom::scale(frame.x, w.1[0]), geom::scale(frame.y, w.1[1])), look.normal);
        let seen = |f: u32| -> Vec<P2> { part.verts[f as usize].iter().map(|p| look.to2(*p)).collect() };
        let up = look.to2(e);
        let across = [up[1], -up[0]];
        let (u, v) = (|q: P2| q[0] * across[0] + q[1] * across[1], |q: P2| q[0] * up[0] + q[1] * up[1]);
        let back = |a: f64, b: f64| [a * across[0] + b * up[0], a * across[1] + b * up[1]];
        let mean = |f: u32| {
            let p = seen(f);
            p.iter().map(|q| u(*q)).sum::<f64>() / p.len().max(1) as f64
        };
        let [left, right] = [-1.0, 1.0].map(|s| {
            let m = head.iter().map(|&f| mean(f)).sum::<f64>() / head.len() as f64;
            jambs.iter().copied().filter(|&j| (mean(j) - m) * s > tol).min_by(|&a, &b| ((mean(a) - m) * s).total_cmp(&((mean(b) - m) * s)))
        });
        let (Some(left), Some(right)) = (left, right) else { continue };
        head.sort_by(|&a, &b| mean(a).total_cmp(&mean(b)));
        // From one jamb over the head to the other, and back along the floor.
        let mut runs: Vec<Run> = Vec::new();
        let (l, r) = (mean(left), mean(right));
        let mut from = back(l, floor);
        let mut ok = true;
        for (i, &f) in std::iter::once(&left).chain(&head).chain(std::iter::once(&right)).enumerate() {
            let Some(trace) = part.surface(f).and_then(|s| Trace::of(s, &look)) else {
                ok = false;
                break;
            };
            let pts = seen(f);
            // Where this face ends and the next starts: its own end on the way across.
            let to = if i == 0 {
                back(l, pts.iter().map(|q| v(*q)).fold(f64::NEG_INFINITY, f64::max).min(head_foot(&head, &seen, &v)))
            } else if i > head.len() {
                back(r, floor)
            } else {
                pts.iter().copied().max_by(|a, b| u(*a).total_cmp(&u(*b))).unwrap_or(from)
            };
            let mut points = vec![trace.foot(from)];
            if let Trace::Circle { c, r } = trace {
                let m = [0.5 * (from[0] + to[0]) - c[0], 0.5 * (from[1] + to[1]) - c[1]];
                let k = r / m[0].hypot(m[1]).max(1e-9);
                points.push([c[0] + k * m[0], c[1] + k * m[1]]);
            }
            points.push(trace.foot(to));
            runs.push(Run { trace, points, own: false, push: 0.0 });
            from = to;
        }
        if !ok {
            continue;
        }
        runs.push(Run { trace: Trace::Line { p: back(l, floor), t: across }, points: vec![back(r, floor), back(l, floor)], own: false, push: 0.0 });
        let Some(profile) = trace_loop(&runs, tol, reach(part)) else { continue };
        let inner = head.iter().map(|&f| part.span(f, look.normal)).map(|(a, b)| if out_way > 0.0 { a } else { b }).fold(level, |a, b| if out_way > 0.0 { a.min(b) } else { a.max(b) });
        let sketch = level + out_way * past(part);
        let (lo, hi) = (inner.min(level), inner.max(level));
        out.push(Candidate {
            kind: Kind::Through,
            shape: Shape::Prism(Prism { frame: look, outer: profile, islands: Vec::new(), sketch, to: Some(inner), towards: -out_way.signum(), adds: false, face_point: None, taper: 0.0, draft: None }),
            faces: Vec::new(),
            walls: head.iter().chain([&left, &right]).map(|&face| WallSpan { face, dir: look.normal, lo, hi }).collect(),
            needs: Vec::new(),
            short: Vec::new(),
            confidence: 0.8,
        });
    }
    out
}

/// The lowest point of a doorway's head.
fn head_foot(head: &[u32], seen: &dyn Fn(u32) -> Vec<P2>, v: &dyn Fn(P2) -> f64) -> f64 {
    head.iter().flat_map(|&f| seen(f)).map(v).fold(f64::INFINITY, f64::min)
}

#[cfg(test)]
mod tests {
    use super::super::extrude::walled_tests::cells;

    /// A block 28 square and 10 high; on it a storey 16 square to z 18, with a room 10 square and 6
    /// high in it and a doorway 4 wide and 3 high through each side; and a roof that widens to 20
    /// square at z 20 and comes in to a blunt point. With `hollow`, the room's ceiling comes in to a
    /// point at z 23.5 in place of a flat one; with `ribs` too, it is a cross with arms 4 wide.
    fn tower(hollow: bool, ribs: bool) -> crate::mesh::Mesh {
        let across = [-14.0, -8.0, -5.0, -2.0, 2.0, 5.0, 8.0, 14.0];
        let ring = |i: i32| (1..6).contains(&i);
        let room = |i: i32| (2..5).contains(&i);
        let body = cells(&across, &across, &[0.0, 10.0, 13.0, 16.0, 18.0], &|i, j, k| match k {
            0 => true,
            1 => ring(i) && ring(j) && !(room(i) && room(j)) && i != 3 && j != 3,
            2 => ring(i) && ring(j) && !(room(i) && room(j)),
            _ => ring(i) && ring(j),
        });
        let mut soup = crate::stl::Soup::default();
        soup.triangles.extend((0..body.triangles.len()).filter_map(|t| body.corners(t)).filter(|c| c.iter().any(|p| p[2] != 18.0)));
        if hollow {
            let corner = |c: &[[f64; 3]; 3]| (0..2).all(|k| (c[0][k] + c[1][k] + c[2][k]).abs() > 6.0);
            soup.triangles.retain(|c| c.iter().any(|p| p[2] != 16.0) || ribs && corner(c));
        }
        for turn in 0..4 {
            let at = |p: [f64; 3]| (0..turn).fold(p, |[x, y, z], _| [-y, x, z]);
            let mut face = |ps: &[[f64; 3]]| (1..ps.len() - 1).for_each(|i| soup.triangles.push([at(ps[0]), at(ps[i]), at(ps[i + 1])]));
            // The +x side, its foot with the grid's corners along it.
            face(&[[8.0, -8.0, 18.0], [10.0, 10.0, 20.0], [10.0, -10.0, 20.0]]);
            face(&[[10.0, 10.0, 20.0], [8.0, -8.0, 18.0], [8.0, -5.0, 18.0], [8.0, -2.0, 18.0], [8.0, 2.0, 18.0], [8.0, 5.0, 18.0], [8.0, 8.0, 18.0]]);
            face(&[[10.0, -10.0, 20.0], [10.0, 10.0, 20.0], [1.0, 1.0, 29.0], [1.0, -1.0, 29.0]]);
            face(&[[1.0, -1.0, 29.0], [1.0, 1.0, 29.0], [0.0, 0.0, 29.2]]);
            if ribs {
                face(&[[2.0, 2.0, 16.0], [5.0, 2.0, 16.0], [0.0, 0.0, 23.5]]);
                face(&[[5.0, -2.0, 16.0], [2.0, -2.0, 16.0], [0.0, 0.0, 23.5]]);
            }
            for w in [-5.0, -2.0, 2.0, 5.0].windows(2).filter(|w| hollow && (!ribs || w[0] == -2.0)) {
                face(&[[5.0, w[1], 16.0], [5.0, w[0], 16.0], [0.0, 0.0, 23.5]]);
            }
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_tower_is_its_storeys_with_a_room_and_its_doorways() {
        let mesh = tower(false, false);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (t, off, _) = crate::assemble::search::search_tree(&mesh, 0.05, u64::MAX, crate::assemble::search::WORK, "Tower");
        let ids: Vec<&str> = t.program.features.iter().map(|f| f.id.as_str()).collect();
        assert!(off < 0.02, "{off} {ids:?}");
        assert_eq!(ids, ["Base", "Boss 1", "Boss 2", "Boss 3", "Pocket 1", "Step 1", "Step 1 pattern"], "and one doorway, four times");
    }

    #[test]
    fn a_room_goes_on_up_into_the_roof() {
        let mesh = tower(true, false);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (t, off, _) = crate::assemble::search::search_tree(&mesh, 0.05, u64::MAX, crate::assemble::search::WORK, "Tower");
        let ids: Vec<&str> = t.program.features.iter().map(|f| f.id.as_str()).collect();
        let place = |id: &str| ids.iter().position(|i| *i == id);
        assert!(off < 0.02, "{off} {ids:?}");
        assert!(place("Loft 1").is_some() && place("Boss 3") < place("Loft 1"), "the hollow is cut from the roof: {ids:?}");
    }

    #[test]
    fn ribs_up_a_hollows_corners_make_its_section_a_cross() {
        let mesh = tower(true, true);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (t, off, _) = crate::assemble::search::search_tree(&mesh, 0.05, u64::MAX, crate::assemble::search::WORK, "Tower");
        let lofts: Vec<usize> = t.program.features.iter().filter_map(|f| if let crate::program::Op::Loft(l) = &f.op { Some(l.sections[0].loops[0].len()) } else { None }).collect();
        assert_eq!(lofts, [12], "{:?}", t.kinds);
        assert!(off < 0.02, "{off}");
    }
}
