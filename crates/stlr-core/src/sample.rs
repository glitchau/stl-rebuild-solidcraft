//! The STL's test points (DESIGN.md §4.5, milestone T1): points on both sides of its surface and
//! through its volume, each known to be inside or outside the STL. A solid is then compared with
//! the STL both ways by classifying the same points against it: a slot left uncut puts the
//! points in the slot's air inside the solid, and a missing boss puts the points in the boss
//! outside it, though every STL vertex may still lie on the solid's surface (decision 216).
//!
//! - **Surface points** stand off each sampled facet along its normal, one outside and one inside.
//!   The stand-off is twice the tolerance plus the facet's own sag (a chord of a curved face lies
//!   inside the true surface), so a solid within tolerance never puts one on the wrong side. Each
//!   is labelled by construction, and kept only when its own facet is still the STL's nearest
//!   (near a thin wall or a concave corner the point would have crossed another face). Each
//!   stands for its share of the STL's area.
//! - **Volume points** fill the STL's box on a jittered grid, each labelled by its winding number
//!   ([`Mesh::contains`]) and standing for its share of the box's volume.

use crate::deviation::Tree;
use crate::geom::{self, V3};
use crate::mesh::Mesh;

/// Where a point was sampled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Band {
    /// Off the surface, along a facet's normal.
    Surface,
    /// In the STL's box.
    Volume,
}

#[derive(Clone, Copy, Debug)]
pub struct Point {
    pub p: V3,
    /// Inside the STL.
    pub inside: bool,
    pub band: Band,
    /// The area (surface points, mm²) or volume (volume points, mm³) it stands for.
    pub weight: f64,
}

/// Facets meeting at less than this bend are one smooth surface, whose chords sag.
const SMOOTH_DEG: f64 = 30.0;

/// The test points of `mesh`: at most `surface` facets sampled (two points each) and about
/// `volume` volume points, fewer on a big mesh (`budget` bounds the passes over its facets). On a
/// closed mesh a pass labels a whole column of points, so the budget bounds columns × facets, and
/// a column holds about the cube root of the points; on an open one each point's winding number is
/// a pass of its own (decision 243). Deterministic: the same mesh gives the same points.
pub fn points(mesh: &Mesh, tolerance: f64, surface: usize, volume: usize, budget: f64) -> Vec<Point> {
    let mut out = surface_points(mesh, tolerance, surface);
    let passes = budget / mesh.triangles.len().max(1) as f64;
    let st = mesh.stats();
    let cap = if st.open_edges == 0 && st.nonmanifold_edges == 0 { passes.powf(1.5) } else { passes };
    out.extend(volume_points(mesh, volume.min(cap as usize)));
    out
}

/// The R2 sequence (Roberts): well spread fractions in the unit square.
fn r2(i: usize) -> (f64, f64) {
    const G: f64 = 1.324_717_957_244_746;
    let (a, b) = (1.0 / G, 1.0 / (G * G));
    ((0.5 + a * i as f64).fract(), (0.5 + b * i as f64).fract())
}

/// The surface points within the box from `lo` to `hi`, `count` facets sampled of those that reach
/// into it and are `of` what is asked for: a feature too small for [`points`], which has one facet
/// for every thousandth of the part.
pub fn points_in(mesh: &Mesh, tolerance: f64, (lo, hi): (V3, V3), count: usize, of: &dyn Fn(usize) -> bool) -> Vec<Point> {
    let near = |t: usize| mesh.corners(t).is_some_and(|c| (0..3).all(|k| c.iter().any(|p| p[k] >= lo[k]) && c.iter().any(|p| p[k] <= hi[k])));
    let mut out = surface_points_of(mesh, tolerance, count, &near, of);
    out.retain(|q| (0..3).all(|k| q.p[k] >= lo[k] && q.p[k] <= hi[k]));
    out
}

fn surface_points(mesh: &Mesh, tolerance: f64, count: usize) -> Vec<Point> {
    surface_points_of(mesh, tolerance, count, &|_| true, &|_| true)
}

