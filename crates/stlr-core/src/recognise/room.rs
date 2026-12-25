//! Round rooms with a rough wall (T6, decision 9-p19.11). A keyhole or a hand-cut bore can have a
//! wall of many small pieces, in and out of one circle by more than the tolerance. No cylinder shows
//! it and its floor's outline doesn't trace. The floor's outline still lies in a narrow band round
//! one circle: that is the room. A slot that runs into it from outside, and a lower floor that ends
//! on it, are cuts of their own. The wall's roughness is left to the gaps.

use crate::faces::EdgeKind;
use crate::geom::{self, V3};
use crate::profile::{Loop, P2, Seg};
use crate::sharp::SharpEdge;
use crate::surface::Surface;

use super::extrude::{past, reach};
use super::trace::{Run, Trace, trace_loop};
use super::{Candidate, Frame, Kind, Part, Prism, Shape, WallSpan};

/// How far the room's wall may lie off its circle, of its radius.
const ROUGH: f64 = 0.1;
/// A wall in fewer pieces than this is not broken: other cuts read it.
const PIECES: usize = 8;
/// A flat wall shorter than this share of a floor's width is a detail.
const LARGE: f64 = 0.1;

/// A room: its floor, its circle, the side it opens to (+1 along the frame), its floor's level and
/// its mouth's.
struct Room {
    floor: u32,
    c: P2,
    r: f64,
    s: f64,
    low: f64,
    mouth: f64,
}

/// The rooms along `d` whose floors nothing in `known` explains, with their slots and lower floors.
pub fn rooms(part: &Part, d: V3, known: &[Candidate]) -> Vec<Candidate> {
    let frame = Frame::along(d);
    let mut out = Vec::new();
    for f in (0..part.model.faces.len() as u32).filter(|&f| part.sharp.kept(f) && !known.iter().any(|k| k.faces.contains(&f))) {
        let Some(room) = room(part, &frame, f) else { continue };
        let outer = Loop { segs: vec![Seg::Circle { c: room.c, r: room.r }] };
        out.push(cut(&frame, Kind::Pocket, outer, (room.mouth, room.low), vec![f], Vec::new()));
        out.extend(slots(part, &frame, &room));
        out.extend((0..part.model.faces.len() as u32).filter_map(|g| beside(part, &frame, &room, g)));
    }
    out
}

fn cut(frame: &Frame, kind: Kind, outer: Loop, (from, to): (f64, f64), faces: Vec<u32>, walls: Vec<WallSpan>) -> Candidate {
    let prism = Prism { frame: *frame, outer, islands: Vec::new(), sketch: from, to: Some(to), towards: (to - from).signum(), adds: false, face_point: None, taper: 0.0, draft: None };
    Candidate { kind, shape: Shape::Prism(prism), faces, walls, needs: Vec::new(), short: Vec::new(), confidence: 0.7 }
}

fn off(c: P2, p: P2) -> f64 {
    (p[0] - c[0]).hypot(p[1] - c[1])
}

fn length(x: &SharpEdge) -> f64 {
    x.points.windows(2).map(|w| geom::norm(geom::sub(w[1], w[0]))).sum()
}

