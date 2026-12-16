//! Revolved bases (DESIGN.md §4.4, M2): a turned part's half profile, read exactly from the faces
//! that turn all the way round an axis (`turn_faces`), revolved once.
//!
//! The axes are the lines the part's cylinders, cones and tori turn about, by their area. The
//! profile's corner rounds and square-corner chamfers are taken out, so the sketch is sharp and
//! the blends come back as Fillet and Chamfer features (decision 176). A profile that is only a
//! rectangle (a plain disc or tube) is an extrude's, not a revolve's: a designer draws a circle.

use crate::geom::{self, V3};
use crate::profile::{self, Loop, Seg};
use crate::program::{Plane, WorldPlane};
use crate::surface::Surface;

use super::trace::{Run, Trace, trace_loop};
use super::{Candidate, Frame, Kind, Part, Shape};

/// A revolve: its sketch plane (containing the axis), the profile in that plane's coordinates,
/// and the axis.
#[derive(Debug, Clone)]
pub struct RevolveShape {
    pub plane: Plane,
    /// The plane's frame: 2D points are (p·x, p·y) for a world plane, and from `origin` for a
    /// frame plane.
    pub x: V3,
    pub y: V3,
    pub loops: Vec<Loop>,
    pub origin: V3,
    pub dir: V3,
    /// The sketch's y runs along the axis (its sizes along y are lengths of the part).
    pub up: bool,
    /// A partial revolve's angle, degrees, split evenly either side of the sketch (`None`: a
    /// full turn).
    pub angle: Option<f64>,
    /// Whether it adds material (a lug) or cuts it (a slot or window).
    pub adds: bool,
    /// Where the sketch lies round the axis: the radial direction of its x.
    pub radial: V3,
}

/// The axes things turn about: (a point on the axis nearest the world origin, its direction),
/// by the area of the faces about them, largest first.
fn axes(part: &Part) -> Vec<(V3, V3, f64)> {
    let tol = part.tol.max(1e-3);
    let mut out: Vec<(V3, V3, f64)> = Vec::new();
    for (f, face) in part.model.faces.iter().enumerate() {
        let (o, d) = match &face.surface {
            Some(Surface::Cylinder { origin, axis, .. }) => (*origin, *axis),
            Some(Surface::Cone { apex, axis, .. }) => (*apex, *axis),
            Some(Surface::Torus { centre, axis, .. }) => (*centre, *axis),
            _ => continue,
        };
        // Snapped to a world axis when within a hair of one, either way round as one.
        let k = (0..3).max_by(|&a, &b| d[a].abs().total_cmp(&d[b].abs())).unwrap_or(2);
        let mut d = if d[k] < 0.0 { geom::scale(d, -1.0) } else { d };
        if d[k] > 1.0 - 1e-6 {
            d = [0.0; 3];
            d[k] = 1.0;
        }
        // The point of the axis nearest the world origin.
        // Snapped to the round numbers a designer typed, within a fifth of the tolerance (the fits
        // leave the axis a few microns off).
        let o = geom::sub(o, geom::scale(d, geom::dot(o, d))).map(|v| profile::snap(v, (0.2 * tol).min(0.01)));
        let area = part.area(f as u32);
        match out.iter_mut().find(|(p, e, _)| geom::dot(*e, d) > 1.0 - 1e-6 && geom::norm(geom::sub(*p, o)) <= tol) {
            Some(x) => x.2 += area,
            None => out.push((o, d, area)),
        }
    }
    out.sort_by(|a, b| b.2.total_cmp(&a.2));
    out
}

/// The sketch plane through the axis: a world plane where the axis is a world axis (XZ for Z,
/// XY for X and Y), else a frame plane. Its frame, the radial direction and whether it is a
/// world plane.
fn sketch_plane(o: V3, d: V3) -> (Plane, V3, V3, V3) {
    for (w, n) in [(WorldPlane::XZ, [0.0, 1.0, 0.0]), (WorldPlane::XY, [0.0, 0.0, 1.0]), (WorldPlane::YZ, [1.0, 0.0, 0.0])] {
        if geom::dot(n, d).abs() > 1e-9 {
            continue;
        }
        let (_, x, y) = w.axes();
        // The radial direction: the frame axis square to the axis.
        let ex = if geom::dot(x, d).abs() < 1e-9 { x } else { y };
        return (Plane::World { world: w, offset: crate::program::Size::Number(geom::dot(o, n)) }, x, y, ex);
    }
    let (ex, _) = geom::frame(d);
    (Plane::Frame { origin: o, x_dir: ex, y_dir: d }, ex, d, ex)
}