/// Points off the facets `on`, each nearest to its own of the facets `near`.
fn surface_points_of(mesh: &Mesh, tolerance: f64, count: usize, near: &dyn Fn(usize) -> bool, on: &dyn Fn(usize) -> bool) -> Vec<Point> {
    // Only the facets' numbers: their corners are in the tree, and a big mesh has no room for more
    // copies of itself (decision 423-p4.1).
    let tris: Vec<u32> = (0..mesh.triangles.len()).filter(|&t| near(t)).filter(|&t| mesh.corners(t).is_some() && mesh.normal_area(t).is_some_and(|n| n.1 > 0.0)).filter_map(|t| u32::try_from(t).ok()).collect();
    let total: f64 = tris.iter().map(|&t| t as usize).filter(|&t| on(t)).filter_map(|t| mesh.normal_area(t)).map(|n| n.1).sum();
    if tris.is_empty() || total <= 0.0 || count == 0 {
        return Vec::new();
    }
    let neighbours = mesh.neighbours();
    let smooth = SMOOTH_DEG.to_radians();
    let tree = Tree::new(tris.iter().filter_map(|&t| mesh.corners(t as usize)).collect());
    let step = total / count as f64;
    let mut out = Vec::with_capacity(2 * count);
    // Stratified by area: the k-th point falls where the running area passes (k + 0.5) steps.
    let (mut run, mut k) = (0.0, 0usize);
    for (i, t) in tris.iter().map(|&t| t as usize).enumerate().filter(|&(_, t)| on(t)) {
        let (Some(c), Some((n, area))) = (mesh.corners(t), mesh.normal_area(t)) else { continue };
        run += area;
        while k < count && (k as f64 + 0.5) * step <= run {
            let (mut u, mut v) = r2(k);
            if u + v > 1.0 {
                (u, v) = (1.0 - u, 1.0 - v);
            }
            k += 1;
            let at = geom::add(c[0], geom::add(geom::scale(geom::sub(c[1], c[0]), u), geom::scale(geom::sub(c[2], c[0]), v)));
            let bend = neighbours
                .get(t)
                .into_iter()
                .flatten()
                .flatten()
                .filter_map(|m| mesh.normal_area(*m as usize))
                .map(|(m, _)| geom::dot(n, m).clamp(-1.0, 1.0).acos())
                .filter(|a| *a < smooth)
                .fold(0.0, f64::max);
            let long = [(0, 1), (1, 2), (2, 0)].iter().map(|&(a, b)| geom::norm(geom::sub(c[a], c[b]))).fold(0.0, f64::max);
            let d = 2.0 * (tolerance + long * bend / 8.0);
            for (sign, inside) in [(1.0, false), (-1.0, true)] {
                let p = geom::add(at, geom::scale(n, sign * d));
                // Its own facet must still be the nearest: else it crossed another face.
                if tree.nearest_triangle(p).is_some_and(|(dist, _, j)| j == i || dist >= 0.75 * d) {
                    out.push(Point { p, inside, band: Band::Surface, weight: step });
                }
            }
        }
    }
    out
}

fn volume_points(mesh: &Mesh, count: usize) -> Vec<Point> {
    let stats = mesh.stats();
    let (lo, hi) = (stats.bbox_min, stats.bbox_max);
    let size = geom::sub(hi, lo);
    let box_volume = size[0] * size[1] * size[2];
    if count == 0 || box_volume <= 0.0 {
        return Vec::new();
    }
    // A grid of cells of equal sides near the box's own proportions, one jittered point a cell.
    let side = (box_volume / count as f64).cbrt();
    let n = size.map(|s| ((s / side).round() as usize).max(1));
    let cells = n[0] * n[1] * n[2];
    let weight = box_volume / cells as f64;
    let mut out = Vec::with_capacity(cells);
    // A closed mesh: each column's points share one (x, y), and one ray up the column finds every
    // crossing, each +1 or -1 by its facet's facing; the sum above a point is its winding number
    // (a pass over the facets per column, not per point: golden arch-rack's 79k facets took 10 s
    // point by point). Overlapping shells count as inside, as by winding number; parity would
    // not (the user's HYDRO_6_1). An open mesh keeps the solid-angle winding number.
    let closed = { let st = mesh.stats(); st.open_edges == 0 && st.nonmanifold_edges == 0 };
    let tris: Vec<[V3; 3]> = if closed { (0..mesh.triangles.len()).filter_map(|t| mesh.corners(t)).collect() } else { Vec::new() };
    let mut k = 0usize;
    for i in 0..n[0] {
        for j in 0..n[1] {
            let (a, b) = r2(k);
            k += 1;
            let x = lo[0] + (i as f64 + 0.2 + 0.6 * a) / n[0] as f64 * size[0];
            let y = lo[1] + (j as f64 + 0.2 + 0.6 * b) / n[1] as f64 * size[1];
            let crossings = if closed { Some(column_crossings(&tris, x, y)) } else { None };
            for l in 0..n[2] {
                let c = (0.5 + 0.618_033_988_749_895 * (k * 31 + l) as f64).fract();
                let z = lo[2] + (l as f64 + 0.2 + 0.6 * c) / n[2] as f64 * size[2];
                let p = [x, y, z];
                let inside = match &crossings {
                    Some(zs) => zs.iter().filter(|h| h.0 > z).map(|h| h.1).sum::<i32>() > 0,
                    None => mesh.contains(p),
                };
                out.push(Point { p, inside, band: Band::Volume, weight });
            }
        }
    }
    out
}

