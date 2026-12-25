//! Rounds whose ridge no circle or line follows (decision 9-p17.6): where a branch leaves a tube,
//! the ball that rolls along both walls runs round the curve two cylinders cross in. No surface
//! kind fits that round, so it comes in pieces, a hundred small tori and cylinders of nearly its
//! radius. The test is the ball itself: at each point a ball of that radius which touches both
//! walls touches the point too. What passes is one face, a round of that radius between the two.

use std::collections::{BTreeMap, HashMap, HashSet};

use super::{Ctx, Face, FaceModel, drop_empty, push};
use crate::geom::{self, V3};
use crate::surface::Surface;

/// A round found by its ball: its face, radius and the two walls it runs between.
#[derive(Debug, Clone)]
pub struct Round {
    pub face: u32,
    pub radius: f64,
    pub walls: [u32; 2],
}

/// The pieces a broken round has at least: fewer are fitted as what they are.
const PIECES: usize = 8;

/// A piece's area is at most this many times the radius squared: larger faces are walls.
const PIECE: f64 = 40.0;

/// `s` moved off itself by `by`: outwards for a round surface, along a plane's normal.
fn offset(s: &Surface, by: f64) -> Option<Surface> {
    Some(match s {
        Surface::Plane { point, normal } => Surface::Plane { point: geom::add(*point, geom::scale(*normal, by)), normal: *normal },
        Surface::Cylinder { origin, axis, radius } if radius + by > 0.0 => Surface::Cylinder { origin: *origin, axis: *axis, radius: radius + by },
        Surface::Cone { apex, axis, half_angle } => Surface::Cone { apex: geom::sub(*apex, geom::scale(*axis, by / half_angle.sin())), axis: *axis, half_angle: *half_angle },
        Surface::Sphere { centre, radius } if radius + by > 0.0 => Surface::Sphere { centre: *centre, radius: radius + by },
        Surface::Torus { centre, axis, major, minor } if minor + by > 0.0 => Surface::Torus { centre: *centre, axis: *axis, major: *major, minor: minor + by },
        _ => return None,
    })
}

/// The point nearest `p` on the curve where `a` and `b` cross.
fn foot(a: &Surface, b: &Surface, p: V3) -> Option<V3> {
    let mut c = p;
    for _ in 0..60 {
        let mut q = c;
        for _ in 0..8 {
            q = a.project(b.project(q));
        }
        let along = geom::unit(geom::cross(a.normal(q)?, b.normal(q)?))?;
        let next = geom::add(q, geom::scale(along, geom::dot(geom::sub(p, q), along)));
        let moved = geom::norm(geom::sub(next, c));
        c = next;
        if moved < 1e-7 {
            break;
        }
    }
    (a.distance(c) <= 1e-4 && b.distance(c) <= 1e-4).then_some(c)
}

/// The radius of a piece that could be a round's.
fn radius(f: &Face) -> Option<f64> {
    match f.surface {
        Some(Surface::Cylinder { radius, .. }) => Some(radius),
        Some(Surface::Torus { minor, .. }) => Some(minor),
        _ => None,
    }
}

/// Joins the pieces of each such round into one face without a surface.
pub(super) fn rolling(ctx: &Ctx, model: &mut FaceModel) -> Vec<Round> {
    let mut out: Vec<Round> = Vec::new();
    for r in radii(model) {
        // A radius one round has is tried on every other group of small faces too, whatever radii its
        // own pieces were fitted with (decision 9-p17.14).
        for least in [PIECES, 0] {
            let before = out.len();
            for piece in components(ctx, model, r, least) {
                for walls in pairs(ctx, model, &piece, r) {
                    if let Some(tris) = rolled(ctx, model, &piece, walls, r) {
                        out.extend(join(ctx, model, tris, walls, r));
                    }
                }
            }
            if out.len() == before {
                break;
            }
        }
    }
    // Emptied faces go, and the numbers move.
    let mut kept = 0;
    let ids: Vec<u32> = model
        .faces
        .iter()
        .map(|f| {
            kept += u32::from(!f.triangles.is_empty());
            kept.saturating_sub(1)
        })
        .collect();
    if !out.is_empty() {
        drop_empty(ctx, model);
    }
    for x in &mut out {
        x.face = ids[x.face as usize];
        x.walls = x.walls.map(|w| ids[w as usize]);
    }
    out
}

