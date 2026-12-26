//! Exact surfaces of a rebuilt body's faces (as SolidCraft's `model.faces` reports them), and
//! distances from points to them. The check uses these so its numbers are the rebuild's real
//! error, not the faceting of a mesh of it.

use crate::deviation::{OneWay, Tree};
use crate::geom::{self, V3};

#[derive(Debug, Clone, PartialEq)]
pub enum Surface {
    Plane { point: V3, normal: V3 },
    Cylinder { origin: V3, axis: V3, radius: f64 },
    /// `half_angle` in radians, between the axis and the surface.
    Cone { apex: V3, axis: V3, half_angle: f64 },
    Sphere { centre: V3, radius: f64 },
    Torus { centre: V3, axis: V3, major: f64, minor: f64 },
}

/// `p` relative to an axis through `origin`: its height along `axis`, its distance from the
/// axis, and the unit direction from the axis to it (`None` on the axis).
fn about_axis(p: V3, origin: V3, axis: V3) -> (f64, f64, Option<V3>) {
    let v = geom::sub(p, origin);
    let h = geom::dot(v, axis);
    let radial = geom::sub(v, geom::scale(axis, h));
    (h, geom::norm(radial), geom::unit(radial))
}

/// The nearest point to (`rho`, `h`) on a cone's two nappes in its half-plane, the rays from the
/// apex along (sin a, ±cos a): its coordinates and distance.
fn cone_nearest(rho: f64, h: f64, a: f64) -> ([f64; 2], f64) {
    cone_nearest_at(rho, h, a.sin(), a.cos())
}

/// [`cone_nearest`] with the half angle's sine and cosine, which many points share.
fn cone_nearest_at(rho: f64, h: f64, s: f64, c: f64) -> ([f64; 2], f64) {
    [c, -c]
        .into_iter()
        .map(|cz| {
            let t = (rho * s + h * cz).max(0.0);
            let q = [t * s, t * cz];
            (q, ((rho - q[0]).powi(2) + (h - q[1]).powi(2)).sqrt())
        })
        .fold(([0.0, 0.0], f64::INFINITY), |best, x| if x.1 < best.1 { x } else { best })
}

impl Surface {
    /// The unit normal of the surface at (or nearest) `p`, either way round; `None` where it has
    /// none (on a cylinder's axis, at a cone's apex, a sphere's centre).
    pub fn normal(&self, p: V3) -> Option<V3> {
        match self {
            Surface::Plane { normal, .. } => Some(*normal),
            Surface::Cylinder { origin, axis, .. } => {
                let v = geom::sub(p, *origin);
                geom::unit(geom::sub(v, geom::scale(*axis, geom::dot(v, *axis))))
            }
            Surface::Sphere { centre, .. } => geom::unit(geom::sub(p, *centre)),
            Surface::Torus { centre, axis, major, .. } => {
                let (_, _, out) = about_axis(p, *centre, *axis);
                let tube = geom::add(*centre, geom::scale(out?, *major));
                geom::unit(geom::sub(p, tube))
            }
            Surface::Cone { apex, axis, half_angle } => {
                let (h, _, out) = about_axis(p, *apex, *axis);
                // Along the surface: (sin a) out ± (cos a) axis, on the nappe `p` is on; the normal
                // is square to that in the plane through the axis.
                let (sa, ca) = (half_angle.sin(), half_angle.cos());
                let along = if h >= 0.0 { -sa } else { sa };
                geom::unit(geom::add(geom::scale(out?, ca), geom::scale(*axis, along)))
            }
        }
    }

