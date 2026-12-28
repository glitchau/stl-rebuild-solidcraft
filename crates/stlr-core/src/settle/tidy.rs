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
    let mut known = Known { directions: vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], axes: Vec::new(), error };
    order.iter().filter_map(|f| if let Some(Surface::Plane { normal, .. }) = f.surface { Some(normal) } else { None }).for_each(|n| known.direction(n));
    let mut out: Vec<Tidy> = Vec::new();
    for f in order {
        let (Some(s), points) = (&f.surface, points(mesh, &f.triangles)) else { continue };
        if let Some(t) = out.iter_mut().find(|t| t.ideal && on(&t.surface, &points, error)) {
            t.triangles.extend(&f.triangles);
            continue;
        }
        let ideal = known.ideal(s, &points);
        // A few triangles can lie on nearly any cylinder: its radius says whether it is one.
        let ideal = ideal.filter(|s| f.triangles.len() >= FEW || !matches!(s, Surface::Cylinder { radius, .. } if (radius * 4.0).fract() != 0.0));
        let (s, ideal) = (ideal.as_ref().unwrap_or(s).clone(), ideal.is_some() || matches!(s, Surface::Plane { .. }));
        if let Surface::Cylinder { origin, axis, .. } = s
            && ideal
        {
            known.direction(axis);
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
            Surface::Cone { apex, axis, half_angle } => self.along(*axis, points).and_then(|d| self.cylinder(d, points).filter(fits).or_else(|| self.cone(*apex, d, *half_angle, points))),
            Surface::Sphere { centre, radius } => Some(Surface::Sphere { centre: centre.map(|v| typed(v, self.error)), radius: typed(*radius, self.error) }),
            Surface::Torus { centre, axis, major, minor } => self.along(*axis, points).map(|d| {
                if let Some(c) = self.cylinder(d, points).filter(fits) {
                    return c;
                }
                let level = typed(geom::dot(*centre, d), self.error);
                let on = self.axis(*centre, d);
                let centre = geom::add(on, geom::scale(d, level - geom::dot(on, d)));
                Surface::Torus { centre, axis: d, major: typed(*major, self.error), minor: typed(*minor, self.error) }
            }),
        }
        .filter(fits)
    }

    /// The known direction that `axis` is, but for what the error can turn it by.
    fn along(&self, axis: V3, points: &[V3]) -> Option<V3> {
        let (lo, hi) = points.iter().map(|p| geom::dot(*p, axis)).fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| (lo.min(v), hi.max(v)));
        let turn = (4.0 * self.error / (hi - lo).max(1e-9)).min(0.2);
        self.directions.iter().copied().find(|k| geom::norm(geom::cross(*k, axis)) <= turn)
    }

    /// A point on the axis along `d` through `p`: a known axis, or one at round numbers.
    fn axis(&self, p: V3, d: V3) -> V3 {
        let across = |q: V3| geom::sub(q, geom::scale(d, geom::dot(q, d)));
        let near = self.axes.iter().find(|(q, k)| geom::dot(*k, d).abs() > 1.0 - 1e-12 && geom::norm(geom::sub(across(*q), across(p))) <= 2.5 * self.error);
        near.map_or_else(|| across(p).map(|v| typed(v, self.error)), |(q, _)| across(*q))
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
        Some(Surface::Cylinder { origin, axis: d, radius: typed(r, self.error) })
    }

    fn cone(&self, apex: V3, d: V3, half_angle: f64, points: &[V3]) -> Option<Surface> {
        let on = self.axis(apex, d);
        // Each point as its place along the axis and its distance from it.
        let at: Vec<(f64, f64)> = points
            .iter()
            .map(|p| {
                let v = geom::sub(*p, on);
                let h = geom::dot(v, d);
                (h, geom::norm(geom::sub(v, geom::scale(d, h))))
            })
            .collect();
        let (lo, hi) = at.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(p.0), hi.max(p.0)));
        let rise = geom::dot(geom::sub(apex, on), d);
        let up = at.iter().map(|p| p.0 - rise).sum::<f64>() >= 0.0;
        let long = ((hi - lo) / half_angle.cos()).max(1e-9);
        let degrees = half_angle.to_degrees();
        let angle = [5.0, 1.0, 0.5].into_iter().map(|s| (degrees / s).round() * s).find(|t| (t - degrees).abs().to_radians() <= 3.0 * self.error / long).unwrap_or(degrees).to_radians();
        // The height that suits the points best at that angle.
        let back = if up { -1.0 } else { 1.0 };
        let height = at.iter().map(|(h, r)| h + back * r / angle.tan()).sum::<f64>() / at.len() as f64;
        height.is_finite().then(|| Surface::Cone { apex: geom::add(on, geom::scale(d, height)), axis: d, half_angle: angle })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_goes_to_the_step_it_is_on_but_for_the_error() {
        assert_eq!([3.0065, 9.50079, 36.9936, 12.7031].map(|v| (typed(v, 0.005) * 1e6).round() / 1e6), [3.0, 9.5, 37.0, 12.7]);
        assert!((typed(12.728, 0.005) - 12.73).abs() < 1e-9 && typed(12.728, 0.001) == 12.728);
    }
}