/// The radii many small pieces share, largest share of area first.
fn radii(model: &FaceModel) -> Vec<f64> {
    let mut all: Vec<(f64, f64)> = model.faces.iter().filter_map(|f| radius(f).filter(|r| f.area <= PIECE * r * r).map(|r| (r, f.area))).collect();
    all.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<(f64, f64)> = Vec::new();
    let mut i = 0;
    while i < all.len() {
        // The pieces within 1% of each other, and their radius in the middle of their area.
        let n = all[i..].iter().take_while(|x| x.0 <= 1.01 * all[i].0).count();
        let area: f64 = all[i..i + n].iter().map(|x| x.1).sum();
        if n >= PIECES {
            let mut sum = 0.0;
            let mid = all[i..i + n].iter().find(|x| {
                sum += x.1;
                sum >= 0.5 * area
            });
            // A designer's radius where the pieces are within their own spread of one.
            out.extend(mid.map(|x| (crate::profile::snap(x.0, 2e-3 * x.0), area)));
        }
        i += n;
    }
    out.sort_by(|a, b| b.1.total_cmp(&a.1));
    out.into_iter().map(|x| x.0).collect()
}

/// The connected groups of at least [`PIECES`] small faces, `least` of them of radius `r`.
fn components(ctx: &Ctx, model: &FaceModel, r: f64, least: usize) -> Vec<Vec<u32>> {
    let small = |f: u32| model.faces.get(f as usize).is_some_and(|f| !f.triangles.is_empty() && f.area <= PIECE * r * r);
    let mut seen = vec![false; model.faces.len()];
    let mut out = Vec::new();
    for start in 0..model.faces.len() as u32 {
        if seen[start as usize] || !small(start) {
            continue;
        }
        seen[start as usize] = true;
        let mut group = vec![start];
        let mut k = 0;
        while let Some(&f) = group.get(k) {
            k += 1;
            for g in beside(ctx, model, &model.faces[f as usize].triangles).into_keys() {
                if !seen[g as usize] && small(g) {
                    seen[g as usize] = true;
                    group.push(g);
                }
            }
        }
        if group.len() >= PIECES && group.iter().filter(|&&f| radius(&model.faces[f as usize]).is_some_and(|x| (x - r).abs() <= 0.02 * r)).count() >= least {
            out.push(group);
        }
    }
    out
}

/// The faces beside `tris`, each with the length of edge they share.
fn beside(ctx: &Ctx, model: &FaceModel, tris: &[u32]) -> BTreeMap<u32, f64> {
    let mut out = BTreeMap::new();
    for &t in tris {
        let (Some(n), Some(c)) = (ctx.neighbours.get(t as usize), ctx.mesh.corners(t as usize)) else { continue };
        for k in 0..3 {
            let Some(g) = n[k].and_then(|u| model.of.get(u as usize).copied()) else { continue };
            if g != model.of[t as usize] {
                *out.entry(g).or_default() += geom::norm(geom::sub(c[(k + 1) % 3], c[k]));
            }
        }
    }
    out
}

/// The pairs of walls beside a group, of the four it shares the most edge with.
fn pairs(ctx: &Ctx, model: &FaceModel, piece: &[u32], r: f64) -> Vec<[u32; 2]> {
    let mut sum: BTreeMap<u32, f64> = BTreeMap::new();
    for &f in piece {
        for (g, l) in beside(ctx, model, &model.faces[f as usize].triangles) {
            if model.faces[g as usize].area > PIECE * r * r && model.faces[g as usize].surface.is_some() {
                *sum.entry(g).or_default() += l;
            }
        }
    }
    let mut walls: Vec<(u32, f64)> = sum.into_iter().filter(|x| x.1 >= 4.0 * r).collect();
    walls.sort_by(|a, b| b.1.total_cmp(&a.1));
    walls.truncate(4);
    (0..walls.len()).flat_map(|i| (i + 1..walls.len()).map(move |j| (i, j))).map(|(i, j)| [walls[i].0, walls[j].0]).collect()
}