    /// The point of the untrimmed surface nearest `p`.
    pub fn project(&self, p: V3) -> V3 {
        match self {
            Surface::Plane { point, normal } => geom::sub(p, geom::scale(*normal, geom::dot(geom::sub(p, *point), *normal))),
            Surface::Cylinder { origin, axis, radius } => {
                let v = geom::sub(p, *origin);
                let foot = geom::add(*origin, geom::scale(*axis, geom::dot(v, *axis)));
                match geom::unit(geom::sub(p, foot)) {
                    Some(u) => geom::add(foot, geom::scale(u, *radius)),
                    None => p,
                }
            }
            Surface::Cone { apex, axis, half_angle } => {
                let (h, rho, out) = about_axis(p, *apex, *axis);
                let Some(out) = out else { return p };
                let (q, _) = cone_nearest(rho, h, *half_angle);
                geom::add(geom::add(*apex, geom::scale(*axis, q[1])), geom::scale(out, q[0]))
            }
            Surface::Sphere { centre, radius } => match geom::unit(geom::sub(p, *centre)) {
                Some(u) => geom::add(*centre, geom::scale(u, *radius)),
                None => p,
            },
            Surface::Torus { centre, axis, major, minor } => {
                let (_, _, out) = about_axis(p, *centre, *axis);
                let Some(out) = out else { return p };
                let tube = geom::add(*centre, geom::scale(out, *major));
                match geom::unit(geom::sub(p, tube)) {
                    Some(u) => geom::add(tube, geom::scale(u, *minor)),
                    None => p,
                }
            }
        }
    }

    /// How far the body's mesh may be from a point that is truly on this face: planar facets lie
    /// on a plane, while a cylinder's facets cut inside it by up to the chord.
    fn mesh_slack(&self, chord: f64) -> f64 {
        match self {
            Surface::Plane { .. } => 1e-5,
            _ => chord + 1e-5,
        }
    }

    /// Distance from `p` to the untrimmed surface.
    pub fn distance(&self, p: V3) -> f64 {
        let mut d = 0.0;
        self.distances(&[p], |x| d = x);
        d
    }

    /// Each point's [`Surface::distance`], in order. What depends on the surface alone (a cone's
    /// sine and cosine) is worked out once: per point, in WebAssembly, it was much of a fit's time
    /// (decision 77-p2.1).
    pub fn distances(&self, points: &[V3], mut each: impl FnMut(f64)) {
        if let Surface::Cone { apex, axis, half_angle } = self {
            let (s, c) = (half_angle.sin(), half_angle.cos());
            for p in points {
                let v = geom::sub(*p, *apex);
                let h = geom::dot(v, *axis);
                let rho = geom::norm(geom::sub(v, geom::scale(*axis, h)));
                each(cone_nearest_at(rho, h, s, c).1);
            }
            return;
        }
        for p in points {
            each(self.distance_to(*p));
        }
    }

    fn distance_to(&self, p: V3) -> f64 {
        match self {
            Surface::Plane { point, normal } => geom::dot(geom::sub(p, *point), *normal).abs(),
            Surface::Cylinder { origin, axis, radius } => {
                let v = geom::sub(p, *origin);
                let along = geom::dot(v, *axis);
                let radial = geom::norm(geom::sub(v, geom::scale(*axis, along)));
                (radial - radius).abs()
            }
            Surface::Cone { apex, axis, half_angle } => {
                let (h, rho, _) = about_axis(p, *apex, *axis);
                cone_nearest(rho, h, *half_angle).1
            }
            Surface::Sphere { centre, radius } => (geom::norm(geom::sub(p, *centre)) - radius).abs(),
            Surface::Torus { centre, axis, major, minor } => {
                let (h, rho, _) = about_axis(p, *centre, *axis);
                (((rho - major).powi(2) + h * h).sqrt() - minor).abs()
            }
        }
    }
}

