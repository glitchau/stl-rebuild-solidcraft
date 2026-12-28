//! The corners of drafted walls (#436 part 1).
//!
//! An extrude with a taper turns the arc at a corner into a cone whose radius changes on the way up.
//! It narrows by a few degrees only, so a dozen tilted cylinders and cones fit pieces of it as well as
//! it does itself. But the two walls beside it say which cone it is: its axis runs along the pull,
//! it leans as much as they do, and, as it touches both, its tip is on the line where they meet.
//! How far along that line is all that is left to find.

use std::collections::{BTreeMap, HashSet};

use super::{Ctx, FaceModel, drop_empty, push};
use crate::geom::{self, V3};
use crate::recognise::WALL_SIN;
use crate::surface::Surface;

/// The most a wall leans from the pull (its normal's part along it): more is a slope. The least is
/// a wall's own, [`WALL_SIN`].
const STEEPEST: f64 = 0.72;
/// Two walls lean alike within this.
const ALIKE: f64 = 1e-3;
/// A piece's area is at most this share of the smaller wall's.
const PIECE: f64 = 0.5;

struct Wall {
    face: u32,
    /// A point on it, and its normal out of the part.
    point: V3,
    normal: V3,
    /// How much of the normal is along the pull.
    lean: f64,
}

/// Joins the pieces of each such corner into one cone.
pub(super) fn drafted(ctx: &Ctx, model: &mut FaceModel) {
    let mut any = false;
    for d in pulls(ctx, model) {
        let walls = leaning(ctx, model, d);
        for i in 0..walls.len() {
            for j in i + 1..walls.len() {
                if (walls[i].lean - walls[j].lean).abs() <= ALIKE
                    && let Some((s, tris)) = corner(ctx, model, d, &walls[i], &walls[j])
                {
                    take(ctx, model, &tris);
                    push(model, ctx, Some(s), tris);
                    any = true;
                }
            }
        }
    }
    if any {
        drop_empty(ctx, model);
    }
}

fn plane(model: &FaceModel, f: u32) -> Option<V3> {
    match model.faces.get(f as usize)?.surface {
        Some(Surface::Plane { normal, .. }) => Some(normal),
        _ => None,
    }
}

/// The directions that two flat walls or more lean from alike: normals of flat faces.
fn pulls(ctx: &Ctx, model: &FaceModel) -> Vec<V3> {
    const MOST: usize = 4;
    let mut flats: Vec<(f64, V3)> = (0..model.faces.len() as u32).filter_map(|f| Some((model.faces[f as usize].area, plane(model, f)?))).collect();
    flats.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut out: Vec<V3> = Vec::new();
    for (_, n) in flats.into_iter().take(32) {
        if out.len() < MOST && !out.iter().any(|d| geom::dot(*d, n).abs() > 1.0 - 1e-6) && leaning(ctx, model, n).len() >= 2 {
            out.push(n);
        }
    }
    out
}

/// The flat walls that lean from `d`, but for scraps.
fn leaning(ctx: &Ctx, model: &FaceModel, d: V3) -> Vec<Wall> {
    let mut out: Vec<(f64, Wall)> = Vec::new();
    for (f, face) in model.faces.iter().enumerate() {
        let Some(Surface::Plane { point, normal }) = face.surface else { continue };
        let normal = if geom::dot(normal, super::outward(ctx, &face.triangles)) < 0.0 { geom::scale(normal, -1.0) } else { normal };
        let lean = geom::dot(normal, d);
        if lean.abs() > WALL_SIN && lean.abs() <= STEEPEST {
            out.push((face.area, Wall { face: f as u32, point, normal, lean }));
        }
    }
    let most = out.iter().map(|w| w.0).fold(0.0, f64::max);
    out.retain(|w| w.0 >= 0.01 * most);
    out.into_iter().map(|w| w.1).collect()
}