/// The triangles of `piece` a ball of radius `r` touching both walls rolls over, when they are
/// most of the faces they come from.
fn rolled(ctx: &Ctx, model: &FaceModel, piece: &[u32], walls: [u32; 2], r: f64) -> Option<Vec<u32>> {
    let near = (2.0 * ctx.eps).max(2e-3 * r);
    let [a, b] = walls.map(|w| model.faces[w as usize].surface.clone());
    let (a, b) = (a?, b?);
    let tris: Vec<u32> = piece.iter().flat_map(|&f| model.faces[f as usize].triangles.iter().copied()).collect();
    let on = |oa: &Surface, ob: &Surface, p: V3| foot(oa, ob, p).filter(|c| (geom::norm(geom::sub(p, *c)) - r).abs() <= near);
    // The ball's side of each wall: the one more of an even sample passes on.
    let sample: Vec<V3> = ctx.vertices(&tris).into_iter().collect();
    let step = sample.len().div_ceil(64).max(1);
    let sides = [[r, r], [r, -r], [-r, r], [-r, -r]].into_iter().filter_map(|[x, y]| Some((offset(&a, x)?, offset(&b, y)?)));
    let (n, oa, ob) = sides.map(|(oa, ob)| (sample.iter().step_by(step).filter(|p| on(&oa, &ob, **p).is_some()).count(), oa, ob)).max_by_key(|x| x.0)?;
    if n < 8 {
        return None;
    }
    let mut known: HashMap<u32, Option<V3>> = HashMap::new();
    let passed: Vec<u32> = tris
        .into_iter()
        .filter(|&t| {
            let (Some(ids), Some(c), Some(Some((_, normal, _)))) = (ctx.mesh.triangles.get(t as usize), ctx.mesh.corners(t as usize), ctx.facets.get(t as usize)) else { return false };
            // It lies along the ball too: its normal is towards or away from the ball's centre.
            (0..3).all(|k| known.entry(ids[k]).or_insert_with(|| on(&oa, &ob, c[k])).is_some_and(|q| geom::dot(geom::sub(c[k], q), *normal).abs() >= 0.8 * r))
        })
        .collect();
    let from: HashSet<u32> = passed.iter().map(|&t| model.of[t as usize]).collect();
    let area = |ts: &mut dyn Iterator<Item = u32>| ts.filter_map(|t| ctx.facets.get(t as usize).copied().flatten()).map(|f| f.2).sum::<f64>();
    let whole: f64 = from.iter().map(|&f| model.faces[f as usize].area).sum();
    let own = area(&mut passed.iter().copied());
    if std::env::var("STLR_DEBUG").is_ok() {
        eprintln!("round r {r:.4} between {walls:?}: {} of {} pieces, {own:.1} of {whole:.1} mm2", from.len(), piece.len());
    }
    (from.len() >= PIECES && own >= 0.8 * whole).then_some(passed)
}

