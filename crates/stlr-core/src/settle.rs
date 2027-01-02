//! An STL whose points are off their surfaces (#434): written with two decimals, saved far from the
//! origin, or gone through a slicer. Its faces are found once as roughly as it is, and its points
//! then settle on them, so that everything after that reads an exact mesh. An exact STL is left as
//! it is.

use std::collections::HashSet;

mod tidy;

use crate::geom::{self, V3};
use crate::mesh::Mesh;
use crate::surface::Surface;

/// Points that are off by less than this, in mm, are as exact as an STL's 32-bit numbers.
const EXACT: f64 = 3e-5;

/// A mesh with a larger error than this share of the tolerance is left alone: what is a face and
/// what is an error can't be told apart.
const ROUGH: f64 = 0.25;

/// How many times the error a point of a face may be off it.
const BAND: f64 = 2.5;

/// The largest triangles, whose neighbours say how exact the mesh is.
const LOOKED_AT: usize = 200;

/// A point is where its surfaces meet when it is this near each of them.
const MEET: f64 = 2e-5;

/// Two flat pieces that meet at less than this, in degrees, can be facets of one round face.
const FACET_DEG: f64 = 35.0;
/// Only an STL rounded more coarsely than this (mm) has its leaning faces and its rounds' edges put on
/// typed places (issue #436 part 7): a finer one's are told well enough by their points.
const COARSE: f64 = 2e-3;

/// One in this many of a flat face's points may be off it on either side.
const STRAYS: usize = 50;

/// A flat piece of the mesh.
struct Flat {
    triangles: Vec<u32>,
    area: f64,
    point: V3,
    normal: V3,
    /// The normal as fitted.
    fitted: V3,
    /// Whether no other flat face runs on from it at a small angle.
    alone: bool,
}

/// How far the points of `mesh` are off their surfaces, in mm: by the step of its numbers, or by
/// how far its large flat faces are from flat.
pub fn error(mesh: &Mesh, tol: f64) -> f64 {
    let largest = mesh.vertices.iter().flatten().fold(0.0, |a: f64, v| a.max(v.abs()));
    let digits = largest * f64::from(f32::EPSILON) * 0.5;
    // Every number a whole number of steps, but for the digits it is kept in.
    let step = [0.1, 0.01, 0.001].into_iter().find(|s| mesh.vertices.iter().flatten().all(|v| (v - (v / s).round() * s).abs() <= 2.0 * digits + 1e-9));
    let step = step.map_or(0.0, |s| 0.5 * s);
    let mut by_area: Vec<(usize, f64)> = (0..mesh.triangles.len()).filter_map(|t| Some((t, mesh.normal_area(t)?.1))).collect();
    by_area.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    if step > 0.0 || digits > EXACT {
        return digits.max(step);
    }
    // In an exact mesh many large triangles have a neighbour in their very plane: the other half of
    // a facet, or more of a flat face.
    let near = mesh.neighbours();
    let beside = by_area.iter().take(LOOKED_AT).filter_map(|&(t, _)| {
        near[t].iter().flatten().filter_map(|u| apart(mesh, t, *u as usize)).min_by(f64::total_cmp)
    });
    let mut beside: Vec<f64> = beside.collect();
    beside.sort_by(f64::total_cmp);
    if beside.get(beside.len() / 10).is_none_or(|b| *b < EXACT) {
        return digits;
    }
    // How far the points of the large flat faces are off them.
    let mut taken = vec![false; mesh.triangles.len()];
    let mut found: Vec<f64> = Vec::new();
    for &(t, _) in by_area.iter().take(LOOKED_AT) {
        let Some(flat) = (!taken[t]).then(|| grow(mesh, &near, &mut taken, t, ROUGH * tol / BAND)).flatten() else { continue };
        let points = points(mesh, &flat.triangles);
        if points.len() >= 6 {
            // Twice the middle one: a few points of a round beside the face say nothing.
            let mut off: Vec<f64> = points.iter().map(|p| geom::dot(geom::sub(*p, flat.point), flat.normal).abs()).collect();
            off.sort_by(f64::total_cmp);
            found.push(2.0 * off[off.len() / 2]);
        }
    }
    // One face that is really flat is enough: no rough mesh has six points in one plane.
    found.sort_by(f64::total_cmp);
    if found.first().is_some_and(|f| *f < EXACT) {
        return digits;
    }
    if let Some(f) = found.get(found.len() / 4) {
        return *f;
    }
    // Faces of two triangles only: their four points are off by more than their own plane says.
    2.0 * beside.get(beside.len() / 2).copied().unwrap_or(0.0)
}

/// How far the four points of two triangles side by side are from one plane.
fn apart(mesh: &Mesh, t: usize, u: usize) -> Option<f64> {
    let (a, b) = (mesh.triangles[t], mesh.triangles[u]);
    let at = |v: u32| mesh.vertices[v as usize];
    let shared: Vec<u32> = a.into_iter().filter(|v| b.contains(v)).collect();
    let (c, d) = (a.into_iter().find(|v| !shared.contains(v))?, b.into_iter().find(|v| !shared.contains(v))?);
    let [p, q] = shared[..] else { return None };
    // Half of how far its two diagonals pass each other.
    let across = geom::unit(geom::cross(geom::sub(at(q), at(p)), geom::sub(at(d), at(c))))?;
    Some(0.5 * geom::dot(geom::sub(at(c), at(p)), across).abs())
}

