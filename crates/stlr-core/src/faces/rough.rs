//! Rough rounds: an edge round whose points come only near one circle, joined up again
//! (decision 9-p19.12).
//!
//! Such a round falls into pieces, as no cylinder passes through all its points within ε. What says
//! that it is one round is where it lies: its two long sides are where the round of one radius
//! touches the two flat faces beside it. The flat faces and one of those lines give the axis and the
//! radius, so nothing is fitted.

use std::collections::{BTreeMap, BTreeSet};

use super::{Ctx, Face, FaceModel, drop_empty};
use crate::geom::{self, V3};
use crate::surface::Surface;

/// How far a point may lie off the round, as a part of its radius, and at most in mm.
const OFF: f64 = 0.015;
const OFF_MM: f64 = 0.05;
/// How near a line's angle a round's points come (10 degrees).
const NEAR: f64 = 0.175;
/// The most small faces looked at for the flat face on a round's other side.
const PIECES: usize = 64;

/// The triangles of a round.
struct Pieces {
    on: Vec<u32>,
    /// Those left over of its pieces, each with the flat face it goes to.
    rest: Vec<(u32, u32)>,
}

/// A round that touches two flat faces along lines.
struct Round {
    /// Where it touches each, and its axis: points on the lines, which all run along `along`.
    touch: [V3; 2],
    origin: V3,
    along: V3,
    radius: f64,
    /// The angle it turns through.
    turn: f64,
}

impl Round {
    /// The rounds that touch plane `a` along the line through `p`, and plane `b`.
    fn between(p: V3, (_, na): (V3, V3), (pb, nb): (V3, V3)) -> Vec<Round> {
        let Some(along) = geom::unit(geom::cross(na, nb)) else { return Vec::new() };
        let (off, lean) = (geom::dot(geom::sub(p, pb), nb), geom::dot(na, nb));
        let mut out = Vec::new();
        for (s, t) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
            let radius = off / (t - s * lean);
            if !radius.is_finite() || radius <= 0.0 {
                continue;
            }
            let origin = geom::add(p, geom::scale(na, s * radius));
            let other = geom::sub(origin, geom::scale(nb, t * radius));
            let turn = (s * t * lean).clamp(-1.0, 1.0).acos();
            out.push(Round { touch: [p, other], origin, along, radius, turn });
        }
        out
    }

    /// How far a point may lie off it.
    fn off(&self) -> f64 {
        (OFF * self.radius).min(OFF_MM)
    }

    /// Straight out from the axis at `p`, and how far `p` is from it.
    fn out(&self, p: V3) -> Option<(V3, f64)> {
        let v = geom::sub(p, self.origin);
        let v = geom::sub(v, geom::scale(self.along, geom::dot(v, self.along)));
        Some((geom::unit(v)?, geom::norm(v)))
    }

    /// The angle from the first line to `p`, when `p` lies on the round between its two lines.
    fn angle(&self, p: V3) -> Option<f64> {
        let (dir, far) = self.out(p)?;
        if (far - self.radius).abs() > self.off() {
            return None;
        }
        let from = |q: V3| Some(geom::dot(self.out(q)?.0, dir).clamp(-1.0, 1.0).acos());
        let (a, b) = (from(self.touch[0])?, from(self.touch[1])?);
        (a + b <= self.turn + 0.02).then_some(a)
    }

    /// Whether a triangle is a piece of the round: its corners on it, and facing its way.
    fn holds(&self, ctx: &Ctx, t: u32) -> bool {
        let faces_out = ctx.facets.get(t as usize).copied().flatten().is_none_or(|(c, n, _)| self.out(c).is_some_and(|(dir, _)| geom::dot(dir, n).abs() > 0.5));
        faces_out && ctx.mesh.corners(t as usize).is_some_and(|c| c.iter().all(|p| self.angle(*p).is_some()))
    }
}

fn plane(face: &Face) -> Option<(V3, V3)> {
    match face.surface {
        Some(Surface::Plane { point, normal }) => Some((point, normal)),
        _ => None,
    }
}

