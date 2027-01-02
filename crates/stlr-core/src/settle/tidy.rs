//! The faces found on a rough mesh, as a designer has them: square to each other, about the same
//! axes and of round sizes, where the mesh's error allows it.

use super::points;
use crate::faces::FaceModel;
use crate::geom::{self, V3};
use crate::mesh::Mesh;
use crate::surface::Surface;

/// How many times the error a point may be off a tidied surface: a fit goes through the middle of
/// its points, and a round number a little beside it.
pub(super) const LOOSE: f64 = 4.0;

/// A cone of less than this half angle (radians) may be a cylinder that was fitted so.
const SLIGHT: f64 = 5e-3;

/// A flat face that leans from an edge by less than this (radians) goes along it: one that has more
/// stray points than it may keeps the direction of its own fit.
const SQUARE: f64 = 5e-4;

/// One point in this many of a face may be another face's.
const STRAY: usize = 25;

/// An arc ends at a height that this many of its points share, with at most one in so many beyond it.
const SHARED: usize = 5;
const FEW_BEYOND: usize = 8;

/// A cylinder of fewer triangles than this has to have a radius on a quarter of a millimetre.
const FEW: usize = 40;

/// `v` on the coarsest step that it is on already but for the error.
pub(super) fn typed(v: f64, error: f64) -> f64 {
    // The fit of many points is better than one point: the finest step takes a smaller part of it.
    let steps = [(1.0, 2.5), (0.5, 2.5), (0.25, 1.5), (0.1, 1.5), (0.05, 1.0), (0.01, 0.5)];
    let on = |(step, share): (f64, f64)| Some((v / step).round() * step).filter(|t| (t - v).abs() <= share * error);
    steps.into_iter().find_map(on).unwrap_or(v)
}

/// `v`, the middle of many points, on the coarsest step a drawing has that it is as good as on, with
/// that step.
pub(super) fn round(v: f64, error: f64) -> Option<(f64, f64)> {
    let steps = [(1.0, 1.0), (0.5, 1.0), (0.25, 0.7), (0.1, 0.5)];
    steps.into_iter().map(|(step, share)| (step, share, (v / step).round() * step)).find(|(_, share, t)| (t - v).abs() <= share * error).map(|(step, _, t)| (step, t))
}

/// `degrees` as a designer types an angle, where it is that but for `turn` (radians).
pub(super) fn typed_angle(degrees: f64, turn: f64) -> Option<f64> {
    [5.0, 1.0, 0.5].into_iter().map(|s| (degrees / s).round() * s).find(|t| (t - degrees).abs().to_radians() <= turn)
}

/// The part of `v` square to `d`.
fn across(v: V3, d: V3) -> V3 {
    geom::sub(v, geom::scale(d, geom::dot(v, d)))
}

/// Whether `points` are on `s` but for the error. A face found on a rough mesh has a few points of
/// the faces beside it.
fn on(s: &Surface, points: &[V3], error: f64) -> bool {
    let off = points.iter().filter(|p| s.distance(**p) > LOOSE * error).count();
    off * STRAY <= points.len()
}

/// A face of a rough mesh.
pub(super) struct Tidy {
    pub surface: Surface,
    pub triangles: Vec<u32>,
    /// How many of them each face found has: a wall can be in several arcs.
    pub parts: Vec<usize>,
    /// Square to the others or about a known axis. A few triangles can lie on many surfaces, so one
    /// that isn't says little.
    pub ideal: bool,
}

impl Tidy {
    /// Takes away the few triangles of a cylinder's arcs that reach past an arc's end, along a flat face
    /// that runs into it. Many points of an arc are at the height where it really ends (decision
    /// 556-p32.1).
    pub fn leave_strays(&mut self, mesh: &Mesh, planes: &[Surface], error: f64) {
        let Surface::Cylinder { origin, axis, .. } = self.surface else { return };
        let high = |v: u32| geom::dot(geom::sub(mesh.vertices[v as usize], origin), axis);
        // The flat faces along the axis, which alone can run into it.
        let beside: Vec<&Surface> = planes.iter().filter(|s| matches!(s, Surface::Plane { normal, .. } if geom::dot(*normal, axis).abs() < SQUARE)).collect();
        let flat = |t: &[u32; 3]| beside.iter().any(|s| t.iter().all(|v| s.distance(mesh.vertices[*v as usize]) <= 2.0 * error));
        let (mut kept, mut parts, mut from) = (Vec::new(), Vec::new(), 0);
        for n in &self.parts {
            let part = &self.triangles[from..from + n];
            from += n;
            let mut ids: Vec<u32> = part.iter().flat_map(|t| mesh.triangles[*t as usize]).collect();
            ids.sort_unstable();
            ids.dedup();
            let mut at: Vec<f64> = ids.into_iter().map(high).collect();
            at.sort_by(f64::total_cmp);
            // The outermost height that enough points share, with few beyond it.
            let end = |at: &[f64]| at.iter().take(at.len() / FEW_BEYOND + 1).copied().find(|h| at.iter().filter(|o| (**o - h).abs() <= 2.0 * error).count() >= SHARED);
            let down: Vec<f64> = at.iter().rev().map(|h| -h).collect();
            let (lo, hi) = (end(&at).unwrap_or(f64::NEG_INFINITY), end(&down).map_or(f64::INFINITY, |h| -h));
            let inside = |t: &[u32; 3]| t.iter().all(|v| (lo - 2.0 * error..=hi + 2.0 * error).contains(&high(*v)));
            let own = part.iter().copied().filter(|t| inside(&mesh.triangles[*t as usize]) || !flat(&mesh.triangles[*t as usize]));
            let before = kept.len();
            kept.extend(own);
            parts.push(kept.len() - before);
        }
        (self.triangles, self.parts) = (kept, parts);
    }
}