/// The surfaces with repeats taken out: many faces of a stacked part lie on one plane, and each
/// is otherwise tried for every point measured (with a nearest-point query each for its trim).
/// Faces on one surface give the same answer, so one of them is enough.
pub fn distinct(surfaces: &[Surface]) -> Vec<Surface> {
    let key = |s: &Surface| -> Vec<i64> {
        let q = |v: f64| (v * 1e8).round() as i64;
        // A direction with its first clear component positive, so n and -n are one.
        let canon = |d: V3| -> V3 {
            let first = d.iter().copied().find(|c| c.abs() > 1e-9).unwrap_or(1.0);
            if first < 0.0 { geom::scale(d, -1.0) } else { d }
        };
        match s {
            Surface::Plane { point, normal } => {
                let n = canon(*normal);
                vec![0, q(n[0]), q(n[1]), q(n[2]), q(geom::dot(n, *point))]
            }
            Surface::Cylinder { origin, axis, radius } => {
                let a = canon(*axis);
                // The axis line's point nearest the origin.
                let o = geom::sub(*origin, geom::scale(a, geom::dot(*origin, a)));
                vec![1, q(a[0]), q(a[1]), q(a[2]), q(o[0]), q(o[1]), q(o[2]), q(*radius)]
            }
            Surface::Cone { apex, axis, half_angle } => {
                vec![2, q(axis[0]), q(axis[1]), q(axis[2]), q(apex[0]), q(apex[1]), q(apex[2]), q(*half_angle)]
            }
            Surface::Sphere { centre, radius } => vec![3, q(centre[0]), q(centre[1]), q(centre[2]), q(*radius)],
            Surface::Torus { centre, axis, major, minor } => {
                let a = canon(*axis);
                vec![4, q(a[0]), q(a[1]), q(a[2]), q(centre[0]), q(centre[1]), q(centre[2]), q(*major), q(*minor)]
            }
        }
    };
    let mut seen = std::collections::HashSet::new();
    surfaces.iter().filter(|s| seen.insert(key(s))).cloned().collect()
}

/// Distance from `p` to the exact surfaces of a body, using `tree` (a mesh of that body, made
/// with chord tolerance `chord`) to find which faces are near: a face counts when its surface
/// passes within `2 * chord` of the mesh point nearest to `p`. A point near no known surface (a
/// face of a kind not listed) falls back to its distance to the mesh.
///
/// Near a face of a kind not listed (a torus, a cone, a spline), the distance to the mesh can be
/// up to `chord` more than the true one, since the mesh's facets cut inside curved faces; that
/// share is taken off, so such a point is judged generously, never harshly. That holds beside a
/// known surface too, when the facet nearest to `p` is on none: a wide chord reaches from a spline
/// fillet to the wall it meets, and the wall's distance is not the body's (decision 9-p17.12). The
/// flag says which way it was measured.
pub fn distance(p: V3, tree: &Tree, surfaces: &[Surface], chord: f64) -> Option<(f64, bool)> {
    let (mesh_d, q, facet) = tree.nearest_triangle(p)?;
    let near = 2.0 * chord + 1e-6;
    // A face counts when its surface passes near the mesh point nearest `p`, and `p` projected
    // onto it lands on the body (within the face's trim, not on its plane beyond its edge).
    let exact = surfaces
        .iter()
        .filter(|s| s.distance(q) <= near)
        .filter(|s| tree.nearest(s.project(p)).is_some_and(|(d, _)| d <= s.mesh_slack(chord)))
        // The true surface is within a chord of the mesh, so a face farther from `p` than the
        // mesh plus a chord is not the surface `p` is on (a cylinder beside a fillet's torus).
        .map(|s| s.distance(p))
        .filter(|d| *d <= mesh_d + chord + 1e-6)
        .fold(f64::INFINITY, f64::min);
    let by_mesh = (mesh_d - chord).max(0.0);
    let listed = || tree.triangle(facet).is_none_or(|t| surfaces.iter().any(|s| t.iter().all(|c| s.distance(*c) <= ON)));
    Some(if exact.is_finite() && (exact <= by_mesh || listed()) { (exact, true) } else { (by_mesh, false) })
}

/// How far `p` is off the body as the mesh at that very place says: the distance to the mesh, less
/// how far the mesh's nearest point is inside the surface its own facet stands for. [`distance`] is
/// generous: it allows the chord of the whole mesh, and takes the body's other surfaces past their
/// edges as far as that chord. What fits there and not here is in doubt (decision 160-p4t.1).
pub fn distance_here(p: V3, tree: &Tree, surfaces: &[Surface]) -> Option<f64> {
    let (d, q, facet) = tree.nearest_triangle(p)?;
    let inside = tree.triangle(facet).and_then(|t| own_surface(t, surfaces)).map_or(0.0, |s| surfaces[s].distance(q));
    Some((d - inside).max(0.0))
}

