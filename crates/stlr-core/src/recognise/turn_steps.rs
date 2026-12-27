//! Grooves and slots over part of a turn, each read from its floor (decision 9-p17.5): a wall
//! round the axis inside the turned body, from an edge below to an edge above. What the body has
//! between that floor, the faces beside it and its own outline is cut over the turn the two edges
//! share. A floor whose lower edge changes on the way (a bayonet's entry, then its groove) is a
//! cut for each, and a face that several cuts share is the widest one's (decision 9-p17.10).

use crate::geom::{self, V3};
use crate::profile::{self, Loop, Seg};
use crate::program::Plane;
use crate::surface::Surface;

use super::revolve::{RevolveShape, SPAN_GAP, rh_trace, seg_distance};
use super::trace::Trace;
use super::{Candidate, Kind, Part, Shape};

type P2 = [f64; 2];

/// Two cuts whose ends are no more than this apart, in radians, end at one place.
const LAP: f64 = 1e-3;

/// One edge of a floor at one height, over the turn from `from` to `to`.
struct Rim {
    at: P2,
    from: f64,
    to: f64,
    other: u32,
}

/// The cuts whose floors no candidate of `found` explains, in the body `half` turns.
pub(super) fn floor_cuts(part: &Part, o: V3, d: V3, half: &[Loop], found: &[Candidate]) -> Vec<Candidate> {
    let tol = part.tol.max(1e-3);
    let mut out = Vec::new();
    for f in (0..part.model.faces.len() as u32).filter(|&f| part.sharp.kept(f)) {
        let (p, t, least) = match (part.surface(f), rh_trace(part, f, o, d)) {
            (Some(Surface::Cylinder { .. }), Some(Trace::Line { p, t })) => (p, t, SPAN_GAP),
            (Some(Surface::Plane { .. }), _) => match strip(part, f, o, d) {
                Some(r) => ([r, 0.0], [0.0, 1.0], 1e-3),
                None => continue,
            },
            _ => continue,
        };
        let taken = found.iter().any(|c| c.faces.contains(&f) && matches!(&c.shape, Shape::Revolve(r) if r.angle.is_some()));
        if taken || t[0].abs() > 1e-6 {
            continue;
        }
        // Inside the body: a floor of the body's own is on its outline.
        let hs = part.verts[f as usize].iter().map(|q| geom::dot(geom::sub(*q, o), d));
        let (lo, hi) = hs.fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| (l.min(v), h.max(v)));
        let middle = [p[0], 0.5 * (lo + hi)];
        let Some(lp) = half.iter().find(|l| l.contains(middle) && l.boundary_distance(middle) > tol) else { continue };
        let Some((m, rims)) = rims(part, f, o, d, p[0]) else { continue };
        for (b, a) in rims.iter().flat_map(|b| rims.iter().map(move |a| (b, a))).filter(|(b, a)| a.at[1] - b.at[1] > tol) {
            let (from, to) = (b.from.max(a.from), b.to.min(a.to));
            if to - from >= least {
                out.extend(region(part, o, d, lp, b, a).and_then(|r| turned(part, o, d, m, lp, r, (from, to), [f, b.other, a.other], false)));
            }
        }
    }
    meet(part, o, d, &mut out);
    share(&mut out);
    lap(&mut out, d, tol);
    let ramps: Vec<Candidate> = (0..part.model.faces.len() as u32).filter_map(|f| ramp(part, o, d, &out, f)).collect();
    out.extend(ramps);
    for c in &mut out {
        open(part, o, d, half, c);
    }
    out.extend(stops(part, o, d, half, found));
    out
}

/// The stops that stand on the body `half` turns, in a groove all round it: the floor of each is
/// outside the body's outline, over part of a turn, and no candidate of `found` explains it. Each is
/// a join from the outline up to its floor. One that ends in a flat ramp goes on over the ramp, and
/// the ramp is cut from it (decision 9-p17.27).
fn stops(part: &Part, o: V3, d: V3, half: &[Loop], found: &[Candidate]) -> Vec<Candidate> {
    let tol = part.tol.max(1e-3);
    let mut out: Vec<Candidate> = Vec::new();
    for f in (0..part.model.faces.len() as u32).filter(|&f| part.sharp.kept(f)) {
        let (Some(Surface::Cylinder { .. }), Some(Trace::Line { p, t })) = (part.surface(f), rh_trace(part, f, o, d)) else { continue };
        if t[0].abs() > 1e-6 || found.iter().any(|c| c.faces.contains(&f)) {
            continue;
        }
        let hs = part.verts[f as usize].iter().map(|q| geom::dot(geom::sub(*q, o), d));
        let (lo, hi) = hs.fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| (l.min(v), h.max(v)));
        let middle = [p[0], 0.5 * (lo + hi)];
        if half.iter().any(|l| l.contains(middle) || l.boundary_distance(middle) <= tol) {
            continue;
        }
        let Some((m, rims)) = rims(part, f, o, d, p[0]) else { continue };
        for (b, a) in rims.iter().flat_map(|b| rims.iter().map(move |a| (b, a))).filter(|(b, a)| a.at[1] - b.at[1] > tol) {
            let (from, to) = (b.from.max(a.from), b.to.min(a.to));
            // Both rims on the outline: the stop fills the groove from one wall to the other.
            let walls = half.iter().find(|l| [a, b].iter().all(|r| l.boundary_distance(r.at) <= tol));
            if let (true, Some(lp)) = (to - from >= SPAN_GAP, walls) {
                out.extend(region(part, o, d, lp, b, a).and_then(|r| turned(part, o, d, m, lp, r, (from, to), [f, b.other, a.other], true)));
            }
        }
    }
    let mut ramps = Vec::new();
    for c in &mut out {
        for f in c.faces.clone().iter().flat_map(|&f| part.sharp.neighbours(f)).map(|(g, _)| g) {
            let mut wider = c.clone();
            if over(part, o, d, &mut wider, f)
                && let Some(r) = ramp(part, o, d, std::slice::from_ref(&wider), f)
            {
                *c = wider;
                ramps.push(r);
            }
        }
    }
    out.extend(ramps);
    out
}