/// `model`'s faces, the largest first. A sliver that lies on a larger face's surface is part of it.
pub(super) fn tidy(mesh: &Mesh, model: &FaceModel, error: f64) -> Vec<Tidy> {
    let mut order: Vec<&crate::faces::Face> = model.faces.iter().filter(|f| f.surface.is_some()).collect();
    order.sort_by(|a, b| b.area.total_cmp(&a.area));
    let mut known = Known { directions: vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], axes: Vec::new(), planes: Vec::new(), rounds: Vec::new(), error };
    order.iter().filter_map(|f| if let Some(Surface::Plane { normal, .. }) = f.surface { Some(normal) } else { None }).for_each(|n| known.direction(n));
    let mut out: Vec<Tidy> = Vec::new();
    known.planes = order.iter().filter_map(|f| if let Some(Surface::Plane { point, normal }) = f.surface { Some((point, normal)) } else { None }).collect();
    for f in order {
        let (Some(s), points) = (&f.surface, points(mesh, &f.triangles)) else { continue };
        if let Some(t) = out.iter_mut().find(|t| t.ideal && on(&t.surface, &points, error)) {
            t.triangles.extend(&f.triangles);
            t.parts.push(f.triangles.len());
            continue;
        }
        let ideal = known.ideal(s, &points);
        // Beside an axis known already, it is rather about that one (decision 556-p31.4).
        let beside = |s: &Surface| matches!(s, Surface::Cylinder { origin, axis, .. } if known.axes.iter().all(|(o, k)| geom::norm(geom::cross(*k, *axis)) > 1e-9 || geom::norm(geom::cross(geom::sub(*o, *origin), *axis)) > 1e-9));
        let ideal = if ideal.as_ref().is_some_and(beside) { known.about(s, &points, 10.0).or(ideal) } else { ideal };
        // A few triangles can lie on nearly any cylinder: its radius says whether it is one.
        let ideal = ideal.filter(|s| f.triangles.len() >= FEW || !matches!(s, Surface::Cylinder { radius, .. } if (radius * 4.0).fract() != 0.0));
        let ideal = ideal.or_else(|| known.about(s, &points, 4.0)).or_else(|| known.coned(s, &points));
        let (s, ideal) = (ideal.as_ref().unwrap_or(s).clone(), ideal.is_some() || matches!(s, Surface::Plane { .. }));
        if let Surface::Cylinder { origin, axis, radius } = s
            && ideal
        {
            known.direction(axis);
            known.rounds.push((origin, axis, radius));
            known.axes.push((origin, axis));
        }
        if let Surface::Cone { apex, axis, .. } = s
            && ideal
        {
            known.axes.push((apex, axis));
        }
        out.push(Tidy { surface: s, triangles: f.triangles.clone(), parts: vec![f.triangles.len()], ideal });
    }
    // A face that nothing was fitted to, as a few of its triangles are another's.
    for f in model.faces.iter().filter(|f| f.surface.is_none() && f.triangles.len() >= FEW) {
        if let Some(ring) = known.ring(&points(mesh, &f.triangles)) {
            out.push(Tidy { surface: ring, triangles: f.triangles.clone(), parts: vec![f.triangles.len()], ideal: true });
        }
    }
    // All the pieces of a cone together say best how it narrows (decision 556-p29.2).
    for t in out.iter_mut().filter(|t| t.ideal && t.parts.len() > 1) {
        if let Surface::Cone { .. } = t.surface
            && let Some(cone) = known.coned(&t.surface, &points(mesh, &t.triangles))
        {
            t.surface = cone;
        }
    }
    // And a fillet that touches one is as far from it as its radius.
    let cones: Vec<Surface> = out.iter().filter(|t| t.ideal && matches!(t.surface, Surface::Cone { .. })).map(|t| t.surface.clone()).collect();
    for t in out.iter_mut().filter(|t| t.ideal) {
        if let Some(ring) = cones.iter().find_map(|c| on_cone(&t.surface, c, error)) {
            t.surface = ring;
        }
    }
    out
}

/// `ring`, a fillet about a cone's axis that touches the cone but for the error, moved out or in
/// until it does (decision 556-p29.3).
fn on_cone(ring: &Surface, cone: &Surface, error: f64) -> Option<Surface> {
    let (Surface::Torus { centre, axis, major, minor }, Surface::Cone { apex, axis: along, half_angle }) = (ring, cone) else { return None };
    let v = geom::sub(*centre, *apex);
    if geom::dot(*axis, *along).abs() < 1.0 - 1e-9 || geom::norm(across(v, *axis)) > 1e-9 {
        return None;
    }
    let wall = geom::norm(v) * half_angle.tan();
    let out = [-1.0, 1.0].map(|k| wall + k * minor / half_angle.cos()).into_iter().min_by(|a, b| (a - major).abs().total_cmp(&(b - major).abs()))?;
    ((out - major).abs() <= LOOSE * error).then_some(Surface::Torus { centre: *centre, axis: *axis, major: out, minor: *minor })
}

/// The directions and axes of the faces before.
struct Known {
    directions: Vec<V3>,
    axes: Vec<(V3, V3)>,
    /// The flat faces, by a point and the normal.
    planes: Vec<(V3, V3)>,
    /// The cylinders, by their axis and radius.
    rounds: Vec<(V3, V3, f64)>,
    error: f64,
}

impl Known {
    fn direction(&mut self, d: V3) {
        if self.directions.iter().all(|k| geom::dot(*k, d).abs() < 1.0 - 1e-12) {
            self.directions.push(d);
        }
    }

