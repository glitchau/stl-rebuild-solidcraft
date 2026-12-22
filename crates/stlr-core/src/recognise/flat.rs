//! Flats cut across a turned body (T6, decision 9-p3d.1): a plane along the body's axis, nearer it
//! than the body's radius, that runs out at both of the body's ends. Every edge round it is convex,
//! so it is no floor of a step ([`super::extrude`]) and no cap of a prism the tree needs: the
//! golden sensor lid's two flats, 58 mm apart on its 64 mm head.

use crate::faces::EdgeKind;
use crate::geom;
use crate::profile::{Loop, Seg};
use crate::surface::Surface;

use super::{Candidate, Frame, Kind, Part, Prism, Shape};

/// How far a cut's sketch goes past the body.
fn past(part: &Part) -> f64 {
    if part.size >= 40.0 { 1.0 } else { (0.025 * part.size).max(0.01) }
}

/// Every flat, each a cut of what the body had beyond it.
pub fn flats(part: &Part) -> Vec<Candidate> {
    (0..part.model.faces.len() as u32).filter_map(|f| flat(part, f)).collect()
}

/// Face `f` as a cut: a rectangle on its plane, over its length along the axis and across the whole
/// body, cut outward past the body's radius.
fn flat(part: &Part, f: u32) -> Option<Candidate> {
    if !part.sharp.kept(f) {
        return None;
    }
    let Surface::Plane { normal, .. } = part.surface(f)? else { return None };
    let frame = Frame::along(*normal);
    let side = part.cap_side(f, frame.normal)?;
    let h = part.level(f, frame.normal);
    let outer = part.sharp.loops.get(f as usize)?.iter().find(|l| l.outer)?;
    if !outer.edges.iter().all(|x| x.kind == EdgeKind::Convex) {
        return None;
    }
    // The body it is cut from: a cylinder on both sides of it, about one axis along the plane.
    let mut body: Option<(geom::V3, geom::V3, f64)> = None;
    let mut sides = 0;
    for x in &outer.edges {
        let Some(Surface::Cylinder { origin, axis, radius }) = part.surface(x.other) else { continue };
        if geom::dot(*axis, frame.normal).abs() > super::WALL_SIN {
            continue;
        }
        match body {
            None => body = Some((*origin, *axis, *radius)),
            Some((o, a, r)) => {
                let w = geom::sub(*origin, o);
                let apart = geom::norm(geom::sub(w, geom::scale(a, geom::dot(w, a))));
                if geom::dot(a, *axis).abs() < super::CAP_COS || apart > part.tol || (r - radius).abs() > part.tol {
                    return None;
                }
            }
        }
        sides += 1;
    }
    let (origin, axis, radius) = body?;
    let depth = side * (h - frame.level(origin));
    if sides < 2 || depth >= radius - part.tol {
        return None;
    }
    let p = past(part);
    let (lo, hi) = part.sharp_span(f, axis);
    // Nothing of the part may stand where the cut goes.
    let beyond = |v: &geom::V3| {
        let t = geom::dot(*v, axis);
        side * (frame.level(*v) - h) > part.tol && t > lo - p && t < hi + p
    };
    if part.mesh.vertices.iter().any(beyond) {
        return None;
    }
    let (c, u) = (frame.to2(origin), frame.to2(axis));
    let l = u[0].hypot(u[1]);
    let u = [u[0] / l, u[1] / l];
    // The axis's own point nearest the frame's origin, and the direction across.
    let t0 = c[0] * u[0] + c[1] * u[1];
    let (m, v) = ([c[0] - t0 * u[0], c[1] - t0 * u[1]], [-u[1], u[0]]);
    let at = |t: f64, w: f64| [m[0] + t * u[0] + w * v[0], m[1] + t * u[1] + w * v[1]];
    let w = radius + p;
    // `lo` and `hi` are along the axis in the world; the plane holds the axis's direction.
    let q = [at(lo - p, -w), at(hi + p, -w), at(hi + p, w), at(lo - p, w)];
    let segs = (0..4).map(|i| Seg::Line { a: q[i], b: q[(i + 1) % 4] }).collect();
    let to = frame.level(origin) + side * w;
    Some(Candidate {
        kind: Kind::Step,
        shape: Shape::Prism(Prism { frame, outer: Loop { segs }, islands: Vec::new(), sketch: h, to: Some(to), towards: side, adds: false, face_point: None, taper: 0.0, draft: None }),
        faces: vec![f],
        walls: Vec::new(),
        needs: Vec::new(),
        short: Vec::new(),
        confidence: 0.9,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::V3;

    /// A shaft 20 across from z 0 to 10 with a head 40 across from z 10 to 30, and two flats on the
    /// head at y 15 and y -15.
    fn flatted() -> crate::mesh::Mesh {
        const N: usize = 96;
        let a = |j: usize| std::f64::consts::TAU * (j % N) as f64 / N as f64;
        // A column at each flat's two ends.
        let end = (15.0f64 / 20.0).asin();
        let turn = |j: usize| {
            let t = a(j);
            [end, std::f64::consts::PI - end, std::f64::consts::PI + end, std::f64::consts::TAU - end].into_iter().find(|e| (t - e).abs() < 0.5 * std::f64::consts::TAU / N as f64).unwrap_or(t)
        };
        let shaft = |j: usize, z: f64| [10.0 * turn(j).cos(), 10.0 * turn(j).sin(), z];
        let head = |j: usize, z: f64| {
            let (x, y) = (turn(j).cos(), turn(j).sin());
            let r = if 20.0 * y.abs() >= 15.0 - 1e-9 { 15.0 / y.abs() } else { 20.0 };
            [r * x, r * y, z]
        };
        let mut soup = crate::stl::Soup::default();
        for j in 0..N {
            let i = j + 1;
            let mut quad = |p: V3, q: V3, r: V3, s: V3| soup.triangles.extend([[p, q, r], [p, r, s]]);
            quad(shaft(j, 0.0), shaft(i, 0.0), shaft(i, 10.0), shaft(j, 10.0));
            quad(shaft(j, 10.0), shaft(i, 10.0), head(i, 10.0), head(j, 10.0));
            quad(head(j, 10.0), head(i, 10.0), head(i, 30.0), head(j, 30.0));
            soup.triangles.push([[0.0, 0.0, 30.0], head(j, 30.0), head(i, 30.0)]);
            soup.triangles.push([[0.0; 3], shaft(i, 0.0), shaft(j, 0.0)]);
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_flat_that_runs_out_at_both_ends_is_a_cut_of_what_the_body_had_beyond_it() {
        let mesh = flatted();
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (_, model, _) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Pin");
        let blends = crate::blends::blends(&mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let part = Part::new(&mesh, &model, &sharp, &blends, 0.05);
        let cuts: Vec<Prism> = flats(&part).into_iter().filter_map(|c| if let Shape::Prism(p) = c.shape { Some(p) } else { None }).collect();
        assert_eq!(cuts.len(), 2);
        for p in &cuts {
            assert!((p.sketch.abs() - 15.0).abs() < 1e-6 && p.to.is_some_and(|t| t * p.sketch.signum() > 20.0), "{} {:?}", p.sketch, p.to);
            // Over the head alone, a little past its two ends, and across all of it.
            let w: Vec<V3> = p.outer.segs.iter().map(|s| p.frame.to3(s.start(), p.sketch)).collect();
            let span = |k: usize| w.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), q| (a.min(q[k]), b.max(q[k])));
            assert!((span(2).0 - 9.0).abs() < 1e-6 && (span(2).1 - 31.0).abs() < 1e-6, "{w:?}");
            assert!(span(0).0 < -20.0 && span(0).1 > 20.0, "{w:?}");
        }
    }
}
