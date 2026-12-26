//! The rim of a slope that a thin wall climbs, where the wall's outline turns away from it (decision
//! 9-p22.17). On the straight wall the slope's edge and the crest are one full round, a torus. Where
//! the outline bends off on a round wall, the ball rolls on between that wall and the slope, which
//! gets a width there. The slope is so narrow that the face model has no cylinder for it, only
//! scraps; but the torus says where it lies.

use std::collections::HashMap;

use super::rolling::{MOST, OFF, POINTS, in_order};
use super::{Blend, BlendKind, Touch, on_both};
use crate::faces::FaceModel;
use crate::geom::{self, V3};
use crate::mesh::Mesh;
use crate::surface::Surface;

/// The slope under a full round: the cylinder its crest lies on.
struct Crest {
    slope: Surface,
    axis: V3,
    round: f64,
}

/// The slope whose crest the torus `f` is, with material below it.
fn crest(mesh: &Mesh, model: &FaceModel, f: usize) -> Option<Crest> {
    let face = model.faces.get(f)?;
    let Some(Surface::Torus { centre, axis, major, minor }) = &face.surface else { return None };
    // On which side of the tube's middle the crest is, and that the tube is solid.
    let (mut inner, mut outer) = (0.0, 0.0);
    for &t in &face.triangles {
        let (Some((n, a)), Some(c)) = (mesh.normal_area(t as usize), mesh.corners(t as usize)) else { continue };
        let v = geom::sub(geom::scale(geom::add(geom::add(c[0], c[1]), c[2]), 1.0 / 3.0), *centre);
        let flat = geom::sub(v, geom::scale(*axis, geom::dot(v, *axis)));
        let r = geom::norm(flat);
        let from_tube = geom::sub(v, geom::scale(flat, major / r.max(1e-9)));
        if geom::dot(n, from_tube) <= 0.0 {
            return None;
        }
        if r < *major { inner += a } else { outer += a }
    }
    let radius = if inner > MOST * (inner + outer) { major - minor } else if outer > MOST * (inner + outer) { major + minor } else { return None };
    Some(Crest { slope: Surface::Cylinder { origin: *centre, axis: *axis, radius }, axis: *axis, round: *minor })
}

/// Adds the faces that go on from a slope's full round along a round wall, as fillets of its radius.
pub(super) fn go_on(mesh: &Mesh, model: &FaceModel, touch: &[HashMap<u32, Touch>], blends: &mut Vec<Blend>, blend_of: &mut HashMap<u32, usize>) {
    let runs_on = |f: u32| touch.get(f as usize).into_iter().flatten().filter(|(_, t)| t.tangent).map(|(k, _)| *k);
    for f in 0..model.faces.len() as u32 {
        if blend_of.contains_key(&f) {
            continue;
        }
        let Some(crest) = crest(mesh, model, f as usize) else { continue };
        let flats: Vec<u32> = runs_on(f)
            .filter(|&s| matches!(model.faces.get(s as usize).and_then(|x| x.surface.as_ref()), Some(Surface::Plane { normal, .. }) if geom::dot(*normal, crest.axis).abs() > 0.9999))
            .collect();
        let mut walls: Vec<u32> = flats
            .iter()
            .flat_map(|&s| runs_on(s))
            .filter(|w| !blend_of.contains_key(w))
            .filter(|&w| matches!(model.faces.get(w as usize).and_then(|x| x.surface.as_ref()), Some(Surface::Cylinder { axis, radius, .. }) if geom::dot(*axis, crest.axis).abs() < 1e-3 && *radius > crest.round))
            .collect();
        walls.sort_unstable();
        walls.dedup();
        for w in walls {
            let Some(wall) = model.faces.get(w as usize).and_then(|x| x.surface.as_ref()) else { continue };
            for g in 0..model.faces.len() as u32 {
                if g == f || g == w || flats.contains(&g) || blend_of.contains_key(&g) {
                    continue;
                }
                let Some(sharp_edge) = rim(mesh, model, g, &crest, wall) else { continue };
                blend_of.insert(g, blends.len());
                blends.push(Blend { face: g, kind: BlendKind::Fillet { r: crest.round }, supports: [w, f], sharp_edge, convex: true });
            }
        }
    }
}