    /// `s` tidied, where its points stay on it.
    fn ideal(&self, s: &Surface, points: &[V3]) -> Option<Surface> {
        let fits = |t: &Surface| on(t, points, self.error);
        match s {
            Surface::Plane { .. } => None,
            Surface::Cylinder { origin, axis, radius } => self.along(*axis, points).or_else(|| self.edge(*origin, *axis, *radius, points)).and_then(|d| self.cylinder(d, points)),
            // A part of a cylinder fitted as a cone that hardly narrows: how far it leans and how it
            // narrows make up for each other, so its axis says less (decision 556-p24.1).
            Surface::Cone { axis, half_angle, .. } if *half_angle < SLIGHT && self.along(*axis, points).is_none() => self.leaning(*axis, points, 5.0).and_then(|d| self.cylinder(d, points)),
            Surface::Cone { apex, axis, half_angle } => self.along(*axis, points).and_then(|d| self.cylinder(d, points).filter(fits).or_else(|| self.cone(*apex, d, *half_angle, points))),
            Surface::Sphere { centre, radius } => Some(Surface::Sphere { centre: centre.map(|v| typed(v, self.error)), radius: typed(*radius, self.error) }),
            Surface::Torus { centre, axis, major, minor } => self.leaning(*axis, points, 5.0).and_then(|d| self.rolled(d, points)).or_else(|| self.along(*axis, points).map(|d| {
                if let Some(c) = self.cylinder(d, points).filter(fits) {
                    return c;
                }
                let level = typed(geom::dot(*centre, d), self.error);
                let on = self.axis(*centre, d);
                let centre = geom::add(on, geom::scale(d, level - geom::dot(on, d)));
                // A round that touches a flat face across its axis is as far from it as its radius, which a
                // fit gets wrong: the flat took its first points (decision 556-p15.1).
                let touched = self.planes.iter().filter(|(_, n)| geom::dot(*n, d).abs() > 1.0 - 1e-9).map(|(p, _)| geom::dot(geom::sub(*p, centre), d).abs());
                let touched = touched.filter(|m| (m - minor).abs() <= LOOSE * self.error).min_by(|a, b| (a - minor).abs().total_cmp(&(b - minor).abs()));
                let minor = typed(touched.unwrap_or(*minor), self.error);
                // Round the corner from a fillet of the same radius, its middle is as far out as the
                // fillet's.
                let from = self.rounds.iter().filter(|(o, k, r)| *r == minor && geom::dot(*k, d).abs() < 1e-9 && (geom::dot(geom::sub(*o, centre), d)).abs() < 1e-9).map(|(o, k, _)| {
                    let v = geom::sub(centre, *o);
                    geom::norm(geom::sub(v, geom::scale(*k, geom::dot(v, *k))))
                });
                let beside = from.filter(|m| (m - major).abs() <= LOOSE * self.error).min_by(|a, b| (a - major).abs().total_cmp(&(b - major).abs()));
                Surface::Torus { centre, axis: d, major: beside.unwrap_or_else(|| typed(*major, self.error)), minor }
            })),
        }
        .filter(fits)
    }

    /// The known direction that `axis` is, but for what the error can turn it by.
    fn along(&self, axis: V3, points: &[V3]) -> Option<V3> {
        self.leaning(axis, points, 1.0)
    }

    /// The direction of the edge that a fillet about `axis` rounds: where the two flat faces that it
    /// touches meet. No face need point that way (decision 556-p25.1).
    fn edge(&self, origin: V3, axis: V3, r: f64, points: &[V3]) -> Option<V3> {
        let turn = self.turn(axis, points, 2.0);
        let middle = geom::scale(points.iter().fold([0.0; 3], |a, p| geom::add(a, *p)), 1.0 / points.len() as f64);
        let origin = geom::add(origin, geom::scale(axis, geom::dot(geom::sub(middle, origin), axis)));
        let near = |(p, n): &&(V3, V3)| geom::dot(*n, axis).abs() <= turn && (geom::dot(geom::sub(origin, *p), *n).abs() - r).abs() <= LOOSE * self.error;
        let touched: Vec<V3> = self.planes.iter().filter(near).map(|x| x.1).collect();
        let meet = touched.iter().enumerate().flat_map(|(i, a)| touched[..i].iter().map(|b| geom::cross(*a, *b)));
        meet.filter(|c| geom::norm(*c) > 0.4).filter_map(geom::unit).find(|d| geom::norm(geom::cross(*d, axis)) <= turn)
    }

    /// [`Known::along`], where `axis` may lean `times` as far.
    fn leaning(&self, axis: V3, points: &[V3], times: f64) -> Option<V3> {
        let turn = self.turn(axis, points, times);
        self.directions.iter().copied().find(|k| geom::norm(geom::cross(*k, axis)) <= turn)
    }