/// `p`, a point of a body's mesh made with chord tolerance `chord`, moved onto the nearest of
/// the body's exact surfaces within that chord (itself when none is): a facet's middle lies
/// inside a curved face by up to the chord, and measured as it is it makes the body look
/// farther from what it is compared with the coarser its mesh.
pub fn onto(p: V3, surfaces: &[Surface], chord: f64) -> V3 {
    surfaces
        .iter()
        .map(|s| (s.distance(p), s))
        .filter(|(d, _)| *d <= chord + 1e-6)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map_or(p, |(_, s)| s.project(p))
}

/// The facets of a body's mesh cut until no edge is over `max_len` long, at most `limit` of them
/// (as [`crate::deviation::split_long`] does), with each new corner on the body: on the surface its
/// own facet lies on, and where the cut edge is shared with another face, on both faces' surfaces.
/// A cut's corner is inside a curved face by up to the mesh's chord, and there the nearest surface
/// can be another face's, carried on past its edge: [`onto`] moved such a point off the body and
/// the check counted it as beyond tolerance (decision 129-p13.1).
pub fn split_on(tris: &[[V3; 3]], surfaces: &[Surface], max_len: f64, limit: usize) -> Vec<[V3; 3]> {
    let long = |t: &[V3; 3], k: usize| geom::norm(geom::sub(t[k], t[(k + 1) % 3]));
    let key = |t: &[V3; 3], k: usize| {
        let q = |p: V3| p.map(|c| (c * 1e6).round() as i64);
        let (a, b) = (q(t[k]), q(t[(k + 1) % 3]));
        (a.min(b), a.max(b))
    };
    // The surface of each facet that is cut, and those on either side of each edge that is.
    let own: Vec<Option<usize>> = tris.iter().map(|t| (0..3).any(|k| long(t, k) > max_len).then(|| own_surface(t, surfaces)).flatten()).collect();
    let mut beside: std::collections::HashMap<_, Vec<Option<usize>>> = std::collections::HashMap::new();
    for (t, own) in tris.iter().zip(&own) {
        (0..3).filter(|&k| long(t, k) > max_len).for_each(|k| beside.entry(key(t, k)).or_default().push(*own));
    }
    type Sides = Option<(usize, usize)>;
    let mut todo: Vec<([V3; 3], [Sides; 3], Option<usize>)> = tris
        .iter()
        .zip(&own)
        .map(|(t, own)| {
            let sides = [0, 1, 2].map(|k| {
                let own = (*own)?;
                match beside.get(&key(t, k))?.iter().find(|o| **o != Some(own)) {
                    Some(Some(other)) => Some((own.min(*other), own.max(*other))),
                    // The face beside it is of a kind that isn't known, so neither is their edge.
                    Some(None) => None,
                    None => Some((own, own)),
                }
            });
            (*t, sides, *own)
        })
        .collect();
    let mut out = Vec::with_capacity(tris.len());
    while let Some((t, sides, own)) = todo.pop() {
        let (k, longest) = (0..3).map(|k| (k, long(&t, k))).fold((0, 0.0), |m, e| if e.1 > m.1 { e } else { m });
        if longest <= max_len || out.len() + todo.len() + 2 > limit {
            out.push(t);
            continue;
        }
        let (a, b, c) = (t[k], t[(k + 1) % 3], t[(k + 2) % 3]);
        let middle = geom::scale(geom::add(a, b), 0.5);
        let on = sides[k].and_then(|(i, j)| Some(on_both(middle, surfaces.get(i)?, surfaces.get(j)?)));
        // An edge's true middle is near the chord's: anything else is another crossing.
        let m = on.filter(|p| geom::norm(geom::sub(*p, middle)) <= 0.5 * longest).unwrap_or(middle);
        let inner = own.map(|o| (o, o));
        todo.push(([a, m, c], [sides[k], inner, sides[(k + 2) % 3]], own));
        todo.push(([m, b, c], [sides[k], sides[(k + 1) % 3], inner], own));
    }
    out
}

/// `p` moved onto two surfaces at once, by turns, or onto the one they both are.
fn on_both(p: V3, a: &Surface, b: &Surface) -> V3 {
    let mut p = a.project(p);
    for _ in 0..100 {
        if b.distance(p) <= 0.1 * ON {
            break;
        }
        p = a.project(b.project(p));
    }
    p
}

