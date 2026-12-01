//! Rounded edges along a 2.5D part's caps: built sharp first, then each cap edge the STL shows as
//! rounded gets a Fillet feature, one per radius. The edges are the rebuilt body's own (from
//! `model.edges`), so every pick lands on a real edge.

use serde_json::{Value, json};
use stlr_core::deviation::Tree;
use stlr_core::geom::{self, V3};
use stlr_core::profile;

use crate::features::{Params, probe_size, step, try_sized};
use crate::rebuild::{Context, round3, round_len};

/// What the STL has at a 90° edge, measured from the sharp corner, with `u` the distance from
/// the cap's plane and `v` from the side face's: where the cut meets the cap (`a`, the nearest cap
/// vertex) and the side (`b`), and the gap between the sharp corner and the STL. A round of
/// radius r has a = b = r and a gap of r(√2 − 1); a chamfer has a gap of ab/√(a² + b²). The
/// nearer prediction decides. A round's radius then comes from its own vertices where it has
/// some: each at (u, v) on it gives r = u + v + √(2uv) (its centre line is r from both planes).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Cut {
    Round(f64),
    /// Distances along the cap (`up` side) and along the side face.
    Chamfer(f64, f64),
}

/// `straight`: the edge is straight, so the faces' boundary lines run along all of it and their
/// vertices anywhere along it count; a curved edge's only near its middle.
#[allow(clippy::too_many_arguments)]
/// `circle`: the edge is a whole circle (its centre and radius): then the side face is a cylinder,
/// distances from it are measured as differences from the radius, and the corners all round it
/// count (golden hex-bolt-blank's chamfered shank end read as a round from the flat plane).
fn cut_at(points: &[V3], corner: V3, along: V3, up: V3, side: V3, half_length: f64, straight: bool, gap: f64, circle: Option<(V3, f64)>, flat: f64) -> Option<Cut> {
    let reach_t = if straight || circle.is_some() { half_length + 1e-6 } else { 2.0 * gap / (std::f64::consts::SQRT_2 - 1.0) };
    // The deepest a cut of this gap can reach into either face: a round's radius is 2.41 times
    // its gap, more than any chamfer's sides.
    let depth = 2.6 * gap;
    let (mut a, mut b) = (f64::INFINITY, f64::INFINITY);
    let mut inside: Vec<[f64; 2]> = Vec::new();
    for p in points {
        let w = geom::sub(*p, corner);
        let (t, u, v) = match circle {
            Some((centre, radius)) => {
                let c = geom::sub(*p, centre);
                let radial = geom::norm(geom::sub(c, geom::scale(up, geom::dot(c, up))));
                (geom::dot(w, along).abs(), geom::dot(w, up).abs(), (radius - radial).abs())
            }
            None => (geom::dot(w, along).abs(), geom::dot(w, up).abs(), geom::dot(w, side).abs()),
        };
        if t > reach_t || u > depth || v > depth {
            continue;
        }
        match (u <= flat, v <= flat) {
            // On the cap: how far its edge is from the sharp corner.
            (true, false) => a = a.min(v),
            // On the side face.
            (false, true) => b = b.min(u),
            (false, false) => inside.push([u, v]),
            (true, true) => {}
        }
    }
    if !a.is_finite() || !b.is_finite() {
        return None;
    }
    // What each reading predicts for the gap at the sharp corner.
    let r = 0.5 * (a + b);
    let round_gap = r * (std::f64::consts::SQRT_2 - 1.0);
    let chamfer_gap = a * b / (a * a + b * b).sqrt();
    if (chamfer_gap - gap).abs() < (round_gap - gap).abs() {
        // `a` is the cut's width on the cap, `b` on the side face.
        return Some(Cut::Chamfer(a, b));
    }
    // A round: from the vertices on it where there are some (exact), else from where it meets
    // the faces.
    let mut radii: Vec<f64> = inside.iter().map(|[u, v]| u + v + (2.0 * u * v).sqrt()).collect();
    radii.sort_by(f64::total_cmp);
    Some(Cut::Round(radii.get(radii.len() / 2).copied().unwrap_or(r)))
}

/// A run of rounded edges: its root, edge middles, and the radii read on its straight and its
/// curved edges.
type Outline = (usize, Vec<V3>, Vec<f64>, Vec<f64>);