/// The heights where the vertical line through (x, y) crosses the facets, each with +1 where the
/// facet faces up (the line leaves the solid going up) and -1 where it faces down.
pub(crate) fn column_crossings(tris: &[[V3; 3]], x: f64, y: f64) -> Vec<(f64, i32)> {
    let mut out = Vec::new();
    for t in tris {
        let [a, b, c] = *t;
        // Barycentric coordinates of (x, y) in the facet's projection.
        let det = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
        if det.abs() < 1e-14 {
            continue;
        }
        let u = ((x - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (y - a[1])) / det;
        let v = ((b[0] - a[0]) * (y - a[1]) - (x - a[0]) * (b[1] - a[1])) / det;
        if u < 0.0 || v < 0.0 || u + v > 1.0 {
            continue;
        }
        out.push((a[2] + u * (b[2] - a[2]) + v * (c[2] - a[2]), if det > 0.0 { 1 } else { -1 }));
    }
    out
}

/// How a solid compares with the STL at its points, given whether the solid holds each one
/// (`None`: unknown, left out; a point on the solid's surface counts as held by neither).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Comparison {
    /// The STL's area whose stand-off points the solid gets wrong, as a share of the area sampled.
    pub surface_share: f64,
    /// Of it, where the STL has material the solid lacks (mm², area weight).
    pub surface_missing: f64,
    /// Where the solid has material the STL lacks.
    pub surface_extra: f64,
    /// Volume the STL has and the solid lacks, and the reverse (mm³, estimated).
    pub volume_missing: f64,
    pub volume_extra: f64,
    /// Both volumes over the STL's volume.
    pub volume_share: f64,
}

impl Comparison {
    /// The STL's area (mm²) and volume (mm³) the solid gets wrong. Unlike the shares, neither moves
    /// when a point the solid gets right becomes unknown (decision 129-p19.2).
    pub fn wrong(&self) -> (f64, f64) {
        (self.surface_missing + self.surface_extra, self.volume_missing + self.volume_extra)
    }
}

pub fn compare(points: &[Point], held: &[Option<Held>], stl_volume: f64) -> Comparison {
    let mut c = Comparison::default();
    let mut surface_total = 0.0;
    for (pt, h) in points.iter().zip(held) {
        let Some(h) = h else { continue };
        let wrong = match h {
            Held::Inside => !pt.inside,
            Held::Outside => pt.inside,
            Held::On => true,
        };
        if pt.band == Band::Surface {
            surface_total += pt.weight;
        }
        if !wrong {
            continue;
        }
        match (pt.band, pt.inside) {
            (Band::Surface, true) => c.surface_missing += pt.weight,
            (Band::Surface, false) => c.surface_extra += pt.weight,
            (Band::Volume, true) => c.volume_missing += pt.weight,
            (Band::Volume, false) => c.volume_extra += pt.weight,
        }
    }
    // Each sampled facet has a point on each side, so the area sampled is half the points'
    // weight: a slot left uncut gets only its air side wrong, and counts its whole wall area.
    if surface_total > 0.0 {
        c.surface_share = ((c.surface_missing + c.surface_extra) / (0.5 * surface_total)).min(1.0);
    }
    if stl_volume > 0.0 {
        c.volume_share = (c.volume_missing + c.volume_extra) / stl_volume;
    }
    c
}

