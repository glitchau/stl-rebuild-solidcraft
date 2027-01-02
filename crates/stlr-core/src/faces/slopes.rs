//! Gentle slopes: a patch divided where its faces meet at a small angle (#606 part 1).
//!
//! A patch ends at a sharp edge. A cone that slopes 15 degrees is in one patch with the flat beside
//! it, and no one surface goes through both. Its facets bend far less from one to the next than the
//! two faces do where they meet, so a smaller angle parts them.

use crate::geom;
use crate::surface::Surface;

use super::{Ctx, ONE_SURFACE, one_surface};

/// The angles to divide at, in degrees, largest first. A cone's facets, 6 degrees of turn each, bend
/// by a tenth of its slope.
const ANGLES: [f64; 5] = [12.0, 6.0, 3.0, 1.5, 0.75];

/// The most faces a patch is divided into. A round wall's facets come apart one by one.
const MOST: usize = 8;

/// The faces of the patch `members`, where dividing it at one of [`ANGLES`] gives a few pieces that
/// each are one surface, at least one of them round.
pub(super) fn divided(ctx: &Ctx, members: &[u32]) -> Option<Vec<(Surface, Vec<u32>)>> {
    if members.len() < ONE_SURFACE {
        return None;
    }
    let mut before = 1;
    for angle in ANGLES {
        let pieces = pieces(ctx, members, angle.to_radians().cos())?;
        if pieces.len() == before {
            continue;
        }
        before = pieces.len();
        let faces: Option<Vec<(Surface, Vec<u32>)>> = pieces.into_iter().map(|p| Some((one_surface(ctx, &p)?, p))).collect();
        if let Some(faces) = faces.filter(|f| f.iter().any(|(s, _)| !matches!(s, Surface::Plane { .. }))) {
            return Some(faces);
        }
    }
    None
}

/// `members` joined across edges that bend by less than the angle with this cosine; `None` where that
/// gives more than [`MOST`] pieces.
fn pieces(ctx: &Ctx, members: &[u32], cos: f64) -> Option<Vec<Vec<u32>>> {
    let mut free = vec![false; ctx.mesh.triangles.len()];
    for &t in members {
        free[t as usize] = true;
    }
    let normal = |t: u32| ctx.facets.get(t as usize).copied().flatten().map(|f| f.1);
    let mut out: Vec<Vec<u32>> = Vec::new();
    for &seed in members {
        if !std::mem::take(&mut free[seed as usize]) {
            continue;
        }
        if out.len() == MOST {
            return None;
        }
        let mut piece = vec![seed];
        let mut k = 0;
        while let Some(&t) = piece.get(k) {
            k += 1;
            for &u in ctx.neighbours.get(t as usize).map(|n| n.as_slice()).unwrap_or(&[]).iter().flatten() {
                if free.get(u as usize) == Some(&true) && normal(t).zip(normal(u)).is_some_and(|(a, b)| geom::dot(a, b) >= cos) {
                    free[u as usize] = false;
                    piece.push(u);
                }
            }
        }
        out.push(piece);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use crate::stl::Soup;

    /// `rh` turned about Z in 64 steps.
    fn turned(rh: &[[f64; 2]]) -> crate::mesh::Mesh {
        const ROUND: usize = 64;
        let at = |i: usize, k: usize| {
            let t = (k % ROUND) as f64 * std::f64::consts::TAU / ROUND as f64;
            [rh[i][0] * t.cos(), rh[i][0] * t.sin(), rh[i][1]]
        };
        let mut triangles = Vec::new();
        for i in 1..rh.len() {
            for k in 0..ROUND {
                let (a, b, c, d) = (at(i - 1, k), at(i - 1, k + 1), at(i, k + 1), at(i, k));
                triangles.extend([[a, b, c], [a, c, d]].into_iter().filter(|t| t[0] != t[1] && t[1] != t[2] && t[2] != t[0]));
            }
        }
        crate::mesh::Mesh::weld(&Soup { triangles, ascii: false }, 1e-6)
    }

    #[test]
    fn a_gentle_slope_beside_a_flat_is_one_cone() {
        for rise in [1.0, 2.0, 4.0, 8.0] {
            // The slope has rows of its own, as an export with even triangles has.
            let mut rh = vec![[0.0, 0.0], [35.0, 0.0], [35.0, 8.0]];
            rh.extend((1..=6).map(|k| f64::from(k) / 6.0).map(|t| [35.0 - 15.0 * t, 8.0 + rise * t]));
            rh.push([0.0, 8.0 + rise]);
            let m = crate::faces::faces(&turned(&rh));
            let mut kinds: Vec<&str> = m.faces.iter().map(|f| f.kind()).collect();
            kinds.sort_unstable();
            assert_eq!(kinds, ["cone", "cylinder", "plane", "plane"], "a rise of {rise}");
        }
    }
}