fn room(part: &Part, frame: &Frame, f: u32) -> Option<Room> {
    let e = frame.normal;
    let s = part.cap_side(f, e)?;
    let low = part.level(f, e);
    let outer = part.sharp.loops.get(f as usize)?.iter().find(|l| l.outer)?;
    let walls: Vec<&SharpEdge> = outer.edges.iter().filter(|x| x.kind == EdgeKind::Concave && x.other != u32::MAX).collect();
    if walls.len() < PIECES {
        return None;
    }
    let ps: Vec<P2> = outer.edges.iter().flat_map(|x| x.points.iter().map(|p| frame.to2(*p))).collect();
    let (c, _) = crate::fit::circle_fit(&ps)?;
    // The circle of the floor's own area.
    let area = 0.5 * ps.iter().zip(ps.iter().cycle().skip(1)).map(|(a, b)| a[0] * b[1] - a[1] * b[0]).sum::<f64>();
    let r = (area.abs() / std::f64::consts::PI).sqrt();
    let round = r > 10.0 * part.tol && ps.iter().all(|p| (off(c, *p) - r).abs() <= ROUGH * r);
    // Walled at least half the way round.
    let walled: f64 = walls.iter().map(|x| length(x)).sum();
    if !round || walled < std::f64::consts::PI * r {
        return None;
    }
    // Its mouth: where the highest piece of its wall ends.
    let top = |f: u32| {
        let (a, b) = part.span(f, e);
        if s > 0.0 { b } else { a }
    };
    let mouth = walls.iter().map(|x| top(x.other)).max_by(|a, b| (a * s).total_cmp(&(b * s)))?;
    let gap = past(part);
    // Its pieces can end anywhere between the two, so the room is looked at itself: empty from its
    // floor to past its mouth, out to near its wall.
    let empty = |h: f64| (0..8).map(|k| (f64::from(k) * std::f64::consts::FRAC_PI_4).sin_cos()).all(|(y, x)| !part.mesh.contains(frame.to3([c[0] + 0.8 * r * x, c[1] + 0.8 * r * y], h)));
    let deep = (mouth - low) * s;
    if deep <= gap || ![0.1, 0.5, 0.9, 1.0 + gap / deep].iter().all(|k| empty(low + k * (mouth - low))) || !part.mesh.contains(frame.to3(c, low - s * 0.5 * gap)) {
        return None;
    }
    Some(Room { floor: f, c, r, s, low, mouth })
}

/// The slots that run from the room out of the part: between two flat walls that face each other
/// across its middle, from its mouth down to where the first of them ends.
fn slots(part: &Part, frame: &Frame, room: &Room) -> Vec<Candidate> {
    let e = frame.normal;
    let end = |f: u32, up: bool| {
        let (a, b) = part.sharp_span(f, e);
        if up == (room.s > 0.0) { b } else { a }
    };
    // Each wall: the way it faces, how far the room's middle lies in front of it, and its ends along `u`.
    let flat = |f: u32| -> Option<(P2, f64)> {
        let Some(Surface::Plane { point, .. }) = part.surface(f) else { return None };
        if !part.sharp.kept(f) || !part.is_wall(f, e) || (end(f, true) - room.mouth).abs() > part.same_level() {
            return None;
        }
        let (n, p) = (frame.to2(part.outward[f as usize]), frame.to2(*point));
        let front = (room.c[0] - p[0]) * n[0] + (room.c[1] - p[1]) * n[1];
        (front > 0.0 && front < room.r).then_some((n, front))
    };
    let ends = |f: u32, u: P2| {
        part.verts[f as usize].iter().map(|v| frame.to2(*v)).map(|q| (q[0] - room.c[0]) * u[0] + (q[1] - room.c[1]) * u[1]).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), x| (a.min(x), b.max(x)))
    };
    let walls: Vec<(u32, P2, f64)> = (0..part.model.faces.len() as u32).filter_map(|f| flat(f).map(|(n, front)| (f, n, front))).collect();
    let gap = past(part);
    let mut out = Vec::new();
    for (i, &(a, na, fa)) in walls.iter().enumerate() {
        for &(b, nb, fb) in walls.iter().skip(i + 1) {
            if na[0] * nb[0] + na[1] * nb[1] > -super::CAP_COS {
                continue;
            }
            for u in [[-na[1], na[0]], [na[1], -na[0]]] {
                let ((a0, a1), (b0, b1)) = (ends(a, u), ends(b, u));
                // Both start on the room's wall and run on from it.
                let starts = |x: f64, front: f64| (x.hypot(front) - room.r).abs() <= 2.0 * ROUGH * room.r;
                if !starts(a0, fa) || !starts(b0, fb) || a0.min(b0) <= 0.0 || a1.min(b1) < room.r + gap {
                    continue;
                }
                let floor = [end(a, false), end(b, false), room.low].into_iter().max_by(|x, y| (x * room.s).total_cmp(&(y * room.s))).unwrap_or(room.low);
                // `x` along the slot from the room's middle, `y` towards wall `b`.
                let at = |x: f64, y: f64| [room.c[0] + x * u[0] + y * na[0], room.c[1] + x * u[1] + y * na[1]];
                let clear = |x: f64| [-0.9 * fa, 0.0, 0.9 * fb].iter().all(|&y| !part.mesh.contains(frame.to3(at(x, y), 0.5 * (floor + room.mouth))));
                // It leaves the part at a slant where its walls end apart: past the farther corner.
                let (near, far) = (a1.min(b1), a1.max(b1));
                let last = if clear(far + fa + fb) { far + fa + fb } else { far + gap };
                if (room.mouth - floor) * room.s <= gap || !clear(0.5 * (room.r + near)) || !clear(near) || !clear(far + gap) {
                    continue;
                }
                let q = [at(0.0, -fa), at(last, -fa), at(last, fb), at(0.0, fb)];
                let outer = Loop { segs: (0..4).map(|k| Seg::Line { a: q[k], b: q[(k + 1) % 4] }).collect() };
                let spans = [a, b].map(|w| WallSpan { face: w, dir: e, lo: floor.min(room.mouth), hi: floor.max(room.mouth) });
                out.push(cut(frame, Kind::Step, outer, (room.mouth, floor), Vec::new(), spans.to_vec()));
            }
        }
    }
    out
}

