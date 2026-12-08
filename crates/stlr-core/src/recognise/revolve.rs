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
        let o = geom::sub(o, geom::scale(d, geom::dot(o, d))).map(|v| if v.abs() < 1e-6 { 0.0 } else { v });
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
        let Ok(half) = crate::turn_faces::half_profile(part.mesh, part.model, o, d, part.tol) else { continue };
        // Sharp: corner rounds and square chamfers out, for Fillet and Chamfer features.
        let sharp: Vec<Loop> = half
            .iter()
            .map(|lp| {
                if lp.circle().is_some() {
                    return lp.clone();
                }
                let (no_rounds, _) = profile::remove_fillets(lp);
                profile::remove_chamfers_keeping(&no_rounds, &[], 1e-3).0
            })
            .collect();
        // A plain disc or tube is an extrude's.
        if sharp.iter().all(|lp| lp.segs.len() <= 4) {
            continue;
        }
        let faces: Vec<u32> = crate::turn_faces::full_turn_faces(part.mesh, part.model, o, d, part.tol).into_iter().filter(|&f| part.sharp.kept(f)).collect();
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
            shape: Shape::Revolve(RevolveShape { plane, x, y, loops, origin: o, dir: d, up }),
            faces,
            walls: Vec::new(),
            needs: Vec::new(),
            short: Vec::new(),
            confidence: 0.9,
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