/// Joins the pieces of each rough round between two flat faces into one cylinder face. Needs the
/// model's edges, and leaves them out of date when it returns true.
pub(super) fn join(ctx: &Ctx, model: &mut FaceModel) -> bool {
    let mut beside: Vec<Vec<(u32, usize)>> = vec![Vec::new(); model.faces.len()];
    for (i, e) in model.edges.iter().enumerate() {
        let [a, b] = e.faces;
        beside[a as usize].push((b, i));
        beside[b as usize].push((a, i));
    }
    let mut taken: BTreeSet<u32> = BTreeSet::new();
    let mut found: Vec<(Vec<u32>, Surface)> = Vec::new();
    let mut rest: Vec<(u32, u32)> = Vec::new();
    for a in 0..model.faces.len() as u32 {
        let Some(flat) = plane(&model.faces[a as usize]) else { continue };
        for &(f, edge) in &beside[a as usize] {
            let face = &model.faces[f as usize];
            if face.area < model.faces[a as usize].area
                && !face.triangles.iter().any(|t| taken.contains(t))
                && let Some((round, s)) = round_at(ctx, model, &beside, (a, flat), f, edge)
                && !round.on.iter().chain(round.rest.iter().map(|r| &r.0)).any(|t| taken.contains(t))
            {
                taken.extend(round.on.iter().chain(round.rest.iter().map(|r| &r.0)));
                rest.extend(round.rest);
                found.push((round.on, s));
            }
        }
    }
    if found.is_empty() {
        return false;
    }
    let area = |tris: &[u32]| tris.iter().filter_map(|t| ctx.facets.get(*t as usize).copied().flatten()).map(|f| f.2).sum::<f64>();
    for (i, face) in (0u32..).zip(&mut model.faces) {
        let before = face.triangles.len();
        face.triangles.retain(|t| !taken.contains(t));
        let kept = face.triangles.len();
        face.triangles.extend(rest.iter().filter(|r| r.1 == i).map(|r| r.0));
        if kept < before || face.triangles.len() > kept {
            face.area = area(&face.triangles);
        }
    }
    model.faces.extend(found.into_iter().map(|(triangles, s)| Face { surface: Some(s), area: area(&triangles), triangles }));
    drop_empty(ctx, model);
    true
}

/// The rough round that starts with face `f` where it meets the flat face `a` along `edge`.
fn round_at(ctx: &Ctx, model: &FaceModel, beside: &[Vec<(u32, usize)>], (a, flat): (u32, (V3, V3)), f: u32, edge: usize) -> Option<(Pieces, Surface)> {
    let line = &model.edges[edge].polyline;
    let (first, last) = (*line.first()?, *line.last()?);
    let way = geom::unit(geom::sub(last, first))?;
    // Small faces within reach, and the flat faces they meet: the round's other side is one of them.
    let limit = model.faces[a as usize].area;
    let (mut near, mut others) = (vec![f], BTreeSet::new());
    let mut at = 0;
    while at < near.len() {
        for &(g, _) in &beside[near[at] as usize] {
            if g == a {
                continue;
            }
            let face = &model.faces[g as usize];
            if plane(face).is_some_and(|(_, n)| geom::dot(n, way).abs() < 1e-3 && geom::dot(n, flat.1).abs() < 0.985) {
                others.insert(g);
            }
            if face.area < limit && near.len() < PIECES && !near.contains(&g) {
                near.push(g);
            }
        }
        at += 1;
    }
    others.into_iter().find_map(|b| {
        Round::between(first, flat, plane(&model.faces[b as usize])?).into_iter().find_map(|round| {
            if geom::dot(round.along, way).abs() < 1.0 - 1e-6 || !model.faces[f as usize].triangles.iter().all(|t| round.holds(ctx, *t)) {
                return None;
            }
            let pieces = pieces(ctx, model, &round, f, [a, b])?;
            Some((pieces, Surface::Cylinder { origin: round.origin, axis: round.along, radius: round.radius }))
        })
    })
}