/// Runs the stop `c` on over the flat face `f`, up to its far end, when that begins where `c` ends
/// and is no more than [`SPAN_GAP`] long.
fn over(part: &Part, o: V3, d: V3, c: &mut Candidate, f: u32) -> bool {
    let Shape::Revolve(r) = &mut c.shape else { return false };
    let Some(half) = r.angle.map(|a| 0.5 * a.to_radians()) else { return false };
    let side = geom::cross(d, r.radial);
    let turn = |p: &V3| {
        let w = geom::sub(*p, o);
        geom::dot(w, side).atan2(geom::dot(w, r.radial))
    };
    let (lo, hi) = part.verts[f as usize].iter().map(turn).fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), t| (l.min(t), h.max(t)));
    let (from, to) = if (lo - half).abs() <= 1e-3 { (-half, hi) } else if (hi + half).abs() <= 1e-3 { (lo, half) } else { return false };
    if hi - lo <= 1e-3 || hi - lo > SPAN_GAP {
        return false;
    }
    let mid = 0.5 * (from + to);
    let middle = geom::add(geom::scale(r.radial, mid.cos()), geom::scale(side, mid.sin()));
    r.angle = Some(profile::snap((to - from).to_degrees(), 0.01));
    (r.x, r.radial) = (middle, middle);
    if let Plane::Frame { x_dir, .. } = &mut r.plane {
        *x_dir = middle;
    }
    true
}

/// Draws the cut `c` on out of the body where its profile ends on the body's own round wall and
/// nothing stands before it. Ending on that wall, it left a sheet of no thickness there, and closed
/// over when the wall's radius was changed (decision 9-p17.22).
fn open(part: &Part, o: V3, d: V3, half: &[Loop], c: &mut Candidate) {
    let tol = part.tol.max(1e-3);
    let Shape::Revolve(r) = &mut c.shape else { return };
    let (Some(angle), [lp]) = (r.angle, &mut r.loops[..]) else { return };
    let Some(inside) = lp.region_point(&[]) else { return };
    let on = |q: P2| half.iter().any(|l| l.boundary_distance(q) <= tol);
    let mouth = lp.segs.iter().position(|s| {
        let (Seg::Line { .. }, [a, b]) = (s, [s.start(), s.end()]) else { return false };
        (a[0] - b[0]).abs() <= tol && (a[1] - b[1]).abs() > tol && [a, [a[0], 0.5 * (a[1] + b[1])], b].into_iter().all(on)
    });
    let Some(i) = mouth else { return };
    if lp.segs.iter().any(|s| !matches!(s, Seg::Line { .. })) {
        return;
    }
    let (a, b) = (lp.segs[i].start(), lp.segs[i].end());
    let way = (a[0] - inside[0]).signum();
    let turn = |k: usize| {
        let t = (k as f64 / 8.0 - 0.5) * 0.98 * angle.to_radians();
        geom::add(geom::scale(r.radial, t.cos()), geom::scale(geom::cross(d, r.radial), t.sin()))
    };
    let dirs: Vec<V3> = (0..=8).map(turn).collect();
    let free = |to: f64| {
        (1..=8).flat_map(|j| [0.02, 0.25, 0.5, 0.75, 0.98].map(|h| [a[0] + (to - a[0]) * f64::from(j) / 8.0, a[1] + (b[1] - a[1]) * h])).all(|q| {
            q[0] > 0.0 && !half.iter().any(|l| l.contains(q)) && dirs.iter().all(|e| !part.mesh.contains(geom::add(o, geom::add(geom::scale(*e, q[0]), geom::scale(d, q[1])))))
        })
    };
    // Room for the wall to grow by a tenth, to a whole millimetre; less where something is near.
    let Some(to) = [1.0, 0.5, 0.25].into_iter().map(|k| (way * (a[0] + way * k * (0.1 * a[0] + 1.0))).ceil() * way).find(|&to| way * (to - a[0]) > tol && free(to)) else { return };
    let mut q: Vec<P2> = lp.segs.iter().map(Seg::start).collect();
    q.splice(i + 1..i + 1, [[to, a[1]], [to, b[1]]]);
    // Where the side beside it goes the same way, the two are one line.
    let n = q.len();
    let straight = |k: usize| {
        let (p, m, s) = (q[(k + n - 1) % n], q[k], q[(k + 1) % n]);
        ((m[0] - p[0]) * (s[1] - m[1]) - (m[1] - p[1]) * (s[0] - m[0])).abs() <= 1e-9
    };
    let q: Vec<P2> = (0..n).filter(|&k| !straight(k)).map(|k| q[k]).collect();
    lp.segs = (0..q.len()).map(|k| Seg::Line { a: q[k], b: q[(k + 1) % q.len()] }).collect();
}

