//! Rounded edges along a 2.5D part's caps: built sharp first, then each cap edge the STL shows as
//! rounded gets a Fillet feature, one per radius. The edges are the rebuilt body's own (from
//! `model.edges`), so every pick lands on a real edge.

use serde_json::{Value, json};
use stlr_core::geom::{self, V3};
use stlr_core::index::Grid;
use stlr_core::profile;
use stlr_core::program::{Chamfer, Fillet, Op};

use crate::builder::{self, Outcome};
use crate::features::{self, Params, feature, length, named, refusal};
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
fn cut_at(points: &[V3], grid: &Grid, corner: V3, along: V3, up: V3, side: V3, half_length: f64, straight: bool, gap: f64, circle: Option<(V3, f64)>, flat: f64) -> Option<Cut> {
    // A whole circle (`half_length` infinite) or a straight edge: all along it; an arc: only near
    // its middle, so the straight faces beside a short corner arc stay out.
    let reach_t = if straight || half_length.is_infinite() {
        half_length + 1e-6
    } else if circle.is_some() {
        // And within the arc's own ends (half its chord along the middle tangent).
        (2.0 * gap / (std::f64::consts::SQRT_2 - 1.0)).min(half_length)
    } else {
        2.0 * gap / (std::f64::consts::SQRT_2 - 1.0)
    };
    // The deepest a cut of this gap can reach into either face: a round's radius is 2.41 times
    // its gap, more than any chamfer's sides.
    let depth = 2.6 * gap;
    let (mut a, mut b) = (f64::INFINITY, f64::INFINITY);
    let mut inside: Vec<[f64; 2]> = Vec::new();
    // Only the vertices that can pass the tests below: within reach of the corner (along, up
    // and side all bounded), or for a circle within its radius and depth of its centre.
    let reach = (reach_t.is_finite()).then(|| (corner, (reach_t * reach_t + 2.0 * depth * depth).sqrt()));
    let round = circle.map(|(centre, radius)| (centre, radius + depth));
    let near = match (reach, round) {
        (Some(x), Some(y)) => Some(if x.1 <= y.1 { x } else { y }),
        (x, y) => x.or(y),
    };
    let candidates: Vec<usize> = match near {
        Some((c, r)) => grid.near(c, r),
        None => (0..points.len()).collect(),
    };
    for p in candidates.iter().filter_map(|&i| points.get(i)) {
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
        // A full round (perno stond's end: R4 across an 8 mm plate) has no side face, only the
        // line it touches at mid-height, a few microns off a refitted outline; and its cap side
        // can be unread too (perno stond's bottom face has vertices only at the part's corners,
        // out of reach). Then the gap gives the radius, if enough of the round's own vertices
        // read it and whichever side was read agrees (decision 154).
        if !inside.is_empty() {
            let radii: Vec<f64> = inside.iter().map(|[u, v]| u + v + (2.0 * u * v).sqrt()).collect();
            // The radius the gap at the corner gives, confirmed by the vertices that read it
            // (within 2%): the round's near half reads it exactly; its far half (past the
            // touching line) and other features' vertices (a pin hole) scatter.
            let from_gap = gap / (std::f64::consts::SQRT_2 - 1.0);
            let on: Vec<f64> = radii.iter().copied().filter(|y| (y - from_gap).abs() <= 0.02 * from_gap).collect();
            let r = on.iter().sum::<f64>() / on.len().max(1) as f64;
            let agrees = |x: f64| !x.is_finite() || (r - x).abs() <= 0.1 * r;
            if on.len() >= 6 && 8 * on.len() >= radii.len() && agrees(a) && agrees(b) {
                return Some(Cut::Round(r));
            }
        }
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

/// The circle through three points: its centre and radius (`None` when they are in a line).
fn circumcircle(a: V3, b: V3, c: V3) -> Option<(V3, f64)> {
    let (ab, ac) = (geom::sub(b, a), geom::sub(c, a));
    let n = geom::cross(ab, ac);
    let nn = geom::dot(n, n);
    if nn <= 1e-18 {
        return None;
    }
    // a + (|ac|² (n × ab) + |ab|² (ac × n)) / (2 |n|²)
    let t1 = geom::scale(geom::cross(n, ab), geom::dot(ac, ac));
    let t2 = geom::scale(geom::cross(ac, n), geom::dot(ab, ab));
    let centre = geom::add(a, geom::scale(geom::add(t1, t2), 0.5 / nn));
    Some((centre, geom::norm(geom::sub(a, centre))))
}

/// A run of rounded edges: its root, edge middles, and the radii read on its straight and its
/// curved edges.
type Outline = (usize, Vec<V3>, Vec<f64>, Vec<f64>);

/// Fillet features on the cap edges the STL shows as rounded.
pub fn build(ctx: &Context, params: &mut Params, body: &str, features: &mut Vec<Value>, notes: &mut Vec<String>) -> Result<(), String> {
    let d = ctx.prism.direction.d;
    let tol = ctx.settings.tolerance;
    let Some(edges) = crate::blend_build::list_edges(body)? else {
        notes.push(format!("the cap edges' rounds and chamfers were not read: the body has more than {} edges, too many to list in one reply", crate::blend_build::MAX_LISTED_EDGES));
        return Ok(());
    };
    let tree = crate::rebuild::stl_tree(ctx.mesh);
    let grid = crate::rebuild::stl_grid(ctx.mesh);
    let v3 = |v: &Value| -> Option<V3> { Some([v[0].as_f64()?, v[1].as_f64()?, v[2].as_f64()?]) };
    let eps = 1e-4 * (1.0 + ctx.prism.levels.iter().fold(0.0f64, |m, l| m.max(l.abs())));
    // (edge middle, radius, start, end, straight)
    let mut rounded: Vec<(V3, f64, V3, V3, bool)> = Vec::new();
    // (edge middle, distance along the cap, along the side)
    let mut chamfers: Vec<(V3, f64, f64)> = Vec::new();
    // Edges off the STL that could not be measured: one note for all (second_box had 723).
    let mut unmeasured: Vec<V3> = Vec::new();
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
        let mut arc_circle = None;
        let (along, straight_edge, half) = match geom::unit(chord) {
            Some(t) => {
                let straight = geom::norm(geom::cross(geom::sub(m, a), t)) <= 1e-6 * (1.0 + geom::norm(chord));
                // An arc in plan: its circle (through its ends and middle), for when the tangent
                // plane can't measure it (perno stond's curved outline; decision 123).
                if !straight {
                    arc_circle = circumcircle(a, m, b);
                }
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
        // An arc the tangent plane at its middle can't measure (its side face curves away
        // from that plane by more than `flat`): measured from its circle, and only a round is
        // believed there (a chamfer read that way was a misreading on rounded-plate's corners).
        let cut = cut_at(&ctx.mesh.vertices, &grid, m, along, d, side, half, straight_edge, gap, circle, flat).or_else(|| {
            arc_circle.and_then(|c| cut_at(&ctx.mesh.vertices, &grid, m, along, d, side, half, straight_edge, gap, Some(c), flat)).filter(|c| matches!(c, Cut::Round(_)))
        });
        let Some(cut) = cut else {
            unmeasured.push(round3(m));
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
    if !unmeasured.is_empty() {
        let shown: Vec<String> = unmeasured.iter().take(5).map(|p| format!("{p:?}")).collect();
        notes.push(format!(
            "{} edge(s) off the STL along the caps could not be measured as rounds or chamfers (first: {}{})",
            unmeasured.len(),
            shown.join(", "),
            if unmeasured.len() > 5 { ", …" } else { "" }
        ));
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
        let picks: Vec<V3> = mids.iter().map(|m| round3(*m)).collect();
        let name = format!("Round {}", k + 1);
        let radius = format!("round_{}_radius", k + 1);
        // Only the picked edges: every rounded edge is picked, and tangent propagation could carry
        // the round onto an edge the STL keeps sharp, or past a face too narrow for it.
        let round = Fillet { tangent_chain: false, ..Fillet::new(features::edges(&picks), named(&radius)) };
        match builder::run(params, body, feature(&name, Op::Fillet(round)), vec![length(&radius, *r, "round.radius")])? {
            Outcome::Made(_) => features.push(json!({"feature": name, "kind": "edge round", "radius_mm": round_len(*r), "edges": picks.len()})),
            other => notes.push(format!("the R{} round on {} edge(s) could not be made: {}", round_len(*r), picks.len(), refusal(other))),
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
        let name = format!("Chamfer {}", k + 1);
        let (distance, distance2) = (format!("chamfer_{}_distance", k + 1), format!("chamfer_{}_distance_2", k + 1));
        let mut declared = vec![length(&distance, *cu, "chamfer.distance")];
        let mut chamfer = Chamfer::new(features::edges(&picks), named(&distance));
        if (cu - cv).abs() > 1e-9 {
            // The first face is the one facing up most: the cap.
            declared.push(length(&distance2, *cv, "chamfer.distance"));
            chamfer.distance2 = Some(named(&distance2));
        }
        match builder::run(params, body, feature(&name, Op::Chamfer(chamfer)), declared)? {
            Outcome::Made(_) => features.push(json!({"feature": name, "kind": "edge chamfer", "distance_mm": round_len(*cu), "distance_2_mm": round_len(*cv), "edges": picks.len()})),
            other => notes.push(format!("the {} mm chamfer on {} edge(s) could not be made: {}", round_len(*cu), picks.len(), refusal(other))),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_circle_through_three_points() {
        let Some((c, r)) = circumcircle([5.0, 0.0, 2.0], [0.0, 5.0, 2.0], [-5.0, 0.0, 2.0]) else { panic!() };
        assert!(geom::norm(geom::sub(c, [0.0, 0.0, 2.0])) < 1e-12 && (r - 5.0).abs() < 1e-12);
        assert!(circumcircle([0.0; 3], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]).is_none());
    }
}