    /// How far the error can turn an axis that `points` go along, `times` over.
    fn turn(&self, axis: V3, points: &[V3], times: f64) -> f64 {
        let (lo, hi) = points.iter().map(|p| geom::dot(*p, axis)).fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| (lo.min(v), hi.max(v)));
        (times * 4.0 * self.error / (hi - lo).max(1e-9)).min(0.2)
    }

    /// A point on the axis along `d` through `p`: a known axis, or one at round numbers.
    fn axis(&self, p: V3, d: V3) -> V3 {
        let near = self.axes.iter().find(|(q, k)| geom::dot(*k, d).abs() > 1.0 - 1e-12 && geom::norm(geom::sub(across(*q, d), across(p, d))) <= 2.5 * self.error);
        near.map_or_else(|| round_about(p, d, self.error).unwrap_or_else(|| across(p, d).map(|v| typed(v, self.error))), |(q, _)| across(*q, d))
    }

    /// The cylinder about an axis known already that a short arc's points lie on, at a radius that is
    /// a whole number of `steps` to the millimetre. A short arc says little of its own middle (decision 556-p16.1).
    fn about(&self, s: &Surface, points: &[V3], steps: f64) -> Option<Surface> {
        let Surface::Cylinder { axis, .. } = s else { return None };
        let d = self.along(*axis, points)?;
        self.axes.iter().filter(|(_, k)| geom::dot(*k, d).abs() > 1.0 - 1e-12).find_map(|(origin, axis)| {
            let far = |p: &V3| geom::norm(geom::cross(geom::sub(*p, *origin), *axis));
            let middle = points.iter().map(far).sum::<f64>() / points.len() as f64;
            let radius = (middle * steps).round() / steps;
            let round = Surface::Cylinder { origin: *origin, axis: *axis, radius };
            (radius > 0.0 && (middle - radius).abs() <= self.error && on(&round, points, self.error)).then_some(round)
        })
    }

    /// The cone about an axis known already that a piece of a cone's points lie on. A piece's own fit
    /// leans, as leaning and narrowing make up for each other (decision 556-p28.1).
    fn coned(&self, s: &Surface, points: &[V3]) -> Option<Surface> {
        let Surface::Cone { axis, .. } = s else { return None };
        let d = self.leaning(*axis, points, 10.0)?;
        self.axes.iter().filter(|(_, k)| geom::dot(*k, d).abs() > 1.0 - 1e-12).find_map(|(origin, axis)| {
            // How far out the points are, as a line over how far along.
            let at: Vec<[f64; 2]> = points.iter().map(|p| geom::sub(*p, *origin)).map(|v| [geom::dot(v, *axis), geom::norm(geom::cross(v, *axis))]).collect();
            let [h, r] = [0, 1].map(|k| at.iter().map(|p| p[k]).sum::<f64>() / at.len() as f64);
            let slope = at.iter().map(|p| (p[0] - h) * (p[1] - r)).sum::<f64>() / at.iter().map(|p| (p[0] - h).powi(2)).sum::<f64>();
            let apex = geom::add(*origin, geom::scale(*axis, h - r / slope));
            let cone = (slope.is_finite() && slope.abs() > 1e-3).then(|| self.cone(apex, *axis, slope.abs().atan(), points)).flatten()?;
            on(&cone, points, self.error).then_some(cone)
        })
    }

    /// The fillet that goes round an axis known already which `points` lie on, but for a few
    /// (decision 556-p30.1).
    fn ring(&self, points: &[V3]) -> Option<Surface> {
        self.axes.iter().find_map(|(origin, axis)| {
            // In a section through the axis, its points are on an arc.
            let at: Vec<[f64; 2]> = points.iter().map(|p| geom::sub(*p, *origin)).map(|v| [geom::norm(geom::cross(v, *axis)), geom::dot(v, *axis)]).collect();
            let off = |(c, r): &([f64; 2], f64), p: &[f64; 2]| ((p[0] - c[0]).hypot(p[1] - c[1]) - r).abs();
            let mut arc = crate::fit::circle_fit(&at)?;
            for _ in 0..3 {
                // Again without the points that are furthest off.
                let mut far: Vec<f64> = at.iter().map(|p| off(&arc, p)).collect();
                far.sort_by(f64::total_cmp);
                let most = far[(far.len() - 1) * (STRAY - 1) / STRAY].max(self.error);
                let near: Vec<[f64; 2]> = at.iter().filter(|p| off(&arc, p) <= most).copied().collect();
                arc = crate::fit::circle_fit(&near)?;
            }
            let ([major, level], minor) = arc;
            let ring = Surface::Torus { centre: geom::add(*origin, geom::scale(*axis, level)), axis: *axis, major, minor };
            (minor < major).then(|| self.ideal(&ring, points)).flatten().filter(|s| matches!(s, Surface::Torus { .. }))
        })
    }

    fn cylinder(&self, d: V3, points: &[V3]) -> Option<Surface> {
        let (u, v) = geom::frame(d);
        let flat: Vec<[f64; 2]> = points.iter().map(|p| [geom::dot(*p, u), geom::dot(*p, v)]).collect();
        let (c, _) = crate::fit::circle_fit(&flat)?;
        let origin = self.axis(geom::add(geom::scale(u, c[0]), geom::scale(v, c[1])), d);
        // The radius about that axis: a short arc's own has the error of its middle too.
        let at = [geom::dot(origin, u), geom::dot(origin, v)];
        let mut far: Vec<f64> = flat.iter().map(|p| (p[0] - at[0]).hypot(p[1] - at[1])).collect();
        far.sort_by(f64::total_cmp);
        let fitted = far[far.len() / 2];
        let r = typed(self.touching(origin, d, fitted, points).unwrap_or(fitted), self.error);
        let round = |r: f64| Surface::Cylinder { origin: self.between(origin, d, r).unwrap_or(origin), axis: d, radius: r };
        // A short arc between two flats is as good at another size: then at that of a larger fillet, which
        // came before it (decision 556-p25.2).
        let sizes = self.rounds.iter().filter(|(_, k, _)| geom::dot(*k, d).abs() > 1.0 - 1e-9).map(|x| x.2);
        // The flats are a little off too: with its middle where its own points have it, if need be.
        let mut same = sizes.filter(|k| (k - fitted).abs() <= LOOSE * self.error).filter_map(|k| {
            let middle = middle_at(origin, d, k, points);
            Some([self.between(middle, d, k)?, middle].map(|origin| Surface::Cylinder { origin, axis: d, radius: k }))
        });
        Some(same.find_map(|s| s.into_iter().find(|s| on(s, points, self.error))).unwrap_or_else(|| round(r)))
    }

    /// The ring about `d` that `points` lie on where a fillet known already goes on round a corner: about
    /// the corner's own axis, as far out as the fillet's (decision 556-p25.2).
    fn rolled(&self, d: V3, points: &[V3]) -> Option<Surface> {
        let corners = self.axes.iter().filter(|(_, k)| geom::dot(*k, d).abs() > 1.0 - 1e-9);
        let fillets = || self.rounds.iter().filter(|(_, k, _)| geom::dot(*k, d).abs() < 1e-9);
        corners.flat_map(|(at, _)| fillets().map(move |x| (at, x))).find_map(|(at, (o, k, r))| {
            let centre = geom::add(*at, geom::scale(d, geom::dot(geom::sub(*o, *at), d)));
            let major = geom::norm(across(geom::sub(centre, *o), *k));
            let ring = Surface::Torus { centre, axis: d, major, minor: *r };
            (major > 1e-6 && ring.distance(points[0]) <= 1.0 && on(&ring, points, self.error)).then_some(ring)
        })
    }

    /// The radius near `r` of a fillet between two flat faces that suits `points` best. Its axis is as
    /// far from both, so that is all there is to find: with its middle free too, a quarter round's
    /// radius is four times the error off (decision 556-p20.1).
    fn touching(&self, origin: V3, d: V3, r: f64, points: &[V3]) -> Option<f64> {
        let at = self.between(origin, d, r)?;
        // How the axis goes as the radius grows.
        let by = geom::scale(geom::sub(self.between(origin, d, r + 0.1 * self.error)?, at), 10.0 / self.error);
        let mut best = r;
        for _ in 0..5 {
            let axis = geom::add(at, geom::scale(by, best - r));
            let (mut up, mut down) = (0.0, 0.0);
            for p in points {
                let out = geom::sub(*p, axis);
                let out = geom::sub(out, geom::scale(d, geom::dot(out, d)));
                let far = geom::norm(out).max(1e-9);
                let change = -geom::dot(out, by) / far - 1.0;
                up += change * (far - best);
                down += change * change;
            }
            best -= up / down.max(1e-12);
        }
        // No nearer a limit than the free fit errs: whether the points lie on it is looked at after.
        ((best - r).abs() <= 2.0 * LOOSE * self.error).then_some(best)
    }

    /// The axis along `d` near `origin` of a fillet of radius `r` between two flat faces: as far from
    /// both. Beside a drafted wall that is no round number (decision 436-p7.1).
    fn between(&self, origin: V3, d: V3, r: f64) -> Option<V3> {
        let far = |(p, n): &(V3, V3)| geom::dot(geom::sub(origin, *p), *n);
        let mut touched = self.planes.iter().filter(|x| geom::dot(x.1, d).abs() < SQUARE && (far(x).abs() - r).abs() <= LOOSE * self.error);
        let first = touched.next()?;
        let second = touched.find(|x| geom::dot(x.1, first.1).abs() < 0.9)?;
        // How far to go, square to `d`, to be `r` from each.
        let [a, b] = [first, second].map(|x| far(x).signum() * r - far(x));
        let c = geom::dot(first.1, second.1);
        let (s, t) = ((a - c * b) / (1.0 - c * c), (b - c * a) / (1.0 - c * c));
        Some(geom::add(origin, geom::add(geom::scale(first.1, s), geom::scale(second.1, t))))
    }

    fn cone(&self, apex: V3, d: V3, half_angle: f64, points: &[V3]) -> Option<Surface> {
        let (u, v) = geom::frame(d);
        let at: Vec<[f64; 3]> = points.iter().map(|p| [geom::dot(*p, u), geom::dot(*p, v), geom::dot(*p, d)]).collect();
        let (lo, hi) = at.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(p[2]), hi.max(p[2])));
        let top = geom::dot(apex, d);
        let back = if at.iter().map(|p| p[2] - top).sum::<f64>() >= 0.0 { -1.0 } else { 1.0 };
        let long = ((hi - lo) / half_angle.cos()).max(1e-9);
        let degrees = half_angle.to_degrees();
        let angle = typed_angle(degrees, 3.0 * self.error / long).unwrap_or(degrees).to_radians();
        // At that angle a corner's middle is far better known than it was with the angle and the
        // direction free: a quarter of a low cone lies nearly as well on one a tenth of a mm beside it.
        let middle = [geom::dot(apex, u), geom::dot(apex, v)];
        let (c, _) = cone_fit(&at, middle, top, back * angle.tan())?;
        let on = self.axis(geom::add(geom::scale(u, c[0]), geom::scale(v, c[1])), d);
        // The height that suits the points best about that axis.
        let c = [geom::dot(on, u), geom::dot(on, v)];
        let height = at.iter().map(|p| p[2] + back * (p[0] - c[0]).hypot(p[1] - c[1]) / angle.tan()).sum::<f64>() / at.len() as f64;
        // It touches the leaning flat faces on either side of it, whose planes meet in its apex. At 45
        // degrees that is a radius from a level.
        let touched = self.planes.iter().filter(|(_, n)| (geom::dot(*n, d).abs() - angle.sin()).abs() < 1e-9).map(|(p, n)| geom::dot(geom::sub(*p, on), *n) / geom::dot(*n, d));
        let beside = touched.filter(|h| (h - height).abs() * angle.tan() <= LOOSE * self.error).min_by(|a, b| (a - height).abs().total_cmp(&(b - height).abs()));
        let height = beside.unwrap_or_else(|| if (angle.tan() - 1.0).abs() < 1e-9 { typed(height, self.error) } else { height });
        height.is_finite().then(|| Surface::Cone { apex: geom::add(on, geom::scale(d, height)), axis: d, half_angle: angle })
    }
}