/// `mesh` with its points on its surfaces, or `None` where they are already, or can't be told.
pub fn settled(mesh: &Mesh, tol: f64) -> Option<Mesh> {
    let error = error(mesh, tol);
    if !(EXACT..=ROUGH * tol).contains(&error) {
        return None;
    }
    // The flat faces first: they are found without a look at their triangles' own directions, which
    // say nothing where a triangle is as narrow as the error.
    let mut on: Vec<Vec<Surface>> = vec![Vec::new(); mesh.vertices.len()];
    for f in flats(mesh, error) {
        let ids: HashSet<u32> = f.triangles.iter().flat_map(|t| mesh.triangles[*t as usize]).collect();
        for v in ids {
            on[v as usize].push(Surface::Plane { point: f.point, normal: f.normal });
        }
    }
    let flat = moved(mesh, &on, error);
    // Then the round ones, with the flat ones exact.
    let mut rough = flat.moved(flat.vertices.clone());
    rough.off = BAND * error;
    let model = crate::faces::faces(&rough);
    let mut on: Vec<Vec<Surface>> = vec![Vec::new(); mesh.vertices.len()];
    let mut faces = tidy::tidy(&flat, &model, error);
    if error > COARSE {
        let planes: Vec<Surface> = faces.iter().filter(|f| matches!(f.surface, Surface::Plane { .. })).map(|f| f.surface.clone()).collect();
        faces.iter_mut().filter(|f| f.ideal).for_each(|f| f.leave_strays(&flat, &planes, error));
    }
    let near = |s: &Surface, v: usize| s.distance(flat.vertices[v]) <= tidy::LOOSE * error;
    let points_in = |ts: &[u32]| ts.iter().flat_map(|t| mesh.triangles[*t as usize]).map(|v| v as usize).collect::<HashSet<usize>>();
    let points_of = |f: &tidy::Tidy| points_in(&f.triangles);
    for f in faces.iter().filter(|f| f.ideal) {
        points_of(f).into_iter().filter(|v| near(&f.surface, *v)).for_each(|v| on[v].push(f.surface.clone()));
    }
    let rounds: Vec<Round> = faces.iter().filter(|f| f.ideal).flat_map(|f| {
        // Each arc of a wall by itself, as they lie on different sides of its axis (decision 556-p31.3).
        // A few triangles may be a scrap of the face beside it.
        let least = f.parts.iter().max().map_or(0, |n| n / 4);
        let ends = f.parts.iter().scan(0, |at, n| {
            *at += n;
            Some((*at - n, *at))
        });
        let arcs: Vec<(usize, usize)> = ends.filter(|(a, b)| b - a >= least).collect();
        arcs.into_iter().filter_map(|(a, b)| Round::of(&f.surface, points_in(&f.triangles[a..b]).into_iter().map(|v| flat.vertices[v]))).collect::<Vec<_>>()
    }).collect();
    // A narrow triangle on an edge can be read with the wrong one of its two faces: a point is also on
    // the faces of the points round it that it is as good as on, where it can be told apart.
    let mut more: Vec<(usize, Surface)> = Vec::new();
    for t in &mesh.triangles {
        let t = t.map(|v| v as usize);
        for v in t.into_iter().filter(|v| error > COARSE && !on[*v].is_empty()) {
            let p = flat.vertices[v];
            let beside = t.iter().filter(|u| **u != v).flat_map(|u| &on[*u]);
            let also = beside.filter(|s| !on[v].contains(s) && s.distance(p) <= error && on[v].iter().all(|o| told_apart(o, s, p)));
            more.extend(also.map(|s| (v, s.clone())));
        }
    }
    for (v, s) in more {
        if !on[v].contains(&s) {
            on[v].push(s);
        }
    }
    let mut from = flat.vertices.clone();
    for (p, on) in from.iter_mut().zip(&mut on).filter(|(_, on)| error > COARSE && on.len() > 1) {
        *p = own_side(*p, on, &rounds, error);
    }
    // A sliver's points are mostly on the faces round it.
    for _ in 0..2 {
        let mut more: Vec<(usize, Surface)> = Vec::new();
        for t in &mesh.triangles {
            let t = t.map(|v| v as usize);
            for v in t.into_iter().filter(|v| on[*v].is_empty()) {
                let beside = t.iter().flat_map(|u| &on[*u]).filter(|s| near(s, v));
                more.extend(beside.min_by(|a, b| a.distance(flat.vertices[v]).total_cmp(&b.distance(flat.vertices[v]))).map(|s| (v, s.clone())));
            }
        }
        for (v, s) in more {
            if !on[v].contains(&s) {
                on[v].push(s);
            }
        }
    }
    for f in faces.iter().filter(|f| !f.ideal) {
        points_of(f).into_iter().filter(|v| near(&f.surface, *v)).for_each(|v| if on[v].is_empty() { on[v].push(f.surface.clone()) });
    }
    let mut settled = moved(&flat.moved(from), &on, error);
    settled.was_off = error;
    Some(settled)
}

/// A round face that flat ones can run into: a point of its axis, the axis's direction, and which way
/// from it the face lies.
struct Round {
    surface: Surface,
    origin: V3,
    axis: V3,
    middle: V3,
    /// A torus's points lie out from the middle of its tube on average: away from the axis, and along it.
    lean: [f64; 2],
}

