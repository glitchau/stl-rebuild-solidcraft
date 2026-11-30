//! 2.5D analysis: is the part a stack of prisms along one direction, and at which heights does its
//! cross-section change?
//!
//! In an STL exported from CAD, a part extruded along `d` has only two kinds of triangle: walls,
//! whose normal is square to `d` (planar walls and the facets of cylinders whose axis is `d`), and
//! caps, whose normal is `±d`. The cap heights along `d` are the levels; between two levels the
//! cross-section is constant, so one sketch of it and one extrude rebuild that slab exactly.

use crate::geom::{self, V3};
use crate::mesh::Mesh;
use crate::segment::{self, Patches};

/// How far from square or parallel a triangle's normal may be and still count (sine of the angle).
/// Float32 STL coordinates put about 1e-6 of noise on a facet's normal; 1e-3 is about 0.06°.
pub const ANGLE_TOL: f64 = 1e-3;

#[derive(Debug, Clone, PartialEq)]
pub struct Direction {
    /// Unit direction, pointing along its largest world component's positive sense.
    pub d: V3,
    /// Share of the surface area that is wall or cap for this direction: 1 for a 2.5D part.
    pub fit: f64,
    /// Area of the caps (normal ±d).
    pub cap_area: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Slab {
    /// Heights along `d` (`p · d`) of the slab's bottom and top.
    pub from: f64,
    pub to: f64,
}

impl Slab {
    pub fn mid(&self) -> f64 {
        0.5 * (self.from + self.to)
    }
    pub fn thickness(&self) -> f64 {
        self.to - self.from
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Prism {
    pub direction: Direction,
    /// Distinct cap heights, lowest first.
    pub levels: Vec<f64>,
    pub slabs: Vec<Slab>,
    /// The sketch frame for every slab: `x × y = d`.
    pub x_dir: V3,
    pub y_dir: V3,
}

/// Point `d` along the positive sense of its largest component, so a part and its mirror image
/// get the same direction.
fn canonical(d: V3) -> V3 {
    let k = (0..3).fold(0, |best, k| if d[k].abs() > d[best].abs() { k } else { best });
    // Float noise off: a component within 1e-12 of 0 or 1 is that (so a world axis is exactly
    // one), and `+ 0.0` turns a -0.0 into 0.0, so replies never show `-0`.
    let d = if d[k] < 0.0 { geom::scale(d, -1.0) } else { d };
    d.map(|v| {
        if v.abs() < 1e-12 {
            0.0
        } else if (v.abs() - 1.0).abs() < 1e-12 {
            v.signum()
        } else {
            v + 0.0
        }
    })
}

/// The world axis `d` lies on, if any (within ANGLE_TOL).
fn world_axis(d: V3) -> Option<usize> {
    (0..3).find(|&k| d[k].abs() > 1.0 - ANGLE_TOL * ANGLE_TOL)
}

/// The sketch frame for direction `d`: the world's own axes when `d` is a world axis, so the
/// sketches read like ones a person draws on XY, XZ or YZ.
pub fn sketch_frame(d: V3) -> (V3, V3) {
    match world_axis(d) {
        // d = +Z: sketch x, y = world X, Y.
        Some(2) => ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        // d = +Y: x = Z, y = X, so x × y = +Y.
        Some(1) => ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
        // d = +X: x = Y, y = Z, so x × y = +X.
        Some(_) => ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
        None => geom::frame(d),
    }
}

/// Candidate directions: the normals carrying the most area, grouped up to sign.
fn candidates(mesh: &Mesh, max: usize) -> Vec<V3> {
    let mut groups: Vec<(V3, f64)> = Vec::new();
    for t in 0..mesh.triangles.len() {
        let Some((n, area)) = mesh.normal_area(t) else { continue };
        let n = canonical(n);
        match groups.iter_mut().find(|(g, _)| geom::dot(*g, n) > 1.0 - 0.5 * ANGLE_TOL * ANGLE_TOL) {
            Some(g) => g.1 += area,
            None => groups.push((n, area)),
        }
        // A curved part can have thousands of facet normals; the big flat faces come early in
        // area order anyway, so stop growing the list once it is long.
        if groups.len() > 4096 {
            groups.sort_by(|a, b| b.1.total_cmp(&a.1));
            groups.truncate(512);
        }
    }
    groups.sort_by(|a, b| b.1.total_cmp(&a.1));
    groups.into_iter().take(max).map(|(n, _)| n).collect()
}

/// Per patch, what it holds: area, and the area-weighted mean of `n` and of `n nᵀ`.
struct PatchSums {
    area: f64,
    /// Σ a·n
    n: V3,
    /// Σ a·n nᵀ, row major.
    nn: [f64; 9],
    /// Every triangle of the patch has the same normal (within ANGLE_TOL): a flat patch.
    flat: bool,
    first: Option<V3>,
}

fn patch_sums(mesh: &Mesh, patches: &Patches) -> Vec<PatchSums> {
    let mut out: Vec<PatchSums> = (0..patches.count)
        .map(|_| PatchSums { area: 0.0, n: [0.0; 3], nn: [0.0; 9], flat: true, first: None })
        .collect();
    for (t, &p) in patches.of.iter().enumerate() {
        let (Some((n, a)), Some(sum)) = (mesh.normal_area(t), out.get_mut(p as usize)) else { continue };
        sum.area += a;
        sum.n = geom::add(sum.n, geom::scale(n, a));
        for i in 0..3 {
            for j in 0..3 {
                sum.nn[3 * i + j] += a * n[i] * n[j];
            }
        }
        match sum.first {
            None => sum.first = Some(n),
            Some(f) => sum.flat &= geom::dot(f, n) > 1.0 - 0.5 * ANGLE_TOL * ANGLE_TOL,
        }
    }
    out
}

/// A wall patch's normals may lean off square to `d` by the tessellation's stagger (a facet
/// joining two columns of a cylinder at different heights leans by up to a few degrees), but
/// the leans alternate and cancel: the mean of n·d stays near 0, while a drafted wall's does not.
const WALL_MEAN: f64 = 2e-3;
/// And the mean of (n·d)² stays small: about 6° of lean at most.
const WALL_SQUARE: f64 = 1e-2;

fn score(sums: &[PatchSums], d: V3) -> Direction {
    let (mut total, mut good, mut caps) = (0.0, 0.0, 0.0);
    for p in sums.iter().filter(|p| p.area > 0.0) {
        total += p.area;
        let mean = geom::dot(p.n, d) / p.area;
        let nn = &p.nn;
        let square = (0..3).map(|i| (0..3).map(|j| d[i] * nn[3 * i + j] * d[j]).sum::<f64>()).sum::<f64>() / p.area;
        if p.flat && mean.abs() > 1.0 - ANGLE_TOL * ANGLE_TOL {
            good += p.area;
            caps += p.area;
        } else if mean.abs() < WALL_MEAN && square < WALL_SQUARE {
            good += p.area;
        }
    }
    Direction { d, fit: if total > 0.0 { good / total } else { 0.0 }, cap_area: caps }
}

/// Directions worth trying, best first.
pub fn directions(mesh: &Mesh) -> Vec<Direction> {
    let sums = patch_sums(mesh, &segment::patches(mesh, segment::SHARP_DEG));
    let mut out: Vec<Direction> = candidates(mesh, 8).into_iter().map(|d| score(&sums, d)).collect();
    // Prefer the better fit; between equal fits, the direction with more cap area (a plate is
    // extruded through its thickness, not along its length).
    out.sort_by(|a, b| b.fit.total_cmp(&a.fit).then(b.cap_area.total_cmp(&a.cap_area)));
    out
}

/// The levels and slabs of the mesh along `d`. `merge` is the height difference below which two
/// cap heights are one level.
pub fn slabs(mesh: &Mesh, direction: Direction, merge: f64) -> Prism {
    let d = direction.d;
    let mut heights: Vec<f64> = Vec::new();
    for t in 0..mesh.triangles.len() {
        let (Some((n, _)), Some(c)) = (mesh.normal_area(t), mesh.corners(t)) else { continue };
        if geom::dot(n, d).abs() > 1.0 - ANGLE_TOL * ANGLE_TOL {
            heights.extend(c.iter().map(|p| geom::dot(*p, d)));
        }
    }
    heights.sort_by(f64::total_cmp);
    // Group runs of heights closer than `merge`; each level is its group's mean.
    let mut levels: Vec<f64> = Vec::new();
    let mut group: Vec<f64> = Vec::new();
    for h in heights {
        if group.last().is_some_and(|last| h - last > merge) {
            levels.push(group.iter().sum::<f64>() / group.len() as f64);
            group.clear();
        }
        group.push(h);
    }
    if !group.is_empty() {
        levels.push(group.iter().sum::<f64>() / group.len() as f64);
    }
    let slabs = levels.windows(2).map(|w| Slab { from: w[0], to: w[1] }).collect();
    let (x_dir, y_dir) = sketch_frame(d);
    Prism { direction, levels, slabs, x_dir, y_dir }
}

/// The 2.5D reading of the mesh that needs the fewest slabs: among the directions whose fit is at
/// least `min_fit`, the one with the fewest levels, then the most cap area. `None` when no
/// direction fits well enough.
pub fn best(mesh: &Mesh, merge: f64, min_fit: f64) -> Option<Prism> {
    directions(mesh)
        .into_iter()
        .filter(|d| d.fit >= min_fit)
        .map(|d| slabs(mesh, d, merge))
        .filter(|p| !p.slabs.is_empty())
        .min_by(|a, b| {
            a.slabs
                .len()
                .cmp(&b.slabs.len())
                .then(b.direction.cap_area.total_cmp(&a.direction.cap_area))
        })
}

/// A point on a cap face at height `level` along `d`, facing along `d` (`up`) or against it: the
/// centroid of the largest STL triangle there, so the point sits well inside a face. `None` when
/// the STL has no cap there facing that way.
pub fn cap_point(mesh: &Mesh, d: V3, level: f64, up: bool, tol: f64) -> Option<V3> {
    let mut best: Option<(f64, V3)> = None;
    for t in 0..mesh.triangles.len() {
        let (Some((n, area)), Some([a, b, c])) = (mesh.normal_area(t), mesh.corners(t)) else { continue };
        let along = geom::dot(n, d);
        let facing = if up { along > 1.0 - ANGLE_TOL * ANGLE_TOL } else { along < -1.0 + ANGLE_TOL * ANGLE_TOL };
        let centroid = geom::scale(geom::add(geom::add(a, b), c), 1.0 / 3.0);
        if facing && (geom::dot(centroid, d) - level).abs() <= tol && best.is_none_or(|(ba, _)| area > ba) {
            best = Some((area, centroid));
        }
    }
    best.map(|(_, p)| p)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::box_soup;
    use crate::stl::Soup;

    fn stacked() -> Mesh {
        // A 20 × 10 × 2 plate with a 4 × 4 × 3 block on top: levels 0, 2, 5 along Z.
        let mut soup = box_soup([0.0, 0.0, 0.0], [20.0, 10.0, 2.0]);
        soup.triangles.extend(box_soup([8.0, 3.0, 2.0], [12.0, 7.0, 5.0]).triangles);
        Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn plate_is_extruded_through_its_thickness() {
        let mesh = stacked();
        let best = directions(&mesh).into_iter().next().unwrap();
        assert_eq!(best.d, [0.0, 0.0, 1.0]);
        assert!((best.fit - 1.0).abs() < 1e-12);
        let prism = slabs(&mesh, best, 1e-6);
        assert_eq!(prism.levels, vec![0.0, 2.0, 5.0]);
        assert_eq!(prism.slabs.len(), 2);
        assert_eq!((prism.slabs[1].mid(), prism.slabs[1].thickness()), (3.5, 3.0));
    }

    #[test]
    fn frames_are_right_handed() {
        for d in [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [0.6, 0.8, 0.0], [0.0, 0.6, 0.8]] {
            let (x, y) = sketch_frame(d);
            let n = geom::cross(x, y);
            assert!(geom::dot(n, d) > 1.0 - 1e-12, "{d:?}");
            assert!(geom::dot(x, y).abs() < 1e-12);
        }
    }

    #[test]
    fn a_tilted_box_finds_its_axis_and_a_wedge_is_not_2_5d() {
        // Turn a box 30° about X: its thickness direction is (0, -sin, cos).
        let (s, c) = (30f64.to_radians().sin(), 30f64.to_radians().cos());
        let turn = |p: V3| [p[0], c * p[1] - s * p[2], s * p[1] + c * p[2]];
        let soup = box_soup([0.0; 3], [10.0, 8.0, 1.0]);
        let tilted = Soup { triangles: soup.triangles.iter().map(|t| t.map(turn)).collect(), ascii: false };
        let best = directions(&Mesh::weld(&tilted, 1e-9)).into_iter().next().unwrap();
        assert!(best.fit > 1.0 - 1e-9);
        // A wedge's sloped face is neither wall nor cap for any direction its faces give.
        let wedge = Soup {
            triangles: vec![
                [[0.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]],
                [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
                [[0.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]],
                [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            ],
            ascii: false,
        };
        let best = directions(&Mesh::weld(&wedge, 1e-9)).into_iter().next().unwrap();
        assert!(best.fit < 0.9, "{best:?}");
    }
}