/// The surface a facet's corners all lie on; of several, the one that faces most as it does.
fn own_surface(t: &[V3; 3], surfaces: &[Surface]) -> Option<usize> {
    let n = geom::unit(geom::cross(geom::sub(t[1], t[0]), geom::sub(t[2], t[0])))?;
    let middle = geom::scale(geom::add(geom::add(t[0], t[1]), t[2]), 1.0 / 3.0);
    let along = |s: &Surface| s.normal(middle).map_or(0.0, |m| geom::dot(m, n).abs());
    surfaces.iter().enumerate().filter(|(_, s)| t.iter().all(|c| s.distance(*c) <= ON)).max_by(|a, b| along(a.1).total_cmp(&along(b.1))).map(|x| x.0)
}

/// A mesh's corner this near a surface, in mm, is on it.
const ON: f64 = 1e-5;

/// [`distance`] for many points, summed up.
pub fn one_way_exact(points: &[V3], tree: &Tree, surfaces: &[Surface], chord: f64, tolerance: f64) -> OneWay {
    OneWay::of(points.iter().filter_map(|&p| Some((p, distance(p, tree, surfaces, chord)?.0))), tolerance)
}

#[cfg(test)]
mod tests {
    #[test]
    fn normals_are_square_to_each_surface() {
        use super::*;
        let a = [0.0, 0.0, 1.0];
        let cases = [
            (Surface::Cylinder { origin: [0.0; 3], axis: a, radius: 2.0 }, [2.0, 0.0, 5.0], [1.0, 0.0, 0.0]),
            (Surface::Sphere { centre: [0.0; 3], radius: 3.0 }, [0.0, 3.0, 0.0], [0.0, 1.0, 0.0]),
            (Surface::Torus { centre: [0.0; 3], axis: a, major: 10.0, minor: 2.0 }, [10.0, 0.0, 2.0], [0.0, 0.0, 1.0]),
            // A 45° cone from the apex upwards: at (1, 0, 1) its normal is (1, 0, -1)/√2.
            (Surface::Cone { apex: [0.0; 3], axis: a, half_angle: std::f64::consts::FRAC_PI_4 }, [1.0, 0.0, 1.0], [std::f64::consts::FRAC_1_SQRT_2, 0.0, -std::f64::consts::FRAC_1_SQRT_2]),
        ];
        for (s, p, want) in cases {
            let n = s.normal(p).unwrap_or([0.0; 3]);
            assert!(geom::dot(n, want).abs() > 1.0 - 1e-12, "{s:?}: {n:?}");
        }
    }

    use super::*;
    use crate::mesh::tests::box_soup;

    #[test]
    fn a_cut_facet_stays_on_its_own_face() {
        // A facet 20 mm long across 10° of a tube of radius 30, and beside it the surface of a
        // boss, carried on under the tube's: the facet's middle is nearer that one.
        let a = [0.0, 0.0, 1.0];
        let wall = |radius: f64| Surface::Cylinder { origin: [0.0; 3], axis: a, radius };
        let (own, other) = (wall(30.0), wall(29.9));
        let at = |deg: f64, z: f64| [30.0 * deg.to_radians().cos(), 30.0 * deg.to_radians().sin(), z];
        let facet = [at(0.0, 0.0), at(10.0, 0.0), at(10.0, 20.0)];
        let surfaces = [other.clone(), own.clone()];
        let worst = |tris: &[[V3; 3]]| tris.iter().flatten().map(|p| own.distance(onto(*p, &surfaces, 0.12))).fold(0.0, f64::max);
        assert!(worst(&crate::deviation::split_long(&[facet], 3.0, 1000)) > 0.09);
        let cut = split_on(&[facet], &surfaces, 3.0, 1000);
        assert!(cut.len() > 10 && worst(&cut) < 1e-9, "{} pieces, {} off", cut.len(), worst(&cut));
        // On no surface it knows, a facet is cut as it was.
        assert_eq!(split_on(&[facet], &[other], 3.0, 1000), crate::deviation::split_long(&[facet], 3.0, 1000));
    }