/// The cut down to the flat ramp `f` between a groove and a shallower one, over which one of `cuts`
/// is already widened: the ramp's own outline, cut from it up to that floor's radius, its sides
/// leaning as the grooves' walls do (decision 9-p17.21).
fn ramp(part: &Part, o: V3, d: V3, cuts: &[Candidate], f: u32) -> Option<Candidate> {
    let tol = part.tol.max(1e-3);
    let (Surface::Plane { point, normal }, true) = (part.surface(f)?, part.sharp.kept(f)) else { return None };
    let [a, b, c, e] = part.verts[f as usize][..] else { return None };
    if cuts.is_empty() || geom::dot(*normal, d).abs() > 1e-3 {
        return None;
    }
    let out = part.outward[f as usize];
    let rh = |p: V3| {
        let w = geom::sub(p, o);
        let h = geom::dot(w, d);
        (geom::norm(geom::sub(w, geom::scale(d, h))), h, geom::sub(w, geom::scale(d, h)))
    };
    // Two corners at each end, each end at one radius.
    let mut at = [a, b, c, e].map(rh);
    at.sort_by(|x, y| x.0.total_cmp(&y.0));
    let (low, high) = (at[0].0, at[3].0);
    if at[1].0 - low > 0.1 * tol || high - at[2].0 > 0.1 * tol || high - low <= tol {
        return None;
    }
    // A cut over the whole of it, down to its shallower end.
    let over = cuts.iter().any(|c| {
        let Shape::Revolve(r) = &c.shape else { return false };
        let radii = r.loops.iter().flat_map(|l| &l.segs).map(|s| s.start()[0]);
        let floor = if r.adds { radii.fold(0.0, f64::max) } else { radii.fold(f64::INFINITY, f64::min) };
        let half = r.angle.map_or(0.0, |a| 0.5 * a.to_radians());
        (floor - high).abs() <= tol && at.iter().all(|x| geom::unit(x.2).is_some_and(|u| geom::dot(u, r.radial).clamp(-1.0, 1.0).acos() <= half + 1e-3))
    });
    if !over {
        return None;
    }
    // The walls above and below it lean away from it alike.
    let middle = geom::scale(geom::add(geom::add(a, b), geom::add(c, e)), 0.25);
    let leans: Vec<f64> = part.sharp.neighbours(f).into_iter().filter_map(|(g, _)| {
        let n = match part.surface(g)? {
            Surface::Plane { .. } => part.outward[g as usize],
            Surface::Cone { .. } => {
                let near = part.verts[g as usize].iter().min_by(|p, q| geom::norm(geom::sub(**p, middle)).total_cmp(&geom::norm(geom::sub(**q, middle))))?;
                let n = part.surface(g)?.normal(*near)?;
                geom::scale(n, geom::dot(n, part.outward[g as usize]).signum())
            }
            _ => return None,
        };
        (geom::dot(n, d).abs() > 0.5).then(|| geom::dot(n, out).asin().to_degrees())
    }).collect();
    let lean = leans.iter().sum::<f64>() / leans.len().max(1) as f64;
    if leans.len() < 2 || leans.iter().any(|x| (x - lean).abs() > 2.0) || !(-0.1..=60.0).contains(&lean) {
        return None;
    }
    let frame = super::Frame::along(out);
    let mut q = [a, b, c, e].map(|p| frame.to2(p));
    let m = frame.to2(middle);
    q.sort_by(|x, y| (x[1] - m[1]).atan2(x[0] - m[0]).total_cmp(&(y[1] - m[1]).atan2(y[0] - m[0])));
    let way = geom::dot(frame.normal, out).signum();
    let level = geom::dot(*point, frame.normal);
    // To the shallower floor, and a little past it: that cut goes on from there.
    let deep = (10.0 * (high - low) + 1.0).ceil() / 10.0;
    if part.mesh.contains(geom::add(middle, geom::scale(out, 0.5 * (high - low)))) {
        return None;
    }
    Some(Candidate {
        kind: Kind::Pocket,
        shape: Shape::Prism(super::Prism {
            frame,
            outer: Loop { segs: (0..4).map(|i| Seg::Line { a: q[i], b: q[(i + 1) % 4] }).collect() },
            islands: Vec::new(),
            sketch: level,
            to: Some(level + way * deep),
            towards: way,
            adds: false,
            face_point: None,
            taper: if lean < 0.5 { 0.0 } else { lean },
            draft: None,
        }),
        faces: vec![f],
        walls: Vec::new(),
        needs: Vec::new(),
        short: Vec::new(),
        confidence: 0.85,
    })
}

/// The radius of the floor that the flat face `f` is a piece of: one strip of a mesh's round wall,
/// so narrow that it was read as a plane. Its corners are on a round wall the part has elsewhere,
/// and between them it strays from it by no more than the tolerance (decision 9-p17.20).
fn strip(part: &Part, f: u32, o: V3, d: V3) -> Option<f64> {
    let tol = part.tol.max(1e-3);
    let Some(Surface::Plane { point, normal }) = part.surface(f) else { return None };
    let inner = geom::dot(geom::sub(*point, o), *normal).abs();
    if geom::dot(*normal, d).abs() > 1e-3 || inner <= tol {
        return None;
    }
    let radius = |p: &V3| {
        let w = geom::sub(*p, o);
        geom::norm(geom::sub(w, geom::scale(d, geom::dot(w, d))))
    };
    let (low, high) = part.verts[f as usize].iter().map(radius).fold((f64::INFINITY, 0.0_f64), |(l, h), r| (l.min(r), h.max(r)));
    let near = 0.1 * tol;
    if high - inner > tol || high - low > near {
        return None;
    }
    (0..part.model.faces.len() as u32).filter(|&g| part.sharp.kept(g) && matches!(part.surface(g), Some(Surface::Cylinder { .. }))).find_map(|g| match rh_trace(part, g, o, d)? {
        Trace::Line { p, t } if t[0].abs() <= 1e-6 && (p[0] - high).abs() <= near => Some(p[0]),
        _ => None,
    })
}