impl Round {
    fn of(surface: &Surface, points: impl Iterator<Item = V3>) -> Option<Round> {
        let (origin, axis) = match surface {
            Surface::Cylinder { origin, axis, .. } => (*origin, *axis),
            Surface::Cone { apex, axis, .. } => (*apex, *axis),
            Surface::Torus { centre, axis, .. } => (*centre, *axis),
            // A ball has no axis of its own: its middle is how its points lie from its centre.
            Surface::Sphere { centre, .. } => (*centre, [0.0; 3]),
            _ => return None,
        };
        let major = if let Surface::Torus { major, .. } = surface { *major } else { 0.0 };
        let (mut sum, mut lean, mut n) = ([0.0; 3], [0.0; 2], 0.0);
        for p in points {
            let out = across(p, origin, axis);
            sum = geom::add(sum, out);
            lean = [lean[0] + geom::norm(out) - major, lean[1] + geom::dot(geom::sub(p, origin), axis)];
            n += 1.0;
        }
        let n = f64::max(n, 1.0);
        Some(Round { surface: surface.clone(), origin, axis, middle: geom::scale(sum, 1.0 / n), lean: lean.map(|v| v / n) })
    }

    /// Where `s` touches this torus along a circle round its axis, a flat face across the axis or a
    /// cylinder about it, or this ball where it ends a cylinder of its radius: how far `p` is from that circle towards the round's own side, and the point
    /// of the circle nearest to it.
    fn touches(&self, s: &Surface, p: V3, error: f64) -> Option<(f64, V3)> {
        if let (Surface::Sphere { radius: ball, .. }, Surface::Cylinder { origin, axis, radius }) = (&self.surface, s) {
            let v = geom::sub(p, self.origin);
            let out = geom::unit(across(p, self.origin, *axis))?;
            let ends = (ball - radius).abs() <= error && geom::norm(across(self.origin, *origin, *axis)) <= error;
            return ends.then(|| (geom::dot(v, *axis) * geom::dot(self.middle, *axis).signum(), geom::add(self.origin, geom::scale(out, *radius))));
        }
        let Surface::Torus { major, minor, .. } = self.surface else { return None };
        let from = across(p, self.origin, self.axis);
        let (out, far) = (geom::unit(from)?, geom::norm(from));
        let high = geom::dot(geom::sub(p, self.origin), self.axis);
        let at = |far: f64, high: f64| geom::add(self.origin, geom::add(geom::scale(out, far), geom::scale(self.axis, high)));
        match s {
            Surface::Plane { point, normal } if geom::dot(*normal, self.axis).abs() > 1.0 - 1e-9 => {
                let level = geom::dot(geom::sub(*point, self.origin), self.axis);
                ((level.abs() - minor).abs() <= error).then(|| ((far - major) * self.lean[0].signum(), at(major, level)))
            }
            Surface::Cylinder { origin, axis, radius } if geom::dot(*axis, self.axis).abs() > 1.0 - 1e-9 && geom::norm(across(*origin, self.origin, self.axis)) <= error => {
                (((radius - major).abs() - minor).abs() <= error).then(|| (high * self.lean[1].signum(), at(*radius, 0.0)))
            }
            Surface::Cone { apex, axis, half_angle } if geom::dot(*axis, self.axis).abs() > 1.0 - 1e-9 && geom::norm(across(*apex, self.origin, self.axis)) <= error => {
                // In a section: the wall's line at the height of the tube's middle, and which way it goes.
                let tip = geom::dot(geom::sub(*apex, self.origin), self.axis);
                let (sin, cos) = half_angle.sin_cos();
                let wall = [-tip.signum() * sin, cos];
                let off = (major - tip.abs() * half_angle.tan()) * cos;
                let foot = [major - off * wall[1], off * wall[0]];
                let lean = self.lean[0] * wall[0] + self.lean[1] * wall[1];
                let side = (far - foot[0]) * wall[0] + (high - foot[1]) * wall[1];
                ((off.abs() - minor).abs() <= error).then(|| (side * lean.signum(), at(foot[0], foot[1])))
            }
            _ => None,
        }
    }
}

/// Whether a point near `p` on both faces can be told to be on one, the other or both: they cross
/// there, or a corner's fillet goes on as a straight one or runs into a flat ([`own_side`]).
fn told_apart(a: &Surface, b: &Surface, p: V3) -> bool {
    let crossing = a.normal(p).zip(b.normal(p)).is_some_and(|(n, m)| geom::dot(n, m).abs() < 0.97);
    let pair = |a: &Surface, b: &Surface| {
        matches!((a, b), (Surface::Plane { .. } | Surface::Cylinder { .. } | Surface::Cone { .. }, Surface::Torus { .. }) | (Surface::Cylinder { .. }, Surface::Sphere { .. }))
    };
    crossing || pair(a, b) || pair(b, a)
}

/// How `p` lies from the line through `origin` along `axis`, square to it.
fn across(p: V3, origin: V3, axis: V3) -> V3 {
    let v = geom::sub(p, origin);
    geom::sub(v, geom::scale(axis, geom::dot(v, axis)))
}