/// The cut down to floor `g`, which ends on the room's circle and is bounded by flat walls elsewhere:
/// up to where the first of its walls ends.
fn beside(part: &Part, frame: &Frame, room: &Room, g: u32) -> Option<Candidate> {
    let e = frame.normal;
    if g == room.floor || !part.sharp.kept(g) || part.cap_side(g, e)? != room.s {
        return None;
    }
    let h = part.level(g, e);
    let outer = part.sharp.loops.get(g as usize)?.iter().find(|l| l.outer)?;
    let on = |x: &SharpEdge| x.points.iter().all(|p| (off(room.c, frame.to2(*p)) - room.r).abs() <= ROUGH * room.r);
    // A higher one is a slot's, read above.
    if (h - room.low) * room.s > part.same_level() || !outer.edges.iter().any(|x| x.other == room.floor || (on(x) && part.sharp.neighbours(x.other).iter().any(|n| n.0 == room.floor))) {
        return None;
    }
    let width: f64 = outer.edges.iter().map(length).sum::<f64>() / 4.0;
    // Round the outline: the room's circle once, and the large flat walls. Small rounds are left out.
    let first = outer.edges.iter().position(|x| !on(x))?;
    let mut runs: Vec<Run> = Vec::new();
    let mut walls: Vec<u32> = Vec::new();
    let mut around = 0.0;
    for x in outer.edges.iter().cycle().skip(first).take(outer.edges.len()) {
        let points: Vec<P2> = x.points.iter().map(|p| frame.to2(*p)).collect();
        if on(x) {
            around += length(x);
            if let Some(Run { trace: Trace::Circle { .. }, points: ps, .. }) = runs.last_mut() {
                ps.extend(points);
            } else {
                runs.push(Run { trace: Trace::Circle { c: room.c, r: room.r }, points, own: false, push: 0.0 });
            }
        } else if x.other != u32::MAX && part.is_wall(x.other, e) && matches!(part.surface(x.other), Some(Surface::Plane { .. })) && length(x) >= LARGE * width {
            let open = x.kind == EdgeKind::Convex;
            if !open {
                walls.push(x.other);
            }
            runs.push(Run { trace: Trace::at(part.surface(x.other)?, frame, h)?, points, own: true, push: if open { past(part) } else { 0.0 } });
        } else if length(x) > 2.0 * LARGE * width {
            return None;
        }
    }
    if around < 0.5 * room.r || walls.is_empty() {
        return None;
    }
    let top = |f: u32| {
        let (a, b) = part.sharp_span(f, e);
        if room.s > 0.0 { b } else { a }
    };
    let to = walls.iter().map(|&w| top(w)).min_by(|a, b| (a * room.s).total_cmp(&(b * room.s)))?;
    if (to - h) * room.s <= past(part) {
        return None;
    }
    let profile = trace_loop(&runs, part.tol.max(1e-3), reach(part))?;
    if part.mesh.contains(frame.to3(profile.interior_point(), 0.5 * (h + to))) {
        return None;
    }
    let spans = walls.iter().map(|&w| WallSpan { face: w, dir: e, lo: h.min(to), hi: h.max(to) }).collect();
    Some(cut(frame, Kind::Step, profile, (to, h), vec![g], spans))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What `rooms` reads in a block 40 x 40 x 20 with a room down to 8, its wall 12 flat pieces with
    /// corners `rough` or 6 from its middle. A slot 4 wide runs out of it to +x above 14, and one to
    /// -x between 4 and 14.
    fn read(rough: f64) -> Vec<(Kind, Loop, f64, f64)> {
        let across = [-20.0, -6.0, -2.0, 2.0, 6.0, 20.0];
        let solid = |[i, j, k]: [usize; 3]| {
            let room = (1..4).contains(&i) && (1..4).contains(&j) && k >= 2;
            let above = i == 4 && j == 2 && k == 3;
            let below = i == 0 && j == 2 && (k == 1 || k == 2);
            !(room || above || below)
        };
        let to = |p: V3| {
            let (x, y) = (p[0], p[1]);
            let big = x.abs().max(y.abs());
            if big != 6.0 {
                return p;
            }
            let (r, short) = if x.abs() == y.abs() { (rough, rough / 2f64.sqrt()) } else { (6.0, x.abs().min(y.abs())) };
            let long = (r * r - short * short).sqrt();
            let on = |v: f64| v.signum() * if v.abs() == 6.0 { long } else { short };
            [on(x), on(y), p[2]]
        };
        let mesh = crate::mesh::tests::cells([&across, &across, &[0.0, 4.0, 8.0, 14.0, 20.0]], &solid, &to);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let model = crate::faces::faces_within(&mesh, u64::MAX);
        let blends = crate::blends::Blends::default();
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let found = rooms(&Part::new(&mesh, &model, &sharp, &blends, 0.05), [0.0, 0.0, 1.0], &[]);
        found.into_iter().map(|c| if let Shape::Prism(p) = c.shape { (c.kind, p.outer, p.sketch, p.to.unwrap()) } else { panic!("a prism") }).collect()
    }

    #[test]
    fn a_room_with_a_rough_wall_is_a_round_pocket_with_its_slots() {
        let found = read(6.4);
        assert_eq!(found.len(), 3, "{found:?}");
        let (kind, outer, from, to) = &found[0];
        let (c, r) = outer.circle().expect("round");
        assert!(*kind == Kind::Pocket && c[0].hypot(c[1]) < 0.05 && (5.5..6.4).contains(&r) && (*from, *to) == (20.0, 8.0), "{found:?}");
        // The slot from the mouth down to where its walls end, out past the part.
        let (kind, outer, from, to) = &found[1];
        assert!(*kind == Kind::Step && outer.contains([19.9, 1.9]) && outer.contains([19.9, -1.9]) && !outer.contains([10.0, 2.1]) && !outer.contains([-10.0, 0.0]) && (*from, *to) == (20.0, 14.0), "{found:?}");
        // The lower one, up to its ceiling, and not under the room's floor.
        let (kind, outer, from, to) = &found[2];
        assert!(*kind == Kind::Step && outer.contains([-19.9, 1.9]) && !outer.contains([-10.0, 2.1]) && !outer.contains([-5.0, 0.0]) && (*from, *to) == (14.0, 4.0), "{found:?}");
    }

    #[test]
    fn a_wall_far_from_any_circle_is_no_room() {
        assert!(read(8.0).is_empty());
    }
}