/// The axis along `d` through `p`, where it is one of several turned about the origin: a round distance
/// from it at a round angle, and not at round numbers along the axes, which move it off its circle
/// (decision 556-p31.2).
fn round_about(p: V3, d: V3, error: f64) -> Option<V3> {
    let up = (0..3).find(|k| d[*k].abs() > 1.0 - 1e-9)?;
    let (i, j) = ((up + 1) % 3, (up + 2) % 3);
    if [p[i], p[j]].iter().all(|v| round(*v, error).is_some()) {
        return None;
    }
    let (_, far) = round(p[i].hypot(p[j]), error).filter(|(_, far)| *far > 0.0)?;
    let angle = typed_angle(p[j].atan2(p[i]).to_degrees(), error / far)?.to_radians();
    let mut at = [0.0; 3];
    (at[i], at[j]) = (far * angle.cos(), far * angle.sin());
    Some(at)
}

/// The point near `origin` whose axis along `d` is the closest to `r` from all `points`.
fn middle_at(origin: V3, d: V3, r: f64, points: &[V3]) -> V3 {
    let (u, v) = geom::frame(d);
    let mut at = origin;
    for _ in 0..20 {
        let (mut m, mut b) = ([0.0; 3], [0.0; 2]);
        for p in points {
            let out = geom::sub(*p, at);
            let (x, y) = (geom::dot(out, u), geom::dot(out, v));
            let far = x.hypot(y).max(1e-9);
            let (x, y) = (x / far, y / far);
            m = [m[0] + x * x, m[1] + x * y, m[2] + y * y];
            b = [b[0] + x * (far - r), b[1] + y * (far - r)];
        }
        let det = m[0] * m[2] - m[1] * m[1];
        if det.abs() < 1e-9 {
            return origin;
        }
        let step = [(b[0] * m[2] - b[1] * m[1]) / det, (b[1] * m[0] - b[0] * m[1]) / det];
        at = geom::add(at, geom::add(geom::scale(u, step[0]), geom::scale(v, step[1])));
        if step[0].hypot(step[1]) < 1e-9 {
            break;
        }
    }
    at
}

