//! Splitting a mesh into patches: its flat faces, and groups of the other triangles joined
//! across edges whose dihedral angle is below a sharpness threshold. In a CAD export each patch
//! is one face of the model, or a run of curved faces that meet tangentially.

use crate::geom;
use crate::mesh::Mesh;

/// Default sharpness: edges bending more than this are face boundaries. Facets of a finely
/// tessellated cylinder bend a few degrees; a chamfer or a square edge bends 45° or 90°.
pub const SHARP_DEG: f64 = 25.0;

#[derive(Debug, Clone, Default)]
pub struct Patches {
    /// The patch of each triangle.
    pub of: Vec<u32>,
    pub count: usize,
}

impl Patches {
    /// The triangles of each patch.
    pub fn members(&self) -> Vec<Vec<u32>> {
        let mut out = vec![Vec::new(); self.count];
        for (t, &p) in self.of.iter().enumerate() {
            if let (Some(list), Ok(t)) = (out.get_mut(p as usize), u32::try_from(t)) {
                list.push(t);
            }
        }
        out
    }
}

/// Flood-fill groups of triangles: `join(t, u)` says whether neighbours `t` and `u` go together;
/// triangles with `skip` set are left alone. Their group ids start at `first`. Returns how many.
fn flood(of: &mut [u32], neighbours: &[[Option<u32>; 3]], first: u32, skip: &[bool], join: impl Fn(usize, usize) -> bool) -> u32 {
    let mut count = first;
    let mut stack = Vec::new();
    for seed in 0..of.len() {
        if of.get(seed).copied() != Some(u32::MAX) || skip.get(seed).copied().unwrap_or(true) {
            continue;
        }
        if let Some(slot) = of.get_mut(seed) {
            *slot = count;
        }
        stack.push(seed);
        while let Some(t) = stack.pop() {
            for &u in neighbours.get(t).map(|n| n.as_slice()).unwrap_or(&[]).iter().flatten() {
                let u = u as usize;
                if of.get(u).copied() != Some(u32::MAX) || skip.get(u).copied().unwrap_or(true) || !join(t, u) {
                    continue;
                }
                if let Some(slot) = of.get_mut(u) {
                    *slot = count;
                }
                stack.push(u);
            }
        }
        count += 1;
    }
    count - first
}

/// Smooth patches, with flat faces split out first: a flat face of three or more coplanar
/// triangles is a patch of its own, and the rest is grouped across edges bending less than
/// `sharp_deg`. Without the split, a face and the fillets that meet it tangentially would be one
/// patch, and a part with rounded edges one big patch that is neither wall nor cap anywhere.
/// (A flat face of two triangles stays with its smooth neighbours: a cylinder's facets come in
/// pairs too.)
pub fn patches(mesh: &Mesh, sharp_deg: f64) -> Patches {
    if sharp_deg == SHARP_DEG {
        return mesh.sharp_patches().clone();
    }
    compute(mesh, sharp_deg)
}