/// Widens each cut to where the next one, or a wall across the turn, begins, when that is less than
/// [`SPAN_GAP`] on and the part is empty up to there: a ramp between two floors, or a corner cut off
/// where two grooves meet, otherwise leaves a thin fin between the two cuts (decision 9-p17.10).
fn meet(part: &Part, o: V3, d: V3, cuts: &mut [Candidate]) {
    let tol = part.tol.max(1e-3);
    let x = geom::frame(d).0;
    let y = geom::cross(d, x);
    let turn = |v: V3| geom::dot(v, y).atan2(geom::dot(v, x));
    let dir = |a: f64| geom::add(geom::scale(x, a.cos()), geom::scale(y, a.sin()));
    let rh = |p: V3| {
        let w = geom::sub(p, o);
        let h = geom::dot(w, d);
        [geom::norm(geom::sub(w, geom::scale(d, h))), h]
    };
    let span = |c: &Candidate| match &c.shape {
        Shape::Revolve(r) => r.angle.map(|a| (turn(r.radial), 0.5 * a.to_radians())),
        _ => None,
    };
    // Where the cuts end, and the planes through the axis.
    let mut stops: Vec<(f64, Option<u32>)> = cuts.iter().filter_map(span).flat_map(|(m, h)| [(m - h, None), (m + h, None)]).collect();
    for f in (0..part.model.faces.len() as u32).filter(|&f| !cuts.is_empty() && part.sharp.kept(f)) {
        let Some(Surface::Plane { point, normal }) = part.surface(f) else { continue };
        if geom::dot(*normal, d).abs() <= super::WALL_SIN && geom::dot(geom::sub(*point, o), *normal).abs() <= tol {
            let middle = part.verts[f as usize].iter().fold([0.0; 3], |s, p| geom::add(s, geom::sub(*p, o)));
            stops.push((turn(middle), Some(f)));
        }
    }
    // Where a cut goes on in another one: it isn't widened over that one.
    let spans: Vec<(f64, f64)> = cuts.iter().filter_map(span).collect();
    for c in cuts {
        let Some((m, half)) = span(c) else { continue };
        let Shape::Revolve(r) = &mut c.shape else { continue };
        let Some((lp, q)) = r.loops.first().and_then(|l| Some((l.clone(), l.region_point(&[])?))) else { continue };
        let empty = |a: f64| {
            let near = lp.segs.iter().map(|s| [0, 1].map(|i| 0.95 * s.start()[i] + 0.05 * q[i]));
            near.chain([q]).all(|q| !part.mesh.contains(geom::add(o, geom::add(geom::scale(dir(a), q[0]), geom::scale(d, q[1])))))
        };
        let mut ends = [m - half, m + half];
        for (end, way) in ends.iter_mut().zip([-1.0, 1.0]) {
            let on = |a: f64| (way * (a - *end)).rem_euclid(std::f64::consts::TAU);
            // A plane counts where it closes this cut's own profile.
            let closes = |f: u32| part.verts[f as usize].iter().map(|p| rh(*p)).any(|p| lp.contains(p) || lp.boundary_distance(p) <= tol);
            let next = stops.iter().filter(|(a, f)| (1e-3..SPAN_GAP).contains(&on(*a)) && f.is_none_or(closes)).min_by(|a, b| on(a.0).total_cmp(&on(b.0)).then(b.1.cmp(&a.1)));
            let Some(&(a, wall)) = next else { continue };
            if spans.iter().any(|(m, h)| (on(m - way * h) + 1e-3).rem_euclid(std::f64::consts::TAU) <= 2e-3) {
                continue;
            }
            let by = on(a);
            if empty(*end + way * 0.5 * by) {
                *end += way * by;
                c.faces.extend(wall);
            }
        }
        let middle = dir(0.5 * (ends[0] + ends[1]));
        r.angle = Some(profile::snap((ends[1] - ends[0]).to_degrees(), 0.01));
        (r.x, r.radial) = (middle, middle);
        if let Plane::Frame { x_dir, .. } = &mut r.plane {
            *x_dir = middle;
        }
        c.faces.sort_unstable();
        c.faces.dedup();
    }
}

/// Runs a cut's end on into the cut that begins there, when that one takes all of its profile. Two
/// cuts that end on one plane, each angle rounded by itself, left a wall of 0.00004 mm between them,
/// and the chamfer of the edge there was made on the wall's foot (decision 9-p17.23).
fn lap(cuts: &mut [Candidate], d: V3, tol: f64) {
    let whole = std::f64::consts::TAU;
    let x = geom::frame(d).0;
    let y = geom::cross(d, x);
    let read = |c: &Candidate| match &c.shape {
        Shape::Revolve(r) => Some((geom::dot(r.radial, y).atan2(geom::dot(r.radial, x)), r.angle?.to_radians(), r.loops.first()?.clone())),
        _ => None,
    };
    let all: Vec<_> = cuts.iter().map(read).collect();
    let within = |a: &Loop, b: &Loop| a.segs.iter().all(|s| b.contains(s.start()) || b.boundary_distance(s.start()) <= tol);
    for (i, c) in cuts.iter_mut().enumerate() {
        let Some((m, angle, lp)) = &all[i] else { continue };
        // How far each end can run on: half of the cut it runs into.
        let room = [-1.0, 1.0].map(|way: f64| {
            all.iter().enumerate().filter_map(|(j, other)| {
                let (n, a, l) = other.as_ref()?;
                let apart = (way * (n - way * 0.5 * a - m) - 0.5 * angle + 0.5 * whole).rem_euclid(whole) - 0.5 * whole;
                (j != i && apart.abs() <= LAP && within(lp, l) && (i < j || !within(l, lp))).then_some(0.5 * a)
            }).reduce(f64::max)
        });
        let ends = room.iter().flatten().count() as f64;
        let Some(least) = room.iter().flatten().copied().reduce(f64::min) else { continue };
        // To a whole angle, where there is room for it.
        let more = |to: f64| (to - angle.to_degrees()) / ends;
        let to = (0..3).map(|k| angle.to_degrees().ceil() + f64::from(k)).find(|&to| more(to) >= 0.25);
        let by = to.map_or(least, |to| more(to).to_radians()).min(least);
        let Shape::Revolve(r) = &mut c.shape else { continue };
        r.angle = Some(profile::snap((angle + ends * by).to_degrees(), 1e-4));
        let turn = 0.5 * by * (f64::from(u8::from(room[1].is_some())) - f64::from(u8::from(room[0].is_some())));
        let middle = geom::add(geom::scale(x, (m + turn).cos()), geom::scale(y, (m + turn).sin()));
        (r.x, r.radial) = (middle, middle);
        if let Plane::Frame { x_dir, .. } = &mut r.plane {
            *x_dir = middle;
        }
    }
}

