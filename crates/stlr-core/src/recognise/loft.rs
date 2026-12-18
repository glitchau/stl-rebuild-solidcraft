//! Lofts (issue #9, part 7c; decision 9-p7c.1): a ring of side faces between two planar section
//! loops, square to one direction, that no prism, tapered prism or revolve makes. The ring is the
//! faces that are not caps of the direction, connected through the mesh's edges; its two open
//! ends are the sections, each read as lines, arcs or a circle.

use std::collections::HashMap;

use crate::geom::{self, V3};
use crate::profile::Loop;
use crate::surface::Surface;

use super::{Candidate, Frame, Kind, Part, Shape};

/// A loft through two sections on planes square to the frame's normal.
#[derive(Debug, Clone)]
pub struct LoftShape {
    pub frame: Frame,
    /// The sections' levels along the normal, lower first, and their loops.
    pub levels: [f64; 2],
    pub loops: [Loop; 2],
    /// Whether it adds material (else it cuts).
    pub adds: bool,
}

/// The lofts along `d`.
pub fn along(part: &Part, d: V3) -> Vec<Candidate> {
    let frame = Frame::along(d);
    let mesh = part.mesh;
    let n = part.model.faces.len();
    let side: Vec<bool> = (0..n as u32).map(|f| part.sharp.kept(f) && part.cap_side(f, d).is_none()).collect();
    // Each mesh edge of a side face's triangles: the faces it borders, and its way round.
    let mut face_of = vec![u32::MAX; mesh.triangles.len()];
    for (f, face) in part.model.faces.iter().enumerate() {
        for &t in &face.triangles {
            face_of[t as usize] = f as u32;
        }
    }
    let mut edges: HashMap<(u32, u32), Vec<(u32, u32, u32)>> = HashMap::new();
    for (t, tri) in mesh.triangles.iter().enumerate() {
        let f = face_of[t];
        if f == u32::MAX || !side[f as usize] {
            continue;
        }
        for k in 0..3 {
            let (a, b) = (tri[k], tri[(k + 1) % 3]);
            edges.entry((a.min(b), a.max(b))).or_default().push((f, a, b));
        }
    }
    // Side faces sharing an edge are one ring.
    let mut parent: Vec<u32> = (0..n as u32).collect();
    fn root(p: &mut [u32], mut x: u32) -> u32 {
        while p[x as usize] != x {
            p[x as usize] = p[p[x as usize] as usize];
            x = p[x as usize];
        }
        x
    }
    for uses in edges.values() {
        for w in uses.windows(2) {
            let (a, b) = (root(&mut parent, w[0].0), root(&mut parent, w[1].0));
            parent[a as usize] = b;
        }
    }
    let mut rings: HashMap<u32, Vec<u32>> = HashMap::new();
    for f in (0..n as u32).filter(|&f| side[f as usize]) {
        rings.entry(root(&mut parent, f)).or_default().push(f);
    }
    let mut out = Vec::new();
    for faces in rings.into_values() {
        // Walls a prism makes, drafted or not, and surfaces a revolve makes, are theirs.
        if faces.iter().all(|&f| part.lean(f, d).is_some()) || faces.iter().all(|&f| matches!(part.surface(f), Some(Surface::Cylinder { .. } | Surface::Cone { .. } | Surface::Sphere { .. } | Surface::Torus { .. }))) {
            continue;
        }
        let root_f = root(&mut parent, faces[0]);
        // The ring's open ends: edges of its triangles used once, chained the way they run.
        let mut next: HashMap<u32, u32> = HashMap::new();
        for uses in edges.values() {
            if let [(f, a, b)] = uses.as_slice()
                && root(&mut parent, *f) == root_f
            {
                next.insert(*a, *b);
            }
        }
        let Some(ends) = chains(next) else { continue };
        if let Some(c) = loft(part, &frame, &faces, &ends) {
            out.push(c);
        }
    }
    out
}