/// The triangles of `round` from face `f` on, when they fill it from flat face to flat face `sides`.
/// The flat faces can have taken its outermost facets.
fn pieces(ctx: &Ctx, model: &FaceModel, round: &Round, f: u32, sides: [u32; 2]) -> Option<Pieces> {
    let mut on = model.faces[f as usize].triangles.clone();
    let mut seen: BTreeSet<u32> = on.iter().copied().collect();
    let mut at = 0;
    while at < on.len() {
        for u in ctx.neighbours.get(on[at] as usize)?.iter().flatten() {
            if !seen.contains(u) && round.holds(ctx, *u) {
                seen.insert(*u);
                on.push(*u);
            }
        }
        at += 1;
    }
    let size = |t: u32| ctx.facets.get(t as usize).copied().flatten().map_or(0.0, |f| f.2);
    let mut parts: BTreeMap<u32, f64> = BTreeMap::new();
    for &t in &on {
        *parts.entry(*model.of.get(t as usize)?).or_default() += size(t);
    }
    let area: f64 = parts.values().sum();
    // One face that is nearly all of it was read well enough.
    if parts.values().any(|p| *p > 0.9 * area) {
        return None;
    }
    // What is left of a piece lies in the flat face beside it: a facet across the line between them.
    let mut rest = Vec::new();
    for g in parts.keys().filter(|g| !sides.contains(g)) {
        for &t in model.faces[*g as usize].triangles.iter().filter(|t| !seen.contains(t)) {
            let corners = ctx.mesh.corners(t as usize)?;
            let flat = |s: &u32| plane(&model.faces[*s as usize]).is_some_and(|(q, n)| corners.iter().all(|p| geom::dot(geom::sub(*p, q), n).abs() <= round.off()));
            rest.push((t, sides.into_iter().find(flat)?));
        }
    }
    let points = ctx.vertices(&on);
    let (lo, hi) = points.iter().map(|p| geom::dot(*p, round.along)).fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), h| (lo.min(h), hi.max(h)));
    let reaches = |line: V3| {
        let near = |p: &V3| geom::norm(geom::cross(geom::sub(*p, line), round.along)) <= 4.0 * ctx.eps;
        let sides = on.iter().filter_map(|t| ctx.mesh.corners(*t as usize)).flat_map(|c| [(c[0], c[1]), (c[1], c[2]), (c[2], c[0])]);
        sides.filter(|(p, q)| near(p) && near(q)).map(|(p, q)| geom::norm(geom::sub(q, p))).sum::<f64>() >= 0.8 * (hi - lo)
    };
    // Points between its two lines, at three angles at least: a chamfer has none, a step one.
    let between: BTreeSet<i64> = points.iter().filter_map(|p| round.angle(*p)).filter(|t| *t > 0.03 && *t < round.turn - 0.03).map(|t| t.to_degrees().round() as i64).collect();
    // A long facet of a flat face can lie across the line where the round starts, so of the two
    // lines one has to be there in the mesh, and at the other the round's points come near it.
    let angles = || points.iter().filter_map(|p| round.angle(*p));
    let ends = angles().fold(f64::INFINITY, f64::min) < NEAR && angles().fold(0.0, f64::max) > round.turn - NEAR;
    // Ends cut at a slant leave one side shorter than the other: it is as long as the two are on
    // average (decision 617-p5.1).
    let long = |side: &dyn Fn(f64) -> bool| {
        let (lo, hi) = points.iter().filter(|p| round.angle(**p).is_some_and(side)).map(|p| geom::dot(*p, round.along)).fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), h| (lo.min(h), hi.max(h)));
        (hi - lo).max(0.0)
    };
    let slanted = 0.5 * (long(&|t| t < NEAR) + long(&|t| t > round.turn - NEAR));
    let filled = |length: f64| {
        let whole = round.radius * round.turn * length;
        area >= 0.9 * whole && area <= 1.05 * whole
    };
    (between.len() >= 3 && (filled(hi - lo) || filled(slanted)) && round.touch.iter().any(|l| reaches(*l)) && ends).then_some(Pieces { on, rest })
}