/// Leaves each face that several cuts have to the widest of them. The entry and the groove of a
/// bayonet have one floor: with it given to both, the entry and the stop at the groove's far end
/// left the groove nothing to explain, and it was not cut (the 3-Way module, decision 9-p17.10).
fn share(cuts: &mut [Candidate]) {
    let wide = |c: &Candidate| if let Shape::Revolve(r) = &c.shape { r.angle.unwrap_or(360.0) } else { 0.0 };
    let all: Vec<(f64, Vec<u32>)> = cuts.iter().map(|c| (wide(c), c.faces.clone())).collect();
    for (i, c) in cuts.iter_mut().enumerate() {
        let wider = |f: &u32| all.iter().enumerate().any(|(j, (w, faces))| j != i && faces.contains(f) && (*w > all[i].0 || *w == all[i].0 && j < i));
        let own: Vec<u32> = c.faces.iter().copied().filter(|f| !wider(f)).collect();
        // A cut with no face of its own keeps them all.
        if !own.is_empty() {
            c.faces = own;
        }
    }
}

/// The edges at one height each of floor `f`, of radius `r`, with their turn about its middle
/// direction, which comes first. Beside a blend the sharp edge is where the two faces' traces cross.
fn rims(part: &Part, f: u32, o: V3, d: V3, r: f64) -> Option<(V3, Vec<Rim>)> {
    let tol = part.tol.max(1e-3);
    let flat = |p: V3| {
        let w = geom::sub(p, o);
        geom::sub(w, geom::scale(d, geom::dot(w, d)))
    };
    let m = geom::unit(part.verts[f as usize].iter().filter_map(|p| geom::unit(flat(*p))).fold([0.0; 3], geom::add))?;
    let side = geom::cross(d, m);
    let outer = part.sharp.loops.get(f as usize)?.iter().find(|l| l.outer)?;
    let mut out: Vec<Rim> = Vec::new();
    for e in &outer.edges {
        let (Some(first), true) = (e.points.first(), e.other != u32::MAX) else { continue };
        let mut at = [r, geom::dot(geom::sub(*first, o), d)];
        if e.points.iter().any(|p| (geom::dot(geom::sub(*p, o), d) - at[1]).abs() > tol) {
            continue;
        }
        let turns = e.points.iter().map(|p| geom::dot(flat(*p), side).atan2(geom::dot(flat(*p), m)));
        let (from, to) = turns.fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| (l.min(v), h.max(v)));
        if let (true, Some(Trace::Line { p, t })) = (e.restored, rh_trace(part, e.other, o, d))
            && t[0].abs() > 1e-6
        {
            at[1] = p[1] + (r - p[0]) / t[0] * t[1];
        }
        // A rim in pieces is one.
        match out.iter_mut().find(|m| m.other == e.other && (m.at[1] - at[1]).abs() <= tol && from <= m.to + 1e-3 && m.from <= to + 1e-3) {
            Some(m) => (m.from, m.to) = (m.from.min(from), m.to.max(to)),
            None => out.push(Rim { at, from, to, other: e.other }),
        }
    }
    Some((m, out))
}

/// Where the face beside `rim` leaves the outline: the rim itself when it is on it, else on along
/// the face to its first crossing, which the face must reach. It is looked for on the side the face
/// goes on furthest, then on the other: a face can reach as far either way.
fn mouth(part: &Part, o: V3, d: V3, lp: &Loop, rim: &Rim) -> Option<P2> {
    let tol = part.tol.max(1e-3);
    if lp.boundary_distance(rim.at) <= tol {
        return Some(rim.at);
    }
    let Trace::Line { t, .. } = rh_trace(part, rim.other, o, d)? else { return None };
    let along = |q: P2| (q[0] - rim.at[0]) * t[0] + (q[1] - rim.at[1]) * t[1];
    let reach = part.verts[rim.other as usize].iter().map(|p| {
        let w = geom::sub(*p, o);
        let h = geom::dot(w, d);
        along([geom::norm(geom::sub(w, geom::scale(d, h))), h])
    });
    let (back, on) = reach.fold((0.0_f64, 0.0_f64), |(b, f), x| (b.max(-x), f.max(x)));
    let sides = if back > on { [(-1.0, back), (1.0, on)] } else { [(1.0, on), (-1.0, back)] };
    sides.into_iter().find_map(|(way, far)| crossing(lp, rim.at, [way * t[0], way * t[1]], far + tol, tol))
}

/// Where the line from `at` along `t` first crosses the loop, no further on than `far`.
fn crossing(lp: &Loop, at: P2, t: P2, far: f64, tol: f64) -> Option<P2> {
    lp.segs
        .iter()
        .filter_map(|s| {
            let Seg::Line { a, b } = s else { return None };
            let (u, w) = ([b[0] - a[0], b[1] - a[1]], [a[0] - at[0], a[1] - at[1]]);
            let det = u[0] * t[1] - u[1] * t[0];
            if det.abs() < 1e-9 {
                return None;
            }
            let s = (u[0] * w[1] - u[1] * w[0]) / det;
            let q = [at[0] + s * t[0], at[1] + s * t[1]];
            (s > tol && seg_distance(&Seg::Line { a: *a, b: *b }, q) <= tol).then_some((s, q))
        })
        .min_by(|x, y| x.0.total_cmp(&y.0))
        .and_then(|(s, q)| (s <= far).then_some(q))
}