/// The point `p` near a round face and a flat one that runs into it smoothly is on the one whose side
/// of the line they share it lies on (decision 436-p7.2). The first few points of the round are as
/// near the flat face as the error, and which of the two is nearer says nothing. One on that line is
/// put there: from one face to the other and back, it would hardly get nearer to it.
fn own_side(p: V3, on: &mut Vec<Surface>, rounds: &[Round], error: f64) -> V3 {
    let near = 2.0 * BAND * error;
    let mut other: Vec<Surface> = Vec::new();
    let mut to = p;
    // Of a wall in several arcs, the one nearest the point.
    let nearer = |r: &Round| geom::norm(geom::sub(geom::add(r.origin, r.middle), p));
    let nearest = |r: &&Round| rounds.iter().all(|o| o.surface != r.surface || nearer(o) >= nearer(r));
    for r in rounds.iter().filter(|r| on.contains(&r.surface)).filter(nearest) {
        // The fillet round a corner goes on from the straight ones at the corner's middle.
        if matches!(r.surface, Surface::Torus { .. } | Surface::Sphere { .. }) {
            for s in on.iter() {
                if let Some((side, foot)) = r.touches(s, p, error) {
                    if side > near {
                        other.push(s.clone());
                    } else if side < -near {
                        other.push(r.surface.clone());
                    } else {
                        to = foot;
                    }
                    continue;
                }
                let (Surface::Cylinder { axis, .. }, Surface::Torus { .. }) = (s, &r.surface) else { continue };
                let way = geom::dot(r.middle, *axis);
                if geom::dot(*axis, r.axis).abs() > 1e-9 || way.abs() <= near {
                    continue;
                }
                let far = geom::dot(geom::sub(p, r.origin), *axis);
                let side = far * way.signum();
                if side > near {
                    other.push(s.clone());
                } else if side < -near {
                    other.push(r.surface.clone());
                } else {
                    to = geom::sub(p, geom::scale(*axis, far));
                }
            }
            continue;
        }
        for s in on.iter() {
            let Surface::Plane { normal, .. } = s else { continue };
            let out = geom::sub(*normal, geom::scale(r.axis, geom::dot(*normal, r.axis)));
            let Some(out) = geom::unit(out).filter(|_| geom::norm(out) > 1e-6) else { continue };
            let from = across(p, r.origin, r.axis);
            let far = geom::dot(from, out);
            // The round's point straight out from its axis towards the flat face: on it, where they touch.
            let foot = r.surface.project(geom::add(geom::sub(p, from), geom::scale(out, far)));
            let along = geom::cross(r.axis, out);
            let way = geom::dot(r.middle, along);
            if s.distance(foot) > error || way.abs() <= near {
                continue;
            }
            let side = geom::dot(from, along) * way.signum();
            if side > near {
                other.push(s.clone());
            } else if side < -near {
                other.push(r.surface.clone());
            } else {
                to = foot;
            }
        }
    }
    on.retain(|s| !other.contains(s));
    to
}

/// Each point of `mesh` moved onto the surfaces it is `on`: where they meet, as near as can be.
fn moved(mesh: &Mesh, on: &[Vec<Surface>], error: f64) -> Mesh {
    let meet = |p: V3, on: &[&Surface]| {
        let mut q = p;
        for _ in 0..200 {
            let from = q;
            for s in on {
                q = s.project(q);
            }
            if geom::norm(geom::sub(q, from)) < 1e-10 {
                break;
            }
        }
        q
    };
    let settle = |(p, on): (&V3, &Vec<Surface>)| {
        let mut on: Vec<&Surface> = on.iter().collect();
        while !on.is_empty() {
            let q = meet(*p, &on);
            if on.iter().all(|s| s.distance(q) <= MEET) && geom::norm(geom::sub(q, *p)) <= 2.0 * BAND * error {
                return q;
            }
            // They don't meet here. The first points of a round are nearly on the flat face it runs
            // into: the surface the point is furthest from isn't its own.
            let far = (0..on.len()).max_by(|a, b| on[*a].distance(*p).total_cmp(&on[*b].distance(*p))).unwrap_or(0);
            on.remove(far);
        }
        *p
    };
    mesh.moved(mesh.vertices.iter().zip(on).map(settle).collect())
}

fn points(mesh: &Mesh, triangles: &[u32]) -> Vec<V3> {
    let mut ids: Vec<u32> = triangles.iter().flat_map(|t| mesh.triangles[*t as usize]).collect();
    ids.sort_unstable();
    ids.dedup();
    ids.into_iter().map(|v| mesh.vertices[v as usize]).collect()
}

/// The flat piece round triangle `first`: those joined to it whose points are within the error of
/// its plane, which is fitted again as it grows.
fn grow(mesh: &Mesh, near: &[[Option<u32>; 3]], taken: &mut [bool], first: usize, error: f64) -> Option<Flat> {
    let (mut normal, _) = mesh.normal_area(first)?;
    let mut point = mesh.corners(first)?[0];
    let mut found: Vec<u32> = Vec::new();
    for _ in 0..3 {
        let mut seen: HashSet<u32> = HashSet::from([first as u32]);
        let mut stack = vec![first as u32];
        found.clear();
        while let Some(t) = stack.pop() {
            found.push(t);
            for u in near[t as usize].iter().flatten().copied() {
                if taken[u as usize] || !seen.insert(u) {
                    continue;
                }
                let Some(c) = mesh.corners(u as usize) else { continue };
                let off = c.iter().all(|p| geom::dot(geom::sub(*p, point), normal).abs() <= BAND * error);
                // Turned over, it is the other side of a thin wall.
                if off && mesh.normal_area(u as usize).is_none_or(|(n, a)| a < error * error || geom::dot(n, normal) > 0.0) {
                    stack.push(u);
                }
            }
        }
        let Some(Surface::Plane { point: p, normal: n }) = crate::fit3d::plane(&points(mesh, &found)) else { break };
        (point, normal) = (p, if geom::dot(n, normal) < 0.0 { geom::scale(n, -1.0) } else { n });
    }
    found.iter().for_each(|t| taken[*t as usize] = true);
    let area = found.iter().filter_map(|t| mesh.normal_area(*t as usize)).map(|n| n.1).sum();
    Some(Flat { triangles: found, area, point, normal, fitted: normal, alone: true })
}