/// The revolve candidates.
pub fn revolves(part: &Part) -> Vec<Candidate> {
    let total: f64 = (0..part.model.faces.len() as u32).map(|f| part.area(f)).sum();
    let mut out = Vec::new();
    for (o, d, area) in axes(part).into_iter().take(3) {
        if area < 0.1 * total {
            continue;
        }
        let half = match crate::turn_faces::half_profile(part.mesh, part.model, o, d, part.tol) {
            Ok(h) => h,
            Err(e) => {
                if std::env::var("STLR_DEBUG").is_ok() {
                    eprintln!("revolve about {o:?} {d:?}: {e}");
                    for l in crate::turn_faces::explain(part.mesh, part.model, o, d, part.tol) {
                        eprintln!("  {l}");
                    }
                }
                continue;
            }
        };
        // Sharp: corner rounds and square chamfers out, for Fillet and Chamfer features, but only
        // where the round or chamfer is a blend (one the blend finder doesn't take is a face of
        // the shape, which a Fillet or Chamfer feature would not bring back: it stays drawn).
        let rh0 = |p: V3| {
            let w = geom::sub(p, o);
            let h = geom::dot(w, d);
            [geom::norm(geom::sub(w, geom::scale(d, h))), h]
        };
        let shaped: Vec<Vec<[f64; 2]>> = crate::turn_faces::full_turn_faces(part.mesh, part.model, o, d, part.tol)
            .into_iter()
            .filter(|&f| part.sharp.kept(f) && matches!(part.surface(f), Some(Surface::Cone { .. } | Surface::Torus { .. } | Surface::Sphere { .. })))
            .map(|f| part.verts[f as usize].iter().map(|p| rh0(*p)).collect())
            .collect();
        let is_shape = |corner: [f64; 2], size: f64| shaped.iter().any(|vs| vs.iter().all(|q| dist2(*q, corner).sqrt() <= 1.5 * size + 1e-3));
        let sharp: Vec<Loop> = half
            .iter()
            .map(|lp| {
                if lp.circle().is_some() {
                    return lp.clone();
                }
                let (_, rounds) = profile::remove_fillets(lp);
                let keep: Vec<[f64; 2]> = rounds.iter().filter(|x| is_shape(x.corner, x.r)).map(|x| x.corner).collect();
                let (no_rounds, _) = profile::remove_fillets_keeping(lp, &keep);
                let (_, cuts) = profile::remove_chamfers_keeping(&no_rounds, &[], 1e-3);
                let keep: Vec<[f64; 2]> = cuts.iter().filter(|x| is_shape(x.corner, x.d)).map(|x| x.corner).collect();
                profile::remove_chamfers_keeping(&no_rounds, &keep, 1e-3).0
            })
            .collect();
        // A plain disc or tube is an extrude's.
        if sharp.iter().all(|lp| lp.segs.len() <= 4) {
            continue;
        }
        // The faces it makes: those that turn all the way round and lie on the sharp profile (a
        // group whose piece the profile left out at a junction is not made by it).
        let tol = part.tol.max(1e-3);
        let rh = |p: V3| {
            let w = geom::sub(p, o);
            let h = geom::dot(w, d);
            [geom::norm(geom::sub(w, geom::scale(d, h))), h]
        };
        let on_profile = |f: u32| part.verts[f as usize].iter().all(|p| sharp.iter().any(|lp| lp.segs.iter().any(|sg| seg_distance(sg, rh(*p)) <= 2.0 * tol)));
        let faces: Vec<u32> = crate::turn_faces::full_turn_faces(part.mesh, part.model, o, d, part.tol).into_iter().filter(|&f| part.sharp.kept(f) && on_profile(f)).collect();
        if std::env::var("STLR_DEBUG").is_ok() {
            for f in crate::turn_faces::full_turn_faces(part.mesh, part.model, o, d, part.tol) {
                if part.sharp.kept(f) && !on_profile(f) {
                    let worst = part.verts[f as usize].iter().map(|p| (rh(*p), sharp.iter().flat_map(|lp| lp.segs.iter()).map(|sg| seg_distance(sg, rh(*p))).fold(f64::INFINITY, f64::min))).max_by(|a, b| a.1.total_cmp(&b.1));
                    eprintln!("revolve: face {f} off the profile, worst {worst:?}");
                }
            }
        }
        if faces.is_empty() {
            continue;
        }
        let (plane, x, y, ex) = sketch_plane(o, d);
        let world = matches!(plane, Plane::World { .. });
        let frame = Frame { normal: geom::cross(x, y), x, y };
        // (radius, height) to the plane's coordinates.
        let map = |q: [f64; 2]| -> [f64; 2] {
            let p = geom::add(o, geom::add(geom::scale(ex, q[0]), geom::scale(d, q[1])));
            if world { frame.to2(p) } else { [geom::dot(geom::sub(p, o), x), geom::dot(geom::sub(p, o), y)] }
        };
        let loops: Vec<Loop> = sharp.iter().map(|lp| mapped(lp, &map)).collect();
        let up = geom::dot(y, d).abs() > 0.9;
        out.push(Candidate {
            kind: Kind::Revolve,
            shape: Shape::Revolve(RevolveShape { plane, x, y, loops, origin: o, dir: d, up, angle: None, adds: true, radial: ex }),
            faces: faces.clone(),
            walls: Vec::new(),
            needs: Vec::new(),
            short: Vec::new(),
            confidence: 0.9,
        });
        // Partial faces are those that don't turn all the way round, whether or not the profile
        // makes the full ones.
        let turning = crate::turn_faces::full_turn_faces(part.mesh, part.model, o, d, part.tol);
        out.extend(partials(part, o, d, &turning));
    }
    out.extend(bends(part));
    out
}