/// The closed chains of `next` (each vertex to the one after it), or `None` where one doesn't close.
fn chains(mut next: HashMap<u32, u32>) -> Option<Vec<Vec<u32>>> {
    let mut out = Vec::new();
    while let Some(&start) = next.keys().next() {
        let mut chain = vec![start];
        let mut at = next.remove(&start)?;
        while at != start {
            chain.push(at);
            at = next.remove(&at)?;
        }
        out.push(chain);
    }
    Some(out)
}

/// The loft of a ring whose open ends are `ends`: two closed loops, each on one level, the levels
/// apart.
fn loft(part: &Part, frame: &Frame, faces: &[u32], ends: &[Vec<u32>]) -> Option<Candidate> {
    let [a, b] = ends else { return None };
    let tol = part.tol.max(1e-6);
    let level = |chain: &[u32]| -> Option<f64> {
        let hs: Vec<f64> = chain.iter().map(|&v| frame.level(part.mesh.vertices[v as usize])).collect();
        let (lo, hi) = hs.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), &x| (l.min(x), h.max(x)));
        (hi - lo <= tol).then(|| 0.5 * (lo + hi))
    };
    let (la, lb) = (level(a)?, level(b)?);
    if (la - lb).abs() <= 10.0 * tol {
        return None;
    }
    let ((l0, c0), (l1, c1)) = if la < lb { ((la, a), (lb, b)) } else { ((lb, b), (la, a)) };
    let flat = |chain: &[u32]| -> Vec<[f64; 2]> { chain.iter().map(|&v| frame.to2(part.mesh.vertices[v as usize])).collect() };
    let (p0, p1) = (flat(c0), flat(c1));
    let loops = [crate::slice::read_loop(&p0, tol), crate::slice::read_loop(&p1, tol)];
    if loops.iter().any(|l| l.segs.is_empty() || l.area() <= tol * tol) {
        return None;
    }
    // It adds when its faces look away from the middle of its sections.
    let mid = p0.iter().chain(&p1).fold([0.0, 0.0], |s, q| [s[0] + q[0], s[1] + q[1]]);
    let mid = [mid[0] / (p0.len() + p1.len()) as f64, mid[1] / (p0.len() + p1.len()) as f64];
    let mut away = 0.0;
    for &f in faces {
        for &t in &part.model.faces[f as usize].triangles {
            let (Some((nrm, area)), Some(c)) = (part.mesh.normal_area(t as usize), part.mesh.corners(t as usize)) else { continue };
            let q = frame.to2(geom::scale(geom::add(c[0], geom::add(c[1], c[2])), 1.0 / 3.0));
            let m = frame.to2(nrm);
            away += area * (m[0] * (q[0] - mid[0]) + m[1] * (q[1] - mid[1]));
        }
    }
    let adds = away > 0.0;
    // The caps it makes: next to the ring at its ends, facing out of it. The faces it stands on:
    // next to it at an end, facing the other way.
    let d = frame.normal;
    let (mut caps, mut needs) = (Vec::new(), Vec::new());
    for &f in faces {
        for (g, _) in part.sharp.neighbours(f) {
            let Some(side) = part.cap_side(g, d) else { continue };
            let at = part.level(g, d);
            let end = if (at - l0).abs() <= tol { -1.0 } else if (at - l1).abs() <= tol { 1.0 } else { continue };
            let list = if (side == end) == adds { &mut caps } else { &mut needs };
            if !list.contains(&g) {
                list.push(g);
            }
        }
    }
    let mut explained = faces.to_vec();
    explained.extend(caps);
    Some(Candidate {
        kind: Kind::Loft,
        shape: Shape::Loft(LoftShape { frame: *frame, levels: [l0, l1], loops, adds }),
        faces: explained,
        walls: Vec::new(),
        needs,
        short: Vec::new(),
        confidence: 0.8,
    })
}