#[cfg(test)]
mod tests {
    use crate::blends::{BlendKind, blends};
    use crate::faces::faces;
    use crate::geom::V3;
    use crate::mesh::Mesh;
    use crate::stl::Soup;

    /// A 20 mm block, 12 high, whose corner at (20, 20) has a round of radius 3. The round's points
    /// stand at the angles `low` below and `high` above, each so many µm inside the circle.
    /// The wall beside it at x = 20 ends at y = `end` at the top, where the round starts at y = 17.
    fn block(low: &[(f64, f64)], high: &[(f64, f64)], end: f64) -> Mesh {
        let at = |(deg, um): (f64, f64), z: f64| -> V3 {
            let (r, t) = (3.0 - um * 1e-3, deg.to_radians());
            [17.0 + r * t.cos(), 17.0 + r * t.sin(), z]
        };
        let ring = |round: &[(f64, f64)], z: f64| -> Vec<V3> {
            let mut v = vec![[0.0, 20.0, z], [0.0, 0.0, z], [20.0, 0.0, z], [20.0, if z > 0.0 { end } else { 17.0 }, z]];
            v.extend(round.iter().map(|p| at(*p, z)));
            v.push([17.0, 20.0, z]);
            v
        };
        let mut soup = Soup::default();
        for (z, round, up) in [(0.0, low, false), (12.0, high, true)] {
            let v = ring(round, z);
            for i in 0..v.len() {
                let (p, q) = (v[i], v[(i + 1) % v.len()]);
                soup.triangles.push(if up { [[10.0, 10.0, z], p, q] } else { [[10.0, 10.0, z], q, p] });
            }
        }
        let mut wall = |p: V3, q: V3| {
            let up = |v: V3| [v[0], if v[1] == 17.0 { end } else { v[1] }, 12.0];
            soup.triangles.push([p, q, up(q)]);
            soup.triangles.push([p, up(q), up(p)]);
        };
        wall([17.0, 20.0, 0.0], [0.0, 20.0, 0.0]);
        wall([0.0, 20.0, 0.0], [0.0, 0.0, 0.0]);
        wall([0.0, 0.0, 0.0], [20.0, 0.0, 0.0]);
        wall([20.0, 0.0, 0.0], [20.0, 17.0, 0.0]);
        // The round: whichever ring's next point comes first is joined up next.
        let ends = |round: &[(f64, f64)]| -> Vec<(f64, f64)> { [&[(0.0, 0.0)], round, &[(90.0, 0.0)]].concat() };
        let (a, b) = (ends(low), ends(high));
        let place = |p: (f64, f64), z: f64| match p.0 {
            0.0 => [20.0, if z > 0.0 { end } else { 17.0 }, z],
            90.0 => [17.0, 20.0, z],
            _ => at(p, z),
        };
        let (mut i, mut j) = (0, 0);
        while i + 1 < a.len() || j + 1 < b.len() {
            let (p, q) = (place(a[i], 0.0), place(b[j], 12.0));
            if j + 1 == b.len() || (i + 1 < a.len() && a[i + 1].0 <= b[j + 1].0) {
                i += 1;
                soup.triangles.push([p, place(a[i], 0.0), q]);
            } else {
                j += 1;
                soup.triangles.push([p, place(b[j], 12.0), q]);
            }
        }
        Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_round_with_points_off_its_circle_is_one_fillet() {
        let mesh = block(&[(16.6, 2.5), (28.4, 0.3), (42.6, 0.0), (54.5, 2.8), (73.4, 2.5), (82.9, 3.0)], &[(3.5, 7.4), (14.2, 0.3), (26.0, 2.7), (45.0, 1.9), (64.0, 23.0), (80.5, 0.0)], 17.0);
        let m = faces(&mesh);
        assert_eq!(m.counts(), vec![("cylinder", 1), ("plane", 6)]);
        let b = blends(&mesh, &m);
        assert!(matches!(b.blends.as_slice(), [b] if b.convex && matches!(b.kind, BlendKind::Fillet { r } if (r - 3.0).abs() < 1e-6)), "{:?}", b.blends);
    }

    #[test]
    fn a_wall_facet_across_the_line_where_the_round_starts_leaves_it_one_fillet() {
        let mesh = block(&[(16.6, 2.5), (28.4, 0.3), (42.6, 0.0), (54.5, 2.8), (73.4, 2.5), (82.9, 3.0)], &[(3.5, 0.0), (14.2, 0.3), (26.0, 2.7), (45.0, 1.9), (64.0, 23.0), (80.5, 0.0)], 15.0);
        let b = blends(&mesh, &faces(&mesh));
        assert!(matches!(b.blends.as_slice(), [b] if matches!(b.kind, BlendKind::Fillet { r } if (r - 3.0).abs() < 1e-6)), "{:?}", b.blends);
    }

    #[test]
    fn a_corner_far_from_any_round_stays_in_pieces() {
        // 0.3 mm inside the circle halfway round.
        let mesh = block(&[(20.0, 100.0), (45.0, 300.0), (70.0, 100.0)], &[(30.0, 200.0), (50.0, 300.0), (65.0, 150.0)], 17.0);
        let m = faces(&mesh);
        assert!(blends(&mesh, &m).blends.iter().all(|b| !matches!(b.kind, BlendKind::Fillet { r } if (r - 3.0).abs() < 0.1)));
        assert!(m.faces.len() > 7);
    }

    #[test]
    fn two_flats_in_place_of_a_round_stay_flat() {
        let mesh = block(&[(45.0, 0.0)], &[(45.0, 0.0)], 17.0);
        assert_eq!(faces(&mesh).counts(), vec![("plane", 8)]);
    }

    /// A block 18 square with corners of 3 whose walls lean in 0.294 for 1, and whose corners keep their
    /// radius, cut off at a slant at the top. In every corner the round moves at a slant too.
    #[test]
    fn a_leaning_corner_under_a_slanted_top_is_one_round() {
        const N: usize = 6;
        let mut rings: [Vec<V3>; 2] = [Vec::new(), Vec::new()];
        for (k, [sx, sy]) in [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]].into_iter().enumerate() {
            for i in 0..=N {
                let (sin, cos) = (std::f64::consts::FRAC_PI_2 * (k as f64 + i as f64 / N as f64)).sin_cos();
                let (x, y) = (6.0 * sx + 3.0 * cos, 6.0 * sy + 3.0 * sin);
                // Up along the lean to the plane z = 7 - x / 6.
                let z = (7.0 - x / 6.0) / (1.0 - 0.294 * sx / 6.0);
                rings[0].push([x, y, 0.0]);
                rings[1].push([x - 0.294 * sx * z, y - 0.294 * sy * z, z]);
            }
        }
        let mut soup = Soup::default();
        let n = rings[0].len();
        for i in 0..n {
            let j = (i + 1) % n;
            soup.triangles.extend([[[0.0, 0.0, 0.0], rings[0][j], rings[0][i]], [[0.0, 0.0, 7.0], rings[1][i], rings[1][j]]]);
            soup.triangles.extend([[rings[0][i], rings[0][j], rings[1][j]], [rings[0][i], rings[1][j], rings[1][i]]]);
        }
        let mesh = Mesh::weld(&soup, 1e-9);
        let m = faces(&mesh);
        assert_eq!(m.counts(), vec![("cylinder", 4), ("plane", 6)]);
        let b = blends(&mesh, &m);
        assert!(b.blends.len() == 4 && b.blends.iter().all(|b| matches!(b.kind, BlendKind::Fillet { r } if (r - 3.127).abs() < 1e-2)), "{:?}", b.blends);
    }
}