/// The cone between two walls that lean from `d` alike, and the triangles on it.
fn corner(ctx: &Ctx, model: &FaceModel, d: V3, a: &Wall, b: &Wall) -> Option<(Surface, Vec<u32>)> {
    let u = geom::unit(geom::cross(a.normal, b.normal))?;
    // Walls that face each other or lie in one plane have no corner.
    if geom::norm(geom::cross(a.normal, b.normal)) < 0.05 {
        return None;
    }
    let small = PIECE * model.faces[a.face as usize].area.min(model.faces[b.face as usize].area);
    let piece = |f: u32| f != a.face && f != b.face && model.faces.get(f as usize).is_some_and(|x| !x.triangles.is_empty() && x.area <= small);
    // The pieces beside one wall, and on from there to the other.
    let mut group: Vec<u32> = beside(ctx, model, a.face).into_iter().filter(|&f| piece(f)).collect();
    let mut seen: HashSet<u32> = group.iter().copied().collect();
    let mut met = false;
    let mut k = 0;
    while let Some(&f) = group.get(k) {
        k += 1;
        if k > 256 {
            return None;
        }
        for g in beside(ctx, model, f) {
            met |= g == b.face;
            if piece(g) && seen.insert(g) {
                group.push(g);
            }
        }
    }
    if !met {
        return None;
    }
    let near = 3.0 * ctx.eps;
    let foot = {
        // The point of the walls' line nearest the first wall's.
        let (na, nb) = (a.normal, b.normal);
        let c = geom::dot(na, nb);
        let h = geom::dot(geom::sub(b.point, a.point), nb);
        geom::add(a.point, geom::scale(geom::sub(nb, geom::scale(na, c)), h / (1.0 - c * c)))
    };
    let half_angle = a.lean.abs().asin();
    let k = 1.0 + half_angle.tan().powi(2);
    let tris: Vec<u32> = group.iter().flat_map(|&f| model.faces[f as usize].triangles.iter().copied()).collect();
    let points = ctx.vertices(&tris);
    // Each point is on two of the cones that touch both walls. The corner's is the one most are on.
    let ud = geom::dot(u, d);
    let tips = |p: V3| {
        let w = geom::sub(p, foot);
        let (wu, wd) = (geom::dot(w, u), geom::dot(w, d));
        let (a, b, c) = (1.0 - k * ud * ud, -(wu - k * wd * ud), geom::dot(w, w) - k * wd * wd);
        let root = (b * b - a * c).max(0.0).sqrt();
        [(-b - root) / a, (-b + root) / a]
    };
    let cone = |t: f64, p: V3| {
        let apex = geom::add(foot, geom::scale(u, t));
        let axis = if geom::dot(geom::sub(p, apex), d) >= 0.0 { d } else { geom::scale(d, -1.0) };
        Surface::Cone { apex, axis, half_angle }
    };
    let on = |s: &Surface| points.iter().filter(|p| s.distance(**p) <= near).count();
    let step = points.len().div_ceil(48).max(1);
    let best = points
        .iter()
        .step_by(step)
        .flat_map(|p| tips(*p).map(|t| (t, *p)))
        .filter(|x| x.0.is_finite())
        .map(|(t, p)| cone(t, p))
        .map(|s| (on(&s), s))
        .max_by_key(|x| x.0)?;
    let (n, s) = best;
    if n < 6 {
        return None;
    }
    // The pieces that lie on it whole.
    let mut mine: Vec<u32> = group.iter().copied().filter(|&f| ctx.vertices(&model.faces[f as usize].triangles).iter().all(|p| s.distance(*p) <= near)).collect();
    // From one wall to the other through one another.
    let ends = |f: &u32| beside(ctx, model, *f);
    let mut reached: Vec<u32> = mine.iter().copied().filter(|f| ends(f).contains(&a.face)).collect();
    let mut k = 0;
    while let Some(f) = reached.get(k).copied() {
        k += 1;
        for g in ends(&f) {
            if mine.contains(&g) && !reached.contains(&g) {
                reached.push(g);
            }
        }
    }
    mine.retain(|f| reached.contains(f));
    if !mine.iter().any(|f| ends(f).contains(&b.face)) {
        return None;
    }
    // One face that is this cone already stays as it is.
    if let [f] = mine[..]
        && let Some(Surface::Cone { axis, .. }) = model.faces[f as usize].surface
        && geom::dot(axis, d).abs() > 1.0 - 1e-9
    {
        return None;
    }
    let mut tris: Vec<u32> = mine.iter().flat_map(|&f| model.faces[f as usize].triangles.iter().copied()).collect();
    tris.sort_unstable();
    (tris.len() >= 4).then_some((s, tris))
}