/// The flat faces of a mesh whose points are off by `error`, largest first, square to each other and
/// to the axes where the error allows it.
fn flats(mesh: &Mesh, error: f64) -> Vec<Flat> {
    let mut by_area: Vec<(usize, f64)> = (0..mesh.triangles.len()).filter_map(|t| Some((t, mesh.normal_area(t)?.1))).collect();
    by_area.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let near = mesh.neighbours();
    let mut taken = vec![false; mesh.triangles.len()];
    let mut out: Vec<Flat> = Vec::new();
    let mut of = vec![usize::MAX; mesh.triangles.len()];
    for (t, _) in by_area {
        if taken[t] {
            continue;
        }
        if let Some(f) = grow(mesh, &near, &mut taken, t, error) {
            f.triangles.iter().for_each(|t| of[*t as usize] = out.len());
            out.push(f);
        }
    }
    // The facets of a round face are left to it.
    let cos = FACET_DEG.to_radians().cos();
    let mut flat = vec![true; out.len()];
    let mut alone = vec![error > COARSE; out.len()];
    for (t, others) in near.iter().enumerate() {
        for u in others.iter().flatten() {
            let (Some(a), Some(b)) = (out.get(of[t]), out.get(of[*u as usize])) else { continue };
            if of[t] != of[*u as usize] && geom::dot(a.normal, b.normal) > cos && b.area >= 0.5 * a.area {
                flat[of[t]] = false;
            }
            // A coarse round's facet lies at any angle and place, however near a typed one.
            if of[t] != of[*u as usize] && geom::dot(a.normal, b.normal) > cos && b.area >= 0.2 * a.area {
                alone[of[t]] = false;
            }
        }
    }
    out.iter_mut().zip(alone).for_each(|(f, alone)| f.alone = alone);
    let mut out: Vec<Flat> = out.into_iter().zip(flat).filter(|(_, flat)| *flat).map(|(f, _)| f).collect();
    out.sort_by(|a, b| b.area.total_cmp(&a.area));
    let mut known: Vec<V3> = vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for f in &mut out {
        let points = points(mesh, &f.triangles);
        let reach = points.iter().map(|p| geom::norm(geom::sub(*p, f.point))).fold(0.0, f64::max).max(1e-9);
        // What the error can turn a face of this size by.
        let turn = 2.0 * error / reach;
        let mut n = f.normal;
        if let Some(k) = known.iter().find(|k| geom::norm(geom::cross(**k, n)) <= turn) {
            n = geom::scale(*k, geom::dot(*k, n).signum());
        } else {
            n = squared(n, &known, turn);
            n = leaning(n, turn).filter(|_| f.alone).unwrap_or(n);
            // A round's facet lies at any angle: no other face is square to it (decision 556-p16.2).
            if f.alone || error <= COARSE {
                known.push(n);
            }
        }
        f.normal = n;
    }
    // Then where they are: those square to an axis first, which the leaning ones are drawn from.
    out.sort_by_key(|f| !f.normal.iter().any(|v| v.abs() > 1.0 - 1e-9));
    let mut placed: Vec<(V3, f64)> = Vec::new();
    // Still through their points.
    let middle = |f: &Flat| level_through(points(mesh, &f.triangles).iter().map(|p| geom::dot(geom::sub(*p, f.point), f.normal)).collect(), error).map(|m| geom::dot(f.point, f.normal) + m);
    let means: Vec<Option<f64>> = out.iter().map(middle).collect();
    let walls: Vec<(V3, f64)> = out.iter().zip(&means).filter(|(f, _)| f.alone).filter_map(|(f, m)| Some((f.normal, (*m)?))).collect();
    for (f, mean) in out.iter_mut().zip(means) {
        let n = f.normal;
        if let Some(mean) = mean {
            let at = level_of(n, mean, error, if f.alone { &placed } else { &[] }, if f.alone { turned(n, mean, error, &walls) } else { None });
            f.point = geom::add(f.point, geom::scale(n, at - geom::dot(f.point, n)));
            placed.push((n, at));
        } else {
            f.normal = f.fitted;
        }
    }
    out.sort_by(|a, b| b.area.total_cmp(&a.area));
    out
}

/// `n` square to the first two of the `known` directions that it is square to but for `turn`. The
/// second leaves it square to the first (decision 556-p16.2).
fn squared(fitted: V3, known: &[V3], turn: f64) -> V3 {
    let (mut n, mut first) = (fitted, None::<V3>);
    for k in known.iter().filter(|k| geom::dot(**k, fitted).abs() <= turn) {
        let Some(k) = first.map_or(Some(*k), |f| {
            let beside = geom::sub(*k, geom::scale(f, geom::dot(*k, f)));
            geom::unit(beside).filter(|_| geom::norm(beside) > 1e-6)
        }) else {
            continue;
        };
        let off = geom::dot(k, n);
        if off.abs() > turn {
            continue;
        }
        n = geom::unit(geom::sub(n, geom::scale(k, off))).unwrap_or(n);
        if first.is_some() {
            break;
        }
        first = Some(k);
    }
    n
}

/// `n` square to one axis and leaning from another by a whole or half angle in degrees, where it is
/// that but for `turn`: a drafted wall or a chamfer (decision 436-p7.1).
fn leaning(n: V3, turn: f64) -> Option<V3> {
    let square = (0..3).find(|k| n[*k].abs() < 1e-9)?;
    let (i, j) = ((square + 1) % 3, (square + 2) % 3);
    let degrees = n[j].atan2(n[i]).to_degrees();
    let typed = tidy::typed_angle(degrees, turn)?.to_radians();
    let mut out = [0.0; 3];
    (out[i], out[j]) = (typed.cos(), typed.sin());
    Some(out)
}

