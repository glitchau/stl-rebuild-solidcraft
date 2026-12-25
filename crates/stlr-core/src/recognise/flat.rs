//! Flats cut across a turned body (T6, decision 9-p3d.1): a plane along the body's axis, nearer it
//! than the body's radius, that runs out at both of the body's ends. Every edge round it is convex,
//! so it is no floor of a step ([`super::extrude`]) and no cap of a prism the tree needs: the
//! golden sensor lid's two flats, 58 mm apart on its 64 mm head.

use crate::faces::EdgeKind;
use crate::geom;
use crate::profile::{Loop, Seg};
use crate::surface::Surface;

use super::{Candidate, Frame, Kind, Part, Prism, Shape};

/// How far a cut's sketch goes past a body of this radius: a quarter of it, in whole millimetres,
/// so a body made 10% larger is still cut right across (decision 9-p3d.2).
pub(super) fn past(radius: f64) -> f64 {
    if radius >= 4.0 { (0.25 * radius).ceil() } else { 0.25 * radius }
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
    let p = past(radius);
    let (lo, hi) = part.sharp_span(f, axis);
    // Nothing of the part may stand where the cut goes.
    let clear = |a: f64, b: f64| !part.mesh.vertices.iter().any(|v| side * (frame.level(*v) - h) > part.tol && (a..=b).contains(&geom::dot(*v, axis)));
    if !clear(lo - p, hi + p) {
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

    /// A shaft 20 across from z 0 to 10, with two grooves round it, and a head 40 across from z 10 to 30, and two flats on the
    /// head at y 18 and y -18. The head's top rim is chamfered 1 mm.
    fn flatted() -> crate::mesh::Mesh {
        const N: usize = 96;
        let a = |j: usize| std::f64::consts::TAU * (j % N) as f64 / N as f64;
        // A column at each flat's two ends.
        let end = |r: f64| (18.0 / r).asin();
        let turn = |j: usize| {
            let t = a(j);
            [end(20.0), end(19.0)].into_iter().flat_map(|e| [e, std::f64::consts::PI - e, std::f64::consts::PI + e, std::f64::consts::TAU - e]).find(|e| (t - e).abs() < 0.5 * std::f64::consts::TAU / N as f64).unwrap_or(t)
        };
        let shaft = |j: usize, q: [f64; 2]| [q[0] * turn(j).cos(), q[0] * turn(j).sin(), q[1]];
        let grooved: &[[f64; 2]] = &[[10.0, 0.0], [10.0, 3.0], [7.0, 3.0], [7.0, 5.0], [10.0, 5.0], [10.0, 7.0], [8.0, 7.0], [8.0, 10.0]];
        // Out to radius `most`, or to the flat.
        let head = |j: usize, most: f64, z: f64| {
            let (x, y) = (turn(j).cos(), turn(j).sin());
            let r = if most * y.abs() >= 18.0 - 1e-9 { 18.0 / y.abs() } else { most };
            [r * x, r * y, z]
        };
        // Where the head's side ends: at the chamfer, or on the flat where the chamfer has run out.
        let rim = |j: usize| {
            let p = head(j, 20.0, 0.0);
            let r = p[0].hypot(p[1]);
            if r <= 19.0 + 1e-9 { head(j, 19.0, 30.0) } else { head(j, 20.0, 49.0 - r) }
        };
        let mut soup = crate::stl::Soup::default();
        for j in 0..N {
            let i = j + 1;
            let mut quad = |p: V3, q: V3, r: V3, s: V3| soup.triangles.extend([[p, q, r], [p, r, s]].into_iter().filter(|t| t[0] != t[1] && t[1] != t[2] && t[2] != t[0]));
            for w in grooved.windows(2) {
                quad(shaft(j, w[0]), shaft(i, w[0]), shaft(i, w[1]), shaft(j, w[1]));
            }
            quad(shaft(j, [8.0, 10.0]), shaft(i, [8.0, 10.0]), head(i, 20.0, 10.0), head(j, 20.0, 10.0));
            quad(head(j, 20.0, 10.0), head(i, 20.0, 10.0), head(i, 20.0, 20.0), head(j, 20.0, 20.0));
            quad(head(j, 20.0, 20.0), head(i, 20.0, 20.0), rim(i), rim(j));
            quad(rim(j), rim(i), head(i, 19.0, 30.0), head(j, 19.0, 30.0));
            soup.triangles.push([[0.0, 0.0, 30.0], head(j, 19.0, 30.0), head(i, 19.0, 30.0)]);
            soup.triangles.push([[0.0; 3], shaft(i, [10.0, 0.0]), shaft(j, [10.0, 0.0])]);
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
            assert!((p.sketch.abs() - 18.0).abs() < 1e-6 && p.to.is_some_and(|t| t * p.sketch.signum() > 20.0), "{} {:?}", p.sketch, p.to);
            // Over the head's length and across all of it, 5 mm past each.
            let w: Vec<V3> = p.outer.segs.iter().map(|s| p.frame.to3(s.start(), p.sketch)).collect();
            let span = |k: usize| w.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), q| (a.min(q[k]), b.max(q[k])));
            assert!((span(2).0 - 5.0).abs() < 1e-6 && (span(2).1 - 35.0).abs() < 1e-6, "{w:?}");
            assert!((span(0).0 + 25.0).abs() < 1e-6 && (span(0).1 - 25.0).abs() < 1e-6, "{w:?}");
        }
    }

    #[test]
    fn a_heads_rim_is_chamfered_whole_before_its_flats_are_cut() {
        let (tree, off, _) = crate::assemble::search::search_tree(&flatted(), 0.05, u64::MAX, crate::assemble::search::WORK, "Pin");
        let ids: Vec<&str> = tree.program.features.iter().map(|f| f.id.as_str()).collect();
        assert_eq!(ids, ["Base", "Chamfer 1", "Step 1", "Step 2"]);
        assert!(off < 1e-3, "{off}");
        let crate::program::Op::Chamfer(c) = &tree.program.features[1].op else { panic!("a chamfer") };
        assert_eq!(c.edges.len(), 1);
    }
}