    #[test]
    fn a_cut_edge_stays_on_both_its_faces() {
        // The rim where a cone meets a flat top, one facet each, 12° of it: on the cone alone the
        // cut's corner rises over the top, and on the top alone it hangs in the hole.
        let cone = Surface::Cone { apex: [0.0; 3], axis: [0.0, 0.0, 1.0], half_angle: std::f64::consts::FRAC_PI_4 };
        let top = Surface::Plane { point: [0.0, 0.0, 30.0], normal: [0.0, 0.0, 1.0] };
        let at = |r: f64, deg: f64| [r * deg.to_radians().cos(), r * deg.to_radians().sin(), 30.0];
        let below = geom::scale(at(30.0, 6.0), 0.9);
        let facets = [[at(30.0, 0.0), at(30.0, 12.0), at(40.0, 6.0)], [at(30.0, 12.0), at(30.0, 0.0), below]];
        let rim = |tris: &[[V3; 3]]| -> Vec<f64> {
            let on: Vec<V3> = tris.iter().flatten().copied().filter(|p| p[0].hypot(p[1]) < 30.5 && p[2] > 29.5).collect();
            on.iter().map(|p| (p[0].hypot(p[1]) - 30.0).abs().max((p[2] - 30.0).abs())).collect()
        };
        let surfaces = [cone, top];
        for facets in [facets, [facets[1], facets[0]]] {
            let cut = rim(&split_on(&facets, &surfaces, 4.0, 1000));
            assert!(cut.len() > 4 && cut.iter().all(|d| *d < 1e-5), "{cut:?}");
        }
        assert!(rim(&crate::deviation::split_long(&facets, 4.0, 1000)).iter().any(|d| *d > 0.1));
        // With no known surface on the other side, the corner is where the chord has it.
        let one = rim(&split_on(&facets, &surfaces[1..], 4.0, 1000));
        assert!(one.iter().any(|d| *d > 0.1), "{one:?}");
    }

    #[test]
    fn a_groove_shallower_than_the_mesh_is_coarse_is_seen() {
        // A tube of radius 30 with a groove 0.5 mm deep, and a point where the wall would go on.
        let wall = |radius: f64| Surface::Cylinder { origin: [0.0; 3], axis: [0.0, 0.0, 1.0], radius };
        let at = |r: f64, deg: f64, z: f64| [r * deg.to_radians().cos(), r * deg.to_radians().sin(), z];
        let strip = |r: f64, from: f64, to: f64| [[at(r, from, 0.0), at(r, to, 0.0), at(r, to, 9.0)], [at(r, from, 0.0), at(r, to, 9.0), at(r, from, 9.0)]];
        let tree = Tree::new([strip(29.5, 0.0, 6.0), strip(30.0, 6.0, 18.0)].concat());
        let surfaces = [wall(30.0), wall(29.5)];
        let over = at(30.0, 3.0, 4.0);
        assert!(distance(over, &tree, &surfaces, 0.6).is_some_and(|(d, listed)| d < 1e-9 && listed));
        assert!(distance_here(over, &tree, &surfaces).is_some_and(|d| (d - 0.5).abs() < 0.05));
        // On the wall itself the facet lies 0.16 mm inside it, which is no fault of the body.
        let on = at(30.0, 12.0, 4.0);
        assert!(tree.nearest(on).is_some_and(|(d, _)| d > 0.15) && distance_here(on, &tree, &surfaces).is_some_and(|d| d < 1e-3));
        // Without the wall's surface nothing is allowed.
        assert!(distance_here(on, &tree, &surfaces[1..]).is_some_and(|d| d > 0.15));
    }

