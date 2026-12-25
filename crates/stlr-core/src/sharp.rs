//! The sharp model (DESIGN.md §4.3): the face model with its blends taken out. Each fillet and
//! chamfer face is set aside, and the two faces it joined (its supports) meet again along the
//! sharp edge it replaced, with the blend's convexity. A face that only touched a blend at the
//! blend's end (a cap across a rounded vertical edge) just loses that run: its neighbours on
//! either side now meet at the sharp corner. Recognisers read the sharp model, so a rounded boss
//! reads as a boss and a chamfered hole as a hole; the blends come back last, as features.

use crate::blends::{BlendKind, Blends};
use crate::faces::{EdgeKind, FaceModel};
use crate::geom::{self, V3};
use crate::surface::Surface;

/// One run of a face's boundary in the sharp model.
#[derive(Debug, Clone)]
pub struct SharpEdge {
    /// The face on the other side (`u32::MAX`: none).
    pub other: u32,
    pub kind: EdgeKind,
    /// The run's points as the mesh has them (along the blend, for a restored edge).
    pub points: Vec<V3>,
    /// Restored: the mesh had a blend here, and the sharp edge is where the supports meet.
    pub restored: bool,
}

#[derive(Debug, Clone)]
pub struct SharpLoop {
    pub edges: Vec<SharpEdge>,
    pub outer: bool,
}

#[derive(Debug, Clone, Default)]
pub struct SharpModel {
    /// For each face of the face model, the blend it is (index into `Blends::blends`).
    pub blend_of: Vec<Option<usize>>,
    /// Faces explained with the blends though not blends themselves: rolling-ball and setback
    /// corner patches, which every fillet meeting there makes.
    pub corner_patch: Vec<bool>,
    /// Rounds no blend explains (decision 190): out of the sharp model, and gaps in the tree.
    pub unsized_round: Vec<bool>,
    /// Slivers (decision 6-p9.1): faces narrower than the tolerance, which other exporters' meshes
    /// leave along edges. Out of the loops: the two faces along a sliver's long sides meet where it
    /// was (decision 6-p9c.1), and a face at its end loses that run, as at a corner patch.
    pub sliver: Vec<bool>,
    /// Each face's loops with the blends taken out (empty for a blend).
    pub loops: Vec<Vec<SharpLoop>>,
}

impl SharpModel {
    /// Whether the face is part of the sharp model (not a blend or a corner patch).
    pub fn kept(&self, f: u32) -> bool {
        self.blend_of.get(f as usize).is_some_and(Option::is_none)
            && !self.corner_patch.get(f as usize).copied().unwrap_or(false)
            && !self.unsized_round.get(f as usize).copied().unwrap_or(false)
            && !self.sliver.get(f as usize).copied().unwrap_or(false)
    }

    /// The faces next to `f` in the sharp model, with the edge's kind (each once).
    pub fn neighbours(&self, f: u32) -> Vec<(u32, EdgeKind)> {
        let mut out: Vec<(u32, EdgeKind)> = Vec::new();
        for l in self.loops.get(f as usize).map(Vec::as_slice).unwrap_or(&[]) {
            for e in &l.edges {
                if e.other != u32::MAX && !out.iter().any(|(o, _)| *o == e.other) {
                    out.push((e.other, e.kind));
                }
            }
        }
        out
    }
}

