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

/// One point in this many of a face may be another face's.
const STRAY: usize = 25;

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
    /// Square to the others or about a known axis. A few triangles can lie on many surfaces, so one
    /// that isn't says little.
    pub ideal: bool,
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
            continue;
        }
        let ideal = known.ideal(s, &points);
        // A few triangles can lie on nearly any cylinder: its radius says whether it is one.
        let ideal = ideal.filter(|s| f.triangles.len() >= FEW || !matches!(s, Surface::Cylinder { radius, .. } if (radius * 4.0).fract() != 0.0));
        let ideal = ideal.or_else(|| known.about(s, &points));
        let (s, ideal) = (ideal.as_ref().unwrap_or(s).clone(), ideal.is_some() || matches!(s, Surface::Plane { .. }));
        if let Surface::Cylinder { origin, axis, radius } = s
            && ideal
        {
            known.direction(axis);
            known.rounds.push((origin, axis, radius));
            known.axes.push((origin, axis));
        }
        out.push(Tidy { surface: s, triangles: f.triangles.clone(), ideal });
    }
    out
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
            Surface::Cylinder { axis, .. } => self.along(*axis, points).and_then(|d| self.cylinder(d, points)),
            // A part of a cylinder fitted as a cone that hardly narrows: how far it leans and how it
            // narrows make up for each other, so its axis says less (decision 556-p24.1).
            Surface::Cone { axis, half_angle, .. } if *half_angle < SLIGHT && self.along(*axis, points).is_none() => self.leaning(*axis, points, 5.0).and_then(|d| self.cylinder(d, points)),
            Surface::Cone { apex, axis, half_angle } => self.along(*axis, points).and_then(|d| self.cylinder(d, points).filter(fits).or_else(|| self.cone(*apex, d, *half_angle, points))),
            Surface::Sphere { centre, radius } => Some(Surface::Sphere { centre: centre.map(|v| typed(v, self.error)), radius: typed(*radius, self.error) }),
            Surface::Torus { centre, axis, major, minor } => self.along(*axis, points).map(|d| {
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
            }),
        }
        .filter(fits)
    }

    /// The known direction that `axis` is, but for what the error can turn it by.
    fn along(&self, axis: V3, points: &[V3]) -> Option<V3> {
        self.leaning(axis, points, 1.0)
    }

    /// [`Known::along`], where `axis` may lean `times` as far.
    fn leaning(&self, axis: V3, points: &[V3], times: f64) -> Option<V3> {
        let (lo, hi) = points.iter().map(|p| geom::dot(*p, axis)).fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| (lo.min(v), hi.max(v)));
        let turn = (times * 4.0 * self.error / (hi - lo).max(1e-9)).min(0.2);
        self.directions.iter().copied().find(|k| geom::norm(geom::cross(*k, axis)) <= turn)
    }

    /// A point on the axis along `d` through `p`: a known axis, or one at round numbers.
    fn axis(&self, p: V3, d: V3) -> V3 {
        let across = |q: V3| geom::sub(q, geom::scale(d, geom::dot(q, d)));
        let near = self.axes.iter().find(|(q, k)| geom::dot(*k, d).abs() > 1.0 - 1e-12 && geom::norm(geom::sub(across(*q), across(p))) <= 2.5 * self.error);
        near.map_or_else(|| across(p).map(|v| typed(v, self.error)), |(q, _)| across(*q))
    }

    /// The cylinder about an axis known already that a short arc's points lie on, at a radius on a
    /// quarter of a millimetre. A short arc says little of its own middle (decision 556-p16.1).
    fn about(&self, s: &Surface, points: &[V3]) -> Option<Surface> {
        let Surface::Cylinder { axis, .. } = s else { return None };
        let d = self.along(*axis, points)?;
        self.axes.iter().filter(|(_, k)| geom::dot(*k, d).abs() > 1.0 - 1e-12).find_map(|(origin, axis)| {
            let far = |p: &V3| geom::norm(geom::cross(geom::sub(*p, *origin), *axis));
            let middle = points.iter().map(far).sum::<f64>() / points.len() as f64;
            let radius = (middle * 4.0).round() / 4.0;
            let round = Surface::Cylinder { origin: *origin, axis: *axis, radius };
            (radius > 0.0 && (middle - radius).abs() <= self.error && on(&round, points, self.error)).then_some(round)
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
        let r = far[far.len() / 2];
        let r = typed(self.touching(origin, d, r, points).unwrap_or(r), self.error);
        Some(Surface::Cylinder { origin: self.between(origin, d, r).unwrap_or(origin), axis: d, radius: r })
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
        let mut touched = self.planes.iter().filter(|x| geom::dot(x.1, d).abs() < 1e-9 && (far(x).abs() - r).abs() <= LOOSE * self.error);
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
        assert_eq!(known.about(&fitted, &arc(26.003)), Some(Surface::Cylinder { origin: [0.0; 3], axis: up, radius: 26.0 }));
        assert_eq!(known.about(&fitted, &arc(26.1)), None);
    }
}