/// Fillet features on the cap edges the STL shows as rounded.
pub fn build(ctx: &Context, params: &mut Params, body: &str, features: &mut Vec<Value>, notes: &mut Vec<String>) -> Result<(), String> {
    let d = ctx.prism.direction.d;
    let tol = ctx.settings.tolerance;
    let edges = step("model.edges", json!({"body": body}))?;
    let stl_tris: Vec<[V3; 3]> = (0..ctx.mesh.triangles.len()).filter_map(|t| ctx.mesh.corners(t)).collect();
    let tree = Tree::new(stl_tris);
    let v3 = |v: &Value| -> Option<V3> { Some([v[0].as_f64()?, v[1].as_f64()?, v[2].as_f64()?]) };
    let eps = 1e-4 * (1.0 + ctx.prism.levels.iter().fold(0.0f64, |m, l| m.max(l.abs())));
    // (edge middle, radius, start, end, straight)
    let mut rounded: Vec<(V3, f64, V3, V3, bool)> = Vec::new();
    // (edge middle, distance along the cap, along the side)
    let mut chamfers: Vec<(V3, f64, f64)> = Vec::new();
    for e in edges["edges"].as_array().map(Vec::as_slice).unwrap_or(&[]) {
        let (Some(a), Some(m), Some(b)) = (v3(&e["start"]), v3(&e["mid"]), v3(&e["end"])) else { continue };
        let h = geom::dot(m, d);
        let on_cap = ctx.prism.levels.iter().any(|l| [a, m, b].iter().all(|p| (geom::dot(*p, d) - l).abs() <= eps));
        if !on_cap {
            continue;
        }
        // The STL's distance from the sharp edge: about 0.41 r for a round, 0 for a sharp edge.
        let Some((gap, _)) = tree.nearest(m) else { continue };
        // (Up to the tolerance it is the STL's own facets cutting inside a curved edge.)
        if gap <= tol.max(0.005) {
            continue;
        }
        // The edge's direction at its middle (an arc's chord is parallel to its middle tangent),
        // and the side face's normal: square to the edge and to the direction.
        let chord = geom::sub(b, a);
        let mut circle = None;
        let (along, straight_edge, half) = match geom::unit(chord) {
            Some(t) => {
                let straight = geom::norm(geom::cross(geom::sub(m, a), t)) <= 1e-6 * (1.0 + geom::norm(chord));
                (t, straight, 0.5 * geom::norm(chord))
            }
            // A closed edge (a full circle on a cap: a round bar's chamfered or rounded end, golden
            // hex-bolt-blank): its middle is opposite its start, so the centre is halfway between,
            // and the edge runs square to the radius there. Measured over a short arc round it.
            None => {
                let centre = geom::scale(geom::add(a, m), 0.5);
                let Some(t) = geom::unit(geom::cross(d, geom::sub(m, centre))) else { continue };
                circle = Some((centre, geom::norm(geom::sub(m, centre))));
                (t, false, f64::INFINITY)
            }
        };
        let Some(side) = geom::unit(geom::cross(along, d)) else { continue };
        // On a face: within 0.1 µm. Looser (a twentieth of the tolerance, for rebuilt edges a few
        // microns off the STL's faces) misread golden rounded-slot's rounds as an oversized
        // chamfer, which SolidCraft refused, ending the run (#24815); arcs measured from their
        // circle broke the rounded-plate test. Both are left for later (decision 103).
        let flat = 1e-4;
        let Some(cut) = cut_at(&ctx.mesh.vertices, m, along, d, side, half, straight_edge, gap, circle, flat) else {
            notes.push(format!("the rounded edge at {:?} could not be measured", round3(m)));
            continue;
        };
        let _ = h;
        let r = match cut {
            Cut::Round(r) => r,
            Cut::Chamfer(cu, cv) => {
                chamfers.push((m, cu, cv));
                continue;
            }
        };
        rounded.push((m, r, a, b, straight_edge));
    }
    // Rounded edges that meet end to end are one round along an outline: one radius for all of
    // them (the median: a curved edge measures a little off), and one feature, since a second
    // feature on a round the first already made through its tangent chain finds no edge.
    let n = rounded.len();
    let mut chain: Vec<usize> = (0..n).collect();
    let find = |chain: &mut Vec<usize>, mut i: usize| {
        while let Some(&p) = chain.get(i) {
            if p == i {
                break;
            }
            i = p;
        }
        i
    };
    let close = |p: V3, q: V3| geom::norm(geom::sub(p, q)) <= 1e-5;
    for i in 0..n {
        for j in i + 1..n {
            let (Some(x), Some(y)) = (rounded.get(i), rounded.get(j)) else { continue };
            if close(x.2, y.2) || close(x.2, y.3) || close(x.3, y.2) || close(x.3, y.3) {
                let (ri, rj) = (find(&mut chain, i), find(&mut chain, j));
                if let Some(slot) = chain.get_mut(ri) {
                    *slot = rj;
                }
            }
        }
    }
    // Per outline: its edge middles, and the radii of its straight edges (or of all, if none is).
    let mut outlines: Vec<Outline> = Vec::new();
    for i in 0..n {
        let root = find(&mut chain, i);
        let Some(&(m, r, _, _, straight)) = rounded.get(i) else { continue };
        let o = match outlines.iter().position(|o| o.0 == root) {
            Some(k) => outlines.get_mut(k),
            None => {
                outlines.push((root, Vec::new(), Vec::new(), Vec::new()));
                outlines.last_mut()
            }
        };
        if let Some(o) = o {
            o.1.push(m);
            if straight { o.2.push(r) } else { o.3.push(r) }
        }
    }
    // Outlines with the same radius share a feature.
    let mut groups: Vec<(f64, Vec<V3>)> = Vec::new();
    for (_, mids, straight, curved) in outlines {
        let mut radii = if straight.is_empty() { curved } else { straight };
        radii.sort_by(f64::total_cmp);
        let median = radii.get(radii.len() / 2).copied().unwrap_or(0.0);
        let r = profile::snap(median, (0.05 * median).max(0.005));
        match groups.iter_mut().find(|g| (g.0 - r).abs() <= 1e-9) {
            Some(g) => g.1.extend(mids),
            None => groups.push((r, mids)),
        }
    }
    for (k, (r, mids)) in groups.iter().enumerate() {
        let radius = params.add(format!("round_{}_radius", k + 1), probe_size(*r))?;
        let picks: Vec<V3> = mids.iter().map(|m| round3(*m)).collect();
        let name = format!("Round {}", k + 1);
        // Only the picked edges: every rounded edge is picked, and tangent propagation could carry
        // the round onto an edge the STL keeps sharp, or past a face too narrow for it.
        let def = json!({"type": "fillet", "name": name, "body": body, "edges": picks, "radius": radius, "tangent_chain": false});
        match try_sized(def, &[(radius, *r)], params)? {
            Ok(()) => features.push(json!({"feature": name, "kind": "edge round", "radius_mm": round_len(*r), "edges": picks.len()})),
            Err(why) => notes.push(format!("the R{} round on {} edge(s) could not be made: {why}", round_len(*r), picks.len())),
        }
    }
    // Chamfers: one feature per size; equal sides as one distance.
    let snap = |x: f64| profile::snap(x, (0.05 * x).max(0.005));
    let mut sizes: Vec<((f64, f64), Vec<V3>)> = Vec::new();
    for (m, cu, cv) in chamfers {
        let key = (snap(cu), snap(cv));
        match sizes.iter_mut().find(|g| g.0 == key) {
            Some(g) => g.1.push(m),
            None => sizes.push((key, vec![m])),
        }
    }
    for (k, ((cu, cv), mids)) in sizes.iter().enumerate() {
        let picks: Vec<V3> = mids.iter().map(|m| round3(*m)).collect();
        let distance = params.add(format!("chamfer_{}_distance", k + 1), probe_size(*cu))?;
        let name = format!("Chamfer {}", k + 1);
        let mut def = json!({"type": "chamfer", "name": name, "body": body, "edges": picks, "distance": distance});
        let mut sizes = vec![(distance, *cu)];
        if (cu - cv).abs() > 1e-9 {
            // The first face is the one facing up most: the cap.
            let second = params.add(format!("chamfer_{}_distance_2", k + 1), probe_size(*cv))?;
            def["distance2"] = json!(second);
            sizes.push((second, *cv));
        }
        match try_sized(def, &sizes, params)? {
            Ok(()) => features.push(json!({"feature": name, "kind": "edge chamfer", "distance_mm": round_len(*cu), "distance_2_mm": round_len(*cv), "edges": picks.len()})),
            Err(why) => notes.push(format!("the {} mm chamfer on {} edge(s) could not be made: {why}", round_len(*cu), picks.len())),
        }
    }
    Ok(())
}
