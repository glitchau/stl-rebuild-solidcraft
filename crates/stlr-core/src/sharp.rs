//! The sharp model (DESIGN.md §4.3): the face model with its blends taken out. Each fillet and
//! chamfer face is set aside, and the two faces it joined (its supports) meet again along the
//! sharp edge it replaced, with the blend's convexity. A face that only touched a blend at the
//! blend's end (a cap across a rounded vertical edge) just loses that run: its neighbours on
//! either side now meet at the sharp corner. Recognisers read the sharp model, so a rounded boss
//! reads as a boss and a chamfered hole as a hole; the blends come back last, as features.

use crate::blends::{BlendKind, Blends};
use crate::faces::{EdgeKind, FaceModel};
use crate::geom::V3;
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
    /// Each face's loops with the blends taken out (empty for a blend).
    pub loops: Vec<Vec<SharpLoop>>,
}

impl SharpModel {
    /// Whether the face is part of the sharp model (not a blend or a corner patch).
    pub fn kept(&self, f: u32) -> bool {
        self.blend_of.get(f as usize).is_some_and(Option::is_none) && !self.corner_patch.get(f as usize).copied().unwrap_or(false)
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

/// The sharp model of `model` with `blends` taken out.
pub fn sharp(model: &FaceModel, blends: &Blends) -> SharpModel {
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
    // A face with no surface of its own whose every neighbour is a blend: a corner patch.
    let corner_patch: Vec<bool> = (0..n)
        .map(|f| {
            blend_of[f].is_none()
                && model.faces[f].surface.is_none()
                && model.loops.get(f).is_some_and(|ls| {
                    let others: Vec<u32> = ls.iter().flat_map(|l| l.edges.iter().map(|e| e.other)).collect();
                    !others.is_empty() && others.iter().all(|&o| blend_of.get(o as usize).is_some_and(Option::is_some))
                })
        })
        .collect();
    let mut loops = Vec::with_capacity(n);
    for f in 0..n {
        if blend_of[f].is_some() || corner_patch[f] {
            loops.push(Vec::new());
            continue;
        }
        let mut out = Vec::new();
        for l in model.loops.get(f).map(Vec::as_slice).unwrap_or(&[]) {
            let mut edges: Vec<SharpEdge> = Vec::new();
            for e in &l.edges {
                let resolved = resolve(f as u32, e.other, e.kind, &blend_of, blends, 0);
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
    SharpModel { blend_of, corner_patch, loops }
}

/// What `f`'s run along `other` becomes with the blends out: the face across it, the kind and
/// whether it was restored; `None` when the run goes (it touched a blend at the blend's end).
fn resolve(f: u32, other: u32, kind: EdgeKind, blend_of: &[Option<usize>], blends: &Blends, depth: usize) -> Option<(u32, EdgeKind, bool)> {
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
        return resolve(f, across, kind, blend_of, blends, depth + 1).map(|(o, _, _)| (o, kind, true));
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
