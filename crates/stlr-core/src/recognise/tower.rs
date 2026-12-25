//! A tower: storeys one above the other along a direction, each a prism or a tapered block whose
//! top is the next one's bottom, standing on a part whose own top is wider (decision 9-p20.4).
//! None of its ends shows as a cap: a storey hides the one below, and what is cut through them
//! takes the rest. So [`super::extrude::along`] sees none of them.
//!
//! - **Storeys**: the tapered blocks [`super::extrude::tapered`] finds, and under or over one the
//!   straight walls that make the same outline there. Each is joined to the part as a boss.
//! - **The room inside**: walls facing each other all round above a floor, a pocket with no mouth.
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
fn same(a: &Loop, b: &Loop, tol: f64) -> bool {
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
        if let Some((c, floor)) = room(part, &frame, &straight, near, *foot) {
            out.extend(doorways(part, &frame, &walls, floor));
            out.push(c);
        }
    }
    out
}

/// A polygon with every side moved out by `by`.
fn tapered_to(outer: &Loop, by: f64) -> Option<Loop> {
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
    /// square at z 20 and comes in to a blunt point.
    fn tower() -> crate::mesh::Mesh {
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
        for turn in 0..4 {
            let at = |p: [f64; 3]| (0..turn).fold(p, |[x, y, z], _| [-y, x, z]);
            let mut face = |ps: &[[f64; 3]]| (1..ps.len() - 1).for_each(|i| soup.triangles.push([at(ps[0]), at(ps[i]), at(ps[i + 1])]));
            // The +x side, its foot with the grid's corners along it.
            face(&[[8.0, -8.0, 18.0], [10.0, 10.0, 20.0], [10.0, -10.0, 20.0]]);
            face(&[[10.0, 10.0, 20.0], [8.0, -8.0, 18.0], [8.0, -5.0, 18.0], [8.0, -2.0, 18.0], [8.0, 2.0, 18.0], [8.0, 5.0, 18.0], [8.0, 8.0, 18.0]]);
            face(&[[10.0, -10.0, 20.0], [10.0, 10.0, 20.0], [1.0, 1.0, 29.0], [1.0, -1.0, 29.0]]);
            face(&[[1.0, -1.0, 29.0], [1.0, 1.0, 29.0], [0.0, 0.0, 29.2]]);
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_tower_is_its_storeys_with_a_room_and_its_doorways() {
        let mesh = tower();
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (t, off, _) = crate::assemble::search::search_tree(&mesh, 0.05, u64::MAX, crate::assemble::search::WORK, "Tower");
        let ids: Vec<&str> = t.program.features.iter().map(|f| f.id.as_str()).collect();
        assert!(off < 0.02, "{off} {ids:?}");
        assert_eq!((&ids[..5], ids.len()), (&["Base", "Boss 1", "Boss 2", "Boss 3", "Pocket 1"][..], 9), "and a cut for each doorway: {ids:?}");
    }
}