/// The middle of a flat face's points at these `levels` across it, where one plane goes through them all
/// but for the error. On a coarse STL a few may be a round's that runs into the face: they say nothing
/// of it (decision 556-p23.1).
fn level_through(mut levels: Vec<f64>, error: f64) -> Option<f64> {
    levels.sort_by(f64::total_cmp);
    let few = if error > COARSE { levels.len() / STRAYS } else { 0 };
    let own = &levels[few..levels.len() - few];
    let (lo, hi) = (own.first()?, own.last()?);
    (hi - lo <= 2.0 * BAND * error).then(|| own.iter().sum::<f64>() / own.len() as f64)
}

/// The level of a wall across `n` that is one of three or more turned about an axis through the origin,
/// all as far from it: a round distance, with its step (decision 556-p31.1).
fn turned(n: V3, level: f64, error: f64, walls: &[(V3, f64)]) -> Option<(f64, f64)> {
    let up = (0..3).find(|k| n[*k].abs() < 1e-9)?;
    let alike: Vec<&(V3, f64)> = walls.iter().filter(|(m, at)| m[up].abs() < 1e-9 && (at.abs() - level.abs()).abs() <= 2.0 * error).collect();
    let mut ways: Vec<V3> = Vec::new();
    for (m, _) in &alike {
        if ways.iter().all(|w| geom::norm(geom::cross(*w, *m)) > 1e-3) {
            ways.push(*m);
        }
    }
    let far = alike.iter().map(|(_, at)| at.abs()).sum::<f64>() / alike.len() as f64;
    (ways.len() >= 3).then(|| tidy::round(far, error)).flatten().map(|(step, at)| (step, at * level.signum()))
}