/// A bend's ring: its major radius and its centre's height along the axis.
type Ring = (f64, f64);

/// Bends (T3 part 5, decision 239): about each axis whose faces are mostly tori that don't turn
/// all the way round, and that is no near-parallel of an axis that turns mostly cylinders and cones, the tori of one centre and one major radius are a ring revolved part of a
/// turn: each minor radius is a circle of the ring's sketch (a tube's outside and bore), and the
/// span is the angle the tori cover. The sketch is at the middle of the span, the revolve split
/// evenly either side of it, as partial revolves are here.
fn bends(part: &Part) -> Vec<Candidate> {
    let tol = part.tol.max(1e-3);
    let mut out = Vec::new();
    let found = crate::axes::axes(part.model, part.tol);
    // The axes turned bodies turn about: mostly cylinders and cones.
    let turned: Vec<V3> = found.iter().filter(|a| a.torus_area < 0.5 * a.area).map(|a| a.dir).collect();
    for axis in found.iter().cloned() {
        // Tori about an axis near a turned body's own (within about 25 degrees) are its threads
        // or rounds, not a bend: the golden gland nut's thread fits tori about a tilted axis.
        if axis.torus_area < 0.5 * axis.area || turned.iter().any(|t| geom::dot(*t, axis.dir).abs() > 0.9) {
            continue;
        }
        let (o, d) = (axis.origin, axis.dir);
        let full = crate::turn_faces::full_turn_faces(part.mesh, part.model, o, d, part.tol);
        // The tori about this axis that don't turn all the way round, by (major radius, height).
        let mut rings: Vec<(Ring, Vec<(u32, f64)>)> = Vec::new();
        for &f in &axis.faces {
            let Some(Surface::Torus { centre, major, minor, .. }) = part.surface(f) else { continue };
            // A bend's bore can read as a concave round (the golden elbow's does): it is taken
            // here whether the sharp model keeps it or not, and a blend a chosen feature takes is
            // left out of the blends.
            if full.contains(&f) {
                continue;
            }
            let h = geom::dot(geom::sub(*centre, o), d);
            match rings.iter_mut().find(|((r, hh), _)| (r - major).abs() <= tol && (hh - h).abs() <= tol) {
                Some((_, v)) => v.push((f, *minor)),
                None => rings.push(((*major, h), vec![(f, *minor)])),
            }
        }
        for ((major, h), tori) in rings {
            // Each minor radius once: a circle of the ring.
            let mut minors: Vec<f64> = tori.iter().map(|t| t.1).collect();
            minors.sort_by(f64::total_cmp);
            minors.dedup_by(|a, b| (*a - *b).abs() <= tol);
            if minors.iter().any(|&r| r >= major) {
                continue;
            }
            // The span: the turn the tori's vertices cover, past the widest gap between them.
            let (ex, _) = geom::frame(d);
            let ey = geom::cross(d, ex);
            let faces: Vec<u32> = tori.iter().map(|t| t.0).collect();
            let mut angles: Vec<f64> = faces
                .iter()
                .flat_map(|&f| part.verts[f as usize].iter())
                .map(|p| {
                    let w = geom::sub(*p, o);
                    geom::dot(w, ey).atan2(geom::dot(w, ex)).rem_euclid(std::f64::consts::TAU)
                })
                .collect();
            angles.sort_by(f64::total_cmp);
            let n = angles.len();
            if n < 3 {
                continue;
            }
            let gap = |k: usize| (angles[(k + 1) % n] - angles[k]).rem_euclid(std::f64::consts::TAU);
            let widest = (0..n).max_by(|&a, &b| gap(a).total_cmp(&gap(b))).unwrap_or(0);
            let span = std::f64::consts::TAU - gap(widest);
            if span < 1e-2 || gap(widest) < 1e-2 {
                continue;
            }
            // Snapped to the degrees a designer types.
            let span_deg = profile::snap(span.to_degrees(), 0.01);
            let start = angles[(widest + 1) % n];
            let mid_angle = start + 0.5 * span;
            let mid = geom::add(geom::scale(ex, mid_angle.cos()), geom::scale(ey, mid_angle.sin()));
            let loops: Vec<Loop> = minors.iter().map(|&r| Loop { segs: vec![Seg::Circle { c: [major, h], r }] }).collect();
            // Only a ring with material in it: the middle between its circles, at the middle of
            // the span.
            let between = if minors.len() >= 2 { 0.5 * (minors[0] + minors[1]) } else { 0.5 * minors[0] };
            let q = geom::add(o, geom::add(geom::scale(mid, major + between), geom::scale(d, h)));
            if std::env::var("STLR_DEBUG").is_ok() {
                eprintln!("bend ring R {major:.3} h {h:.3} minors {minors:?} span {:.2} material {}", span.to_degrees(), part.mesh.contains(q));
            }
            if !part.mesh.contains(q) {
                continue;
            }
            out.push(Candidate {
                kind: Kind::Revolve,
                shape: Shape::Revolve(RevolveShape {
                    plane: Plane::Frame { origin: o, x_dir: mid, y_dir: d },
                    x: mid,
                    y: d,
                    loops,
                    origin: o,
                    dir: d,
                    up: true,
                    angle: Some(span_deg),
                    adds: true,
                    radial: mid,
                }),
                faces,
                walls: Vec::new(),
                needs: Vec::new(),
                short: Vec::new(),
                confidence: 0.85,
            });
        }
    }
    out
}

