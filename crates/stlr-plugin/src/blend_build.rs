//! Fillet and chamfer features from the blends the face model finds (E3, WP3.2–3.3, first cut).
//!
//! - **Order (R1):** a blend whose support is another blend's face is built after it (a chamfer
//!   along a rounded edge rides on the round). Blends are put in levels by that dependency;
//!   everything else is level 0.
//! - **Edge mapping:** after the sharp body is built, and again after each level, the body's edges
//!   are read and each blend's sharp edge (where its supports meet) is matched to the edges lying
//!   along it: the edge's middle within reach of the traced edge, and running the same way. Never
//!   by index.
//! - **Grouping:** one feature per kind and size at each level, as a designer would make them, so
//!   rounds meeting at a rolling-ball corner are made together. `tangent_chain` is off: every
//!   edge is picked.
//! - **Fallback ladder,** each step through a safe trial: the group, then each chain alone, then
//!   each edge alone, then a note naming the edge and its size.
//!
//! - **Variable rounds** (a cone tangent to its supports) are features of their own, `type:
//!   variable` from the radius at their sharp edge's start; **setback corners** make their
//!   group `corner: g2` with `setbacks`.

use serde_json::{Value, json};
use stlr_core::blends::{BlendKind, Blends};
use stlr_core::faces::FaceModel;
use stlr_core::geom::{self, V3};
use stlr_core::mesh::Mesh;
use stlr_core::profile::{self, P2};
use stlr_core::program::{Chamfer, Corner, Fillet, Op, Setback};
use stlr_core::recipe;
use stlr_core::surface::Surface;

use crate::builder::{self, Outcome};
use crate::features::{Params, edges, feature, length, named, step};
use crate::rebuild::{Context, StlBlends, round_len, round3};

/// The face-model work all of a run's blend building may spend (shared by its calls), well
/// below the analyse entry's 55 million: a rebuild spends most of its fuel elsewhere, and each
/// million residuals costs about 2e9 fuel (golden arch-rack fits only with the model limited to
/// the STL near the edges off it). Every golden part's whole model needs at most 14.2 million
/// (block-setback-corners, whose G2 patches are left freeform). Past it the model is incomplete
/// and the cap edges are rounded as before (`rounds.rs`).
pub const FACE_WORK: u64 = 16_000_000;

/// What one level's group would build: kind and sizes (snapped), and the blends in it; for a
/// variable fillet, where its first radius is (the start of its sharp edge).
struct Group {
    kind: BlendKind,
    blends: Vec<usize>,
    start: Option<V3>,
}