/// Where a point lies against a solid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    Inside,
    Outside,
    On,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::box_soup;

    fn cube() -> Mesh {
        Mesh::weld(&box_soup([0.0; 3], [10.0, 20.0, 5.0]), 1e-9)
    }

    #[test]
    fn points_are_labelled_by_side() {
        let m = cube();
        let pts = points(&m, 0.05, 400, 300, 1e9);
        assert!(pts.iter().filter(|p| p.band == Band::Surface).count() >= 700, "corners drop a few");
        for p in &pts {
            let inside_box = p.p.iter().zip([10.0, 20.0, 5.0]).all(|(x, h)| *x > 0.0 && *x < h);
            assert_eq!(p.inside, inside_box, "{p:?}");
        }
        let vol: f64 = pts.iter().filter(|p| p.band == Band::Volume).map(|p| p.weight).sum();
        assert!((vol - 1000.0).abs() < 1e-6);
    }

    #[test]
    fn a_closed_meshs_budget_bounds_its_columns_not_its_points() {
        // A cube of 12 facets with a budget of 100 passes over them: an open mesh's points would
        // each be a pass (100 points); a closed one's columns are, so 1,000 points fit.
        let m = cube();
        let volume = |pts: &[Point]| pts.iter().filter(|p| p.band == Band::Volume).count();
        let pts = points(&m, 0.05, 0, 1000, 100.0 * 12.0);
        assert!(volume(&pts) >= 800, "{}", volume(&pts));
        // A tighter budget still holds it back.
        let pts = points(&m, 0.05, 0, 1000, 10.0 * 12.0);
        assert!(volume(&pts) <= 60, "{}", volume(&pts));
    }

    #[test]
    fn a_right_point_that_becomes_unknown_leaves_the_area_wrong_as_it_was() {
        let pts = points(&cube(), 0.05, 400, 300, 1e9);
        let mut held: Vec<_> = pts.iter().map(|p| Some(if p.inside { Held::Inside } else { Held::Outside })).collect();
        let on: Vec<usize> = (0..pts.len()).filter(|&i| pts[i].band == Band::Surface).collect();
        held[on[0]] = Some(Held::On);
        let before = compare(&pts, &held, 1000.0);
        held[on[1]] = None;
        let after = compare(&pts, &held, 1000.0);
        assert!(before.wrong().0 > 0.0 && after.surface_share > before.surface_share);
        assert_eq!(after.wrong(), before.wrong());
    }

    #[test]
    fn a_solid_compares_both_ways() {
        let m = cube();
        let pts = points(&m, 0.05, 400, 300, 1e9);
        let exact: Vec<Option<Held>> = pts.iter().map(|p| Some(if p.inside { Held::Inside } else { Held::Outside })).collect();
        assert_eq!(compare(&pts, &exact, 1000.0).surface_share, 0.0);
        // A solid that also fills the space above z = 5 up to z = 6: the top's outside points are
        // wrong, and the extra slab's volume is not in the box (so not counted there).
        let taller: Vec<Option<Held>> = pts.iter().map(|p| Some(if p.p[2] > 0.0 && p.p[2] < 6.0 && p.p.iter().zip([10.0, 20.0]).all(|(x, h)| *x > 0.0 && *x < h) { Held::Inside } else { Held::Outside })).collect();
        let c = compare(&pts, &taller, 1000.0);
        assert!(c.surface_extra > 150.0 && c.surface_missing == 0.0, "{c:?}");
        // The top is 200 of the cube's 700 mm²: wrong on its air side only, it counts whole.
        assert!((c.surface_share - 200.0 / 700.0).abs() < 0.03, "{c:?}");
        // A solid missing its top half: missing both on the surface and in the volume.
        let short: Vec<Option<Held>> = pts.iter().map(|p| Some(if p.inside && p.p[2] < 2.5 { Held::Inside } else { Held::Outside })).collect();
        let c = compare(&pts, &short, 1000.0);
        assert!(c.surface_missing > 0.0 && (c.volume_missing - 500.0).abs() < 60.0, "{c:?}");
    }
}
