//! The rest of a fillet whose surface the face model has no kind for (decision 9-p23.1). A ball
//! rolling between two round walls makes neither a cylinder nor a torus, so such a stretch is read
//! as scraps; and a sliver along a plain stretch hides that it touches the faces it joins. Here
//! each face that runs on from a fillet is tested for what makes it one: a ball of the fillet's
//! radius that touches the part there touches two of the part's faces as well.

use std::collections::{HashMap, HashSet};

use super::{Blend, BlendKind, Touch, on_both};
use crate::faces::FaceModel;
use crate::geom::{self, V3};
use crate::mesh::Mesh;
use crate::surface::Surface;

/// How far off a support the ball may be, as a share of its radius: a facet's middle and normal
/// are off the true surface by its sag.
pub(super) const OFF: f64 = 0.03;

/// How much of a face's area has to pass.
pub(super) const MOST: f64 = 0.9;

/// The most points kept of a sharp edge.
pub(super) const POINTS: usize = 64;

/// A face of a rolling round: the two faces the ball touches, and its sharp edge.
struct Rolled {
    supports: [u32; 2],
    sharp_edge: Vec<V3>,
}

/// Adds the faces that go on from each fillet in `blends` as fillets of its radius. Returns them.
pub(super) fn go_on(mesh: &Mesh, model: &FaceModel, touch: &[HashMap<u32, Touch>], blends: &mut Vec<Blend>, blend_of: &mut HashMap<u32, usize>) -> HashSet<u32> {
    let before = blends.len();
    let area = |f: u32| model.faces.get(f as usize).map_or(0.0, |x| x.area);
    let runs_on = |f: u32| -> Vec<u32> {
        let mut to: Vec<u32> = touch.get(f as usize).into_iter().flatten().filter(|(_, t)| t.tangent).map(|(k, _)| *k).collect();
        to.sort_unstable();
        to
    };
    // A face a blend rests on is a face of the part.
    let boxes: Vec<[V3; 2]> = model
        .faces
        .iter()
        .map(|f| {
            f.triangles.iter().filter_map(|&t| mesh.corners(t as usize)).flatten().fold([[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]], |[lo, hi], p| {
                [std::array::from_fn(|k| lo[k].min(p[k])), std::array::from_fn(|k| hi[k].max(p[k]))]
            })
        })
        .collect();
    let part_faces: HashSet<u32> = blends.iter().flat_map(|b| b.supports).collect();
    let mut seeds: Vec<(u32, f64, bool, [u32; 2])> = blends.iter().filter_map(|b| if let BlendKind::Fillet { r } = b.kind { Some((b.face, r, b.convex, b.supports)) } else { None }).collect();
    seeds.sort_by(|a, b| area(b.0).total_cmp(&area(a.0)).then(a.0.cmp(&b.0)));
    for (seed, r, convex, supports) in seeds {
        let mut rests: Vec<u32> = supports.to_vec();
        let mut tried: HashSet<u32> = HashSet::new();
        let mut from = vec![seed];
        let first = blends.len();
        while let Some(f) = from.pop() {
            for g in runs_on(f) {
                if blend_of.contains_key(&g) || part_faces.contains(&g) || !tried.insert(g) {
                    continue;
                }
                // Where the ball leaves a face it rests on, that face runs on smoothly into the next.
                let mut near: Vec<u32> = rests.iter().copied().chain(rests.iter().flat_map(|&s| runs_on(s))).filter(|s| *s != g && !blend_of.contains_key(s)).collect();
                near.sort_by(|a, b| area(*b).total_cmp(&area(*a)).then(a.cmp(b)));
                near.dedup();
                let Some(found) = rolled(mesh, model, &boxes, g, r, convex, &near) else { continue };
                rests.extend(found.supports.iter().filter(|s| !rests.contains(s)).copied().collect::<Vec<_>>());
                blend_of.insert(g, blends.len());
                blends.push(Blend { face: g, kind: BlendKind::Fillet { r }, supports: found.supports, sharp_edge: found.sharp_edge, convex });
                // What was refused before may rest on the faces found now.
                tried.retain(|t| blend_of.contains_key(t));
                from.push(f);
                from.push(g);
                break;
            }
        }
        // A stretch found early can seem to rest on another one, found later: read again.
        rests.retain(|s| !blend_of.contains_key(s));
        rests.sort_by(|a, b| area(*b).total_cmp(&area(*a)).then(a.cmp(b)));
        for b in blends.iter_mut().skip(first) {
            if let Some(found) = rolled(mesh, model, &boxes, b.face, r, convex, &rests) {
                (b.supports, b.sharp_edge) = (found.supports, found.sharp_edge);
            }
        }
    }
    blends.iter().skip(before).map(|b| b.face).collect()
}