/// The middle and the apex's height of the cone about the third axis that suits `points` best, where
/// its radius changes by `-slope` with each mm up, from a first guess.
fn cone_fit(points: &[[f64; 3]], middle: [f64; 2], top: f64, slope: f64) -> Option<([f64; 2], f64)> {
    let (mut c, mut top) = (middle, top);
    for _ in 0..20 {
        // Each point's distance from the axis less the cone's radius there, and how it changes.
        let (mut m, mut r) = ([[0.0; 3]; 3], [0.0; 3]);
        for p in points {
            let (x, y) = (p[0] - c[0], p[1] - c[1]);
            let far = x.hypot(y).max(1e-9);
            let (off, by) = (far - slope * (top - p[2]), [-x / far, -y / far, -slope]);
            for i in 0..3 {
                r[i] -= by[i] * off;
                (0..3).for_each(|j| m[i][j] += by[i] * by[j]);
            }
        }
        let step = crate::fit3d::solve3(m, r)?;
        (c, top) = ([c[0] + step[0], c[1] + step[1]], top + step[2]);
        if geom::norm(step) < 1e-9 {
            break;
        }
    }
    (top.is_finite() && c.iter().all(|v| v.is_finite())).then_some((c, top))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_goes_to_the_step_it_is_on_but_for_the_error() {
        assert_eq!([3.0065, 9.50079, 36.9936, 12.7031].map(|v| (typed(v, 0.005) * 1e6).round() / 1e6), [3.0, 9.5, 37.0, 12.7]);
        assert!((typed(12.728, 0.005) - 12.73).abs() < 1e-9 && typed(12.728, 0.001) == 12.728);
    }

    #[test]
    fn a_low_corner_of_a_cone_has_its_middle_back() {
        // A quarter of a 45 degree cone, 0.6 high, from a middle and a height 0.08 off.
        let mut points: Vec<[f64; 3]> = Vec::new();
        for z in [0.0, 0.6] {
            points.extend((0..=20).map(|i| (4.5 * f64::from(i)).to_radians()).map(|a| [17.0 + (3.0 + z) * a.cos(), 17.0 + (3.0 + z) * a.sin(), z]));
        }
        let (c, top) = cone_fit(&points, [16.92, 16.92], -2.9, -1.0).expect("a cone");
        assert!((c[0] - 17.0).abs() < 1e-6 && (c[1] - 17.0).abs() < 1e-6 && (top + 3.0).abs() < 1e-6, "{c:?} {top}");
    }

    /// A 3 mm fillet between two flat faces at two decimals, without the points the flats took.
    #[test]
    fn a_fillet_between_two_flats_is_as_far_from_both() {
        let planes = vec![([0.0; 3], [1.0, 0.0, 0.0]), ([0.0; 3], [0.0, 1.0, 0.0])];
        let known = Known { directions: vec![[0.0, 0.0, 1.0]], axes: Vec::new(), planes, rounds: Vec::new(), error: 0.005 };
        let two = |v: f64| (v * 100.0).round() / 100.0;
        let points: Vec<V3> = (8..=82).map(|a| f64::from(a).to_radians()).flat_map(|a| [0.0, 9.0].map(|z| [two(3.0 - 3.0 * a.cos()), two(3.0 - 3.0 * a.sin()), z])).collect();
        // As a fit with its middle free has it.
        let r = known.touching([3.014, 3.014, 0.0], [0.0, 0.0, 1.0], 3.019, &points).expect("a fillet");
        assert!((r - 3.0).abs() < 2e-3, "{r}");
        assert_eq!(known.touching([3.1, 3.014, 0.0], [0.0, 0.0, 1.0], 3.019, &points), None);
    }

    /// A 1 mm fillet along the top of a wall at 27 degrees, as golden star-plate-blends has them.
    #[test]
    fn a_fillet_along_a_slanted_wall_goes_where_the_two_flats_meet() {
        let (sin, cos) = 27.0_f64.to_radians().sin_cos();
        let (out, along) = ([sin, -cos, 0.0], [cos, sin, 0.0]);
        let planes = vec![([0.0; 3], out), ([0.0; 3], [0.0, 0.0, 1.0])];
        let known = Known { directions: vec![[0.0, 0.0, 1.0], out], axes: Vec::new(), planes, rounds: Vec::new(), error: 0.005 };
        let at = |x: f64, a: f64| geom::add(geom::scale(along, x), geom::add(geom::scale(out, a.cos() - 1.0), [0.0, 0.0, a.sin() - 1.0]));
        let points: Vec<V3> = (1..18).map(|a| (5.0 * f64::from(a)).to_radians()).flat_map(|a| [0.0, 10.0].map(|x| at(x, a).map(|v| (v * 100.0).round() / 100.0))).collect();
        let origin = geom::add(geom::scale(out, -1.0), [0.0, 0.0, -1.0]);
        let fitted = |lean: f64| Surface::Cylinder { origin, axis: geom::unit(geom::add(along, [0.0, 0.0, lean])).unwrap(), radius: 1.003 };
        let Some(Surface::Cylinder { axis, radius, .. }) = known.ideal(&fitted(1e-3), &points) else { panic!("no cylinder") };
        assert!(geom::norm(geom::cross(axis, along)) < 1e-9 && radius == 1.0, "{axis:?} {radius}");
        assert_eq!(known.ideal(&fitted(0.05), &points), None);
    }

    /// The same fillet round the corner, where two such walls meet in a 2 mm round.
    #[test]
    fn a_fillet_goes_on_round_a_corner() {
        let z = [0.0, 0.0, 1.0];
        let corner = ([5.0, 3.0, 0.0], z);
        let rounds = vec![(corner.0, z, 2.0), ([0.0, 4.0, 7.0], [1.0, 0.0, 0.0], 1.0)];
        let known = Known { directions: vec![z], axes: vec![corner], planes: Vec::new(), rounds, error: 0.005 };
        let ring = Surface::Torus { centre: [5.0, 3.0, 7.0], axis: z, major: 1.0, minor: 1.0 };
        let turns = |n: i32| (0..n).map(|a| (15.0 * f64::from(a)).to_radians());
        let point = |a: f64, b: f64| [5.0 + (1.0 + b.cos()) * a.cos(), 3.0 + (1.0 + b.cos()) * a.sin(), 7.0 + b.sin()].map(|v| (v * 100.0).round() / 100.0);
        let points: Vec<V3> = turns(7).flat_map(|a| turns(7).map(move |b| point(a, b))).collect();
        // As a small ring is fitted: leaning by a degree, and its middle beside the corner's.
        let fitted = Surface::Torus { centre: [5.02, 3.01, 6.95], axis: geom::unit([0.02, 0.0, 1.0]).unwrap(), major: 0.97, minor: 1.02 };
        assert_eq!(known.ideal(&fitted, &points), Some(ring));
        assert_eq!(known.rolled(z, &points.iter().map(|p| [p[0], p[1], p[2] + 0.1]).collect::<Vec<_>>()), None);
    }

    /// Between two walls at 47 degrees an arc says little of its size: it has that of a larger one.
    #[test]
    fn a_short_round_between_two_flats_has_the_size_of_a_larger_one() {
        // The walls are 0.003 mm beside where they touch a 2 mm round about the origin.
        let wall = |degrees: f64| degrees.to_radians().sin_cos();
        let planes = [13.0, 60.0].map(wall).map(|(sin, cos)| ([2.003 * cos, 2.003 * sin, 0.0], [cos, sin, 0.0])).to_vec();
        let z = [0.0, 0.0, 1.0];
        let mut known = Known { directions: vec![z], axes: Vec::new(), planes, rounds: vec![([20.0, 0.0, 0.0], z, 2.0)], error: 0.005 };
        let points: Vec<V3> = (13..=60).map(|a| f64::from(a).to_radians()).flat_map(|a| [0.0, 8.0].map(|h| [2.0 * a.cos(), 2.0 * a.sin(), h].map(|v| (v * 100.0).round() / 100.0))).collect();
        let radius = |known: &Known| if let Some(Surface::Cylinder { radius, .. }) = known.cylinder(z, &points) { radius } else { 0.0 };
        assert_eq!(radius(&known), 2.0);
        known.rounds.clear();
        assert!((radius(&known) - 2.0).abs() > 1e-3);
    }

    /// A floor's 2 mm fillet, 30 long, as golden pocket-floor-and-rim has it at two decimals.
    #[test]
    fn a_fillet_fitted_as_a_slight_cone_is_a_cylinder() {
        let planes = vec![([0.0; 3], [0.0, 1.0, 0.0]), ([0.0; 3], [0.0, 0.0, 1.0])];
        let known = Known { directions: vec![[1.0, 0.0, 0.0]], axes: Vec::new(), planes, rounds: Vec::new(), error: 0.005 };
        let two = |v: f64| (v * 100.0).round() / 100.0;
        let points: Vec<V3> = (1..18).map(|a| (5.0 * f64::from(a)).to_radians()).flat_map(|a| [0.0, 30.0].map(|x| [x, two(2.0 - 2.0 * a.cos()), two(2.0 - 2.0 * a.sin())])).collect();
        let axis = geom::unit([1.0, 0.0012, 0.0008]).unwrap();
        let cone = |half_angle: f64| Surface::Cone { apex: geom::scale(axis, -2.0 / half_angle.tan()), axis, half_angle };
        let Some(Surface::Cylinder { axis, radius, .. }) = known.ideal(&cone(7e-5), &points) else { panic!("no cylinder") };
        assert!(axis == [1.0, 0.0, 0.0] && radius == 2.0, "{axis:?} {radius}");
        assert_eq!(known.ideal(&cone(0.02), &points), None);
    }

    #[test]
    fn a_short_arc_takes_an_axis_known_already() {
        let up = [0.0, 1.0, 0.0];
        let known = Known { directions: vec![up], axes: vec![([0.0; 3], up)], planes: Vec::new(), rounds: Vec::new(), error: 0.005 };
        let arc = |r: f64| -> Vec<V3> {
            (0..=10).flat_map(|i| [51.5, 55.5].map(|y| [r * (0.02 * f64::from(i)).cos(), y, r * (0.02 * f64::from(i)).sin()])).collect()
        };
        // As its own points have it: 2 mm beside the axis.
        let fitted = Surface::Cylinder { origin: [2.0, 0.0, 0.3], axis: up, radius: 24.0 };
        assert_eq!(known.about(&fitted, &arc(26.003), 4.0), Some(Surface::Cylinder { origin: [0.0; 3], axis: up, radius: 26.0 }));
        assert_eq!(known.about(&fitted, &arc(26.1), 4.0), None);
    }

    #[test]
    fn a_piece_of_a_cone_takes_an_axis_known_already() {
        // 40 degrees of a cup's wall, 22 mm out at its foot and 30 at its rim, 58 mm up, to 0.01 mm.
        let up = [0.0, 1.0, 0.0];
        let known = Known { directions: vec![up], axes: vec![([0.0, 7.0, 0.0], up)], planes: Vec::new(), rounds: Vec::new(), error: 0.005 };
        let two = |v: f64| (v * 100.0).round() / 100.0;
        let piece = |bulge: f64| -> Vec<V3> {
            let at = (0..=20).flat_map(|i| (0..=8).map(move |k| (f64::from(2 * i).to_radians(), 7.25 * f64::from(k))));
            at.map(|(a, y)| (a, y, 22.0 + y * 8.0 / 58.0 + bulge * y * (58.0 - y) / 841.0)).map(|(a, y, r)| [two(r * a.cos()), two(y), two(r * a.sin())]).collect()
        };
        // Its own fit leans by 0.16 degrees.
        let fitted = Surface::Cone { apex: [0.6, -164.1, -0.24], axis: geom::unit([-0.0028, 1.0, 0.0011]).unwrap(), half_angle: 0.134 };
        assert_eq!(known.ideal(&fitted, &piece(0.0)), None);
        let Some(Surface::Cone { apex, axis, half_angle }) = known.coned(&fitted, &piece(0.0)) else { panic!("no cone") };
        assert!(axis == up && apex[0].hypot(apex[2]) < 1e-9 && (apex[1] + 159.5).abs() < 0.5 && (half_angle.tan() - 8.0 / 58.0).abs() < 3e-4, "{apex:?} {half_angle}");
        // A wall that bulges by 0.1 mm is no cone.
        assert_eq!(known.coned(&fitted, &piece(0.1)), None);
    }

    #[test]
    fn a_fillet_that_touches_a_cone_is_as_far_from_it_as_its_radius() {
        let (up, angle) = ([0.0, 1.0, 0.0], (8.0_f64 / 58.0).atan());
        let cone = Surface::Cone { apex: [0.0, -159.5, 0.0], axis: up, half_angle: angle };
        let ring = |major: f64| Surface::Torus { centre: [0.0, 56.5, 0.0], axis: up, major, minor: 1.5 };
        let Some(Surface::Torus { major, .. }) = on_cone(&ring(31.3), &cone, 0.005) else { panic!("no fillet") };
        assert!((major - 31.3073).abs() < 1e-4, "{major}");
        // One that is 0.05 mm further out doesn't touch it.
        assert_eq!(on_cone(&ring(31.36), &cone, 0.005), None);
    }
    #[test]
    fn a_face_with_a_few_stray_points_is_a_ring_about_a_known_axis() {
        let up = [0.0, 1.0, 0.0];
        let known = Known { directions: vec![up], axes: vec![([0.0, 7.0, 0.0], up)], planes: Vec::new(), rounds: Vec::new(), error: 0.005 };
        let two = |v: f64| (v * 100.0).round() / 100.0;
        let turned = |far: f64, high: f64, a: f64| [two(far * a.cos()), two(high), two(far * a.sin())];
        let arc = (0..60).flat_map(|i| (0..=8).map(move |k| (f64::from(6 * i).to_radians(), f64::from(10 * k).to_radians())));
        let mut points: Vec<V3> = arc.map(|(a, b)| turned(31.3 - 1.5 * b.cos(), 56.5 + 1.5 * b.sin(), a)).collect();
        // Points of the wall under it.
        points.extend((0..12).map(|i| turned(29.5, 54.0, f64::from(i) * 0.05)));
        assert_eq!(known.ring(&points), Some(Surface::Torus { centre: [0.0, 56.5, 0.0], axis: up, major: 31.3, minor: 1.5 }));
        // A wall is no ring.
        let wall: Vec<V3> = (0..60).flat_map(|i| (0..=8).map(move |k| turned(22.0 + f64::from(k), 7.25 * f64::from(k), f64::from(6 * i).to_radians()))).collect();
        assert_eq!(known.ring(&wall), None);
    }

    #[test]
    fn a_centre_turned_about_the_origin_stays_on_its_circle() {
        let up = [0.0, 0.0, 1.0];
        // 60 degrees round from (16, 0), to 0.01 mm.
        let at = round_about([8.0, 13.858, 3.0], up, 0.005).unwrap();
        assert!((at[0] - 8.0).abs() < 1e-9 && (at[1] - 192.0_f64.sqrt()).abs() < 1e-9 && at[2] == 0.0, "{at:?}");
        // At round numbers along both axes it is there, and at no round distance it is not turned.
        assert_eq!(round_about([6.0, 8.0, 0.0], up, 0.005), None);
        assert_eq!(round_about([8.0, 13.79, 0.0], up, 0.005), None);
    }
    #[test]
    fn a_sliver_past_an_arcs_end_is_not_the_arcs() {
        // A wall of radius 20 from y = 0 to 10, and the flat it runs into at x = 20, which goes on up.
        let ring = |y: f64| (0..=10).map(move |i| (0.03 * f64::from(i)).sin_cos()).map(move |(s, c)| [20.0 * c, y, 20.0 * s]);
        let mut vertices: Vec<V3> = ring(0.0).chain(ring(10.0)).collect();
        vertices.extend([[20.0, 12.0, 0.0], [20.0, 12.0, 0.1], [20.0, 10.0, 0.05]]);
        let mut triangles: Vec<[u32; 3]> = (0..10).flat_map(|i| [[i, i + 1, i + 12], [i, i + 12, i + 11]]).collect();
        triangles.push([22, 23, 24]);
        let triangles = triangles.into_iter().map(|t: [u32; 3]| t.map(|v| vertices[v as usize])).collect();
        let mesh = Mesh::weld(&crate::stl::Soup { triangles, ascii: false }, 1e-9);
        let wall = || Tidy { surface: Surface::Cylinder { origin: [0.0; 3], axis: [0.0, 1.0, 0.0], radius: 20.0 }, triangles: (0..21).collect(), parts: vec![21], ideal: true };
        let flat = Surface::Plane { point: [20.0, 0.0, 0.0], normal: [1.0, 0.0, 0.0] };
        let (mut with, mut without) = (wall(), wall());
        with.leave_strays(&mesh, &[flat], 0.005);
        assert_eq!((with.triangles.len(), with.parts), (20, vec![20]));
        // Where no flat face runs into it, it is the arc's.
        without.leave_strays(&mesh, &[], 0.005);
        assert_eq!(without.triangles.len(), 21);
    }
}