/// The sharp edge that face `g` rounds, where a ball of the crest's radius that touches its facets
/// from inside touches the slope and `wall` as well.
fn rim(mesh: &Mesh, model: &FaceModel, g: u32, crest: &Crest, wall: &Surface) -> Option<Vec<V3>> {
    let face = model.faces.get(g as usize)?;
    let r = crest.round;
    let mut passed = 0.0;
    let mut points = Vec::new();
    for &t in &face.triangles {
        let (Some((n, a)), Some(c)) = (mesh.normal_area(t as usize), mesh.corners(t as usize)) else { continue };
        let p = geom::scale(geom::add(geom::add(c[0], c[1]), c[2]), 1.0 / 3.0);
        let ball = geom::sub(p, geom::scale(n, r));
        let way = |s: &Surface| {
            let v = geom::sub(s.project(ball), ball);
            ((geom::norm(v) - r).abs() <= OFF * r).then(|| geom::unit(v)).flatten()
        };
        let (Some(u), Some(v)) = (way(&crest.slope), way(wall)) else { continue };
        // The facet lies between the two touching points.
        if geom::dot(n, u).min(geom::dot(n, v)) >= geom::dot(u, v) - OFF {
            passed += a;
            points.push(p);
        }
    }
    if passed < MOST * face.area {
        return None;
    }
    let step = points.len().div_ceil(POINTS).max(1);
    let edge = points.iter().step_by(step).filter_map(|p| on_both(&crest.slope, wall, *p).filter(|q| geom::norm(geom::sub(*p, *q)) <= 4.0 * r)).collect();
    let edge = in_order(edge);
    (edge.len() >= 2).then_some(edge)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stl::Soup;

    const STEPS: usize = 12;

    /// The outside half of a wall 4 thick that climbs a slope of R15 about the y axis. From x = 4 on
    /// its outline bends off on a round wall of R15 about z. The rim along that wall is a ball's of
    /// R2, or with `ball` false a flat between the ball's two touching lines.
    fn wall(ball: bool) -> (Mesh, Vec<(Surface, Vec<u32>)>) {
        let start = (4.0_f64 / 17.0).asin();
        let along = |k: usize| start * (k as f64 / 10.0 - 1.0);
        let on = |k: usize| start + 0.6 * k as f64 / 20.0;
        let middle = |t: f64| {
            let x = 17.0 * t.sin();
            let y = if t > start { (289.0 - (x - 4.0).powi(2)).sqrt() - 17.0 } else { 0.0 };
            [x, y, -17.0 * t.cos()]
        };
        // Across the round, from the crest to the wall's side.
        let across = |t: f64, flat: bool| -> Vec<V3> {
            let c = middle(t);
            let up = [-t.sin(), 0.0, t.cos()];
            let out = if t > start { [(4.0 - c[0]) / 17.0, (-17.0 - c[1]) / 17.0, 0.0] } else { [0.0, -1.0, 0.0] };
            let turn = geom::dot(up, out).clamp(-1.0, 1.0).acos();
            (0..=STEPS)
                .map(|i| {
                    let f = i as f64 / STEPS as f64;
                    let way = if flat { [1.0 - f, f] } else { [((1.0 - f) * turn).sin() / turn.sin(), (f * turn).sin() / turn.sin()] };
                    geom::add(c, geom::scale(geom::add(geom::scale(up, way[0]), geom::scale(out, way[1])), 2.0))
                })
                .collect()
        };
        let mut soup = Soup::default();
        let mut faces: Vec<Vec<u32>> = vec![Vec::new(); 4];
        let mut strip = |face: usize, a: &[V3], b: &[V3]| {
            for i in 0..a.len() - 1 {
                for t in [[a[i], a[i + 1], b[i + 1]], [a[i], b[i + 1], b[i]]] {
                    faces[face].push(soup.triangles.len() as u32);
                    soup.triangles.push(t);
                }
            }
        };
        let down = |line: &[V3]| line.last().map(|p| vec![*p, [p[0], p[1], -24.0]]).unwrap_or_default();
        for k in 0..10 {
            let (a, b) = (across(along(k), false), across(along(k + 1), false));
            strip(0, &a, &b);
            strip(1, &down(&a), &down(&b));
        }
        for k in 0..20 {
            // The first line is the full round's own.
            let (a, b) = (across(on(k), !ball && k > 0), across(on(k + 1), !ball));
            strip(3, &a, &b);
            strip(2, &down(&a), &down(&b));
        }
        let surfaces = [
            Surface::Torus { centre: [0.0; 3], axis: [0.0, 1.0, 0.0], major: 17.0, minor: 2.0 },
            Surface::Plane { point: [0.0, -2.0, -20.0], normal: [0.0, -1.0, 0.0] },
            Surface::Cylinder { origin: [4.0, -17.0, 0.0], axis: [0.0, 0.0, 1.0], radius: 15.0 },
            Surface::Cylinder { origin: [0.0, 9.0, 0.0], axis: [1.0, 0.0, 0.0], radius: 3.0 },
        ];
        // The top faces up.
        if Mesh::weld(&soup, 1e-9).normal_area(0).is_some_and(|(n, _)| n[2] < 0.0) {
            soup.triangles.iter_mut().for_each(|t| t.swap(1, 2));
        }
        (Mesh::weld(&soup, 1e-9), surfaces.into_iter().zip(faces).collect())
    }

    #[test]
    fn a_slopes_rim_goes_on_along_a_round_wall() {
        for ball in [true, false] {
            let (mesh, faces) = wall(ball);
            let model = crate::faces::known_faces(&mesh, faces);
            let found = super::super::blends(&mesh, &model);
            let rim: Vec<&Blend> = found.blends.iter().filter(|b| b.face == 3).collect();
            if !ball {
                assert!(rim.is_empty(), "a flat is no round: {rim:?}");
                continue;
            }
            let [rim] = rim[..] else { panic!("one rim: {:?}", found.blends) };
            assert!(rim.convex && rim.supports == [2, 0] && matches!(rim.kind, BlendKind::Fillet { r } if (r - 2.0).abs() < 1e-9), "{rim:?}");
            // Its sharp edge is on the slope and on the round wall.
            assert!(rim.sharp_edge.iter().all(|p| (p[0].hypot(p[2]) - 15.0).abs() < 1e-6 && ((p[0] - 4.0).hypot(p[1] + 17.0) - 15.0).abs() < 1e-6));
        }
    }
}