/// Makes `tris` one face without a surface: `None` when it does not touch both walls.
fn join(ctx: &Ctx, model: &mut FaceModel, tris: Vec<u32>, walls: [u32; 2], r: f64) -> Option<Round> {
    let touched = beside(ctx, model, &tris);
    if walls.iter().any(|w| touched.get(w).is_none_or(|l| *l < 2.0 * r)) {
        return None;
    }
    let taken: HashSet<u32> = tris.iter().copied().collect();
    for f in &mut model.faces {
        let gone: f64 = f.triangles.iter().filter(|t| taken.contains(t)).filter_map(|&t| ctx.facets.get(t as usize).copied().flatten()).map(|x| x.2).sum();
        if gone > 0.0 {
            f.triangles.retain(|t| !taken.contains(t));
            f.area = if f.triangles.is_empty() { 0.0 } else { f.area - gone };
        }
    }
    push(model, ctx, None, tris);
    Some(Round { face: model.faces.len() as u32 - 1, radius: r, walls })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blends::{BlendKind, blends};
    use crate::mesh::Mesh;

    /// A branch (radius 10, about X) leaving a tube (radius 20, about Z) with a round of 2.5.
    fn branch() -> Mesh {
        Mesh::weld(&branch_at(0.0), 1e-9)
    }

    /// That branch `up` along the tube.
    fn branch_at(up: f64) -> crate::stl::Soup {
        let n = 96;
        let mut soup = crate::stl::Soup::default();
        // Across the round at step i: along the tube's wall, over the round, out along the branch.
        let row = |i: usize| -> Vec<(V3, V3)> {
            let t = std::f64::consts::TAU * (i % n) as f64 / n as f64;
            let (y, z) = (12.5 * t.cos(), 12.5 * t.sin());
            let c = [(22.5f64.powi(2) - y * y).sqrt(), y, z];
            let (from, to) = ([c[0] / 22.5, c[1] / 22.5, 0.0], [0.0, t.cos(), t.sin()]);
            let mut out = Vec::new();
            for k in (1..=6).rev() {
                let s = 1.0 + 0.1 * f64::from(k);
                let (y, z) = (20.0 * from[1] * s, z * s);
                let x = (400.0 - y * y).sqrt();
                out.push(([x, y, z], [x / 20.0, y / 20.0, 0.0]));
            }
            let turn = geom::dot(from, to).acos();
            for k in 0..=8 {
                let a = turn * f64::from(k) / 8.0;
                let u = geom::scale(geom::add(geom::scale(from, (turn - a).sin()), geom::scale(to, a.sin())), 1.0 / turn.sin());
                out.push((geom::sub(c, geom::scale(u, 2.5)), u));
            }
            for k in 1..=6 {
                out.push(([c[0] + 3.0 * f64::from(k), 10.0 * t.cos(), 10.0 * t.sin()], to));
            }
            out
        };
        for i in 0..n {
            let (p, q) = (row(i), row(i + 1));
            for k in 0..p.len() - 1 {
                for t in [[p[k], q[k], q[k + 1]], [p[k], q[k + 1], p[k + 1]]] {
                    let [a, b, c] = t.map(|x| x.0);
                    let out = geom::dot(geom::cross(geom::sub(b, a), geom::sub(c, a)), t[0].1) >= 0.0;
                    let t = if out { [a, b, c] } else { [a, c, b] };
                    soup.triangles.push(t.map(|p| [p[0], p[1], p[2] + up]));
                }
            }
        }
        soup
    }

    #[test]
    fn a_round_where_a_branch_leaves_a_tube_is_one_fillet() {
        let mesh = branch();
        let model = super::super::faces(&mesh);
        let [round] = model.rounds.as_slice() else { panic!("{:?} of {:?}", model.rounds, model.counts()) };
        assert!((round.radius - 2.5).abs() < 0.01, "{round:?}");
        let found = blends(&mesh, &model);
        let fillet = found.blends.iter().find(|b| b.face == round.face).expect("a fillet");
        assert!(matches!(fillet.kind, BlendKind::Fillet { r } if (r - 2.5).abs() < 0.01) && !fillet.convex, "{:?}", fillet.kind);
        for p in &fillet.sharp_edge {
            assert!((p[0].hypot(p[1]) - 20.0).abs() < 0.01 && (p[1].hypot(p[2]) - 10.0).abs() < 0.01, "{p:?}");
        }
    }
    /// The rounds found on branches 60 apart on one tube, when the twelve pieces of each one's
    /// round were fitted with the radii `fitted` gives.
    fn rounds_of(fitted: &[fn(usize) -> f64]) -> Vec<f64> {
        let mut soup = crate::stl::Soup::default();
        for b in 0..fitted.len() {
            soup.triangles.extend(branch_at(60.0 * b as f64).triangles);
        }
        let mesh = Mesh::weld(&soup, 1e-9);
        let ctx = Ctx::new(&mesh);
        let mut model = FaceModel { of: vec![u32::MAX; mesh.triangles.len()], complete: true, ..FaceModel::default() };
        for (b, radius) in fitted.iter().enumerate() {
            let up = 60.0 * b as f64;
            // Each of the 96 steps is 20 quads: 6 on the tube, 8 on the round, 6 on the branch.
            let tris = |steps: std::ops::Range<usize>, quads: std::ops::Range<usize>| -> Vec<u32> { steps.flat_map(|i| quads.clone().flat_map(move |k| [0, 1].map(|t| (2 * (20 * (96 * b + i) + k) + t) as u32))).collect() };
            push(&mut model, &ctx, Some(Surface::Cylinder { origin: [0.0; 3], axis: [0.0, 0.0, 1.0], radius: 20.0 }), tris(0..96, 0..6));
            push(&mut model, &ctx, Some(Surface::Cylinder { origin: [0.0, 0.0, up], axis: [1.0, 0.0, 0.0], radius: 10.0 }), tris(0..96, 14..20));
            for i in 0..12 {
                push(&mut model, &ctx, Some(Surface::Torus { centre: [0.0, 0.0, up], axis: [1.0, 0.0, 0.0], major: 12.5, minor: radius(i) }), tris(8 * i..8 * i + 8, 6..14));
            }
        }
        rolling(&ctx, &mut model).iter().map(|r| r.radius).collect()
    }

    #[test]
    fn a_round_whose_pieces_have_other_radii_is_found_beside_one_like_it() {
        let spread = |i: usize| 2.2 + 0.03 * i as f64;
        assert_eq!(rounds_of(&[|_| 2.5, spread]), [2.5, 2.5]);
        // By themselves such pieces name no radius to try.
        assert!(rounds_of(&[spread]).is_empty());
    }
}
