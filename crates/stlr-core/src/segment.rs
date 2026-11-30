//! Splitting a mesh into smooth patches: groups of triangles joined across edges whose dihedral
//! angle is below a sharpness threshold. In a CAD export each patch is one face of the model, or
//! a run of faces that meet tangentially (a wall and the fillet beside it).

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

pub fn patches(mesh: &Mesh, sharp_deg: f64) -> Patches {
    let cos_sharp = sharp_deg.to_radians().cos();
    let normals: Vec<Option<geom::V3>> =
        (0..mesh.triangles.len()).map(|t| mesh.normal_area(t).map(|(n, _)| n)).collect();
    let neighbours = mesh.neighbours();
    let mut of = vec![u32::MAX; mesh.triangles.len()];
    let mut count = 0u32;
    let mut stack = Vec::new();
    for seed in 0..mesh.triangles.len() {
        if of.get(seed).copied() != Some(u32::MAX) {
            continue;
        }
        if let Some(slot) = of.get_mut(seed) {
            *slot = count;
        }
        stack.push(seed);
        while let Some(t) = stack.pop() {
            let Some(Some(nt)) = normals.get(t) else { continue };
            for &u in neighbours.get(t).map(|n| n.as_slice()).unwrap_or(&[]).iter().flatten() {
                let u = u as usize;
                if of.get(u).copied() != Some(u32::MAX) {
                    continue;
                }
                let Some(Some(nu)) = normals.get(u) else { continue };
                if geom::dot(*nt, *nu) >= cos_sharp {
                    if let Some(slot) = of.get_mut(u) {
                        *slot = count;
                    }
                    stack.push(u);
                }
            }
        }
        count += 1;
    }
    Patches { of, count: count as usize }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::box_soup;

    #[test]
    fn a_box_has_six_patches() {
        let mesh = Mesh::weld(&box_soup([0.0; 3], [3.0, 2.0, 1.0]), 1e-9);
        let p = patches(&mesh, SHARP_DEG);
        assert_eq!(p.count, 6);
        assert!(p.members().iter().all(|m| m.len() == 2));
    }
}