fn beside(ctx: &Ctx, model: &FaceModel, f: u32) -> Vec<u32> {
    let mut out: BTreeMap<u32, ()> = BTreeMap::new();
    for &t in &model.faces[f as usize].triangles {
        for n in ctx.neighbours.get(t as usize).into_iter().flatten().flatten() {
            if let Some(&g) = model.of.get(*n as usize)
                && g != f
                && g != u32::MAX
            {
                out.insert(g, ());
            }
        }
    }
    out.into_keys().collect()
}

/// Takes `tris` out of the faces they are in.
fn take(ctx: &Ctx, model: &mut FaceModel, tris: &[u32]) {
    let taken: HashSet<u32> = tris.iter().copied().collect();
    for f in &mut model.faces {
        let gone: f64 = f.triangles.iter().filter(|t| taken.contains(t)).filter_map(|&t| ctx.facets.get(t as usize).copied().flatten()).map(|x| x.2).sum();
        if gone > 0.0 {
            f.triangles.retain(|t| !taken.contains(t));
            f.area = if f.triangles.is_empty() { 0.0 } else { f.area - gone };
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::mesh::Mesh;
    use crate::program::Op;

    /// The outline of a rectangle of half sizes `half` with corners of radius `r`, moved out by `by`:
    /// `n` lines to a corner.
    fn outline(half: [f64; 2], r: f64, by: f64, n: usize) -> Vec<[f64; 2]> {
        let mut out = Vec::new();
        for (k, [sx, sy]) in [[1.0, 1.0], [-1.0, 1.0], [-1.0, -1.0], [1.0, -1.0]].into_iter().enumerate() {
            for i in 0..=n {
                let (sin, cos) = (std::f64::consts::FRAC_PI_2 * (k as f64 + i as f64 / n as f64)).sin_cos();
                out.push([sx * (half[0] - r) + (r + by) * cos, sy * (half[1] - r) + (r + by) * sin]);
            }
        }
        out
    }

    /// A block 60 by 40 with corners of 5 at its foot, `high` high, whose walls lean out by `degrees`.
    /// In `rows`, the lines round its corners going up by turns: a mesh as an exporter leaves it.
    pub(crate) fn block(degrees: f64, high: f64, rows: usize) -> Mesh {
        const N: usize = 12;
        let ring = |k: usize| -> Vec<V3> {
            let z = high * k as f64 / rows as f64;
            outline([30.0, 20.0], 5.0, z * degrees.to_radians().tan(), N).into_iter().map(|q| [q[0], q[1], z]).collect()
        };
        stack(&(0..=rows).map(ring).collect::<Vec<_>>())
    }

    /// The solid whose skin runs from ring to ring, each of as many points, closed flat at both ends.
    pub(crate) fn stack(rings: &[Vec<V3>]) -> Mesh {
        let mut soup = crate::stl::Soup::default();
        let (first, last) = (&rings[0], &rings[rings.len() - 1]);
        let n = first.len();
        for i in 0..n {
            let j = (i + 1) % n;
            soup.triangles.push([[0.0, 0.0, first[0][2]], first[j], first[i]]);
            soup.triangles.push([[0.0, 0.0, last[0][2]], last[i], last[j]]);
            for (k, w) in rings.windows(2).enumerate() {
                let [a, b, c, d] = [w[0][i], w[0][j], w[1][j], w[1][i]];
                if (i + k) % 2 == 0 {
                    soup.triangles.extend([[a, b, c], [a, c, d]]);
                } else {
                    soup.triangles.extend([[a, b, d], [b, c, d]]);
                }
            }
        }
        Mesh::weld(&soup, 1e-9)
    }

    /// Rings of a rounded rectangle moved out by `by` at height `z`, in four rows from `from` to `to`.
    fn rows(half: [f64; 2], r: f64, from: (f64, f64), to: (f64, f64)) -> impl Iterator<Item = Vec<V3>> {
        (0..=4).map(move |k| {
            let t = f64::from(k) / 4.0;
            let (z, by) = (from.0 + t * (to.0 - from.0), from.1 + t * (to.1 - from.1));
            outline(half, r, by, 12).into_iter().map(|q| [q[0], q[1], z]).collect()
        })
    }

    /// The design of `mesh`: each feature's kind, and its named sizes.
    fn design(mesh: &Mesh) -> (Vec<&'static str>, Vec<(String, f64)>) {
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (tree, ..) = crate::assemble::tree_and_candidates(mesh, 0.05, u64::MAX, "Part");
        let kinds = tree.kinds.iter().map(|k| k.1).collect();
        (kinds, tree.program.parameters.iter().map(|p| (p.name.clone(), p.value)).collect())
    }

    fn has(sizes: &[(String, f64)], name: &str, value: f64) -> bool {
        sizes.iter().any(|s| s.0 == name && (s.1 - value).abs() < 1e-6)
    }

    #[test]
    fn a_drafted_tray_is_one_extrude_and_its_shell() {
        let lean = 3f64.to_radians();
        let inside = |z: f64| z * lean.tan() - 2.0 / lean.cos();
        let mut rings: Vec<_> = rows([30.0, 20.0], 5.0, (0.0, 0.0), (20.0, 20.0 * lean.tan())).collect();
        rings.extend(rows([30.0, 20.0], 5.0, (20.0, inside(20.0)), (2.0, inside(2.0))));
        let (kinds, sizes) = design(&stack(&rings));
        assert_eq!(kinds.len(), 2, "{kinds:?}");
        assert!(kinds[1] == "shell" && has(&sizes, "wall_thickness", 2.0) && has(&sizes, "base_draft_angle", 3.0), "{kinds:?} {sizes:?}");
    }

    #[test]
    fn a_drafted_post_is_a_boss_and_a_hole() {
        let circle = |r: f64, z: f64| (0..52).map(|i| (f64::from(i) / 52.0 * std::f64::consts::TAU).sin_cos()).map(|(s, c)| [r * c, r * s, z]).collect::<Vec<V3>>();
        let plate = |z: f64| outline([30.0, 20.0], 5.0, 0.0, 12).into_iter().map(|q| [q[0], q[1], z]).collect::<Vec<V3>>();
        let top = 4.0 - 15.0 * 1f64.to_radians().tan();
        let (kinds, sizes) = design(&stack(&[plate(0.0), plate(5.0), circle(4.0, 5.0), circle(top, 20.0), circle(1.25, 20.0), circle(1.25, 8.0)]));
        assert!(!kinds.contains(&"revolve") && kinds.contains(&"hole"), "{kinds:?}");
        assert!(has(&sizes, "boss_1_diameter", 8.0) && has(&sizes, "boss_1_draft_angle", 1.0) && has(&sizes, "hole_1_diameter", 2.5), "{sizes:?}");
    }

    #[test]
    fn a_foot_that_widens_in_steps_is_a_boss_a_step() {
        let mut rings: Vec<_> = rows([17.8, 17.8], 0.8, (0.0, 0.0), (0.8, 0.8)).collect();
        rings.extend(rows([17.8, 17.8], 0.8, (2.6, 0.8), (4.75, 2.95)));
        rings.extend(rows([17.8, 17.8], 0.8, (12.0, 2.95), (12.0, 2.95)).take(1));
        let (kinds, sizes) = design(&stack(&rings));
        assert!(!kinds.contains(&"loft") && kinds.iter().filter(|k| **k == "boss" || **k == "extrude").count() == 3, "{kinds:?}");
        assert!(has(&sizes, "boss_1_draft_angle", 45.0) && has(&sizes, "boss_1_height", 2.15) && has(&sizes, "boss_1_corner_radius", 3.75), "{sizes:?}");
        assert!(has(&sizes, "boss_2_height", 2.6), "{sizes:?}");
    }

    #[test]
    fn the_last_digit_of_a_foot_at_45_degrees_decides_nothing() {
        // Windows and Linux differ in the last digit of a sine: the foot above had its corners read as
        // rounds on one of them.
        for seed in 1..=6u32 {
            let mut n = f64::from(seed);
            let mut nudge = |v: f64| {
                n += 1.0;
                v * (1.0 + (n * 12.9898).sin().signum() * f64::EPSILON)
            };
            let rings = [plate_ring(0.0, 0.0), plate_ring(2.6, 0.0)].into_iter().chain(rows([17.8, 17.8], 1.6, (2.6, 0.0), (4.75, 2.15))).chain([plate_ring(12.0, 2.15)]);
            let rings: Vec<Vec<V3>> = rings.map(|r| r.into_iter().map(|p| [nudge(p[0]), nudge(p[1]), p[2]]).collect()).collect();
            let mesh = stack(&rings);
            assert_eq!(crate::blends::blends(&mesh, &crate::faces::faces(&mesh)).drafted.len(), 4, "{seed}");
        }
    }

    /// A ring of the foot's outline at height `z`, moved out by `by`.
    fn plate_ring(z: f64, by: f64) -> Vec<V3> {
        outline([17.8, 17.8], 1.6, by, 12).into_iter().map(|q| [q[0], q[1], z]).collect()
    }

    #[test]
    fn a_drafted_blocks_corners_are_cones_along_the_pull() {
        for degrees in [3.0, -3.0, 1.0, 12.0] {
            let mesh = block(degrees, 20.0, 4);
            assert!(mesh.stats().closed(), "{:?}", mesh.stats());
            let model = crate::faces::faces(&mesh);
            let cones: Vec<f64> = model
                .faces
                .iter()
                .filter_map(|f| match &f.surface {
                    Some(Surface::Cone { axis, half_angle, .. }) if axis[2].abs() > 1.0 - 1e-9 => Some(half_angle.to_degrees()),
                    _ => None,
                })
                .collect();
            assert_eq!((model.faces.len(), cones.len()), (10, 4), "{degrees}");
            assert!(cones.iter().all(|a| (a - f64::abs(degrees)).abs() < 0.01), "{degrees}: {cones:?}");
        }
    }

    #[test]
    fn a_drafted_block_with_round_corners_is_one_tapered_extrude() {
        for degrees in [3.0, -3.0] {
            let (tree, ..) = crate::assemble::tree_and_candidates(&block(degrees, 20.0, 4), 0.05, u64::MAX, "Part");
            let [f] = &tree.program.features[..] else { panic!("{:?}", tree.program.features) };
            let Op::Extrude { sketch, extent, .. } = &f.op else { panic!("{:?}", f.op) };
            assert!(extent.taper.is_some());
            assert_eq!(sketch.loops[0].len(), 8, "four lines and four arcs");
            let named = |v: f64| tree.program.parameters.iter().any(|p| (p.value - v).abs() < 1e-6);
            assert!(named(3.0) && named(20.0) && named(60.0) && named(40.0) && named(5.0), "{:?}", tree.program.parameters);
        }
    }
}