/// [`patches`], computed (the mesh caches the usual angle's).
pub(crate) fn compute(mesh: &Mesh, sharp_deg: f64) -> Patches {
    let cos_sharp = sharp_deg.to_radians().cos();
    // Coplanar: normals within 0.2 degrees (CAD faces are exactly flat; a cylinder's facets
    // turn by its chord angle, a degree or more).
    let cos_flat = 0.2f64.to_radians().cos();
    let normals: Vec<Option<geom::V3>> = (0..mesh.triangles.len()).map(|t| mesh.normal_area(t).map(|(n, _)| n)).collect();
    let neighbours = mesh.neighbours();
    let n = mesh.triangles.len();
    let close = |t: usize, u: usize, cos: f64| match (normals.get(t), normals.get(u)) {
        (Some(Some(a)), Some(Some(b))) => geom::dot(*a, *b) >= cos,
        _ => false,
    };
    // 1. Flat regions.
    let mut flat = vec![u32::MAX; n];
    let regions = flood(&mut flat, &neighbours, 0, &vec![false; n], |t, u| close(t, u, cos_flat));
    // Each region's triangle count, area and longest edge. A face is three or more triangles,
    // and either at least 0.1% of the surface or clearly wider than the triangles around it: a
    // few coplanar facets of a cylinder can lean a fraction of a degree (and on their own they
    // would not cancel as a whole cylinder's facets do), but they are as narrow as the facets
    // beside them, while a face between two rounds is much wider than the rounds' facets.
    let longest = |t: usize| -> f64 {
        mesh.corners(t).map_or(0.0, |c| (0..3).map(|k| geom::norm(geom::sub(c[(k + 1) % 3], c[k]))).fold(0.0, f64::max))
    };
    let area = |t: usize| mesh.normal_area(t).map_or(0.0, |(_, a)| a);
    let width = |t: usize| {
        let l = longest(t);
        if l > 0.0 { 2.0 * area(t) / l } else { 0.0 }
    };
    let mut size = vec![(0usize, 0.0f64, 0.0f64); regions as usize];
    let mut total = 0.0;
    for (t, &r) in flat.iter().enumerate() {
        total += area(t);
        if let Some(s) = size.get_mut(r as usize) {
            s.0 += 1;
            s.1 += area(t);
            s.2 = s.2.max(longest(t));
        }
    }
    // Small regions of three or more triangles are judged by the triangles around them: their
    // widths, gathered for those regions only and in one flat list (a list per region cost more
    // than the mesh on a fine cylinder, where nearly every facet is a region of its own).
    let judged = |s: &(usize, f64, f64)| s.0 >= 3 && s.1 < 1e-3 * total && s.1 >= 1e-5 * total;
    let mut around: Vec<(u32, f64)> = Vec::new();
    for (t, &r) in flat.iter().enumerate() {
        if !size.get(r as usize).is_some_and(judged) {
            continue;
        }
        for &u in neighbours.get(t).map(|n| n.as_slice()).unwrap_or(&[]).iter().flatten() {
            if flat.get(u as usize) != Some(&r) {
                around.push((r, width(u as usize)));
            }
        }
    }
    around.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let mut median = vec![0.0f64; regions as usize];
    for run in around.chunk_by(|a, b| a.0 == b.0) {
        if let (Some(m), Some(mid)) = (median.get_mut(run[0].0 as usize), run.get(run.len() / 2)) {
            *m = mid.1;
        }
    }
    drop(around);
    let face_regions: Vec<bool> = size
        .iter()
        .zip(&median)
        .map(|(s, &median)| {
            if s.0 < 3 {
                return false;
            }
            if s.1 >= 1e-3 * total {
                return true;
            }
            let own = if s.2 > 0.0 { s.1 / s.2 } else { 0.0 };
            judged(s) && median > 0.0 && own >= 3.0 * median
        })
        .collect();
    let is_face = |t: usize| flat.get(t).and_then(|r| face_regions.get(*r as usize)).copied().unwrap_or(false);
    // 2. Flat faces keep their region; the rest is grouped by smoothness among itself.
    let mut of = vec![u32::MAX; n];
    let mut remap = vec![u32::MAX; regions as usize];
    let mut count = 0u32;
    for t in 0..n {
        if is_face(t) {
            let r = flat.get(t).copied().unwrap_or(0) as usize;
            if let Some(m) = remap.get_mut(r) {
                if *m == u32::MAX {
                    *m = count;
                    count += 1;
                }
                if let Some(slot) = of.get_mut(t) {
                    *slot = *m;
                }
            }
        }
    }
    let faces: Vec<bool> = (0..n).map(is_face).collect();
    count += flood(&mut of, &neighbours, count, &faces, |t, u| close(t, u, cos_sharp));
    Patches { of, count: count as usize }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::box_soup;

    #[test]
    fn a_flat_face_is_split_from_the_round_beside_it() {
        // A quarter-round (R1, 8 facets) between a flat top (4 x 2, as 4 coplanar triangles) and a
        // flat side: three patches, not one.
        let mut soup = crate::stl::Soup::default();
        let top = |x: f64, y0: f64, y1: f64| [[x, y0, 1.0], [x + 1.0, y0, 1.0], [x + 1.0, y1, 1.0]];
        for k in 0..2 {
            let x = f64::from(k);
            soup.triangles.push(top(x, 0.0, 2.0));
            soup.triangles.push([[x, 0.0, 1.0], [x + 1.0, 2.0, 1.0], [x, 2.0, 1.0]]);
        }
        // The round from (x, 2, 1) down to (x, 3, 0) about (x, 2, 0).
        let at = |k: u32| {
            let t = std::f64::consts::FRAC_PI_2 * f64::from(k) / 8.0;
            (2.0 + t.sin(), t.cos())
        };
        for k in 0..8 {
            let ((y0, z0), (y1, z1)) = (at(k), at(k + 1));
            soup.triangles.push([[0.0, y0, z0], [2.0, y0, z0], [2.0, y1, z1]]);
            soup.triangles.push([[0.0, y0, z0], [2.0, y1, z1], [0.0, y1, z1]]);
        }
        let mesh = Mesh::weld(&soup, 1e-9);
        let p = patches(&mesh, SHARP_DEG);
        let first_round = p.of[4];
        assert!(p.of[..4].iter().all(|&x| x == p.of[0]));
        assert_ne!(p.of[0], first_round, "the flat top is its own patch");
        assert!(p.of[4..].iter().all(|&x| x == first_round), "the round's facets are one patch");
    }

    #[test]
    fn a_box_has_six_patches() {
        let mesh = Mesh::weld(&box_soup([0.0; 3], [3.0, 2.0, 1.0]), 1e-9);
        let p = patches(&mesh, SHARP_DEG);
        assert_eq!(p.count, 6);
        assert!(p.members().iter().all(|m| m.len() == 2));
    }
}
