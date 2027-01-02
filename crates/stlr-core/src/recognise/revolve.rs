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
    /// A revolved branch, closed at its root (decision 236): it joins a tree, never starts one.
    pub branch: bool,
    /// A solid branch's end cap, by a point on it: the shell opens it, so the bore comes back.
    pub opening: Option<V3>,
}

/// The axes things turn about: (a point on the axis nearest the world origin, its direction),
/// by the area of the faces about them, largest first.
pub(super) fn axes(part: &Part) -> Vec<(V3, V3, f64)> {
    let tol = part.tol.max(1e-3);
    let mut out: Vec<(V3, V3, f64)> = Vec::new();
    let own = part.model.faces.iter().enumerate().filter_map(|(f, face)| match &face.surface {
        Some(Surface::Cylinder { origin, axis, .. }) => Some((f, *origin, *axis)),
        Some(Surface::Cone { apex, axis, .. }) => Some((f, *apex, *axis)),
        Some(Surface::Torus { centre, axis, .. }) => Some((f, *centre, *axis)),
        _ => None,
    });
    for (f, o, d) in own.chain(ball_axes(part)) {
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

/// The axes of the balls: through the centre, square to a flat that cuts the ball. A ball has none of
/// its own, and a whole one that is all there is stands upright (decision 606-p2.1).
fn ball_axes(part: &Part) -> Vec<(usize, V3, V3)> {
    let mut out: Vec<(usize, V3, V3)> = Vec::new();
    for (f, face) in part.model.faces.iter().enumerate() {
        let Some(Surface::Sphere { centre, .. }) = &face.surface else { continue };
        if part.model.faces.len() == 1 {
            out.push((f, *centre, [0.0, 0.0, 1.0]));
        }
        let first = out.len();
        for e in part.model.loops[f].iter().flat_map(|l| &l.edges).filter(|e| e.other != u32::MAX) {
            let Some(Surface::Plane { normal, .. }) = part.surface(e.other) else { continue };
            if !out[first..].iter().any(|(_, _, d)| geom::dot(*d, *normal).abs() > 1.0 - 1e-6) {
                out.push((f, *centre, *normal));
            }
        }
    }
    out
}

/// The sketch plane through the axis: a world plane where the axis is a world axis (XZ for Z,
/// XY for X and Y), else a frame plane. Its frame, the radial direction and whether it is a
/// world plane.
pub(super) fn sketch_plane(o: V3, d: V3) -> (Plane, V3, V3, V3) {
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
    // The axes a whole revolve turns about: a branch stands on one of them.
    let mut bases: Vec<(V3, V3)> = Vec::new();
    for (o, d, area) in axes(part).into_iter().take(MAX_AXES) {
        if area < 0.1 * total {
            continue;
        }
        let (half, alternatives) = match crate::turn_faces::half_profile_and_alternatives(part.mesh, part.model, o, d, part.tol) {
            Ok(h) => h,
            Err(e) => {
                if std::env::var("STLR_DEBUG").is_ok() {
                    eprintln!("revolve about {o:?} {d:?}: {e}");
                    for l in crate::turn_faces::explain(part.mesh, part.model, o, d, part.tol) {
                        eprintln!("  {l}");
                    }
                }
                // Lugs and slots turn about it all the same (decision 9-p8d.1): a swept elbow's
                // socket has walls all round, but no closed profile, as its bend goes on.
                let turning = crate::turn_faces::full_turn_faces(part.mesh, part.model, o, d, part.tol);
                if !turning.is_empty() {
                    out.extend(partials(part, o, d, &turning));
                }
                if let Some(c) = super::spun::spun(part, o, d) {
                    out.push(c);
                    bases.push((o, d));
                }
                continue;
            }
        };
        // A curve read in clean pieces is a run of arcs that hardly turn from one to the next.
        let curved = half.iter().any(super::drawn::follows_curve);
        let Some(c) = curved.then(|| super::spun::spun(part, o, d)).flatten().or_else(|| revolve_of(part, o, d, &half)) else { continue };
        out.push(c);
        bases.push((o, d));
        // Partial faces are those that don't turn all the way round, whether or not the profile
        // makes the full ones.
        let turning = crate::turn_faces::full_turn_faces(part.mesh, part.model, o, d, part.tol);
        out.extend(partials(part, o, d, &turning));
        out.extend(alternatives.iter().flat_map(|alt| spans_of(part, o, d, alt)));
        let cuts = super::turn_steps::floor_cuts(part, o, d, &half, &out);
        out.extend(cuts);
    }
    out.extend(branch_revolves(part, &bases));
    out.extend(standing_revolves(part, &bases));
    out.extend(bends(part));
    out.extend(super::slanted::slanted(part));
    out
}

/// A bend's ring: its major radius and its centre's height along the axis.
type Ring = (f64, f64);

/// Bends (T3 part 5, decision 239): about each axis whose faces are mostly tori that don't turn
/// all the way round, and that is no near-parallel of an axis that turns mostly cylinders and
/// cones, the tori of one centre and one major radius are a ring revolved part of a turn: each minor radius is a circle of the ring's sketch (a tube's outside and bore), and the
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
                    branch: false,
                    opening: None,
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

/// The torus face `f`, a whole ring, as a circle turned round its axis. It joins once `carried` are
/// there: alone it would touch nothing.
pub(super) fn ring(part: &Part, f: u32, carried: Vec<u32>) -> Option<Candidate> {
    let Surface::Torus { centre, axis, major, minor } = *part.surface(f)? else { return None };
    if minor >= major {
        return None;
    }
    let (o, d, _) = axes(part).into_iter().find(|(p, e, _)| {
        let w = geom::sub(centre, *p);
        geom::dot(*e, axis).abs() >= super::CAP_COS && geom::norm(geom::sub(w, geom::scale(*e, geom::dot(w, *e)))) <= part.tol
    })?;
    let (plane, x, y, ex) = sketch_plane(o, d);
    let world = matches!(plane, Plane::World { .. });
    let at = geom::add(o, geom::add(geom::scale(ex, major), geom::scale(d, geom::dot(geom::sub(centre, o), d))));
    let c = if world { [geom::dot(at, x), geom::dot(at, y)] } else { [geom::dot(geom::sub(at, o), x), geom::dot(geom::sub(at, o), y)] };
    let c = c.map(|v| profile::snap(v, 0.2 * part.tol));
    Some(Candidate {
        kind: Kind::Revolve,
        shape: Shape::Revolve(RevolveShape { plane, x, y, loops: vec![Loop { segs: vec![Seg::Circle { c, r: minor }] }], origin: o, dir: d, up: geom::dot(y, d).abs() > 0.9, angle: None, adds: true, radial: ex, branch: true, opening: None }),
        faces: vec![f],
        walls: Vec::new(),
        needs: carried,
        short: Vec::new(),
        confidence: 0.9,
    })
}

/// Axes more than about 25 degrees from the base's are a branch's, not along it (as in assembly).
const BRANCH_COS: f64 = 0.9;

/// Revolved branches (T3 part 4d, decision 236). About each axis more than about 25 degrees from
/// a base's (an axis a whole revolve turns about, `bases`), the branch's profile is closed at the
/// root: where the axis passes nearest the base's axis, as a designer starts a branch from the
/// middle of the part. It is proposed as it is (a tube where it has a bore), and solid, its bore
/// left to a shell open at its end (as decision 234 reads the base).
fn branch_revolves(part: &Part, bases: &[(V3, V3)]) -> Vec<Candidate> {
    let mut out = Vec::new();
    for (o, d, _) in axes(part).into_iter().take(8) {
        let Some(&(o0, d0)) = bases.iter().find(|(_, d0)| geom::dot(d, *d0).abs() < BRANCH_COS) else { continue };
        let b = geom::dot(d, d0);
        // The height along this axis nearest the base's axis.
        let w = geom::sub(o, o0);
        let root = (b * geom::dot(w, d0) - geom::dot(w, d)) / (1.0 - b * b);
        let half = match crate::turn_faces::branch_profile(part.mesh, part.model, o, d, part.tol, root) {
            Ok(h) => h,
            Err(e) => {
                if std::env::var("STLR_DEBUG").is_ok() {
                    eprintln!("branch revolve about {o:?} {d:?} from {root:.3}: {e}");
                }
                continue;
            }
        };
        let solid = solid_branch(&half, root);
        // Where the solid reading's end cap is, in the world: the shell opens it.
        let (ex, _) = geom::frame(d);
        let opening = solid.as_ref().map(|(_, q)| geom::add(o, geom::add(geom::scale(ex, q[0]), geom::scale(d, q[1]))));
        if std::env::var("STLR_DEBUG").is_ok() {
            eprintln!("branch revolve about {o:?} {d:?} from {root:.3}: {} pieces, solid reading {}", half.iter().map(|l| l.segs.len()).sum::<usize>(), solid.is_some());
        }
        let tube = revolve_of(part, o, d, &half).map(|c| (c, None));
        // The grooves round it are cut after the shell (decision 9-p2e.1): drawn in the solid, the
        // shell's inside bulged in behind each.
        let solid = solid.and_then(|(lp, _)| {
            let (plain, grooves) = without_grooves(&lp);
            out.extend(grooves.iter().filter_map(|g| groove_cut(part, o, d, g)));
            revolve_shape(part, o, d, &[plain], !grooves.is_empty())
        }).map(|c| (c, opening));
        for (mut c, opening) in tube.into_iter().chain(solid) {
            if let Shape::Revolve(r) = &mut c.shape {
                r.branch = true;
                r.opening = opening;
            }
            out.push(c);
        }
    }
    out
}

/// Turned pieces standing on a flat face (decision 9-p2c.1): a hose barb on a hex flange. About
/// each axis no whole revolve turns about, the faces beyond a flat face square to it, closed
/// across the root where they stand. It joins the part, once something explains that face.
fn standing_revolves(part: &Part, bases: &[(V3, V3)]) -> Vec<Candidate> {
    let mut out: Vec<Candidate> = Vec::new();
    for (o, d, _) in axes(part).into_iter().take(3) {
        if bases.iter().any(|(_, b)| geom::dot(d, *b).abs() >= super::CAP_COS) {
            continue;
        }
        for g in (0..part.model.faces.len() as u32).filter(|&g| part.sharp.kept(g)) {
            let Some(side) = part.cap_side(g, d) else { continue };
            // Something stands on it round the axis: a concave run of its boundary. Or it is the
            // end of a piece behind it that carries on a swept tube (decision 9-p8e.1): a spigot
            // whose bore is narrower than the tube's shows a ring of its end inside the tube.
            let tube = carries_on(part, g, o, d);
            let behind = tube.is_some();
            if !behind && !part.sharp.neighbours(g).iter().any(|(_, k)| *k == crate::faces::EdgeKind::Concave) {
                continue;
            }
            let up = geom::scale(d, if behind { -side } else { side });
            let root = part.level(g, up) - geom::dot(o, up);
            let half = match crate::turn_faces::standing_profile(part.mesh, part.model, o, up, part.tol, root) {
                Ok(h) => h,
                Err(e) => {
                    if std::env::var("STLR_DEBUG").is_ok() {
                        eprintln!("standing revolve on face {g} about {o:?} {up:?} from {root:.3}: {e}");
                    }
                    continue;
                }
            };
            // Square steps are bosses and holes, as a designer draws a screw boss (golden
            // enclosure-lid's came back as revolves): only what they can't make is turned.
            let square = |s: &Seg| matches!(s, Seg::Line { a, b } if (a[0] - b[0]).abs() <= 1e-3 || (a[1] - b[1]).abs() <= 1e-3);
            // So is a drafted post: its one wall leans, from its foot up, no more than a taper's does
            // (decision 436-p4.1).
            let drafted = |s: &Seg| {
                let (a, b) = (s.start(), s.end());
                let lean = ((a[0] - b[0]) / (a[1] - b[1])).abs();
                matches!(s, Seg::Line { .. }) && lean <= 15f64.to_radians().tan() && [a, b].iter().any(|p| (p[1] - root).abs() <= 1e-3)
            };
            let slopes: Vec<&Seg> = half.iter().flat_map(|l| &l.segs).filter(|s| !square(s)).collect();
            if slopes.is_empty() || !behind && matches!(slopes[..], [s] if drafted(s)) {
                continue;
            }
            // Solid where it has a straight bore: the hole through it is a feature of its own, and
            // so is the hole's counterbore (decision 235-p5.1).
            // A piece that carries on a tube is drawn with its bore, as the tube is.
            let half = if behind { half } else { solid_branch(&half, root).map_or(half, |(lp, _)| vec![without_counterbore(&lp, root)]) };
            let Some(mut c) = revolve_of(part, o, up, &half) else { continue };
            // The face it stands on is another's. A piece that carries on a tube stands on no face:
            // the ring is its own end, and it needs the tube.
            if !behind {
                // Nor is one below it, such as the other cap of a ball that comes out on two sides
                // (decision 606-p2.1).
                let beyond = |f: u32| part.verts[f as usize].iter().all(|p| geom::dot(geom::sub(*p, o), up) >= root - part.tol.max(1e-3));
                c.faces.retain(|&f| f != g && beyond(f));
            } else if !c.faces.contains(&g) {
                c.faces.push(g);
            }
            if c.faces.is_empty() || out.iter().any(|x| x.faces == c.faces) {
                continue;
            }
            c.needs = vec![tube.unwrap_or(g)];
            if let Shape::Revolve(r) = &mut c.shape {
                r.branch = true;
            }
            out.push(c);
        }
    }
    out
}

/// The bend whose end is flat face `g`, a ring square to the axis through `o` along `d`: the torus a
/// run of its boundary is on, whose tube the axis leaves there.
fn carries_on(part: &Part, g: u32, o: V3, d: V3) -> Option<u32> {
    part.sharp.neighbours(g).iter().map(|(t, _)| *t).find(|t| match part.surface(*t) {
        Some(Surface::Torus { centre, axis, major, .. }) => {
            // The tube's middle where the axis meets the torus's plane, square to the torus's axis.
            let w = geom::sub(geom::add(o, geom::scale(d, geom::dot(geom::sub(*centre, o), d))), *centre);
            geom::dot(*axis, d).abs() <= super::WALL_SIN && (geom::norm(w) - major).abs() <= part.tol
        }
        _ => false,
    })
}

/// A tube branch's profile made solid: its bore (a wall at the smaller radius at the root) taken
/// out, and the end cap the bore meets carried on to the axis; with the middle of the cap as it
/// was, in (radius, height), where the shell opens it. `None` unless the profile is one loop with
/// a straight bore ending in a straight cap.
fn solid_branch(half: &[Loop], root: f64) -> Option<(Loop, [f64; 2])> {
    let [lp] = half else { return None };
    // The profile's corners are fitted: a few microns apart.
    const EPS: f64 = 1e-3;
    let near = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).hypot(p[1] - q[1]) <= EPS;
    let at_root = |p: [f64; 2]| (p[1] - root).abs() <= EPS && p[0] > EPS;
    // The line across the root, from the bore's foot to the outer wall's.
    let (inner, outer) = lp.segs.iter().find_map(|s| match s {
        Seg::Line { a, b } if at_root(*a) && at_root(*b) => Some(if a[0] < b[0] { (*a, *b) } else { (*b, *a) }),
        _ => None,
    })?;
    // Walk from the outer wall's foot, away from the root.
    let n = lp.segs.len();
    let (lp, k) = match (0..n).find(|&k| near(lp.segs[k].start(), outer) && !near(lp.segs[k].end(), inner)) {
        Some(k) => (lp.clone(), k),
        None => {
            let r = lp.reversed();
            let k = (0..n).find(|&k| near(r.segs[k].start(), outer) && !near(r.segs[k].end(), inner))?;
            (r, k)
        }
    };
    let mut segs = Vec::new();
    for j in 0..n {
        let s = &lp.segs[(k + j) % n];
        // The bore: straight down to its foot at the root.
        if near(s.end(), inner) {
            let top = s.start();
            let Seg::Line { a, .. } = s else { return None };
            if (a[0] - inner[0]).abs() > EPS {
                return None;
            }
            // The cap before it, carried on to the axis.
            let Some(Seg::Line { a: cap, b }) = segs.pop() else { return None };
            if !near(b, top) || (cap[1] - top[1]).abs() > EPS {
                return None;
            }
            segs.push(Seg::Line { a: cap, b: [0.0, top[1]] });
            segs.push(Seg::Line { a: [0.0, top[1]], b: [0.0, root] });
            segs.push(Seg::Line { a: [0.0, root], b: outer });
            let solid = Loop { segs };
            let mid = [0.5 * (cap[0] + top[0]), top[1]];
            return Some((if solid.signed_area() < 0.0 { solid.reversed() } else { solid }, mid));
        }
        segs.push(s.clone());
    }
    None
}

/// A solid piece's profile ([`solid_branch`]) without the counterbore in its free end: a flat floor
/// from the axis out to a wall straight along it, which ends in the flat end. The end is carried on
/// to the axis. A hole starts on that end, and has no face to start on where the piece leaves its
/// counterbore empty (decision 235-p5.1).
fn without_counterbore(lp: &Loop, root: f64) -> Loop {
    const EPS: f64 = 1e-3;
    let near = |p: [f64; 2], q: [f64; 2]| (p[0] - q[0]).hypot(p[1] - q[1]) <= EPS;
    let n = lp.segs.len();
    for lp in [lp.clone(), lp.reversed()] {
        // The end, the wall, the floor and the axis, one after the other.
        for k in 0..n {
            let at = |j: usize| &lp.segs[(k + j) % n];
            let (Seg::Line { a: end, b: rim }, Seg::Line { a: mouth, b: foot }, Seg::Line { a: floor, b: middle }, Seg::Line { a: _, b: last }) = (at(0), at(1), at(2), at(3)) else { continue };
            let flat = |p: &[f64; 2], q: &[f64; 2]| (p[1] - q[1]).abs() <= EPS && p[0] > q[0] + EPS;
            let drilled = near(*rim, *mouth) && near(*foot, *floor) && (mouth[0] - foot[0]).abs() <= EPS && flat(end, rim) && flat(floor, middle);
            if n < 6 || !drilled || middle[0].abs() > EPS || !near(*last, [0.0, root]) || (rim[1] - root).abs() <= (foot[1] - root).abs() {
                continue;
            }
            let mut segs = vec![Seg::Line { a: *end, b: [0.0, end[1]] }, Seg::Line { a: [0.0, end[1]], b: *last }];
            segs.extend((4..n).map(|j| at(j).clone()));
            let solid = Loop { segs };
            return if solid.signed_area() < 0.0 { solid.reversed() } else { solid };
        }
    }
    lp.clone()
}

/// A half profile without the square grooves in its outer walls, and each groove's section: its
/// floor's radius, the wall's and its two heights. A groove is a line in across the axis, its floor
/// along it, and a line out again to the wall it left.
fn without_grooves(lp: &Loop) -> (Loop, Vec<[f64; 4]>) {
    const EPS: f64 = 1e-3;
    let across = |s: &Seg| matches!(s, Seg::Line { a, b } if (a[1] - b[1]).abs() <= EPS && (a[0] - b[0]).abs() > EPS);
    let along = |s: &Seg| matches!(s, Seg::Line { a, b } if (a[0] - b[0]).abs() <= EPS && (a[1] - b[1]).abs() > EPS);
    let mut segs = lp.segs.clone();
    let mut grooves = Vec::new();
    let mut k = 0;
    while k < segs.len() && segs.len() >= 8 {
        let n = segs.len();
        let at = |j: usize| &segs[(k + j) % n];
        let (before, into, floor, out_of, after) = (at(0), at(1), at(2), at(3), at(4));
        let (wall, r) = (before.end()[0], floor.start()[0]);
        let is = along(before) && across(into) && along(floor) && across(out_of) && along(after) && r < wall - EPS && r > EPS && (after.start()[0] - wall).abs() <= EPS
            // The wall goes on the same way past the groove.
            && (before.end()[1] - before.start()[1]) * (after.end()[1] - after.start()[1]) > 0.0;
        if !is {
            k += 1;
            continue;
        }
        grooves.push([r, wall, floor.start()[1], floor.end()[1]]);
        let joined = Seg::Line { a: before.start(), b: after.end() };
        let gone: Vec<usize> = (0..5).map(|j| (k + j) % n).collect();
        let first = gone[0];
        segs[first] = joined;
        let mut rest: Vec<usize> = gone[1..].to_vec();
        rest.sort_unstable_by(|a, b| b.cmp(a));
        for j in rest {
            segs.remove(j);
        }
        k = 0;
    }
    (Loop { segs }, grooves)
}

/// The cut of a groove round the axis through `o` along `d`, `[floor radius, wall radius, height,
/// height]`: from its floor out past the wall.
fn groove_cut(part: &Part, o: V3, d: V3, &[r, wall, h0, h1]: &[f64; 4]) -> Option<Candidate> {
    let tol = part.tol.max(1e-3);
    let (lo, hi) = (h0.min(h1), h0.max(h1));
    // The floor and the two sides.
    let faces: Vec<u32> = (0..part.model.faces.len() as u32).filter(|&f| part.verts.get(f as usize).is_some_and(|vs| {
        let rh = |p: &V3| {
            let w = geom::sub(*p, o);
            let h = geom::dot(w, d);
            (geom::norm(geom::sub(w, geom::scale(d, h))), h)
        };
        let all = |on: &dyn Fn(f64, f64) -> bool| !vs.is_empty() && vs.iter().all(|p| { let (x, h) = rh(p); on(x, h) });
        let within = |x: f64, h: f64| x > r - tol && x < wall + tol && h > lo - tol && h < hi + tol;
        all(&|x, h| within(x, h) && (x - r).abs() <= tol) || all(&|x, h| within(x, h) && (h - lo).abs() <= tol) || all(&|x, h| within(x, h) && (h - hi).abs() <= tol)
    })).collect();
    if faces.is_empty() {
        return None;
    }
    let out = 2.0 * wall - r;
    let rect = [[r, lo], [out, lo], [out, hi], [r, hi]];
    let lp = Loop { segs: (0..4).map(|k| Seg::Line { a: rect[k], b: rect[(k + 1) % 4] }).collect() };
    let mut c = revolve_shape(part, o, d, &[lp], true)?;
    if let Shape::Revolve(s) = &mut c.shape {
        s.adds = false;
        s.branch = true;
    }
    c.kind = Kind::Pocket;
    c.faces = faces;
    Some(c)
}

/// The revolve of `half` (a half profile in (radius, height) about the axis through `o` along
/// `d`), with its corner rounds and square chamfers left to Fillet and Chamfer features, and the
/// faces it makes. `None` for a plain disc or tube, or where it makes no face.
pub(super) fn revolve_of(part: &Part, o: V3, d: V3, half: &[Loop]) -> Option<Candidate> {
    revolve_shape(part, o, d, half, false)
}

/// [`revolve_of`], a plain disc or tube too when `plain`: a branch whose groove is cut later, and
/// the groove.
fn revolve_shape(part: &Part, o: V3, d: V3, half: &[Loop], plain: bool) -> Option<Candidate> {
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
    // A plain disc or tube is an extrude's, and so is a tapered plug. A cone to its point is not, nor is
    // half a ball (decision 606-p2.1).
    let extruded = |lp: &Loop| lp.circle().is_some() || lp.segs.len() == 4 && lp.segs.iter().all(|s| matches!(s, Seg::Line { .. }));
    if !plain && sharp.iter().all(extruded) {
        return None;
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
        return None;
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
    Some(Candidate {
        kind: Kind::Revolve,
        shape: Shape::Revolve(RevolveShape { plane, x, y, loops, origin: o, dir: d, up, angle: None, adds: true, radial: ex, branch: false, opening: None }),
        faces: faces.clone(),
        walls: Vec::new(),
        needs: Vec::new(),
        short: Vec::new(),
        confidence: 0.9,
    })
}

/// A face's trace in (radius, height) about the axis through `o` along `d`, when it turns about
/// it: a plane square to the axis, a coaxial cylinder or cone, a torus round the axis or a
/// sphere centred on it.
pub(super) fn rh_trace(part: &Part, f: u32, o: V3, d: V3) -> Option<Trace> {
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
pub(crate) fn seg_distance(s: &Seg, q: [f64; 2]) -> f64 {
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
        let traced = |edges: &mut dyn Iterator<Item = (u32, &[V3], bool)>| -> Option<Loop> {
            let runs: Option<Vec<Run>> = edges.map(|(other, points, own)| Some(Run { trace: (other != u32::MAX).then(|| rh_trace(part, other, o, d)).flatten()?, points: points.iter().map(|p| rh(*p)).collect(), own, push: 0.0 })).collect();
            trace_loop(&runs?, tol, (0.25 * part.size).max(10.0 * tol))
        };
        // Else its outline as the mesh has it: a blend's cone can carry on over the lug as its slope
        // (a chamfer round a bore, lugs under it), and the sharp outline lacks that run (decision
        // 9-p15.1).
        let as_meshed = || part.model.loops.get(sides[0] as usize)?.iter().find(|l| l.outer).and_then(|l| traced(&mut l.edges.iter().map(|e| (e.other, e.points.as_slice(), true))));
        let Some(profile) = traced(&mut outer.edges.iter().map(|e| (e.other, e.points.as_slice(), !e.restored))).or_else(as_meshed) else { continue };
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
                branch: false,
                opening: None,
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

/// The axes looked at for turned bodies, by the area about them: a body and three branches
/// (decision 9-p17.4). Each must also turn a tenth of the part's surface.
pub(super) const MAX_AXES: usize = 4;

/// The widest gap round the axis within one span of a path's faces, in radians: wider is
/// between two spans (a lug or a slot each).
pub(super) const SPAN_GAP: f64 = 5.0 * std::f64::consts::PI / 180.0;

/// A path the profile left out (decision 6-p8.1), as partial revolves of the region between it and
/// the profile, one over each span where its faces stand: a cut where the part has no material
/// there (a bayonet's slots between its lugs), a join where it has (lugs on a wall). The tester
/// chooses: a ramp or a step a span doesn't hold stays off.
fn spans_of(part: &Part, o: V3, d: V3, alt: &crate::turn_faces::Alternative) -> Vec<Candidate> {
    use std::f64::consts::TAU;
    let tol = part.tol.max(1e-3);
    let mut angles: Vec<(f64, u32)> = alt.middles.iter().map(|(a, f)| (a.rem_euclid(TAU), *f)).collect();
    angles.sort_by(|a, b| a.0.total_cmp(&b.0));
    let n = angles.len();
    if n < 2 {
        return Vec::new();
    }
    let gap = |k: usize| (angles[(k + 1) % n].0 - angles[k].0).rem_euclid(TAU);
    // Spans start after each gap wider than SPAN_GAP; none means the path turns all the way.
    let starts: Vec<usize> = (0..n).filter(|&k| gap(k) > SPAN_GAP).map(|k| (k + 1) % n).collect();
    if starts.is_empty() {
        return Vec::new();
    }
    let Some(q) = alt.region.region_point(&[]) else { return Vec::new() };
    // Angles are measured as the path's are.
    let (ex, ey) = crate::prism::sketch_frame(d);
    let dir = |a: f64| geom::add(geom::scale(ex, a.cos()), geom::scale(ey, a.sin()));
    let material = |a: f64| part.mesh.contains(geom::add(o, geom::add(geom::scale(dir(a), q[0]), geom::scale(d, q[1]))));
    let side = |f: u32| match part.surface(f) {
        Some(Surface::Plane { point, normal }) => geom::dot(*normal, d).abs() <= super::WALL_SIN && geom::dot(geom::sub(*point, o), *normal).abs() <= tol,
        _ => false,
    };
    let within = |a: f64, lo: f64, width: f64| (a - lo).rem_euclid(TAU) <= width;
    let mut out = Vec::new();
    for (i, &s) in starts.iter().enumerate() {
        let end = (starts[(i + 1) % starts.len()] + n - 1) % n;
        let (lo, hi) = (angles[s].0, angles[end].0);
        let inner = (hi - lo).rem_euclid(TAU);
        // Out to the corners of its triangles at the path's heights: a slot floor's ends are its
        // walls'.
        let slack = 0.5 * SPAN_GAP;
        let from = lo - slack;
        let offsets: Vec<f64> = alt.corners.iter().map(|&a| (a - from).rem_euclid(TAU)).filter(|&t| t <= inner + 2.0 * slack).collect();
        let first = offsets.iter().copied().fold(slack, f64::min);
        let last = offsets.iter().copied().fold(inner + slack, f64::max);
        let (lo, width) = (from + first, last - first);
        if width < 1e-2 || width > TAU - SPAN_GAP {
            continue;
        }
        let mid = lo + 0.5 * width;
        // What the part has in the region in the middle of the span, and just past its end.
        let adds = material(mid);
        if material(lo + width + 0.5 * SPAN_GAP) == adds {
            continue;
        }
        let mid_dir = dir(mid);
        let faces: Vec<u32> = {
            let mut fs: Vec<u32> = angles.iter().filter(|(a, _)| within(*a, lo, width)).map(|(_, f)| *f).collect();
            // Its walls: planes through the axis beside its faces, at its ends.
            let walls: Vec<u32> = fs
                .iter()
                .flat_map(|&f| part.sharp.neighbours(f).into_iter().map(|(g, _)| g))
                .filter(|&g| side(g) && part.sharp.kept(g))
                .filter(|&g| part.verts[g as usize].iter().all(|p| within(geom::dot(geom::sub(*p, o), ey).atan2(geom::dot(geom::sub(*p, o), ex)).rem_euclid(TAU), lo - slack, width + 2.0 * slack)))
                .collect();
            fs.extend(walls);
            fs.sort_unstable();
            fs.dedup();
            fs
        };
        if std::env::var("STLR_DEBUG").is_ok() {
            eprintln!("alternative span at {:.2} width {:.2} adds {adds} faces {faces:?} region {:?}", mid.to_degrees(), width.to_degrees(), alt.region.segs.iter().map(|x| x.start()).collect::<Vec<_>>());
        }
        out.push(Candidate {
            kind: if adds { Kind::Boss } else { Kind::Pocket },
            shape: Shape::Revolve(RevolveShape {
                plane: Plane::Frame { origin: o, x_dir: mid_dir, y_dir: d },
                x: mid_dir,
                y: d,
                loops: vec![alt.region.clone()],
                origin: o,
                dir: d,
                up: true,
                angle: Some(profile::snap(width.to_degrees(), 0.01)),
                adds,
                radial: mid_dir,
                branch: false,
                opening: None,
            }),
            faces,
            walls: Vec::new(),
            needs: Vec::new(),
            short: Vec::new(),
            confidence: 0.85,
        });
    }
    out
}

/// `lp` through `map` (a rigid map: arcs keep their radius; a mirror flips their sense).
pub(super) fn mapped(lp: &Loop, map: &dyn Fn([f64; 2]) -> [f64; 2]) -> Loop {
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A square flange 30 x 30 x 5 on a hose barb: from under it (z 0) a 12 mm neck 6 long, and a
    /// barb from 16 mm down to `2 * tip` at z -12.
    fn barbed_flange(tip: f64) -> crate::mesh::Mesh {
        const N: usize = 48;
        let a = |j: usize| std::f64::consts::TAU * j as f64 / N as f64;
        let round = |j: usize, r: f64, z: f64| [r * a(j).cos(), r * a(j).sin(), z];
        // On the flange's edge, out from the axis.
        let edge = |j: usize, z: f64| {
            let (x, y) = (a(j).cos(), a(j).sin());
            let k = 15.0 / x.abs().max(y.abs());
            [k * x, k * y, z]
        };
        let mut soup = crate::stl::Soup::default();
        for j in 0..N {
            let i = (j + 1) % N;
            let mut quad = |p: V3, q: V3, r: V3, s: V3| soup.triangles.extend([[p, q, r], [p, r, s]]);
            quad(edge(j, 0.0), edge(i, 0.0), edge(i, 5.0), edge(j, 5.0));
            // Under the flange, round the neck.
            quad(round(j, 6.0, 0.0), round(i, 6.0, 0.0), edge(i, 0.0), edge(j, 0.0));
            // The neck in two rows, the barb's shoulder and its cone.
            quad(round(j, 6.0, -3.0), round(i, 6.0, -3.0), round(i, 6.0, 0.0), round(j, 6.0, 0.0));
            quad(round(j, 6.0, -6.0), round(i, 6.0, -6.0), round(i, 6.0, -3.0), round(j, 6.0, -3.0));
            quad(round(j, 8.0, -6.0), round(i, 8.0, -6.0), round(i, 6.0, -6.0), round(j, 6.0, -6.0));
            quad(round(j, tip, -12.0), round(i, tip, -12.0), round(i, 8.0, -6.0), round(j, 8.0, -6.0));
            soup.triangles.push([[0.0, 0.0, 5.0], edge(j, 5.0), edge(i, 5.0)]);
            soup.triangles.push([[0.0, 0.0, -12.0], round(i, tip, -12.0), round(j, tip, -12.0)]);
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_barb_under_a_square_flange_is_a_revolve_standing_on_it() {
        // A knob with square steps is two bosses: nothing turned stands there.
        let knob = barbed_flange(8.0);
        let (_, _, cands) = crate::assemble::tree_and_candidates(&knob, 0.05, u64::MAX, "Knob");
        assert!(!cands.iter().any(|c| matches!(&c.shape, Shape::Revolve(r) if r.branch)));
        let mesh = barbed_flange(6.0);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (tree, model, _) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Barb");
        let blends = crate::blends::blends(&mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let part = Part::new(&mesh, &model, &sharp, &blends, 0.05);
        // The flange doesn't turn, so no whole revolve does: the barb stands on its underside.
        let standing = standing_revolves(&part, &[]);
        assert_eq!(standing.len(), 1);
        let c = &standing[0];
        assert_eq!(c.needs.len(), 1);
        assert!((part.level(c.needs[0], [0.0, 0.0, 1.0])).abs() < 1e-6);
        let Shape::Revolve(r) = &c.shape else { panic!() };
        assert!(r.branch && r.adds && r.angle.is_none());
        // Solid: down the axis and across the root, six sides.
        assert_eq!(r.loops.iter().map(|l| l.segs.len()).collect::<Vec<_>>(), vec![6]);
        // Nothing where a whole revolve turns about that axis already.
        assert!(standing_revolves(&part, &[([0.0; 3], [0.0, 0.0, 1.0])]).is_empty());
        let kinds: Vec<&str> = tree.kinds.iter().map(|k| k.1).collect();
        assert_eq!(kinds, ["extrude", "revolve"]);
        let (score, _) = crate::evaluate::score(&tree.program, &mesh, 0.05).expect("a score");
        assert!(score.surface_share.max(score.volume_share) <= 2e-3, "{score:?}");
    }

    fn line(a: [f64; 2], b: [f64; 2]) -> Seg {
        Seg::Line { a, b }
    }

    /// A tube branch like the golden hub's, in (radius, height): from its root at 17.7 up the
    /// outer wall, round an O-ring groove, to the end cap at 107.7 and down the bore.
    fn tube_branch() -> Loop {
        let pts = [[22.5, 17.7], [25.0, 17.7], [25.0, 96.7], [23.8, 96.7], [23.8, 99.7], [25.0, 99.7], [25.0, 106.7], [24.0, 107.7], [22.5, 107.7]];
        Loop { segs: (0..pts.len()).map(|k| line(pts[k], pts[(k + 1) % pts.len()])).collect() }
    }

    #[test]
    fn a_tube_branch_is_also_read_solid_to_its_end() {
        for lp in [tube_branch(), tube_branch().reversed()] {
            let (solid, opening) = solid_branch(&[lp], 17.7).expect("a solid reading");
            // The shell opens the cap where it was: between the bore and the chamfer.
            assert!((opening[0] - 23.25).abs() < 1e-9 && (opening[1] - 107.7).abs() < 1e-9, "{opening:?}");
            let pts: Vec<[f64; 2]> = solid.segs.iter().map(Seg::start).collect();
            // No bore: the cap runs on to the axis, and the axis down to the root.
            assert!(!pts.iter().any(|p| (p[0] - 22.5).abs() < 1e-9), "{pts:?}");
            assert!(pts.contains(&[0.0, 107.7]) && pts.contains(&[0.0, 17.7]), "{pts:?}");
            // The groove stays.
            assert!(pts.contains(&[23.8, 96.7]) && pts.contains(&[23.8, 99.7]), "{pts:?}");
            assert!(solid.signed_area() > 0.0);
            assert!((solid.area() - (tube_branch().area() + 22.5 * 90.0)).abs() < 1e-6, "{}", solid.area());
        }
    }

    fn closed(pts: &[[f64; 2]]) -> Loop {
        Loop { segs: (0..pts.len()).map(|i| line(pts[i], pts[(i + 1) % pts.len()])).collect() }
    }

    #[test]
    fn a_solid_branchs_grooves_are_taken_out_of_its_profile() {
        // A solid branch 40 mm across and 60 long with two square grooves, 36 across, in its wall.
        let pts = [[0.0, 0.0], [20.0, 0.0], [20.0, 40.0], [18.0, 40.0], [18.0, 43.0], [20.0, 43.0], [20.0, 50.0], [18.0, 50.0], [18.0, 53.0], [20.0, 53.0], [20.0, 60.0], [0.0, 60.0]];
        // Whichever corner the profile starts at, and either way round.
        for start in 0..pts.len() {
            let turned: Vec<[f64; 2]> = (0..pts.len()).map(|i| pts[(start + i) % pts.len()]).collect();
            for lp in [closed(&turned), closed(&turned).reversed()] {
                let (plain, mut grooves) = without_grooves(&lp);
                assert_eq!(plain.segs.len(), 4, "from corner {start}");
                assert!((plain.area() - 1200.0).abs() < 1e-9);
                for g in &mut grooves {
                    if g[2] > g[3] {
                        g.swap(2, 3);
                    }
                }
                grooves.sort_by(|a, b| a[2].total_cmp(&b[2]));
                assert_eq!(grooves, vec![[18.0, 20.0, 40.0, 43.0], [18.0, 20.0, 50.0, 53.0]], "from corner {start}");
            }
        }
        // A step is no groove, nor is a groove down to another wall.
        let step = closed(&[[0.0, 0.0], [20.0, 0.0], [20.0, 40.0], [18.0, 40.0], [18.0, 60.0], [16.0, 60.0], [16.0, 70.0], [0.0, 70.0]]);
        assert!(without_grooves(&step).1.is_empty());
        let uneven = closed(&[[0.0, 0.0], [20.0, 0.0], [20.0, 40.0], [18.0, 40.0], [18.0, 43.0], [21.0, 43.0], [21.0, 60.0], [0.0, 60.0]]);
        assert!(without_grooves(&uneven).1.is_empty());
    }

    #[test]
    fn a_standing_pieces_counterbore_is_left_to_its_hole() {
        // A spigot 16 across under a flange at height 0, with a groove round it, an 8 mm bore, and an
        // 11 mm counterbore 10 deep in its end at 12.
        let pts = [[4.0, 0.0], [8.0, 0.0], [8.0, 4.0], [6.6, 4.0], [6.6, 6.0], [8.0, 6.0], [8.0, 11.0], [7.0, 12.0], [5.5, 12.0], [5.5, 2.0], [4.0, 2.0]];
        for lp in [closed(&pts), closed(&pts).reversed()] {
            let (bored, _) = solid_branch(&[lp], 0.0).expect("a solid reading");
            let solid = without_counterbore(&bored, 0.0);
            assert!((solid.area() - bored.area() - 5.5 * 10.0).abs() < 1e-9, "{:?}", solid.segs);
            assert_eq!(solid.segs.len(), 9);
            assert!(solid.signed_area() > 0.0 && solid.segs.iter().any(|s| s.start() == [0.0, 12.0]));
            // Solid already: the same.
            assert_eq!(without_counterbore(&solid, 0.0).segs.len(), 9);
        }
        // A recess with a sloped wall is no counterbore: it stays drawn.
        let cone = closed(&[[0.0, 0.0], [8.0, 0.0], [8.0, 12.0], [6.0, 12.0], [5.0, 2.0], [0.0, 2.0]]);
        assert!((without_counterbore(&cone, 0.0).area() - cone.area()).abs() < 1e-9);
    }

    #[test]
    fn a_branch_with_no_bore_has_no_solid_reading() {
        let pts = [[0.0, 17.7], [25.0, 17.7], [25.0, 107.7], [0.0, 107.7]];
        let lp = Loop { segs: (0..4).map(|k| line(pts[k], pts[(k + 1) % 4])).collect() };
        assert!(solid_branch(&[lp], 17.7).is_none());
    }
}

/// A prism's corners turned off at its ends (T6, decision 9-p5d.1): about each axis, the cones that
/// widen from an end of the part out to its widest, as a hex nut's 30-degree corner chamfers do.
/// Each is a triangle beyond its cone's line, from the end out past the part, and an axis's
/// triangles are one revolve cut.
pub fn corner_cuts(part: &Part) -> Vec<Candidate> {
    let tol = part.tol.max(1e-3);
    let mut out = Vec::new();
    for (o, d, _) in axes(part).into_iter().take(3) {
        let (plane, x, y, ex) = sketch_plane(o, d);
        let framed = matches!(plane, Plane::Frame { .. });
        let to2 = |p: V3| if framed { [geom::dot(geom::sub(p, o), x), geom::dot(geom::sub(p, o), y)] } else { [geom::dot(p, x), geom::dot(p, y)] };
        let rh = |p: V3| {
            let w = geom::sub(p, o);
            let h = geom::dot(w, d);
            (geom::norm(geom::sub(w, geom::scale(d, h))), h)
        };
        let widest = part.mesh.vertices.iter().map(|v| rh(*v).0).fold(0.0, f64::max);
        // The cones about this axis, one group per apex and angle.
        let mut cones: Vec<(V3, f64, Vec<u32>)> = Vec::new();
        for (f, face) in part.model.faces.iter().enumerate() {
            let Some(Surface::Cone { apex, axis, half_angle }) = &face.surface else { continue };
            let off = geom::sub(*apex, o);
            if geom::dot(*axis, d).abs() < 1.0 - 1e-6 || geom::norm(geom::sub(off, geom::scale(d, geom::dot(off, d)))) > 10.0 * tol {
                continue;
            }
            match cones.iter_mut().find(|c| geom::norm(geom::sub(c.0, *apex)) <= 10.0 * tol && (c.1 - half_angle).abs() < 1e-4) {
                Some(c) => c.2.push(f as u32),
                None => cones.push((*apex, *half_angle, vec![f as u32])),
            }
        }
        let mut loops = Vec::new();
        let mut faces = Vec::new();
        for (_, _, group) in &cones {
            let pts: Vec<V3> = group.iter().flat_map(|&f| part.verts[f as usize].iter().copied()).collect();
            let (Some(inner), Some(outer)) = (pts.iter().min_by(|a, b| rh(**a).0.total_cmp(&rh(**b).0)), pts.iter().max_by(|a, b| rh(**a).0.total_cmp(&rh(**b).0))) else { continue };
            let ((r0, h0), (r1, h1)) = (rh(*inner), rh(*outer));
            // From an end of the part out to its widest.
            if r1 < widest - 10.0 * tol || r1 - r0 <= tol || (h1 - h0).abs() <= tol {
                continue;
            }
            let reach = (widest + (0.1 * widest).max(1.0)).ceil();
            // The inner edge snapped to the round numbers a designer typed, as the axes are; the
            // slope as fitted.
            let slope = (h1 - h0) / (r1 - r0);
            // Its level to two places, as the end it lies on is typed: an end at -7.91 is no -7.9
            // (decision 556-p1.1).
            let snap_tol = (0.2 * tol).min(0.01);
            let (r0, h0) = (profile::snap(r0, snap_tol), profile::typed(h0, snap_tol));
            let line = |r: f64| h0 + (r - r0) * slope;
            // Round the axis where the cones are, the triangle is empty and the cone's other side is
            // material.
            // (One face's: a nut's six corners sum to nothing.)
            let mut sum = [0.0; 3];
            for p in group.first().and_then(|&f| part.verts.get(f as usize)).map_or(&[][..], |v| &v[..]) {
                let w = geom::sub(*p, o);
                sum = geom::add(sum, geom::sub(w, geom::scale(d, geom::dot(w, d))));
            }
            let Some(u) = geom::unit(sum) else { continue };
            let at = |r: f64, h: f64| geom::add(o, geom::add(geom::scale(u, r), geom::scale(d, h)));
            let rm = 0.5 * (r0 + r1);
            let (cut, kept) = (at(rm, h0 + 0.5 * (line(rm) - h0)), at(rm, line(rm) + 0.5 * (line(rm) - h0)));
            if part.mesh.contains(cut) || !part.mesh.contains(kept) {
                continue;
            }
            let world = |r: f64, h: f64| to2(geom::add(o, geom::add(geom::scale(ex, r), geom::scale(d, h))));
            let tri = [world(r0, h0), world(reach, h0), world(reach, line(reach))];
            faces.extend_from_slice(group);
            // One triangle each: a cone the face model split in two gives the same one twice, and
            // two loops on each other would cancel.
            let same = |l: &Loop| l.segs.iter().any(|sg| { let q = sg.start(); (q[0] - tri[1][0]).abs() < 1e-6 && (q[1] - tri[1][1]).abs() < 1e-6 });
            if loops.iter().any(same) {
                continue;
            }
            let lp = Loop { segs: (0..3).map(|k| Seg::Line { a: tri[k], b: tri[(k + 1) % 3] }).collect() };
            loops.push(if lp.signed_area() < 0.0 { lp.reversed() } else { lp });
        }
        if loops.is_empty() {
            continue;
        }
        out.push(Candidate {
            kind: Kind::Pocket,
            shape: Shape::Revolve(RevolveShape { plane, x, y, loops, origin: o, dir: d, up: true, angle: None, adds: false, radial: ex, branch: false, opening: None }),
            faces,
            walls: Vec::new(),
            needs: Vec::new(),
            short: Vec::new(),
            confidence: 0.85,
        });
    }
    out
}

#[cfg(test)]
mod corner_tests {
    use super::*;
    use crate::stl::Soup;

    /// The profile `rh` (radius, height; from the axis at the bottom round to the axis at the
    /// top) turned about Z in 120 steps.
    fn turned(rh: &[[f64; 2]]) -> crate::mesh::Mesh {
        let n = 120;
        let at = |k: usize, p: [f64; 2]| {
            let t = std::f64::consts::TAU * (k % n) as f64 / n as f64;
            [p[0] * t.cos(), p[0] * t.sin(), p[1]]
        };
        let mut soup = Soup::default();
        for k in 0..n {
            for w in rh.windows(2) {
                let (a, b) = (w[0], w[1]);
                let (p, q, r, s) = (at(k, a), at(k + 1, a), at(k + 1, b), at(k, b));
                if a[0] > 0.0 {
                    soup.triangles.push([p, q, r]);
                }
                if b[0] > 0.0 {
                    soup.triangles.push([p, r, s]);
                }
            }
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_pointed_cone_half_a_ball_and_a_bowl_are_one_revolve() {
        let round = |r: f64, up: bool| (0..=30).map(move |k| if up { 30 - k } else { k }).map(|k| (3.0 * f64::from(k)).to_radians()).map(move |t| [if t.cos() < 1e-9 { 0.0 } else { r * t.cos() }, -r * t.sin()]);
        let cone = vec![[0.0, 0.0], [35.0, 0.0], [0.0, 10.0]];
        let half: Vec<[f64; 2]> = round(22.0, true).chain([[0.0, 0.0]]).collect();
        let bowl: Vec<[f64; 2]> = round(22.0, true).chain(round(20.0, false)).collect();
        let ball: Vec<[f64; 2]> = round(20.0, true).chain((1..=30).map(|k| (3.0 * f64::from(k)).to_radians()).map(|t| [if t.cos() < 1e-9 { 0.0 } else { 20.0 * t.cos() }, 20.0 * t.sin()])).collect();
        for (rh, sides) in [(cone, 3), (half, 3), (bowl, 4), (ball, 2)] {
            let (t, _, _) = crate::assemble::tree_and_candidates(&turned(&rh), 0.05, u64::MAX, "Part");
            let [f] = t.program.features.as_slice() else { panic!("{:?}", t.program.features) };
            let crate::program::Op::Revolve { sketch, .. } = &f.op else { panic!("{f:?}") };
            assert_eq!(sketch.loops[0].len(), sides, "{sketch:?}");
            assert!(t.explained > 0.999, "{}", t.explained);
        }
    }

    #[test]
    fn a_balls_cap_on_a_block_is_turned_onto_it() {
        // A block 50 x 50 x 20 with the cap of a ball of radius 20, 15 wide at its foot.
        let n = 96;
        // How far the ball's centre lies under the block's top.
        let under = (400f64 - 225.0).sqrt();
        let ring = |k: usize, r: f64, z: f64, square: bool| {
            let (s, c) = (std::f64::consts::TAU * (k % n) as f64 / n as f64).sin_cos();
            let r = if square { 25.0 / s.abs().max(c.abs()) } else { r };
            [r * c, r * s, z]
        };
        let foot = 15f64.atan2(under);
        let mut rows: Vec<(f64, f64, bool)> = vec![(0.0, 0.0, false), (0.0, 0.0, true), (0.0, 20.0, true)];
        rows.extend((0..=16).map(|k| foot * (1.0 - f64::from(k) / 16.0)).map(|t| (20.0 * t.sin(), 20.0 * t.cos() + 20.0 - under, false)));
        let mut soup = Soup::default();
        for w in rows.windows(2) {
            for k in 0..n {
                let (p, q, r, s) = (ring(k, w[0].0, w[0].1, w[0].2), ring(k + 1, w[0].0, w[0].1, w[0].2), ring(k + 1, w[1].0, w[1].1, w[1].2), ring(k, w[1].0, w[1].1, w[1].2));
                soup.triangles.extend([[p, q, r], [p, r, s]].into_iter().filter(|t| t[0] != t[1] && t[1] != t[2] && t[2] != t[0]));
            }
        }
        let (t, _, _) = crate::assemble::tree_and_candidates(&crate::mesh::Mesh::weld(&soup, 1e-9), 0.05, u64::MAX, "Part");
        let [_, cap] = t.program.features.as_slice() else { panic!("{:?}", t.program.features) };
        assert!(matches!(&cap.op, crate::program::Op::Revolve { operation: crate::program::Operation::Join, sketch, .. } if sketch.loops[0].len() == 3), "{cap:?}");
        assert!(t.explained > 0.999, "{}", t.explained);
    }

    /// A block 40 x 40 x 20 with a bore 30 across, and three lugs 30 degrees wide in the bore, in
    /// to radius 13 from z 8 to 12: walls turn all round the bore's axis, but no profile about it
    /// closes.
    fn lugged_block() -> crate::mesh::Mesh {
        const N: usize = 72;
        let at = |j: usize, q: [f64; 2]| {
            let t = std::f64::consts::TAU * (j % N) as f64 / N as f64;
            let r = if q[0] == 20.0 { 20.0 / t.cos().abs().max(t.sin().abs()) } else { q[0] };
            [r * t.cos(), r * t.sin(), q[1]]
        };
        let plain: &[[f64; 2]] = &[[15.0, 0.0], [20.0, 0.0], [20.0, 20.0], [15.0, 20.0], [15.0, 12.0], [15.0, 8.0], [15.0, 0.0]];
        let lug: &[[f64; 2]] = &[[15.0, 0.0], [20.0, 0.0], [20.0, 20.0], [15.0, 20.0], [15.0, 12.0], [13.0, 12.0], [13.0, 8.0], [15.0, 8.0], [15.0, 0.0]];
        let mut soup = Soup::default();
        for j in 0..N {
            for w in (if j % 24 < 6 { lug } else { plain }).windows(2) {
                let (p, q, r, s) = (at(j, w[0]), at(j + 1, w[0]), at(j + 1, w[1]), at(j, w[1]));
                soup.triangles.extend([[p, q, r], [p, r, s]]);
            }
        }
        for j in [0, 24, 48] {
            let side = |k: usize| [[13.0, 8.0], [15.0, 8.0], [15.0, 12.0], [13.0, 12.0]].map(|q| at(k, q));
            let ([a, b, c, d], [e, f, g, h]) = (side(j), side(j + 6));
            soup.triangles.extend([[a, b, c], [a, c, d], [e, g, f], [e, h, g]]);
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn lugs_turn_about_an_axis_with_no_closed_profile() {
        let mesh = lugged_block();
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (_, model, _) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Block");
        let blends = crate::blends::blends(&mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let part = Part::new(&mesh, &model, &sharp, &blends, 0.05);
        assert!(crate::turn_faces::half_profile_and_alternatives(part.mesh, part.model, [0.0; 3], [0.0, 0.0, 1.0], part.tol).is_err());
        let lugs = revolves(&part).into_iter().filter(|c| matches!(&c.shape, Shape::Revolve(r) if r.adds && r.angle.is_some_and(|a| (a - 30.0).abs() < 0.1))).count();
        assert_eq!(lugs, 3);
    }

    #[test]
    fn a_corner_cut_starts_at_the_end_it_is_cut_from() {
        // Half of it only, as the corners of a nut are not all round either.
        let whole = turned(&[[0.0, -7.91], [18.0, -7.91], [23.0, -5.02], [23.0, 12.0], [0.0, 12.0]]);
        let mesh = whole.moved(whole.vertices.iter().map(|p| [p[0].max(0.0), p[1], p[2]]).collect());
        let model = crate::faces::faces(&mesh);
        let blends = crate::blends::blends(&mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let cuts = corner_cuts(&Part::new(&mesh, &model, &sharp, &blends, 0.05));
        let Some(Shape::Revolve(cut)) = cuts.first().map(|c| &c.shape) else { panic!("no cut") };
        let far = cut.loops[0].segs.iter().map(|s| s.start()[1].abs()).fold(0.0, f64::max);
        assert!((far - 7.91).abs() < 1e-9, "{far}");
    }

    /// A tube, 35 to 40 and 40 high, its bore chamfered by 2.5 at the top. Three lugs in the bore, 20
    /// degrees wide, slope back to it above along the chamfer's own cone.
    fn lugs_under_a_chamfer() -> crate::mesh::Mesh {
        const N: usize = 144;
        let at = |j: usize, q: [f64; 2]| {
            let t = std::f64::consts::TAU * (j % N) as f64 / N as f64;
            [q[0] * t.cos(), q[0] * t.sin(), q[1]]
        };
        let ring = [[35.0, 0.0], [40.0, 0.0], [40.0, 40.0], [37.5, 40.0], [35.0, 37.5]];
        let (bore, lug) = ([[35.0, 37.5], [35.0, 30.0], [35.0, 0.0]], [[35.0, 37.5], [32.5, 35.0], [32.5, 32.5], [35.0, 30.0], [35.0, 0.0]]);
        let mut soup = Soup::default();
        for j in 0..N {
            for way in [&ring[..], if j % 48 < 8 { &lug[..] } else { &bore[..] }] {
                for w in way.windows(2) {
                    let (p, q, r, s) = (at(j, w[0]), at(j + 1, w[0]), at(j + 1, w[1]), at(j, w[1]));
                    soup.triangles.extend([[p, q, r], [p, r, s]]);
                }
            }
        }
        for j in [0, 48, 96] {
            let side = |k: usize| [[32.5, 32.5], [35.0, 30.0], [35.0, 37.5], [32.5, 35.0]].map(|q| at(k, q));
            let ([a, b, c, d], [e, f, g, h]) = (side(j), side(j + 8));
            soup.triangles.extend([[a, b, c], [a, c, d], [e, g, f], [e, h, g]]);
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_lug_that_slopes_back_along_a_chamfers_cone_is_proposed() {
        let mesh = lugs_under_a_chamfer();
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let t = crate::assemble::Reading::new(&mesh, 0.05, u64::MAX).tree(Some(crate::assemble::search::WORK), "Tube", &[]).0;
        assert!(t.gaps.is_empty(), "{:?}", t.gaps);
        let turned: Vec<bool> = t.program.features.iter().filter_map(|f| if let crate::program::Op::Revolve { angle, .. } = &f.op { Some(angle.is_some()) } else { None }).collect();
        assert_eq!(turned.iter().filter(|&&part_way| part_way).count(), 1, "{:?}", t.program.features);
        // The mouth is chamfered before the lugs go on: they reach to the chamfer's very edge
        // (decision 9-p15.2).
        assert_eq!(t.kinds.iter().map(|k| k.1).nth(1), Some("chamfer"), "{:?}", t.kinds);
    }

    #[test]
    fn a_cone_from_an_end_out_to_the_widest_is_a_corner_cut() {
        // A 40 mm cylinder 12 high, its top corner turned off at 30 degrees from 36 mm across.
        let rise = 2.0 * (30f64).to_radians().tan();
        let mesh = turned(&[[0.0, 0.0], [20.0, 0.0], [20.0, 12.0 - rise], [18.0, 12.0], [0.0, 12.0]]);
        let (_, model, _) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Disc");
        let blends = crate::blends::blends(&mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let part = Part::new(&mesh, &model, &sharp, &blends, 0.05);
        let cuts = corner_cuts(&part);
        let c = cuts.first().expect("a corner cut");
        let Shape::Revolve(r) = &c.shape else { panic!() };
        assert!(!r.adds && r.angle.is_none());
        assert_eq!(r.loops.len(), 1);
        // The triangle: from the cone's inner edge on the top, out past the part (23), down the
        // cone's line.
        let pts: Vec<[f64; 2]> = r.loops[0].segs.iter().map(Seg::start).collect();
        // (The sketch is on XZ, whose y runs down Z.)
        let has = |p: [f64; 2]| pts.iter().any(|q| (q[0] - p[0]).abs() < 1e-3 && (q[1].abs() - p[1]).abs() < 1e-3);
        assert!(has([18.0, 12.0]) && has([23.0, 12.0]), "{pts:?}");
        assert!(has([23.0, 12.0 - 5.0 * (30f64).to_radians().tan()]), "{pts:?}");
    }
}