    #[test]
    fn a_wall_just_off_is_off_all_along_beside_another_surface() {
        // The part's tube has radius 30 and the body's 30.06, with a tolerance of 0.05. A surface
        // of radius 30 beside it would take the cut's corners, and hide them.
        let wall = |radius: f64| Surface::Cylinder { origin: [0.0; 3], axis: [0.0, 0.0, 1.0], radius };
        let at = |r: f64, deg: f64, z: f64| [r * deg.to_radians().cos(), r * deg.to_radians().sin(), z];
        let part: Vec<[V3; 3]> = (-20..120).flat_map(|i| {
            let (a, b) = (0.1 * f64::from(i), 0.1 * f64::from(i + 1));
            [[at(30.0, a, -5.0), at(30.0, b, -5.0), at(30.0, b, 25.0)], [at(30.0, a, -5.0), at(30.0, b, 25.0), at(30.0, a, 25.0)]]
        }).collect();
        let part = Tree::new(part);
        let facet = [at(30.06, 0.0, 0.0), at(30.06, 10.0, 0.0), at(30.06, 10.0, 20.0)];
        let surfaces = [wall(30.0), wall(30.06)];
        // The least any new corner is off the part.
        let least = |tris: &[[V3; 3]]| tris.iter().flatten().filter(|p| !facet.contains(p)).filter_map(|p| part.nearest(onto(*p, &surfaces, 0.12))).map(|n| n.0).fold(f64::INFINITY, f64::min);
        assert!(least(&crate::deviation::split_long(&[facet], 3.0, 1000)) < 0.01);
        assert!(least(&split_on(&[facet], &surfaces, 3.0, 1000)) > 0.055);
    }

    #[test]
    fn a_facet_point_goes_onto_its_cylinder_and_a_far_one_stays() {
        let c = Surface::Cylinder { origin: [0.0; 3], axis: [0.0, 0.0, 1.0], radius: 5.0 };
        let p = onto([4.99, 0.0, 1.0], std::slice::from_ref(&c), 0.02);
        assert!((p[0] - 5.0).abs() < 1e-12 && p[1].abs() < 1e-12 && (p[2] - 1.0).abs() < 1e-12, "{p:?}");
        assert_eq!(onto([4.9, 0.0, 1.0], &[c], 0.02), [4.9, 0.0, 1.0]);
    }

    #[test]
    fn repeated_surfaces_count_once() {
        let a = Surface::Plane { point: [0.0, 0.0, 2.0], normal: [0.0, 0.0, 1.0] };
        let b = Surface::Plane { point: [5.0, -3.0, 2.0], normal: [0.0, 0.0, -1.0] };
        let c = Surface::Plane { point: [0.0, 0.0, 2.5], normal: [0.0, 0.0, 1.0] };
        let d = Surface::Cylinder { origin: [1.0, 1.0, 0.0], axis: [0.0, 0.0, 1.0], radius: 3.0 };
        let e = Surface::Cylinder { origin: [1.0, 1.0, 7.0], axis: [0.0, 0.0, -1.0], radius: 3.0 };
        assert_eq!(distinct(&[a.clone(), b, c.clone(), d.clone(), e]), vec![a, c, d]);
    }

    #[test]
    fn distances() {
        let c = Surface::Cylinder { origin: [0.0; 3], axis: [0.0, 0.0, 1.0], radius: 2.0 };
        assert!((c.distance([3.0, 0.0, 7.0]) - 1.0).abs() < 1e-12);
        assert!((c.distance([0.0, 0.0, 0.0]) - 2.0).abs() < 1e-12);
        let p = Surface::Plane { point: [0.0, 0.0, 1.0], normal: [0.0, 0.0, 1.0] };
        assert!((p.distance([5.0, 5.0, -1.0]) - 2.0).abs() < 1e-12);
    }