/// The level of a plane across `n`, a round number where a drawing would have one: square to an axis,
/// or as steep to each axis it leans to (a chamfer), where it is round along the axes.
///
/// A drafted wall is where its outline is a round number on one of the flat faces `placed` before it,
/// or a wall's thickness from one (decision 436-p7.1).
fn level_of(n: V3, level: f64, error: f64, placed: &[(V3, f64)], turned: Option<(f64, f64)>) -> f64 {
    let lean = n.iter().fold(0.0, |a: f64, v| a.max(v.abs()));
    if n.iter().all(|v| v.abs() < 1e-9 || (v.abs() - lean).abs() < 1e-9) {
        return tidy::typed(level / lean, error) * lean;
    }
    let mut best = turned;
    for (m, at) in placed {
        let along = geom::dot(n, *m);
        let found = if along.abs() > 1.0 - 1e-9 {
            tidy::round(level - along * at, error).map(|(step, t)| (step, t + along * at))
        } else if along.abs() > 1e-9 && m.iter().any(|v| v.abs() > 1.0 - 1e-9) {
            let out = (1.0 - along * along).sqrt();
            tidy::round((level - along * at) / out, error).map(|(step, t)| (step, t * out + along * at))
        } else {
            None
        };
        // The coarsest step, and of two as coarse the nearer.
        let better = |f: &(f64, f64)| best.is_none_or(|b| f.0 > b.0 || f.0 == b.0 && (f.1 - level).abs() < (b.1 - level).abs());
        if let Some(f) = found.filter(better) {
            best = Some(f);
        }
    }
    best.map_or(level, |b| b.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A block with a round post on it, in facets of 5 degrees.
    fn post() -> Mesh {
        const N: u32 = 72;
        let ring = |r: f64, z: f64| (0..N).map(move |k| {
            let (s, c) = (f64::from(k) * std::f64::consts::TAU / f64::from(N)).sin_cos();
            [20.0 + r * c, 15.0 + r * s, z]
        });
        let mut vertices: Vec<V3> = [ring(12.0, 0.0), ring(12.0, 8.0), ring(5.0, 8.0), ring(5.0, 30.0)].into_iter().flatten().collect();
        vertices.extend([[20.0, 15.0, 0.0], [20.0, 15.0, 30.0]]);
        let mut triangles = Vec::new();
        for a in 0..N {
            let b = (a + 1) % N;
            for row in 0..3 {
                let (p, q, r, s) = (row * N + a, row * N + b, (row + 1) * N + a, (row + 1) * N + b);
                triangles.extend([[p, q, s], [p, s, r]]);
            }
            triangles.extend([[b, a, 4 * N], [3 * N + a, 3 * N + b, 4 * N + 1]]);
        }
        Mesh::default().moved(vertices).with(triangles)
    }

    fn rough(mesh: &Mesh, by: impl Fn(usize, f64) -> f64) -> Mesh {
        mesh.moved(mesh.vertices.iter().enumerate().map(|(i, p)| [0, 1, 2].map(|k| by(3 * i + k, p[k]))).collect())
    }

    #[test]
    fn a_few_stray_points_dont_undo_a_flat_face() {
        let mut levels: Vec<f64> = (0..100).map(|i| 0.004 * f64::from(i % 3 - 1)).collect();
        levels[7] = 0.03;
        let middle = level_through(levels.clone(), 0.005).expect("a flat face");
        assert!(middle.abs() < 1e-3, "{middle}");
        // A fine STL's points are all its own, and many that are off are another face's.
        assert_eq!(level_through(levels.iter().map(|v| 0.1 * v).collect(), 0.0005), None);
        levels[10..20].fill(0.03);
        assert_eq!(level_through(levels, 0.005), None);
    }

    #[test]
    fn an_exact_mesh_is_left_alone() {
        assert!(settled(&rough(&post(), |_, v| f64::from(v as f32)), 0.05).is_none());
    }

    #[test]
    fn the_points_of_a_rough_mesh_go_back_to_its_faces() {
        // Two decimals, and up to 0.005 mm either way.
        let two = |_: usize, v: f64| (v * 100.0).round() / 100.0;
        // Irregular: with an even sequence the four points of a facet move alike and stay in one plane.
        let shaken = |i: usize, v: f64| v + 0.01 * (((i as f64 * 12.9898).sin() * 43_758.545_3).rem_euclid(1.0) - 0.5);
        for mesh in [rough(&post(), two), rough(&post(), shaken)] {
            let found = error(&mesh, 0.05);
            assert!((0.002..0.0125).contains(&found), "{found}");
            let done = settled(&mesh, 0.05).expect("it is rough");
            // Copies in it may differ by more, also once it is read in another frame.
            assert!(done.moved(done.vertices.clone()).alike() > 0.01 && mesh.alike() == 1e-3);
            for (p, q) in post().vertices.iter().zip(&done.vertices).take(288) {
                let r = (q[0] - 20.0).hypot(q[1] - 15.0);
                let own = (p[0] - 20.0).hypot(p[1] - 15.0).round();
                assert!((r - own).abs() < 1e-4 && (q[2] - p[2]).abs() < 1e-4, "{p:?} went to {q:?}");
            }
        }
    }

    #[test]
    fn a_chamfer_keeps_its_size() {
        // Two mm off a corner at (40, 20): x + z is 58, so its level along the normal isn't round.
        let half = 0.5_f64.sqrt();
        for off in [0.0, 0.003, -0.003] {
            assert!((level_of([half, 0.0, half], 58.0 * half + off, 0.005, &[], None) - 58.0 * half).abs() < 1e-12);
        }
        let n = geom::unit([1.0, 0.0, 3.0]).unwrap();
        assert_eq!(level_of(n, 12.3457, 0.005, &[], None), 12.3457);
    }

    #[test]
    fn a_mesh_rougher_than_the_tolerance_allows_is_left_alone() {
        assert!(settled(&rough(&post(), |_, v| (v * 10.0).round() / 10.0), 0.05).is_none());
    }

    #[test]
    fn a_drafted_wall_is_where_its_outline_is_a_round_number() {
        let (sin, cos) = 2f64.to_radians().sin_cos();
        // 30 out from the middle at the floor, and another one 2 inside it.
        let n = [cos, 0.0, -sin];
        let floor = ([0.0, 0.0, 1.0], 0.0);
        let out = level_of(n, 30.0 * cos + 0.0012, 0.005, &[floor], None);
        assert!((out - 30.0 * cos).abs() < 1e-12);
        assert!((level_of(n, out - 2.001, 0.005, &[floor, (n, out)], None) - (out - 2.0)).abs() < 1e-12);
    }

    #[test]
    fn walls_turned_about_an_axis_are_a_round_distance_from_it_together() {
        let wall = |degrees: f64, at: f64| ([degrees.to_radians().cos(), degrees.to_radians().sin(), 0.0], at);
        // Six sides of three slots 16 mm wide, each a little off.
        let slots = [wall(20.0, 8.004), wall(200.0, 7.997), wall(140.0, -8.003), wall(320.0, 8.006), wall(260.0, 7.999), wall(80.0, 7.998)];
        for (n, at) in slots {
            assert_eq!(turned(n, at, 0.005, &slots), Some((1.0, 8.0 * at.signum())));
        }
        // One wall by itself can be near a round number by chance, and so can two.
        assert_eq!(turned(slots[0].0, 8.0, 0.005, &slots[..2]), None);
        // Three as far as each other, but at no round number.
        let odd = [wall(20.0, 8.039), wall(140.0, 8.037), wall(260.0, 8.038)];
        assert_eq!(turned(odd[0].0, odd[0].1, 0.005, &odd), None);
    }

    #[test]
    fn a_point_near_a_rounds_edge_is_on_its_own_side_of_it() {
        // A corner of radius 5 about (0, 0), from the flat face at x = 5 to the one at y = 5.
        let round = Surface::Cylinder { origin: [0.0; 3], axis: [0.0, 0.0, 1.0], radius: 5.0 };
        let flat = Surface::Plane { point: [5.0, 0.0, 0.0], normal: [1.0, 0.0, 0.0] };
        let end = Surface::Plane { point: [0.0; 3], normal: [0.0, 0.0, 1.0] };
        let rounds = [Round::of(&round, [[5.0, 0.0, 0.0], [0.0, 5.0, 0.0]].into_iter()).expect("a round")];
        let on = |p: V3| {
            let mut on = vec![round.clone(), flat.clone(), end.clone()];
            let to = own_side(p, &mut on, &rounds, 0.005);
            (on, to)
        };
        assert_eq!(on([4.99, 0.2, 0.0]).0, [round.clone(), end.clone()]);
        assert_eq!(on([5.0, -0.2, 0.0]).0, [flat.clone(), end.clone()]);
        let (both, to) = on([5.004, 0.003, 0.0]);
        assert_eq!((both.len(), to), (3, [5.0, 0.0, 0.0]));
    }

    #[test]
    fn a_point_near_a_turned_rounds_edge_is_on_its_own_side_of_it() {
        // A puck of radius 20 rounded by 3: the round touches the top at 17 and the wall at 12.
        let round = Surface::Torus { centre: [0.0, 0.0, 12.0], axis: [0.0, 0.0, 1.0], major: 17.0, minor: 3.0 };
        let top = Surface::Plane { point: [0.0, 0.0, 15.0], normal: [0.0, 0.0, 1.0] };
        let wall = Surface::Cylinder { origin: [0.0; 3], axis: [0.0, 0.0, 1.0], radius: 20.0 };
        let middle = std::f64::consts::FRAC_1_SQRT_2 * 3.0;
        let rounds = [Round::of(&round, [[17.0 + middle, 0.0, 12.0 + middle], [-17.0 - middle, 0.0, 12.0 + middle]].into_iter()).expect("a round")];
        let on = |p: V3, flat: &Surface| {
            let mut on = vec![round.clone(), flat.clone()];
            let to = own_side(p, &mut on, &rounds, 0.005);
            (on, to)
        };
        assert_eq!(on([17.25, 0.0, 15.0], &top).0, std::slice::from_ref(&round));
        assert_eq!(on([0.0, 16.8, 15.0], &top).0, std::slice::from_ref(&top));
        assert_eq!(on([20.0, 0.0, 12.2], &wall).0, std::slice::from_ref(&round));
        assert_eq!(on([20.0, 0.0, 11.8], &wall).0, std::slice::from_ref(&wall));
        let (both, to) = on([17.004, 0.0, 15.0], &top);
        assert_eq!(both.len(), 2);
        assert!(geom::norm(geom::sub(to, [17.0, 0.0, 15.0])) < 1e-9, "{to:?}");
        assert!(told_apart(&top, &round, [17.25, 0.0, 15.0]));
    }

    #[test]
    fn a_point_near_a_fillets_edge_on_a_cone_is_on_its_own_side_of_it() {
        // A cup's wall, 22 mm out at its foot and 30 at 58 mm up, and the 1.5 mm fillet under its rim.
        let angle = (8.0_f64 / 58.0).atan();
        let (sin, cos) = angle.sin_cos();
        let wall = Surface::Cone { apex: [0.0, -159.5, 0.0], axis: [0.0, 1.0, 0.0], half_angle: angle };
        let major = 216.0 * angle.tan() + 1.5 / cos;
        let round = Surface::Torus { centre: [0.0, 56.5, 0.0], axis: [0.0, 1.0, 0.0], major, minor: 1.5 };
        let touch = [major - 1.5 * cos, 56.5 + 1.5 * sin];
        let rounds = [Round::of(&round, [[major - 1.0, 57.6, 0.0], [1.0 - major, 57.6, 0.0]].into_iter()).expect("a round")];
        // `up` mm along the wall from where they touch.
        let on = |up: f64| {
            let (mut on, p) = (vec![wall.clone(), round.clone()], [touch[0] + up * sin, touch[1] + up * cos, 0.0]);
            let to = own_side(p, &mut on, &rounds, 0.005);
            (on, to)
        };
        assert_eq!(on(0.3).0, std::slice::from_ref(&round));
        assert_eq!(on(-0.3).0, std::slice::from_ref(&wall));
        let (both, to) = on(0.004);
        assert_eq!(both.len(), 2);
        assert!(geom::norm(geom::sub(to, [touch[0], touch[1], 0.0])) < 1e-9, "{to:?}");
        assert!(told_apart(&wall, &round, [touch[0], touch[1], 0.0]));
    }

    #[test]
    fn of_a_wall_in_two_arcs_the_nearer_one_tells_the_side() {
        // Two lugs across from each other on one wall of radius 25.8, each from a flat's middle to +z.
        let wall = Surface::Cylinder { origin: [0.0; 3], axis: [0.0, 1.0, 0.0], radius: 25.8 };
        let flat = Surface::Plane { point: [25.8, 0.0, 0.0], normal: [1.0, 0.0, 0.0] };
        let arc = |x: f64| Round::of(&wall, (0..=10).map(move |i| (0.02 * f64::from(i)).sin_cos()).map(|(s, c)| [x * 25.8 * c, 0.0, x * 25.8 * s])).expect("a round");
        let rounds = [arc(-1.0), arc(1.0)];
        let on = |z: f64| {
            let mut on = vec![flat.clone(), wall.clone()];
            own_side([25.799, 0.0, z], &mut on, &rounds, 0.005);
            on
        };
        assert_eq!(on(0.5), std::slice::from_ref(&wall));
        assert_eq!(on(-0.5), std::slice::from_ref(&flat));
    }

    #[test]
    fn a_face_stays_square_to_its_first_direction() {
        // A lug's end, square to Y but for the error, and nearly square to a leaning face too.
        let (up, leaning) = ([0.0, 1.0, 0.0], geom::unit([0.96, 0.1, 0.26]).unwrap());
        let n = geom::unit([-0.2588, 0.002, 0.9659]).unwrap();
        let to = squared(n, &[up, leaning], 0.01);
        assert!(to[1].abs() < 1e-12 && geom::dot(to, leaning).abs() < 1e-12, "{to:?}");
    }

    #[test]
    fn a_point_near_a_balls_edge_is_on_its_own_side_of_it() {
        // A pin of radius 5 that ends in half a ball from y = 45.
        let ball = Surface::Sphere { centre: [0.0, 45.0, 0.0], radius: 5.0 };
        let wall = Surface::Cylinder { origin: [0.0; 3], axis: [0.0, 1.0, 0.0], radius: 5.0 };
        let rounds = [Round::of(&ball, [[3.0, 49.0, 0.0], [-3.0, 49.0, 0.0]].into_iter()).expect("a round")];
        let on = |p: V3| {
            let mut on = vec![ball.clone(), wall.clone()];
            let to = own_side(p, &mut on, &rounds, 0.005);
            (on, to)
        };
        assert_eq!(on([4.985, 45.39, 0.0]).0, std::slice::from_ref(&ball));
        assert_eq!(on([0.0, 44.8, 5.0]).0, std::slice::from_ref(&wall));
        assert_eq!(on([5.004, 45.01, 0.0]), (vec![ball.clone(), wall.clone()], [5.0, 45.0, 0.0]));
        assert!(told_apart(&wall, &ball, [4.985, 45.39, 0.0]));
    }
}