/// Face `g` as a stretch of a fillet of radius `r` between two of the faces `near` (largest first).
#[allow(clippy::too_many_arguments)]
fn rolled(mesh: &Mesh, model: &FaceModel, boxes: &[[V3; 2]], g: u32, r: f64, convex: bool, near: &[u32]) -> Option<Rolled> {
    let face = model.faces.get(g as usize)?;
    // A ball in a corner touches three faces: the corner is the fillets' that meet there.
    if matches!(face.surface, Some(Surface::Sphere { .. } | Surface::Plane { .. })) {
        return None;
    }
    let surfaces: Vec<(u32, &Surface)> = near.iter().filter_map(|&s| Some((s, model.faces.get(s as usize)?.surface.as_ref()?))).collect();
    let mut on: HashMap<[usize; 2], (f64, Vec<V3>)> = HashMap::new();
    for &t in &face.triangles {
        let (Some((n, a)), Some(c)) = (mesh.normal_area(t as usize), mesh.corners(t as usize)) else { continue };
        let p = geom::scale(geom::add(geom::add(c[0], c[1]), c[2]), 1.0 / 3.0);
        let into = if convex { -r } else { r };
        let ball = geom::add(p, geom::scale(n, into));
        // How far the ball misses each face it may touch, and the way there from its centre.
        let touched: Vec<(usize, f64, V3)> = surfaces
            .iter()
            .enumerate()
            .filter_map(|(i, (f, s))| {
                let q = s.project(ball);
                let v = geom::sub(q, ball);
                let miss = (geom::norm(v) - r).abs();
                let [lo, hi] = boxes.get(*f as usize)?;
                let on_it = (0..3).all(|k| q[k] >= lo[k] - OFF * r && q[k] <= hi[k] + OFF * r);
                (on_it && miss <= OFF * r).then_some((i, miss, geom::unit(v)?))
            })
            .collect();
        // The two it touches best with the facet between them: past its edge, a face the ball has
        // just left is nearly touched still.
        let out = if convex { n } else { geom::scale(n, -1.0) };
        let between = |u: V3, v: V3| geom::dot(out, u).min(geom::dot(out, v)) >= geom::dot(u, v) - OFF;
        let pairs = touched.iter().enumerate().flat_map(|(k, x)| touched.iter().skip(k + 1).map(move |y| (x, y)));
        let Some((i, j)) = pairs.filter(|(x, y)| between(x.2, y.2)).min_by(|a, b| (a.0.1 + a.1.1).total_cmp(&(b.0.1 + b.1.1))).map(|(x, y)| (x.0, y.0)) else { continue };
        let e = on.entry([i, j]).or_default();
        e.0 += a;
        e.1.push(p);
    }
    let passed: f64 = on.values().map(|x| x.0).sum();
    if passed < MOST * face.area {
        return None;
    }
    let (pair, (_, points)) = on.into_iter().max_by(|a, b| a.1.0.total_cmp(&b.1.0).then(b.0.cmp(&a.0)))?;
    let [(s1, a), (s2, b)] = [surfaces.get(pair[0])?, surfaces.get(pair[1])?];
    let step = points.len().div_ceil(POINTS).max(1);
    let edge: Vec<V3> = points.iter().step_by(step).filter_map(|p| on_both(a, b, *p)).filter(|q| points.iter().any(|p| geom::norm(geom::sub(*p, *q)) <= 4.0 * r)).collect();
    let sharp_edge = in_order(edge);
    (sharp_edge.len() >= 2).then_some(Rolled { supports: [*s1, *s2], sharp_edge })
}