    #[test]
    fn cone_sphere_and_torus_distances() {
        // The chamfer cone of a Ø20 bar's C1.5 bottom edge, as SolidCraft reports it: apex 8.5 mm
        // below the bottom on the axis, 45°.
        let cone = Surface::Cone { apex: [0.0, 0.0, -8.5], axis: [0.0, 0.0, 1.0], half_angle: 45f64.to_radians() };
        // A point on it (radius 9.25 at z = 0.75) and one 0.1 mm out along its normal.
        let on = [9.25, 0.0, 0.75];
        assert!(cone.distance(on) < 1e-12);
        let n = [std::f64::consts::FRAC_1_SQRT_2, 0.0, -std::f64::consts::FRAC_1_SQRT_2];
        let off = geom::add(on, geom::scale(n, 0.1));
        assert!((cone.distance(off) - 0.1).abs() < 1e-12);
        assert!(geom::norm(geom::sub(cone.project(off), on)) < 1e-12);
        let sphere = Surface::Sphere { centre: [0.0, 0.0, 15.0], radius: 4.0 };
        assert!((sphere.distance([0.0, 0.0, 20.0]) - 1.0).abs() < 1e-12);
        assert!(geom::norm(geom::sub(sphere.project([0.0, 3.0, 15.0]), [0.0, 4.0, 15.0])) < 1e-12);
        // An R3 round on a Ø20 bar's top edge: the tube's centre circle has radius 7 at z = 12.
        let torus = Surface::Torus { centre: [0.0, 0.0, 12.0], axis: [0.0, 0.0, 1.0], major: 7.0, minor: 3.0 };
        assert!(torus.distance([10.0, 0.0, 12.0]) < 1e-12);
        assert!(torus.distance([0.0, 7.0, 15.0]) < 1e-12);
        assert!((torus.distance([0.0, 7.0, 15.5]) - 0.5).abs() < 1e-12);
        assert!(geom::norm(geom::sub(torus.project([11.0, 0.0, 12.0]), [10.0, 0.0, 12.0])) < 1e-12);
    }

    #[test]
    fn exact_distance_ignores_the_mesh_chord() {
        // A box's mesh is exact, so check a point a little above its top: 0.003 from the top plane.
        let tree = Tree::new(box_soup([0.0; 3], [10.0, 10.0, 1.0]).triangles);
        let top = Surface::Plane { point: [0.0, 0.0, 1.0], normal: [0.0, 0.0, 1.0] };
        let side = Surface::Plane { point: [0.0; 3], normal: [1.0, 0.0, 0.0] };
        let w = one_way_exact(&[[5.0, 5.0, 1.003]], &tree, &[top, side], 0.01, 0.002);
        assert!((w.max - 0.003).abs() < 1e-12);
        assert_eq!(w.beyond, 1);
    }

    #[test]
    fn a_point_on_a_face_not_listed_is_not_measured_from_the_wall_beside_it() {
        // Two walls, one of them bent a little, that meet in a rounded edge, 2 mm in radius, in
        // three facets. The round is not listed, as a spline's face isn't.
        let at = |deg: f64, z: f64| [8.0 + 2.0 * deg.to_radians().cos(), 8.0 + 2.0 * deg.to_radians().sin(), z];
        let outline = |z: f64| [[10.0, 0.0, z], at(0.0, z), at(30.0, z), at(60.0, z), at(90.0, z), [0.0, 10.0, z]];
        let (low, high) = (outline(0.0), outline(10.0));
        let tris: Vec<[V3; 3]> = (0..5).flat_map(|i| [[low[i], low[i + 1], high[i + 1]], [low[i], high[i + 1], high[i]]]).collect();
        let tree = Tree::new(tris);
        let bent = 10.0 - (1e6f64 - 16.0).sqrt();
        let walls = [Surface::Cylinder { origin: [bent, 4.0, 0.0], axis: [0.0, 0.0, 1.0], radius: 1000.0 }, Surface::Plane { point: [0.0, 10.0, 0.0], normal: [0.0, 1.0, 0.0] }];
        // The round's middle is 0.59 mm from either wall, and on the body.
        let (off, exact) = distance(at(45.0, 5.0), &tree, &walls, 0.6).unwrap();
        assert!(off == 0.0 && !exact, "{off} {exact}");
        // Where the round begins, and on a wall, the walls count as before.
        assert_eq!(distance([10.0, 8.0, 5.0], &tree, &walls, 0.6).map(|x| x.1), Some(true));
        let (off, exact) = distance([bent + 1000.3, 4.0, 5.0], &tree, &walls, 0.6).unwrap();
        assert!((off - 0.3).abs() < 1e-9 && exact, "{off} {exact}");
        // Off the round by more than the chord still counts.
        let (off, _) = distance([10.5, 10.5, 5.0], &tree, &walls, 0.6).unwrap();
        assert!(off > 0.4, "{off}");
    }
}