/// The sharp model of `model` with `blends` taken out, and faces narrower than `tol`.
pub fn sharp(model: &FaceModel, blends: &Blends, tol: f64) -> SharpModel {
    let n = model.faces.len();
    let mut blend_of = vec![None; n];
    let area = |f: u32| model.faces.get(f as usize).map_or(0.0, |x| x.area);
    for (i, b) in blends.blends.iter().enumerate() {
        // A "chamfer" joining a chamfer no bigger than itself, or cutting as far into a face as
        // the face is wide, is a face of the shape (a top between two chamfers, a hexagon's side
        // between two others), not a cut-off edge (decision 186).
        let chamfer_face = |f: u32| blends.blends.iter().find(|x| x.face == f && matches!(x.kind, BlendKind::Chamfer { .. }));
        if let BlendKind::Chamfer { d1, d2 } = b.kind {
            let joins_chamfer = b.supports.iter().any(|&s| chamfer_face(s).is_some() && area(s) <= area(b.face));
            let wide = [(b.supports[0], d1), (b.supports[1], d2)].iter().any(|&(s, d)| width(model, s, &b.sharp_edge).is_some_and(|w| d >= 0.9 * w));
            if joins_chamfer || wide {
                continue;
            }
        }
        if let Some(slot) = blend_of.get_mut(b.face as usize) {
            *slot = Some(i);
        }
    }
    // Corner patches: small curved or freeform faces that meet only blends, other such patches,
    // or faces they run into tangentially (a setback corner's patches, which the exporter can
    // split into many small pieces). Found as what is left of the small curved faces once those
    // that meet anything else are taken out, until none is.
    let total: f64 = model.faces.iter().map(|f| f.area).sum::<f64>().max(1e-12);
    // A face a blend rounds is a face of the shape (a slot's round end), never a patch.
    let supports: Vec<u32> = blends.blends.iter().flat_map(|b| b.supports).collect();
    let mut corner_patch: Vec<bool> =
        (0..n).map(|f| blend_of[f].is_none() && !matches!(model.faces[f].surface, Some(Surface::Plane { .. })) && model.faces[f].area < 0.02 * total && !supports.contains(&(f as u32))).collect();
    // Unsized rounds (decision 190): a torus, cone, sphere or freeform face that runs into two or
    // more faces tangentially, which the blend finder could not size, comes out with the blends:
    // the corner it rounds is left sharp, and the face is reported as a gap.
    let round: Vec<bool> = (0..n)
        .map(|f| {
            blend_of[f].is_none()
                && !supports.contains(&(f as u32))
                && !matches!(model.faces[f].surface, Some(Surface::Plane { .. } | Surface::Cylinder { .. }))
                && model.loops.get(f).is_some_and(|ls| {
                    let mut tangent: Vec<u32> = ls.iter().flat_map(|l| l.edges.iter()).filter(|e| e.kind == EdgeKind::Tangent && e.other != u32::MAX).map(|e| e.other).collect();
                    tangent.sort_unstable();
                    tangent.dedup();
                    tangent.len() >= 2
                })
        })
        .collect();
    loop {
        let mut changed = false;
        for f in 0..n {
            if !corner_patch[f] {
                continue;
            }
            let ok = model.loops.get(f).is_some_and(|ls| {
                let edges: Vec<_> = ls.iter().flat_map(|l| l.edges.iter()).collect();
                let touches_blend = edges.iter().any(|e| blend_of.get(e.other as usize).is_some_and(Option::is_some));
                touches_blend
                    && edges.iter().all(|e| {
                        let o = e.other as usize;
                        blend_of.get(o).is_some_and(Option::is_some) || corner_patch.get(o).copied().unwrap_or(false) || e.kind == EdgeKind::Tangent
                    })
            });
            if !ok {
                corner_patch[f] = false;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    for s in &blends.setbacks {
        for f in setback_pieces(model, blends, &blend_of, s) {
            corner_patch[f as usize] = true;
        }
    }
    let unsized_round: Vec<bool> = (0..n).map(|f| round[f] && !corner_patch[f]).collect();
    // A sliver: twice its area over its boundary's length (a strip's width) under the tolerance.
    let sliver: Vec<bool> = (0..n)
        .map(|f| {
            let rim: f64 = model.loops.get(f).map_or(0.0, |ls| ls.iter().flat_map(|l| l.edges.iter()).flat_map(|e| e.points.windows(2)).map(|w| crate::geom::norm(crate::geom::sub(w[1], w[0]))).sum());
            blend_of[f].is_none() && rim > 0.0 && 2.0 * model.faces[f].area / rim < tol
        })
        .collect();
    let aside: Vec<bool> = (0..n).map(|f| corner_patch[f] || unsized_round[f] || sliver[f]).collect();
    let sides: Vec<Option<Sides>> = (0..n).map(|f| if sliver[f] { sides_of(model, f) } else { None }).collect();
    let mut loops = Vec::with_capacity(n);
    for f in 0..n {
        if blend_of[f].is_some() || aside[f] {
            loops.push(Vec::new());
            continue;
        }
        let mut out = Vec::new();
        for l in model.loops.get(f).map(Vec::as_slice).unwrap_or(&[]) {
            let mut edges: Vec<SharpEdge> = Vec::new();
            for e in &l.edges {
                let (other, kind) = across_slivers(f as u32, (e.other, e.kind), &sides);
                let resolved = resolve(f as u32, other, kind, &blend_of, &aside, blends, 0);
                let Some((other, kind, restored)) = resolved else { continue };
                // Runs that now have the same neighbour are one.
                if let Some(last) = edges.last_mut()
                    && last.other == other
                {
                    last.points.extend(e.points.iter().skip(1).copied());
                    last.restored |= restored;
                    continue;
                }
                edges.push(SharpEdge { other, kind, points: e.points.clone(), restored });
            }
            // The last run and the first may be one.
            if edges.len() > 1
                && let (Some(first), Some(last)) = (edges.first(), edges.last())
                && first.other == last.other
                && let Some(last) = edges.pop()
            {
                let mut pts = last.points;
                pts.extend(edges[0].points.iter().skip(1).copied());
                edges[0].points = pts;
                edges[0].restored |= last.restored;
            }
            if !edges.is_empty() {
                out.push(SharpLoop { edges, outer: l.outer });
            }
        }
        loops.push(out);
    }
    SharpModel { blend_of, corner_patch, unsized_round, sliver, loops }
}

/// The two faces along a sliver's long sides, each with the kind of the edge between them.
type Sides = [(u32, EdgeKind); 2];

/// The two faces that sliver `s` runs along the furthest.
fn sides_of(model: &FaceModel, s: usize) -> Option<Sides> {
    let mut along: Vec<(u32, f64, EdgeKind)> = Vec::new();
    for e in model.loops.get(s)?.iter().flat_map(|l| &l.edges).filter(|e| e.other != u32::MAX) {
        let long: f64 = e.points.windows(2).map(|w| crate::geom::norm(crate::geom::sub(w[1], w[0]))).sum();
        match along.iter_mut().find(|a| a.0 == e.other) {
            Some(a) => a.1 += long,
            None => along.push((e.other, long, e.kind)),
        }
    }
    along.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let [a, b, ..] = along.as_slice() else { return None };
    Some([(a.0, a.2), (b.0, b.2)])
}

/// The face `f` meets where its run lies along `other`, and how: past a sliver, the face on the
/// sliver's other long side (decision 6-p9c.1). Unchanged, so that the run goes, where `f` only
/// touches the sliver's end, or where the sliver is a step between two faces that never meet.
fn across_slivers(f: u32, (other, kind): (u32, EdgeKind), sides: &[Option<Sides>]) -> (u32, EdgeKind) {
    let (mut from, mut at, mut bend) = (f, other, kind);
    for _ in 0..4 {
        let Some(Some([a, b])) = sides.get(at as usize) else { return (at, bend) };
        let next = if a.0 == from {
            b
        } else if b.0 == from {
            a
        } else {
            break;
        };
        bend = match (bend, next.1) {
            (EdgeKind::Tangent, k) | (k, EdgeKind::Tangent) => k,
            (k, l) if k == l => k,
            _ => break,
        };
        (from, at) = (at, next.0);
        if at == f {
            break;
        }
    }
    (other, kind)
}

/// What `f`'s run along `other` becomes with the blends out: the face across it, the kind and
/// whether it was restored; `None` when the run goes (it touched a blend at the blend's end).
/// The pieces of a setback corner's patch (decision 129-p18.1): the curved faces that lie in the
/// box its fillets stop short of, reached from those fillets through each other. On a coarse mesh
/// the patch comes apart into small tori and cones that meet the flats beside them at a bend.
pub(crate) fn setback_pieces(model: &FaceModel, blends: &Blends, blend_of: &[Option<usize>], s: &crate::blends::Setback) -> Vec<u32> {
    let fillets: Vec<&crate::blends::Blend> = s.blends.iter().filter_map(|&i| blends.blends.get(i)).collect();
    let along: Vec<V3> = fillets.iter().filter_map(|b| geom::unit(geom::sub(*b.sharp_edge.last()?, *b.sharp_edge.first()?))).collect();
    // A piece can hold the first facets of the round beside it, so further than the setback. What
    // holds the search in is that it never crosses a flat face or a blend.
    let reach = 2.0 * s.distance;
    let inside = |f: u32| {
        model.loops.get(f as usize).is_some_and(|ls| {
            ls.iter().flat_map(|l| &l.edges).flat_map(|e| &e.points).all(|p| along.iter().all(|u| geom::dot(geom::sub(*p, s.vertex), *u).abs() <= reach))
        })
    };
    let beside = |f: u32| model.loops.get(f as usize).into_iter().flatten().flat_map(|l| &l.edges).map(|e| e.other).filter(|&o| o != u32::MAX);
    let mut out: Vec<u32> = Vec::new();
    let mut next: Vec<u32> = fillets.iter().map(|b| b.face).collect();
    while let Some(f) = next.pop() {
        for o in beside(f) {
            let curved = model.faces.get(o as usize).is_some_and(|x| !matches!(x.surface, Some(Surface::Plane { .. })));
            if curved && blend_of.get(o as usize).is_some_and(Option::is_none) && !out.contains(&o) && inside(o) {
                out.push(o);
                next.push(o);
            }
        }
    }
    out
}

fn resolve(f: u32, other: u32, kind: EdgeKind, blend_of: &[Option<usize>], corner_patch: &[bool], blends: &Blends, depth: usize) -> Option<(u32, EdgeKind, bool)> {
    // A corner patch goes, as a blend's end does.
    if corner_patch.get(other as usize).copied().unwrap_or(false) {
        return None;
    }
    let Some(Some(b)) = blend_of.get(other as usize) else { return Some((other, kind, false)) };
    let blend = blends.blends.get(*b)?;
    let [s1, s2] = blend.supports;
    let across = if s1 == f {
        s2
    } else if s2 == f {
        s1
    } else {
        return None;
    };
    let kind = if blend.convex { EdgeKind::Convex } else { EdgeKind::Concave };
    // A support that is itself a blend (a chamfer along a round): through it, once more.
    if depth < 3
        && let Some(Some(_)) = blend_of.get(across as usize)
    {
        return resolve(f, across, kind, blend_of, corner_patch, blends, depth + 1).map(|(o, _, _)| (o, kind, true));
    }
    Some((across, kind, true))
}

/// How wide face `f` is across a straight `edge` lying along it: its vertices' spread square to
/// the edge, in its plane.
fn width(model: &FaceModel, f: u32, edge: &[V3]) -> Option<f64> {
    let (_, n) = plane_of(model, f)?;
    let along = crate::geom::unit(crate::geom::sub(*edge.last()?, *edge.first()?))?;
    let across = crate::geom::unit(crate::geom::cross(n, along))?;
    let mut lo = f64::INFINITY;
    let mut hi = f64::NEG_INFINITY;
    // The face's boundary points stand for its vertices.
    for l in model.loops.get(f as usize)? {
        for e in &l.edges {
            for p in &e.points {
                let x = crate::geom::dot(*p, across);
                lo = lo.min(x);
                hi = hi.max(x);
            }
        }
    }
    (hi > lo).then_some(hi - lo)
}

/// The plane of a face, when it is one.
pub fn plane_of(model: &FaceModel, f: u32) -> Option<(V3, V3)> {
    match model.faces.get(f as usize)?.surface.as_ref()? {
        Surface::Plane { point, normal } => Some((*point, *normal)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom;

    /// A block (x 0 to 20, y 0 to 10) whose top steps up 0.01 at x 10: z 10 to its right and
    /// 10.01 to its left, the riser between them a strip 0.01 tall.
    fn stepped() -> crate::mesh::Mesh {
        prism(&[[0.0, 0.0], [20.0, 0.0], [20.0, 10.0], [10.0, 10.0], [10.0, 10.01], [0.0, 10.01]])
    }

    /// `pts` (x, z), counter-clockwise and star-shaped from the first, drawn from y 0 to 10.
    fn prism(pts: &[[f64; 2]]) -> crate::mesh::Mesh {
        let mut soup = crate::stl::Soup::default();
        let mut push = |t: [V3; 3], out: V3| {
            let n = geom::cross(geom::sub(t[1], t[0]), geom::sub(t[2], t[0]));
            soup.triangles.push(if geom::dot(n, out) >= 0.0 { t } else { [t[0], t[2], t[1]] });
        };
        let at = |p: [f64; 2], y: f64| [p[0], y, p[1]];
        // The two ends: a fan from the first corner (the profile is star-shaped from it).
        for k in 1..pts.len() - 1 {
            push([at(pts[0], 0.0), at(pts[k], 0.0), at(pts[k + 1], 0.0)], [0.0, -1.0, 0.0]);
            push([at(pts[0], 10.0), at(pts[k], 10.0), at(pts[k + 1], 10.0)], [0.0, 1.0, 0.0]);
        }
        // The sides along y, each facing out of the profile (it runs counter-clockwise).
        for k in 0..pts.len() {
            let (a, b) = (pts[k], pts[(k + 1) % pts.len()]);
            let out = [b[1] - a[1], 0.0, -(b[0] - a[0])];
            push([at(a, 0.0), at(b, 0.0), at(b, 10.0)], out);
            push([at(a, 0.0), at(b, 10.0), at(a, 10.0)], out);
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_strip_narrower_than_the_tolerance_never_breaks_a_loop() {
        let mesh = stepped();
        let model = crate::faces::faces(&mesh);
        let blends = crate::blends::blends(&mesh, &model);
        let riser = model.faces.iter().position(|f| matches!(f.surface, Some(Surface::Plane { normal, .. }) if normal[0].abs() > 0.99) && f.area < 1.0).expect("the riser") as u32;
        // At a tolerance wider than the strip it is set aside, and no loop runs along it.
        let coarse = sharp(&model, &blends, 0.05);
        assert!(coarse.sliver[riser as usize] && !coarse.kept(riser));
        assert!(coarse.loops.iter().flatten().flat_map(|l| l.edges.iter()).all(|e| e.other != riser));
        // At a finer one it is a face of the part.
        let fine = sharp(&model, &blends, 0.005);
        assert!(!fine.sliver[riser as usize] && fine.kept(riser));
        assert!(fine.loops.iter().flatten().flat_map(|l| l.edges.iter()).any(|e| e.other == riser));
    }

    #[test]
    fn two_faces_meet_across_the_sliver_between_them() {
        // A block (x 0 to 20, y and z 0 to 10) whose edge between top and right side is cut off
        // by a strip 0.01 wide.
        let mesh = prism(&[[0.0, 0.0], [20.0, 0.0], [20.0, 9.99], [19.995, 10.0], [0.0, 10.0]]);
        let model = crate::faces::faces(&mesh);
        let blends = Blends::default();
        let at = |k: usize, v: f64| model.faces.iter().position(|f| f.area > 1.0 && matches!(f.surface, Some(Surface::Plane { point, normal }) if normal[k].abs() > 0.9999 && (point[k] - v).abs() < 0.02)).expect("a face") as u32;
        let (top, side, end) = (at(2, 10.0), at(0, 20.0), at(1, 0.0));
        let coarse = sharp(&model, &blends, 0.05);
        assert_eq!(coarse.sliver.iter().filter(|s| **s).count(), 1);
        let with = |f: u32, g: u32| coarse.loops[f as usize].iter().flat_map(|l| &l.edges).filter(|e| e.other == g).map(|e| e.kind).collect::<Vec<_>>();
        assert_eq!((with(top, side), with(side, top)), (vec![EdgeKind::Convex], vec![EdgeKind::Convex]));
        // The end only touches the strip's end: that run goes.
        assert_eq!((with(end, top).len(), with(end, side).len(), coarse.loops[end as usize][0].edges.len()), (1, 1, 4));
    }
}