/// Fillet and chamfer features for the STL's blends on `body`. Returns how many blends were
/// built; 0 when the face model found none (or ran out of budget), so the caller can fall back.
pub fn build(ctx: &Context, params: &mut Params, body: &str, features: &mut Vec<Value>, notes: &mut Vec<String>) -> Result<usize, String> {
    let tol = ctx.settings.tolerance;
    let Some((cached, edges)) = near_off_edges(ctx, body)? else { return Ok(0) };
    let (mesh, model, found) = (&cached.0, &cached.1, &cached.2);
    if !model.complete {
        return Ok(0);
    }
    // Sphere corners are made by the rounds meeting there; the rest are built from their edges.
    let wanted: Vec<usize> = (0..found.blends.len()).filter(|&i| !found.corners.contains(&found.blends[i].face) && found.blends[i].sharp_edge.len() >= 2).collect();
    if wanted.is_empty() {
        return Ok(0);
    }
    let reach = (2.0 * tol).max(0.02);
    // Blends the body already has (outline corners rounded in the sketch) have no sharp edge to
    // match; they are dropped unless they rest on another blend (their edge appears once it is
    // built).
    let rests = |i: usize| wanted.iter().any(|&a| a != i && found.blends[i].supports.contains(&found.blends[a].face));
    let wanted: Vec<usize> = wanted.iter().copied().filter(|&i| rests(i) || !matching(&found.blends[i].sharp_edge, &edges, reach).is_empty()).collect();
    if wanted.is_empty() {
        return Ok(0);
    }
    let levels = levels(found, &wanted);
    let mut built = 0;
    let mut count = (0usize, 0usize);
    let top = levels.iter().copied().max().unwrap_or(0);
    for level in 0..=top {
        let here: Vec<usize> = wanted.iter().copied().filter(|&i| levels.get(i) == Some(&level)).collect();
        if here.is_empty() {
            continue;
        }
        let edges = body_edges(body)?;
        // Each blend's picks: the middles of the edges along its sharp edge.
        let picks: Vec<Vec<V3>> = here.iter().map(|&i| matching(&found.blends[i].sharp_edge, &edges, reach)).collect();
        // An edge goes to one group only: the first that matches it (a sliver face beside a blend
        // can match its edge too).
        let mut taken: Vec<V3> = Vec::new();
        for group in groups(found, &here, tol) {
            let picks: Vec<Vec<V3>> = picks.iter().map(|p| p.iter().copied().filter(|q| !taken.contains(q)).collect()).collect();
            let members: Vec<(usize, &Vec<V3>)> = group.blends.iter().filter_map(|b| here.iter().position(|h| h == b).map(|k| (*b, &picks[k]))).filter(|(_, p)| !p.is_empty()).collect();
            if members.is_empty() {
                continue;
            }
            // The ladder: the whole group, each chain, each edge.
            let all: Vec<V3> = dedup(members.iter().flat_map(|(_, p)| p.iter().copied()).collect());
            taken.extend(all.iter().copied());
            let mut tries: Vec<Vec<Vec<V3>>> = vec![vec![all.clone()]];
            let chains: Vec<Vec<V3>> = chains_of(found, &members);
            if chains.len() > 1 {
                tries.push(chains);
            }
            if all.len() > 1 {
                tries.push(all.iter().map(|p| vec![*p]).collect());
            }
            let mut left = all.clone();
            for attempt in tries {
                let mut failed: Vec<V3> = Vec::new();
                for picks in attempt {
                    let picks: Vec<V3> = picks.into_iter().filter(|p| left.contains(p)).collect();
                    if picks.is_empty() {
                        continue;
                    }
                    match add(mesh, model, found, &group, &picks, params, body, &mut count)? {
                        Some(feature) => {
                            features.push(feature);
                            built += 1;
                            left.retain(|p| !picks.contains(p));
                        }
                        None => failed.extend(picks),
                    }
                }
                if failed.is_empty() {
                    break;
                }
            }
            if !left.is_empty() {
                notes.push(format!("{} left sharp on {} edge(s) (first at {:?}): SolidCraft refused it", describe(&group.kind), left.len(), left[0]));
            }
        }
    }
    Ok(built)
}

/// An edge of the rebuilt body: its start, middle and end.
pub type BodyEdge = (V3, V3, V3);

/// At most this many edges are listed: `model.edges` gives about 300 bytes an edge (up to 570
/// with long blend names), and a reply over SolidCraft's 1 MiB result limit ends the run, which
/// the plugin can't catch (tangency-labs/solidcraft#25866; the user's second_box on 0.56).
pub const MAX_LISTED_EDGES: u64 = 2_800;

/// `model.edges` of `body`, or `None` when it has too many edges for one reply.
pub fn list_edges(body: &str) -> Result<Option<Value>, String> {
    let measured = step("inspect.measure", json!({"bodies": [body]}))?;
    if measured["bodies"][0]["edges"].as_u64().is_some_and(|n| n > MAX_LISTED_EDGES) {
        return Ok(None);
    }
    step("model.edges", json!({"body": body})).map(Some)
}