/// The closed region between the floor from `b` to `a`, the faces beside it and the outline, by
/// the shorter way round the outline.
fn region(part: &Part, o: V3, d: V3, lp: &Loop, b: &Rim, a: &Rim) -> Option<Loop> {
    let tol = part.tol.max(1e-3);
    let (from, to) = (mouth(part, o, d, lp, a)?, mouth(part, o, d, lp, b)?);
    let ways = [lp.clone(), lp.reversed()].into_iter().filter_map(|l| {
        let segs = [vec![Seg::Line { a: to, b: b.at }, Seg::Line { a: b.at, b: a.at }, Seg::Line { a: a.at, b: from }], way(&l, from, to, tol)?].concat();
        let segs = segs.into_iter().filter(|s| (s.start()[0] - s.end()[0]).hypot(s.start()[1] - s.end()[1]) > tol).collect();
        Some(Loop { segs })
    });
    ways.filter(|l| l.area() > tol * tol).min_by(|x, y| x.area().total_cmp(&y.area()))
}

/// Along the loop from `from` to `to`, both on straight parts of it.
fn way(lp: &Loop, from: P2, to: P2, tol: f64) -> Option<Vec<Seg>> {
    let n = lp.segs.len();
    let on = |q: P2| (0..n).filter(|&i| matches!(lp.segs[i], Seg::Line { .. })).min_by(|&i, &j| seg_distance(&lp.segs[i], q).total_cmp(&seg_distance(&lp.segs[j], q))).filter(|&i| seg_distance(&lp.segs[i], q) <= tol);
    let (i, j) = (on(from)?, on(to)?);
    let ahead = |q: P2| (q[0] - lp.segs[i].start()[0]).hypot(q[1] - lp.segs[i].start()[1]);
    if i == j && ahead(to) >= ahead(from) {
        return Some(vec![Seg::Line { a: from, b: to }]);
    }
    let mut out = vec![Seg::Line { a: from, b: lp.segs[i].end() }];
    let between = if i == j { n - 1 } else { (j + n - i) % n - 1 };
    out.extend((1..=between).map(|k| lp.segs[(i + k) % n].clone()));
    out.push(Seg::Line { a: lp.segs[j].start(), b: to });
    Some(out)
}

/// The steps of a cut's middle: half a turn typed to 0.01 degrees.
const TURN_STEPS: [f64; 7] = [1.0, 0.5, 0.25, 0.1, 0.05, 0.01, 0.005];

/// The direction `m` across the axis `d` at the angle a person types, where the STL's rounding is all
/// that keeps it from that: read as 22.499967 degrees, a bayonet groove began 0.00001 mm beside the
/// plane its body is drawn on (decision 9-p17.26). A typed angle is a multiple of one of `steps`.
pub(super) fn whole_way(d: V3, m: V3, steps: &[f64]) -> V3 {
    let x = geom::frame(d).0;
    let y = geom::cross(d, x);
    let a = geom::dot(m, y).atan2(geom::dot(m, x)).to_degrees();
    let to = profile::snap_steps(a, 1e-4, steps);
    if to == a {
        return m;
    }
    let (sin, cos) = to.to_radians().sin_cos();
    geom::add(geom::scale(x, cos), geom::scale(y, sin))
}