/// The points of a short curve in order along it, repeats left out.
pub(super) fn in_order(mut points: Vec<V3>) -> Vec<V3> {
    let far = |from: V3| points.iter().copied().max_by(|a, b| geom::norm(geom::sub(*a, from)).total_cmp(&geom::norm(geom::sub(*b, from))));
    let Some(end) = points.first().and_then(|p| far(*p)) else { return points };
    points.sort_by(|a, b| geom::norm(geom::sub(*a, end)).total_cmp(&geom::norm(geom::sub(*b, end))));
    points.dedup_by(|a, b| geom::norm(geom::sub(*a, *b)) <= 1e-4);
    points
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stl::Soup;

    /// The edge of a plate, R2, along y from 20 to 0, and on over the plate's front: there its top
    /// (a cylinder of R4 along x) and its corner (a cylinder of R4 along z) are both round, to 80
    /// degrees of their turn. With `ball` false the front's edge is broken flat instead.
    fn edge(ball: bool) -> Mesh {
        let columns: Vec<(f64, f64)> = [(20.0, 0.0), (10.0, 0.0)].into_iter().chain((0..=40).map(|k| (0.0, (2.0 * f64::from(k)).to_radians()))).collect();
        let column = |(y, t): (f64, f64)| -> Vec<V3> {
            let (s, c) = t.sin_cos();
            // The ball's centre, and the ways from it to the corner's wall and to the top.
            let ball_at = [4.0 - 2.0 * c, y - 2.0 * s, 2.0 * c];
            let (wall, top) = ([-c, -s, 0.0], [0.0, -s, c]);
            let mut out = vec![[10.0, y - 4.0 * s, 4.0 * c]];
            let turn = geom::dot(wall, top).clamp(-1.0, 1.0).acos();
            for k in 0..=12 {
                let f = f64::from(k) / 12.0;
                let way = if ball || t == 0.0 {
                    geom::add(geom::scale(top, ((1.0 - f) * turn).sin() / turn.sin()), geom::scale(wall, (f * turn).sin() / turn.sin()))
                } else {
                    geom::add(geom::scale(top, 1.0 - f), geom::scale(wall, f))
                };
                out.push(geom::add(ball_at, geom::scale(way, 2.0)));
            }
            out.push([4.0 - 4.0 * c, y - 4.0 * s, -1.0]);
            out
        };
        let mut soup = Soup::default();
        for w in columns.windows(2) {
            let (p, q) = (column(w[0]), column(w[1]));
            for k in 0..p.len() - 1 {
                soup.triangles.push([p[k], p[k + 1], q[k + 1]]);
                soup.triangles.push([p[k], q[k + 1], q[k]]);
            }
        }
        // Wound so that the top faces up.
        let mesh = Mesh::weld(&soup, 1e-9);
        if mesh.normal_area(0).is_some_and(|(n, _)| n[2] > 0.0) {
            return mesh;
        }
        soup.triangles.iter_mut().for_each(|t| t.swap(1, 2));
        Mesh::weld(&soup, 1e-9)
    }

    /// The faces between the walls: the area that is a fillet's, all of it, and the chains.
    fn rounds(mesh: &Mesh) -> (f64, f64, usize) {
        let model = crate::faces::faces(mesh);
        let found = super::super::blends(mesh, &model);
        // A facet of the edge has its middle off both walls and off the top.
        let on_edge = |t: u32| {
            let Some(c) = mesh.corners(t as usize) else { return false };
            let p = geom::scale(geom::add(geom::add(c[0], c[1]), c[2]), 1.0 / 3.0);
            let y = p[1].min(0.0);
            (p[2].hypot(y) - 4.0).abs() > 0.02 && ((p[0] - 4.0).hypot(y) - 4.0).abs() > 0.02
        };
        let area = |ts: &[u32]| ts.iter().filter(|&&t| on_edge(t)).filter_map(|&t| mesh.normal_area(t as usize)).map(|x| x.1).sum::<f64>();
        let all = model.faces.iter().map(|f| area(&f.triangles)).sum();
        let of_blends = found.blends.iter().filter(|b| matches!(b.kind, BlendKind::Fillet { r } if (r - 2.0).abs() < 1e-3)).map(|b| area(&model.faces[b.face as usize].triangles)).sum();
        (of_blends, all, found.chains.len())
    }

    #[test]
    fn a_fillet_goes_on_between_two_round_walls() {
        let (fillet, all, chains) = rounds(&edge(true));
        assert!(fillet > 0.97 * all, "{fillet} of {all}");
        assert_eq!(chains, 1, "one pick with its chain takes it all");
    }

    #[test]
    fn a_broken_edge_beside_a_fillet_is_not_part_of_it() {
        let (fillet, all, _) = rounds(&edge(false));
        // The straight stretch alone.
        assert!(fillet > 0.75 * all && fillet < 0.85 * all, "{fillet} of {all}");
    }
}