/// A face's trace in (radius, height) about the axis through `o` along `d`, when it turns about
/// it: a plane square to the axis, a coaxial cylinder or cone, a torus round the axis or a
/// sphere centred on it.
fn rh_trace(part: &Part, f: u32, o: V3, d: V3) -> Option<Trace> {
    let tol = part.tol.max(1e-3);
    let rh = |p: V3| {
        let w = geom::sub(p, o);
        let h = geom::dot(w, d);
        [geom::norm(geom::sub(w, geom::scale(d, h))), h]
    };
    let parallel = |a: V3| geom::norm(geom::cross(a, d)) <= 1e-3;
    match part.surface(f)? {
        Surface::Plane { point, normal } if parallel(*normal) => Some(Trace::Line { p: [0.0, rh(*point)[1]], t: [1.0, 0.0] }),
        Surface::Cylinder { origin, axis, radius } if parallel(*axis) && rh(*origin)[0] <= tol => Some(Trace::Line { p: [*radius, 0.0], t: [0.0, 1.0] }),
        Surface::Cone { apex, axis, half_angle } if parallel(*axis) && rh(*apex)[0] <= tol => {
            let ha = rh(*apex)[1];
            let below = part.verts[f as usize].iter().map(|p| rh(*p)[1] - ha).sum::<f64>() < 0.0;
            Some(Trace::Line { p: [0.0, ha], t: [half_angle.sin(), if below { -half_angle.cos() } else { half_angle.cos() }] })
        }
        Surface::Torus { centre, axis, major, minor } if parallel(*axis) && rh(*centre)[0] <= tol => Some(Trace::Circle { c: [*major, rh(*centre)[1]], r: *minor }),
        Surface::Sphere { centre, radius } if rh(*centre)[0] <= tol => Some(Trace::Circle { c: [0.0, rh(*centre)[1]], r: *radius }),
        // A small face fitted a hair off the axis (a cone tilted 0.4°): its vertices, on one line
        // in (radius, height), are the trace.
        _ => {
            let pts: Vec<[f64; 2]> = part.verts[f as usize].iter().map(|p| rh(*p)).collect();
            let (a, b) = pts.iter().flat_map(|p| pts.iter().map(move |q| (*p, *q))).max_by(|x, y| dist2(x.0, x.1).total_cmp(&dist2(y.0, y.1)))?;
            let l = dist2(a, b).sqrt();
            if l < 10.0 * tol {
                return None;
            }
            let t = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
            pts.iter().all(|q| ((q[0] - a[0]) * t[1] - (q[1] - a[1]) * t[0]).abs() <= tol).then_some(Trace::Line { p: a, t })
        }
    }
}