/// `region` over the turn `(from, to)` about direction `m`: cut where the part is empty there and
/// the body `lp` is not, or, when it `adds`, joined where the part is solid and the body is not.
#[allow(clippy::too_many_arguments)]
fn turned(part: &Part, o: V3, d: V3, m: V3, lp: &Loop, region: Loop, (from, to): (f64, f64), beside: [u32; 3], adds: bool) -> Option<Candidate> {
    let tol = part.tol.max(1e-3);
    let dir = |a: f64| geom::add(geom::scale(m, a.cos()), geom::scale(geom::cross(d, m), a.sin()));
    let mid = whole_way(d, dir(0.5 * (from + to)), &TURN_STEPS);
    let q = region.region_point(&[])?;
    if lp.contains(q) == adds || part.mesh.contains(geom::add(o, geom::add(geom::scale(mid, q[0]), geom::scale(d, q[1])))) != adds {
        return None;
    }
    let rh = |p: V3| {
        let w = geom::sub(p, o);
        let h = geom::dot(w, d);
        [geom::norm(geom::sub(w, geom::scale(d, h))), h]
    };
    // Its own faces: not those the body's outline makes. Its walls: planes through the axis at its ends.
    let own = |f: u32| part.sharp.kept(f) && part.verts[f as usize].iter().any(|p| lp.boundary_distance(rh(*p)) > tol && region.boundary_distance(rh(*p)) <= tol);
    let ends = [dir(from), dir(to)];
    let wall = |g: u32| match part.surface(g) {
        Some(Surface::Plane { normal, .. }) => {
            geom::dot(*normal, d).abs() <= super::WALL_SIN
                && ends.iter().any(|e| {
                    let n = geom::cross(d, *e);
                    part.verts[g as usize].iter().all(|p| geom::dot(geom::sub(*p, o), n).abs() <= tol && geom::dot(geom::sub(*p, o), *e) > 0.0)
                })
        }
        _ => false,
    };
    // A stop's floor is its own, though all its corners are on the groove's walls.
    let mut faces: Vec<u32> = beside.into_iter().filter(|&f| own(f) || adds && f == beside[0]).collect();
    faces.extend(part.sharp.neighbours(beside[0]).into_iter().map(|(g, _)| g).filter(|&g| part.sharp.kept(g) && wall(g)));
    faces.sort_unstable();
    faces.dedup();
    Some(Candidate {
        kind: if adds { Kind::Boss } else { Kind::Pocket },
        shape: Shape::Revolve(RevolveShape {
            plane: Plane::Frame { origin: o, x_dir: mid, y_dir: d },
            x: mid,
            y: d,
            loops: vec![if region.signed_area() < 0.0 { region.reversed() } else { region }],
            origin: o,
            dir: d,
            up: true,
            angle: Some(profile::snap((to - from).to_degrees(), 0.01)),
            adds,
            radial: mid,
            branch: false,
            opening: None,
        }),
        faces,
        walls: Vec::new(),
        needs: Vec::new(),
        short: Vec::new(),
        confidence: 0.85,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cuts_direction_loses_the_stls_rounding() {
        let y = [0.0, 1.0, 0.0];
        // The direction of a golden's groove as its STL gives it: 0.000033 degrees off.
        let read = [0.9238797539985885, 0.0, -0.3826828976470045];
        let m = whole_way(y, read, &TURN_STEPS);
        let a = 22.5_f64.to_radians();
        assert!((m[0] - a.cos()).abs() < 1e-14 && m[1] == 0.0 && (m[2] + a.sin()).abs() < 1e-14, "{m:?}");
        // A direction that is really off a typed angle stays as it was read.
        let b = 22.50042_f64.to_radians();
        assert_eq!(whole_way(y, [b.cos(), 0.0, -b.sin()], &TURN_STEPS), [b.cos(), 0.0, -b.sin()]);
    }

    /// The shaft's side in steps of 3°: its radius from height 0 to 3, and from 3 to 6. A bayonet slot
    /// with its floor at radius 12: open below over 30°, then a groove over the next 60°.
    fn bayonet(i: usize) -> [f64; 2] {
        [if i < 10 { 12.0 } else { 14.0 }, if i < 30 { 12.0 } else { 14.0 }]
    }

    /// A shaft (radius 14, height 10, with a neck) whose side is cut as `radii` says at each of its 120
    /// steps, to a radius of [`RADII`].
    fn shaft(radii: fn(usize) -> [f64; 2]) -> crate::mesh::Mesh {
        shaft_with(radii, 13.0)
    }

    /// The same with radius `r13` where `radii` says 13.
    fn shaft_with(radii: fn(usize) -> [f64; 2], r13: f64) -> crate::mesh::Mesh {
        const RADII: [f64; 4] = [12.0, 12.5, 13.0, 14.0];
        let n = 120;
        let step = std::f64::consts::TAU / n as f64;
        let mut soup = crate::stl::Soup::default();
        let mut push = |t: [V3; 3], out: V3| {
            let nrm = geom::cross(geom::sub(t[1], t[0]), geom::sub(t[2], t[0]));
            if geom::norm(nrm) > 1e-9 {
                soup.triangles.push(if geom::dot(nrm, out) >= 0.0 { t } else { [t[0], t[2], t[1]] });
            }
        };
        let at = |[r, z]: P2, i: usize| {
            let r = if r == 13.0 { r13 } else { r };
            [r * (step * i as f64).cos(), r * (step * i as f64).sin(), z]
        };
        let rings = |from: f64, to: f64| RADII.windows(2).map(|w| [w[0], w[1]]).filter(move |w| w[0] >= from && w[1] <= to);
        for i in 0..n {
            let t = step * (i as f64 + 0.5);
            let (radial, up, down) = ([t.cos(), t.sin(), 0.0], [0.0, 0.0, 1.0], [0.0, 0.0, -1.0]);
            let mut quad = |a: P2, b: P2, out: V3| {
                push([at(a, i), at(b, i), at(b, i + 1)], out);
                push([at(a, i), at(b, i + 1), at(a, i + 1)], out);
            };
            let [low, high] = radii(i);
            quad([0.0, 0.0], [12.0, 0.0], down);
            quad([8.0, 10.0], [14.0, 10.0], up);
            quad([8.0, 10.0], [8.0, 16.0], radial);
            quad([0.0, 16.0], [8.0, 16.0], up);
            quad([14.0, 6.0], [14.0, 10.0], radial);
            quad([low, 0.0], [low, 3.0], radial);
            quad([high, 3.0], [high, 6.0], radial);
            rings(12.0, low).for_each(|[r, s]| quad([r, 0.0], [s, 0.0], down));
            rings(high, low).for_each(|[r, s]| quad([r, 3.0], [s, 3.0], up));
            rings(high, 14.0).for_each(|[r, s]| quad([r, 6.0], [s, 6.0], down));
        }
        for i in 0..n {
            let t = step * i as f64;
            for (band, z) in [(0, 0.0), (1, 3.0)] {
                let (was, is) = (radii((i + n - 1) % n)[band], radii(i)[band]);
                let out = geom::scale([-t.sin(), t.cos(), 0.0], if is < was { 1.0 } else { -1.0 });
                for [r, s] in rings(was.min(is), was.max(is)) {
                    push([at([r, z], i), at([s, z], i), at([s, z + 3.0], i)], out);
                    push([at([r, z], i), at([s, z + 3.0], i), at([r, z + 3.0], i)], out);
                }
            }
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    /// Each cut's turn in degrees, its profile's corners and its faces, by its turn.
    fn cuts(mesh: &crate::mesh::Mesh) -> Vec<(f64, Vec<P2>, Vec<u32>)> {
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let r = crate::assemble::Reading::new(mesh, 0.05, u64::MAX);
        let mut cuts: Vec<(f64, Vec<P2>, Vec<u32>)> = r
            .candidates
            .iter()
            .filter_map(|c| match &c.shape {
                Shape::Revolve(v) if !v.adds => v.angle.map(|a| {
                    let mut pts: Vec<P2> = v.loops[0].segs.iter().map(|s| s.start().map(|x| (x * 1e2).round() / 1e2 + 0.0)).collect();
                    pts.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
                    (a, pts, c.faces.clone())
                }),
                _ => None,
            })
            .collect();
        cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
        cuts
    }

    #[test]
    fn a_bayonets_entry_and_groove_are_a_cut_each() {
        let cuts = cuts(&shaft(bayonet));
        assert_eq!(cuts.len(), 2, "{cuts:?}");
        for ((angle, pts, faces), (want, low)) in cuts.iter().zip([(30.0, 0.0), (61.0, 3.0)]) {
            assert!((angle - want).abs() < 0.05, "{cuts:?}");
            // Drawn on out of the shaft, whose radius is 14.
            assert_eq!(pts, &vec![[12.0, low], [12.0, 6.0], [17.0, low], [17.0, 6.0]]);
            assert!(!faces.is_empty());
        }
        // Their floor and the edge above it are the groove's, the wider one.
        assert!(cuts[0].2.iter().all(|f| !cuts[1].2.contains(f)), "{cuts:?}");
    }

    #[test]
    fn a_shallower_floor_is_cut_up_to_the_groove_beside_it() {
        // The groove goes on 3° less deep, then 60° less deep still: a stop at its far end.
        let stop = |i: usize| match i {
            30 => [14.0, 12.5],
            31..=50 => [14.0, 13.0],
            _ => bayonet(i),
        };
        for r13 in [13.0, 13.0 - 1e-6, 13.0 + 1e-6] {
            // The stop's end wall goes 1 mm on to both sides of its floor: neither way may be lost.
            let cuts = cuts(&shaft_with(stop, r13));
            let turns: Vec<(f64, f64)> = cuts.iter().map(|(a, pts, _)| (a.round(), pts[0][0])).collect();
            // The stop runs on into the groove, and the groove into its entry, to a whole degree.
            assert_eq!(turns, [(30.0, 12.0), (61.0, 12.0), (64.0, 13.0)], "{cuts:?}");
        }
    }

    #[test]
    fn a_stop_in_a_groove_all_round_is_a_lug() {
        // A groove 2 mm deep all round, over 45° of it 1 mm shallower.
        let mesh = shaft(|i| [14.0, if i < 15 { 13.0 } else { 12.0 }]);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let read = crate::assemble::Reading::new(&mesh, 0.05, u64::MAX);
        let lugs: Vec<_> = read.candidates.iter().filter_map(|c| match &c.shape {
            Shape::Revolve(v) if v.adds => v.angle.map(|a| (a, v.loops[0].area(), c.faces.len())),
            _ => None,
        }).collect();
        // Its floor and both its ends; 1 deep and 3 high.
        assert!(lugs.iter().any(|(a, area, faces)| (a - 45.0).abs() < 0.05 && (area - 3.0).abs() < 1e-2 && *faces == 3), "{lugs:?}");
    }

    #[test]
    fn a_grooves_floor_one_strip_wide_is_a_cut() {
        // After the stop, the groove is as deep as before for one step of the mesh.
        let catch = |i: usize| match i {
            30..=49 => [14.0, 13.0],
            50 => [14.0, 12.0],
            _ => bayonet(i),
        };
        let cuts = cuts(&shaft(catch));
        let turns: Vec<(f64, f64)> = cuts.iter().map(|(a, pts, _)| (a.round(), pts[0][0])).collect();
        assert_eq!(turns, [(3.0, 12.0), (30.0, 12.0), (61.0, 12.0), (61.0, 13.0)], "{cuts:?}");
    }

    #[test]
    fn a_ramp_up_to_a_shallower_floor_is_a_cut_of_its_own() {
        // The groove's floor rises to the stop's over one step of the mesh.
        let mut soup = crate::stl::Soup::default();
        let stop = shaft(|i| match i {
            30 => [14.0, 12.0],
            31..=50 => [14.0, 13.0],
            _ => bayonet(i),
        });
        let turn = std::f64::consts::TAU * 31.0 / 120.0;
        for t in 0..stop.triangles.len() {
            let c = stop.corners(t).expect("a triangle").map(|p| {
                let r = p[0].hypot(p[1]);
                let here = (p[1].atan2(p[0]) - turn).abs() < 1e-6 && (3.0..=6.0).contains(&p[2]) && (11.9..12.9).contains(&r);
                if here { [13.0 * turn.cos(), 13.0 * turn.sin(), p[2]] } else { p }
            });
            if geom::norm(geom::cross(geom::sub(c[1], c[0]), geom::sub(c[2], c[0]))) > 1e-9 {
                soup.triangles.push(c);
            }
        }
        let mesh = crate::mesh::Mesh::weld(&soup, 1e-9);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let read = crate::assemble::Reading::new(&mesh, 0.05, u64::MAX);
        let ramps: Vec<_> = read.candidates.iter().filter_map(|c| match &c.shape {
            Shape::Prism(p) if !p.adds && c.faces.len() == 1 && p.frame.normal[2].abs() < 1e-6 => Some((p.outer.area(), p.taper, (p.to? - p.sketch).abs())),
            _ => None,
        }).collect();
        // 3 high and as long as the step from radius 12 to 13.
        let long = (13.0 * (turn / 31.0).cos() - 12.0).hypot(13.0 * (turn / 31.0).sin());
        assert!(ramps.iter().any(|(area, taper, deep)| (area - 3.0 * long).abs() < 1e-6 && *taper == 0.0 && (deep - 1.1).abs() < 1e-6), "{ramps:?}");
    }
}