/// The body's edges (none when there are too many to list).
pub fn body_edges(body: &str) -> Result<Vec<BodyEdge>, String> {
    let Some(edges) = list_edges(body)? else { return Ok(Vec::new()) };
    Ok(edges["edges"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or(&[])
        .iter()
        .filter_map(|e| Some((v3(&e["start"])?, v3(&e["mid"])?, v3(&e["end"])?)))
        .collect())
}

/// The face model and blends of the STL near the edges of `body` that are off it, with the body's
/// edges; `None` when no edge is off it. A blend the body lacks leaves a sharp edge off the STL
/// (a round's by 0.41 r at a square edge), and its ends too (the corner is cut away with it); an
/// arc's middle a chord's sagitta off the facets is not a blend (golden arch-rack: 144 of 376
/// edges had their middles off). Faces are fitted only there: the face model costs 2–4e10 fuel on
/// all of arch-rack, which needs about 1.07e11 already and has no blends.
fn near_off_edges(ctx: &Context, body: &str) -> Result<Option<(StlBlends, Vec<BodyEdge>)>, String> {
    let tol = ctx.settings.tolerance;
    let edges = body_edges(body)?;
    let tree = crate::rebuild::stl_tree(ctx.mesh);
    let gap = |p: V3| tree.nearest(p).map_or(0.0, |(g, _)| g);
    let floor = tol.max(0.005);
    let off: Vec<((V3, V3, V3), f64)> = edges.iter().map(|e| (*e, gap(e.1))).filter(|(e, g)| *g > floor && gap(e.0) > 0.5 * floor && gap(e.2) > 0.5 * floor).collect();
    if off.is_empty() {
        return Ok(None);
    }
    let piece = near_edges(ctx, &off, tol);
    Ok(Some((crate::rebuild::stl_blends(ctx.mesh, piece, FACE_WORK), edges)))
}

/// Which of the outline's rounded corners (`groups`' edges, placed in the world by `place`) to
/// leave sharp for [`build`]: those whose round meets a rolling-ball corner (a sphere of its
/// radius) or a setback corner with the cap edges' rounds. Made first, as their own feature, the cap round runs round
/// them instead (golden block-all-round, filleted-cube: all twelve edges in one feature).
pub fn for_rolling_corners(ctx: &Context, body: &str, groups: &[recipe::FilletGroup], place: &dyn Fn(P2, f64) -> V3) -> Result<Vec<Vec<bool>>, String> {
    let mut leave: Vec<Vec<bool>> = groups.iter().map(|g| vec![false; g.edges.len()]).collect();
    if groups.is_empty() || !(ctx.rounds && ctx.settings.round_edges) {
        return Ok(leave);
    }
    let Some((cached, _)) = near_off_edges(ctx, body)? else { return Ok(leave) };
    let (model, found) = (&cached.1, &cached.2);
    if !model.complete {
        return Ok(leave);
    }
    let spheres: Vec<(V3, f64)> = found
        .corners
        .iter()
        .filter_map(|&f| match model.faces.get(f as usize).and_then(|f| f.surface.as_ref()) {
            Some(Surface::Sphere { centre, radius }) => Some((*centre, *radius)),
            _ => None,
        })
        .collect();
    let d = ctx.prism.direction.d;
    for (g, marks) in groups.iter().zip(leave.iter_mut()) {
        for ((c, h), mark) in g.edges.iter().zip(marks.iter_mut()) {
            let p = place(*c, *h);
            // A square corner's sphere centre is r√2 from the sharp edge's line.
            let across = |q: V3| {
                let w = geom::sub(q, p);
                geom::norm(geom::sub(w, geom::scale(d, geom::dot(w, d))))
            };
            // ...or a setback corner, whose patch needs every edge at it rounded in one feature
            // (golden block-setback-corners): its vertex lies on the corner's sharp edge.
            let set_back = found.setbacks.iter().any(|s| {
                across(s.vertex) <= (0.1 * g.r).max(2.0 * ctx.settings.tolerance)
                    && s.blends.iter().any(|&i| matches!(found.blends[i].kind, BlendKind::Fillet { r } if (r - g.r).abs() <= 0.05 * g.r))
            });
            *mark = set_back || spheres.iter().any(|(centre, r)| (r - g.r).abs() <= 0.05 * g.r && across(*centre) <= 1.6 * g.r);
        }
    }
    Ok(leave)
}

/// The STL's triangles near the edges off it: within reach of each edge's line (start, middle,
/// end) of its blend and a strip of its supports, 4 gaps (1.7 r for a square edge's round) and
/// twice the tolerance, with a quarter of the edge's chord for an arc's bulge.
fn near_edges(ctx: &Context, off: &[((V3, V3, V3), f64)], tol: f64) -> Vec<usize> {
    let mesh = ctx.mesh;
    let grid = crate::rebuild::stl_grid(mesh);
    let mut of_vertex: Vec<Vec<u32>> = vec![Vec::new(); mesh.vertices.len()];
    for (t, tri) in mesh.triangles.iter().enumerate() {
        for &v in tri {
            if let Some(list) = of_vertex.get_mut(v as usize) {
                list.push(t as u32);
            }
        }
    }
    let mut keep = vec![false; mesh.triangles.len()];
    for &((a, m, b), gap) in off {
        let chord = geom::norm(geom::sub(b, a));
        let reach = 4.0 * gap + 2.0 * tol + 0.25 * chord;
        // Points along the edge, closer than the reach.
        let line = [a, m, b];
        for w in line.windows(2) {
            let len = geom::norm(geom::sub(w[1], w[0]));
            let n = ((len / (0.5 * reach)).ceil() as usize).clamp(1, 10_000);
            for k in 0..=n {
                let p = geom::add(w[0], geom::scale(geom::sub(w[1], w[0]), k as f64 / n as f64));
                for v in grid.near(p, reach) {
                    for &t in of_vertex.get(v).map(Vec::as_slice).unwrap_or(&[]) {
                        if let Some(slot) = keep.get_mut(t as usize) {
                            *slot = true;
                        }
                    }
                }
            }
        }
    }
    (0..keep.len()).filter(|&t| keep[t]).collect()
}

fn v3(v: &Value) -> Option<V3> {
    Some([v[0].as_f64()?, v[1].as_f64()?, v[2].as_f64()?])
}

fn describe(kind: &BlendKind) -> String {
    match kind {
        BlendKind::Fillet { r } => format!("the R{} round", round_len(*r)),
        BlendKind::Chamfer { d1, d2 } if (d1 - d2).abs() < 1e-9 => format!("the {} mm chamfer", round_len(*d1)),
        BlendKind::Chamfer { d1, d2 } => format!("the {} × {} mm chamfer", round_len(*d1), round_len(*d2)),
        BlendKind::VariableFillet { r1, r2 } => format!("the R{}–R{} variable round", round_len(*r1), round_len(*r2)),
    }
}

/// Each wanted blend's level: one more than the highest level among the blends whose faces it
/// rests on (R1), and a chain's blends all at its highest (a tangent chain split between two
/// features leaves the second's ends against the first's). A cycle (which R1 should never give)
/// is cut by leaving the rest at their level.
fn levels(found: &Blends, wanted: &[usize]) -> Vec<usize> {
    let mut level = vec![0usize; found.blends.len()];
    for _ in 0..=wanted.len() {
        let mut moved = false;
        for &b in wanted {
            for &a in wanted {
                if a != b && found.blends[b].supports.contains(&found.blends[a].face) && level[b] <= level[a] {
                    level[b] = level[a] + 1;
                    moved = true;
                }
            }
        }
        for chain in &found.chains {
            let top = chain.blends.iter().filter(|b| wanted.contains(b)).map(|&b| level[b]).max().unwrap_or(0);
            for &b in &chain.blends {
                if wanted.contains(&b) && level[b] < top {
                    level[b] = top;
                    moved = true;
                }
            }
        }
        if !moved {
            break;
        }
    }
    level
}

/// The blends at one level by kind and size: sizes snapped as a designer would (to 0.1 mm or a
/// whole mm within 5%), fillets by radius, chamfers by both distances.
fn groups(found: &Blends, here: &[usize], tol: f64) -> Vec<Group> {
    let snap = |x: f64| profile::snap(x, (0.05 * x).max(0.005).min(tol.max(0.005)));
    let mut out: Vec<Group> = Vec::new();
    for &i in here {
        let kind = match found.blends[i].kind {
            BlendKind::Fillet { r } => BlendKind::Fillet { r: snap(r) },
            BlendKind::Chamfer { d1, d2 } => BlendKind::Chamfer { d1: snap(d1), d2: snap(d2) },
            BlendKind::VariableFillet { r1, r2 } => BlendKind::VariableFillet { r1: snap(r1), r2: snap(r2) },
        };
        // A variable round is a feature of its own: its radii belong to its own ends.
        if matches!(kind, BlendKind::VariableFillet { .. }) {
            out.push(Group { kind, blends: vec![i], start: found.blends[i].sharp_edge.first().copied() });
            continue;
        }
        let same = |g: &Group| match (&g.kind, &kind) {
            (BlendKind::Fillet { r: a }, BlendKind::Fillet { r: b }) => (a - b).abs() < 1e-9,
            // A chamfer's distances in either order: which face is first is decided per edge.
            (BlendKind::Chamfer { d1: a1, d2: a2 }, BlendKind::Chamfer { d1: b1, d2: b2 }) => ((a1 - b1).abs() < 1e-9 && (a2 - b2).abs() < 1e-9) || ((a1 - b2).abs() < 1e-9 && (a2 - b1).abs() < 1e-9),
            _ => false,
        };
        match out.iter_mut().find(|g| same(g)) {
            Some(g) => g.blends.push(i),
            None => out.push(Group { kind, blends: vec![i], start: None }),
        }
    }
    out
}

/// The picks of each chain among `members` (blends not in a chain are their own).
fn chains_of(found: &Blends, members: &[(usize, &Vec<V3>)]) -> Vec<Vec<V3>> {
    let mut out: Vec<Vec<V3>> = Vec::new();
    let mut done: Vec<usize> = Vec::new();
    for &(b, _) in members {
        if done.contains(&b) {
            continue;
        }
        let chain: Vec<usize> = found.chains.iter().find(|c| c.blends.contains(&b)).map(|c| c.blends.clone()).unwrap_or_else(|| vec![b]);
        let picks: Vec<V3> = members.iter().filter(|(m, _)| chain.contains(m)).flat_map(|(_, p)| p.iter().copied()).collect();
        done.extend(chain);
        out.push(dedup(picks));
    }
    out
}

fn dedup(points: Vec<V3>) -> Vec<V3> {
    let mut out: Vec<V3> = Vec::new();
    for p in points {
        if !out.iter().any(|q| geom::norm(geom::sub(*q, p)) < 1e-9) {
            out.push(p);
        }
    }
    out
}

/// The distance from `p` to the polyline, and the polyline's direction at the nearest point.
fn to_polyline(p: V3, line: &[V3]) -> (f64, V3) {
    let mut best = (f64::INFINITY, [0.0; 3]);
    for w in line.windows(2) {
        let (a, b) = (w[0], w[1]);
        let ab = geom::sub(b, a);
        let len2 = geom::dot(ab, ab);
        if len2 <= 0.0 {
            continue;
        }
        let t = (geom::dot(geom::sub(p, a), ab) / len2).clamp(0.0, 1.0);
        let d = geom::norm(geom::sub(p, geom::add(a, geom::scale(ab, t))));
        if d < best.0 {
            best = (d, geom::scale(ab, 1.0 / len2.sqrt()));
        }
    }
    best
}

/// The middles of the edges lying along a traced sharp edge: the middle within `reach` of it,
/// the edge running its way there (its chord, parallel to the middle's tangent for an arc), and
/// for a straight-looking edge its ends near it too unless they lie past its traced ends (a
/// trace stops where the blend face does, short of a corner).
fn matching(sharp: &[V3], edges: &[(V3, V3, V3)], reach: f64) -> Vec<V3> {
    let mut out = Vec::new();
    for &(a, m, b) in edges {
        let (d, t) = to_polyline(m, sharp);
        if d > reach {
            continue;
        }
        let chord = geom::sub(b, a);
        let Some(u) = geom::unit(chord) else {
            // A closed edge (a whole circle): its start, opposite its middle, must lie on the trace too.
            if to_polyline(a, sharp).0 <= reach {
                out.push(round3(m));
            }
            continue;
        };
        if geom::dot(u, t).abs() < 0.95 {
            continue;
        }
        out.push(round3(m));
    }
    out
}

/// One feature for `picks` (edge middles) of `group`'s kind, through a safe trial. `None` when
/// SolidCraft reports an error for it (feature and parameters taken out again).
#[allow(clippy::too_many_arguments)]
fn add(mesh: &Mesh, model: &FaceModel, found: &Blends, group: &Group, picks: &[V3], params: &mut Params, body: &str, count: &mut (usize, usize)) -> Result<Option<Value>, String> {
    match group.kind {
        BlendKind::Fillet { r } => {
            count.0 += 1;
            let k = count.0;
            let name = format!("Blend round {k}");
            let radius = format!("blend_round_{k}_radius");
            let mut declared = vec![length(&radius, r, "round.radius")];
            let mut round = Fillet { tangent_chain: false, ..Fillet::new(edges(picks), named(&radius)) };
            // Setback corners among this group's fillets: G2 patches, set back as far as the
            // furthest the STL shows (near the seam a G2 patch is all but the fillet's cylinder,
            // which can grow into it, never short of it).
            let corners: Vec<&stlr_core::blends::Setback> = found.setbacks.iter().filter(|s| s.blends.iter().any(|b| group.blends.contains(b))).collect();
            let mut setback = None;
            if let Some(far) = corners.iter().map(|s| s.distance).reduce(f64::max) {
                let far = profile::snap(far, (0.05 * far).max(0.005));
                let distance = format!("blend_round_{k}_setback");
                declared.push(length(&distance, far, "round.setback"));
                round.corner = Some(Corner::G2);
                round.setbacks = corners.iter().map(|s| Setback { vertex: s.vertex, distance: named(&distance) }).collect();
                setback = Some(far);
            }
            Ok(match builder::run(params, body, feature(&name, Op::Fillet(round)), declared)? {
                Outcome::Made(_) => Some(json!({"feature": name, "kind": "edge round", "radius_mm": round_len(r), "edges": picks.len(), "setback_mm": setback.map(round_len)})),
                _ => {
                    count.0 -= 1;
                    None
                }
            })
        }
        BlendKind::VariableFillet { r1, r2 } => {
            count.0 += 1;
            let k = count.0;
            let name = format!("Blend round {k}");
            let (radius, radius2) = (format!("blend_round_{k}_radius"), format!("blend_round_{k}_radius_2"));
            let declared = vec![length(&radius, r1, "round.radius"), length(&radius2, r2, "round.radius")];
            let round = Fillet { radius2: Some(named(&radius2)), start: group.start, tangent_chain: false, ..Fillet::new(edges(picks), named(&radius)) };
            Ok(match builder::run(params, body, feature(&name, Op::Fillet(round)), declared)? {
                Outcome::Made(_) => Some(json!({"feature": name, "kind": "variable edge round", "radius_mm": round_len(r1), "radius_2_mm": round_len(r2), "edges": picks.len()})),
                _ => {
                    count.0 -= 1;
                    None
                }
            })
        }
        BlendKind::Chamfer { d1, d2 } => {
            count.1 += 1;
            let k = count.1;
            // SolidCraft's first face is the one facing up most; `distance` is measured along it.
            let (first, second) = if (d1 - d2).abs() < 1e-9 { (d1, d2) } else { up_first(mesh, model, found, group, d1, d2) };
            let name = format!("Blend chamfer {k}");
            let (distance, distance2) = (format!("blend_chamfer_{k}_distance"), format!("blend_chamfer_{k}_distance_2"));
            let mut declared = vec![length(&distance, first, "chamfer.distance")];
            let mut chamfer = Chamfer { tangent_chain: false, ..Chamfer::new(edges(picks), named(&distance)) };
            if (first - second).abs() > 1e-9 {
                declared.push(length(&distance2, second, "chamfer.distance"));
                chamfer.distance2 = Some(named(&distance2));
            }
            Ok(match builder::run(params, body, feature(&name, Op::Chamfer(chamfer)), declared)? {
                Outcome::Made(_) => Some(json!({"feature": name, "kind": "edge chamfer", "distance_mm": round_len(first), "distance_2_mm": round_len(second), "edges": picks.len()})),
                _ => {
                    count.1 -= 1;
                    None
                }
            })
        }
    }
}

/// An unequal chamfer's distances with the one along the support facing up most first: that
/// support's outward normal (its STL facets') has the larger component along +Z.
fn up_first(mesh: &Mesh, model: &FaceModel, found: &Blends, group: &Group, d1: f64, d2: f64) -> (f64, f64) {
    let Some(&b) = group.blends.first() else { return (d1, d2) };
    let blend = &found.blends[b];
    // The group's sizes may be in the other order from this blend's own.
    let (own1, own2) = match blend.kind {
        BlendKind::Chamfer { d1, d2 } => (d1, d2),
        BlendKind::Fillet { .. } | BlendKind::VariableFillet { .. } => (d1, d2),
    };
    let swapped = (own1 - d2).abs() + (own2 - d1).abs() < (own1 - d1).abs() + (own2 - d2).abs();
    let (s1, s2) = if swapped { (d2, d1) } else { (d1, d2) };
    let mid = blend.sharp_edge[blend.sharp_edge.len() / 2];
    let up = |face: u32| -> f64 {
        let mut best = (f64::INFINITY, 0.0);
        for (t, &f) in model.of.iter().enumerate() {
            if f != face {
                continue;
            }
            let (Some((n, _)), Some(c)) = (mesh.normal_area(t), mesh.corners(t)) else { continue };
            let centre = geom::scale(geom::add(geom::add(c[0], c[1]), c[2]), 1.0 / 3.0);
            let d = geom::norm(geom::sub(centre, mid));
            if d < best.0 {
                best = (d, n[2]);
            }
        }
        best.1
    };
    if up(blend.supports[0]) >= up(blend.supports[1]) { (s1, s2) } else { (s2, s1) }
}