/// How far `q` is from a profile curve (an arc as its whole circle, near enough for a check).
fn seg_distance(s: &Seg, q: [f64; 2]) -> f64 {
    match s {
        Seg::Line { a, b } => {
            let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
            let l2 = dx * dx + dy * dy;
            let t = if l2 > 0.0 { (((q[0] - a[0]) * dx + (q[1] - a[1]) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
            dist2(q, [a[0] + t * dx, a[1] + t * dy]).sqrt()
        }
        Seg::Arc { c, r, .. } | Seg::Circle { c, r } => (dist2(q, *c).sqrt() - r).abs(),
    }
}

fn dist2(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)
}

/// Partial revolves about the axis (M2): lugs, slots and windows. Each is bounded round the axis
/// by two planes through it, its sides, with coaxial faces between that don't turn all the way
/// round. Its profile is a side's outline, each run traced exactly in (radius, height) from the
/// face beside it; its angle is the span between the sides; it adds material when its sides
/// face away from the span (a lug), and cuts when they face into it (a slot's walls).
fn partials(part: &Part, o: V3, d: V3, full: &[u32]) -> Vec<Candidate> {
    let tol = part.tol.max(1e-3);
    let n = part.model.faces.len() as u32;
    let radial_of = |p: V3| {
        let w = geom::sub(p, o);
        geom::unit(geom::sub(w, geom::scale(d, geom::dot(w, d))))
    };
    // Sides: planes through the axis.
    let side = |f: u32| match part.surface(f) {
        Some(Surface::Plane { point, normal }) => geom::dot(*normal, d).abs() <= super::WALL_SIN && geom::dot(geom::sub(*point, o), *normal).abs() <= tol,
        _ => false,
    };
    let partial = |f: u32| !full.contains(&f) && rh_trace(part, f, o, d).is_some();
    let member = |f: u32| part.sharp.kept(f) && (side(f) || partial(f));
    // Connected groups of sides and partial faces.
    let mut seen = vec![false; n as usize];
    let mut out = Vec::new();
    for start in 0..n {
        if seen[start as usize] || !member(start) {
            continue;
        }
        let mut group = vec![start];
        seen[start as usize] = true;
        let mut k = 0;
        while let Some(&f) = group.get(k) {
            k += 1;
            for (g, _) in part.sharp.neighbours(f) {
                if (g as usize) < seen.len() && !seen[g as usize] && member(g) {
                    seen[g as usize] = true;
                    group.push(g);
                }
            }
        }
        let sides: Vec<u32> = group.iter().copied().filter(|&f| side(f)).collect();
        let between: Vec<u32> = group.iter().copied().filter(|&f| !side(f)).collect();
        if sides.len() != 2 || between.is_empty() {
            continue;
        }
        // Round the axis: the middle of the faces between, and each side's direction.
        let mut sum = [0.0; 3];
        for &f in &between {
            for p in &part.verts[f as usize] {
                if let Some(u) = radial_of(*p) {
                    sum = geom::add(sum, u);
                }
            }
        }
        let Some(m) = geom::unit(sum) else { continue };
        let (Some(c1), Some(c2)) = (super::extrude::inside_point(part, sides[0]), super::extrude::inside_point(part, sides[1])) else { continue };
        let (Some(r1), Some(r2)) = (radial_of(c1), radial_of(c2)) else { continue };
        // The span: the angle from one side to the other through the middle.
        let ang = |u: V3| geom::dot(geom::cross(m, u), d).atan2(geom::dot(m, u));
        let (a1, a2) = (ang(r1), ang(r2));
        if a1 * a2 >= 0.0 {
            continue;
        }
        let span = (a1 - a2).abs();
        if span < 1e-3 || span > std::f64::consts::TAU - 1e-3 {
            continue;
        }
        // The middle of the span (the sides may not be even about the faces' middle).
        let mid_angle = 0.5 * (a1 + a2);
        let perp = geom::cross(d, m);
        let mid = geom::add(geom::scale(m, mid_angle.cos()), geom::scale(perp, mid_angle.sin()));
        // The profile: the first side's outline in (radius, height).
        let Some(loops) = part.sharp.loops.get(sides[0] as usize) else { continue };
        let Some(outer) = loops.iter().find(|l| l.outer) else { continue };
        let rh = |p: V3| {
            let w = geom::sub(p, o);
            let h = geom::dot(w, d);
            [geom::norm(geom::sub(w, geom::scale(d, h))), h]
        };
        let mut runs = Vec::new();
        let mut ok = true;
        for e in &outer.edges {
            let Some(trace) = (e.other != u32::MAX).then(|| rh_trace(part, e.other, o, d)).flatten() else {
                ok = false;
                break;
            };
            runs.push(Run { trace, points: e.points.iter().map(|p| rh(*p)).collect(), own: !e.restored, push: 0.0 });
        }
        if !ok {
            continue;
        }
        let Some(profile) = trace_loop(&runs, tol, (0.25 * part.size).max(10.0 * tol)) else { continue };
        // Adds when the part has material just inside the span, at a point of the profile; cuts
        // when that is empty (a slot's or a window's walls).
        let Some(q) = profile.region_point(&[]) else { continue };
        let step = (0.25 * span).min(0.05);
        let toward = if a1 < 0.0 { step } else { -step };
        let into = geom::add(geom::scale(r1, toward.cos()), geom::scale(geom::cross(d, r1), toward.sin()));
        let adds = part.mesh.contains(geom::add(o, geom::add(geom::scale(into, q[0]), geom::scale(d, q[1]))));
        if std::env::var("STLR_DEBUG").is_ok() {
            eprintln!("partial sides {sides:?} between {between:?} span {:.2} adds {adds} q {q:?} a1 {a1:.3} a2 {a2:.3} r1 {r1:?} loop {:?}", span.to_degrees(), profile.segs.iter().map(|x| x.start()).collect::<Vec<_>>());
        }
        let profile = if profile.signed_area() < 0.0 { profile.reversed() } else { profile };
        out.push(Candidate {
            kind: if adds { Kind::Boss } else { Kind::Pocket },
            shape: Shape::Revolve(RevolveShape {
                plane: Plane::Frame { origin: o, x_dir: mid, y_dir: d },
                x: mid,
                y: d,
                loops: vec![profile],
                origin: o,
                dir: d,
                up: true,
                angle: Some(span.to_degrees()),
                adds,
                radial: mid,
            }),
            faces: group,
            walls: Vec::new(),
            needs: Vec::new(),
            short: Vec::new(),
            confidence: 0.85,
        });
    }
    out
}

/// `lp` through `map` (a rigid map: arcs keep their radius; a mirror flips their sense).
fn mapped(lp: &Loop, map: &dyn Fn([f64; 2]) -> [f64; 2]) -> Loop {
    // Whether the map mirrors: the sense of the unit square's corners.
    let (o, u, v) = (map([0.0, 0.0]), map([1.0, 0.0]), map([0.0, 1.0]));
    let mirrors = (u[0] - o[0]) * (v[1] - o[1]) - (u[1] - o[1]) * (v[0] - o[0]) < 0.0;
    let round = |q: [f64; 2]| q.map(|x| (x * 1e9).round() / 1e9 + 0.0);
    Loop {
        segs: lp
            .segs
            .iter()
            .map(|s| match s {
                Seg::Line { a, b } => Seg::Line { a: round(map(*a)), b: round(map(*b)) },
                Seg::Arc { c, r, a, b, ccw } => Seg::Arc { c: round(map(*c)), r: *r, a: round(map(*a)), b: round(map(*b)), ccw: *ccw != mirrors },
                Seg::Circle { c, r } => Seg::Circle { c: round(map(*c)), r: *r },
            })
            .collect(),
    }
}
