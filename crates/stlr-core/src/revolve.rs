//! Turned parts: the axis, how much of the surface turns about it, and the half profile to
//! revolve, chosen from sections through the axis at several angles so that holes, lugs and
//! flats cut at some angles don't end up in it.

use crate::fit::circle_fit;
use crate::geom::{self, V3};
use crate::mesh::Mesh;
use crate::profile::{Loop, P2, Seg};
use crate::segment;

#[derive(Debug, Clone, PartialEq)]
pub struct Axis {
    pub origin: V3,
    pub d: V3,
    /// Share of the surface area whose normals lie in the plane through the axis: 1 for a part
    /// that is turned all over.
    pub fit: f64,
}

/// The axis along `d`: the centre of the biggest smooth patch that wraps round `d` (a cylinder,
/// cone or torus), fitted to its vertices; then how much of the surface turns about it.
pub fn axis(mesh: &Mesh, d: V3) -> Option<Axis> {
    let (x, y) = crate::prism::sketch_frame(d);
    let patches = segment::patches(mesh, segment::SHARP_DEG);
    let mut best: Option<(f64, Vec<u32>)> = None;
    for members in patches.members() {
        // A wall round the axis: its normals all square to it (a cylinder), not a patch that
        // runs on over a fillet onto a face, whose vertices would pull the centre off.
        let mut area = 0.0;
        let mut flat = true;
        let mut wall = true;
        let mut first: Option<V3> = None;
        for &t in &members {
            let Some((n, a)) = mesh.normal_area(t as usize) else { continue };
            area += a;
            wall &= geom::dot(n, d).abs() < 0.1;
            match first {
                None => first = Some(n),
                Some(f) => flat &= geom::dot(f, n) > 0.9999,
            }
        }
        if !flat && wall && best.as_ref().is_none_or(|b| area > b.0) {
            best = Some((area, members));
        }
    }
    let (_, members) = best?;
    let mut ids: Vec<u32> = members.iter().filter_map(|&t| mesh.triangles.get(t as usize)).flatten().copied().collect();
    ids.sort_unstable();
    ids.dedup();
    let pts: Vec<P2> = ids
        .iter()
        .filter_map(|&i| mesh.vertices.get(i as usize))
        .map(|p| [geom::dot(*p, x), geom::dot(*p, y)])
        .collect();
    let (c, _) = circle_fit(&pts)?;
    let origin = geom::add(geom::scale(x, c[0]), geom::scale(y, c[1]));
    let fit = turned_share(mesh, origin, d);
    Some(Axis { origin, d, fit })
}

/// The share of the surface area that turns about the axis. Judged per smooth patch, as for
/// extrusions: a facet's normal can be a few degrees off the plane through the axis (a triangle's
/// middle is not at its facet's middle angle), but those offsets cancel over a patch, while the
/// wall of a hole off the axis swings right round and does not.
pub fn turned_share(mesh: &Mesh, origin: V3, d: V3) -> f64 {
    let patches = segment::patches(mesh, segment::SHARP_DEG);
    // Per patch: area, Σ a (n·t), Σ a (n·t)².
    let mut sums = vec![(0.0f64, 0.0f64, 0.0f64); patches.count];
    for (t, &p) in patches.of.iter().enumerate() {
        let (Some((n, a)), Some([p0, p1, p2]), Some(sum)) = (mesh.normal_area(t), mesh.corners(t), sums.get_mut(p as usize)) else { continue };
        let centroid = geom::scale(geom::add(geom::add(p0, p1), p2), 1.0 / 3.0);
        let round = geom::unit(geom::cross(d, geom::sub(centroid, origin)));
        let c = round.map_or(0.0, |t| geom::dot(n, t));
        sum.0 += a;
        sum.1 += a * c;
        sum.2 += a * c * c;
    }
    let (mut total, mut good) = (0.0, 0.0);
    for (a, m, q) in sums {
        if a <= 0.0 {
            continue;
        }
        total += a;
        if (m / a).abs() < 5e-3 && q / a < 1e-2 {
            good += a;
        }
    }
    if total > 0.0 { good / total } else { 0.0 }
}

/// The loops of a section through the axis that lie on its positive side (`x` is the distance
/// from the axis, `y` along it). A loop that crosses the axis is cut there along the axis, when
/// it does so with straight lines; `None` when it crosses with a curve.
pub fn half(loops: &[Loop], tol: f64) -> Option<Vec<Loop>> {
    let mut out = Vec::new();
    for lp in loops {
        let pts: Vec<P2> = lp.segs.iter().map(Seg::start).collect();
        let (lo, hi) = pts.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| (lo.min(p[0]), hi.max(p[0])));
        let reach = match lp.circle() {
            Some((c, r)) => (c[0] - r, c[0] + r),
            None => (lo, hi),
        };
        if reach.0 >= -tol {
            out.push(lp.clone());
        } else if reach.1 > tol {
            out.push(clip(lp, tol)?);
        }
    }
    Some(out)
}

/// The part of a loop with x ≥ 0, closed along x = 0: only for loops made of lines where they
/// cross the axis.
fn clip(lp: &Loop, tol: f64) -> Option<Loop> {
    let mut segs: Vec<Seg> = Vec::new();
    let mut on_axis: Option<P2> = None;
    let n = lp.segs.len();
    // Start at a segment that begins on the kept side, so the walk opens and closes cleanly.
    let start = lp.segs.iter().position(|s| s.start()[0] > tol)?;
    for k in 0..n {
        let s = lp.segs.get((start + k) % n)?;
        let (a, b) = (s.start(), s.end());
        let (ina, inb) = (a[0] >= -tol, b[0] >= -tol);
        match (ina, inb) {
            (true, true) => segs.push(s.clone()),
            (false, false) => {}
            _ => {
                let Seg::Line { .. } = s else { return None };
                let t = a[0] / (a[0] - b[0]);
                let m = [0.0, a[1] + t * (b[1] - a[1])];
                if ina {
                    segs.push(Seg::Line { a, b: m });
                    on_axis = Some(m);
                } else {
                    let from = on_axis.take()?;
                    segs.push(Seg::Line { a: from, b: m });
                    segs.push(Seg::Line { a: m, b });
                }
            }
        }
    }
    (segs.len() >= 3).then_some(Loop { segs })
}

/// The half profile most of the angles agree on: for each candidate, how many others have the
/// same loops (within `tol`); the first with the most wins. Its index and the count.
pub fn majority(halves: &[Vec<Loop>], tol: f64) -> Option<(usize, usize)> {
    let same = |a: &[Loop], b: &[Loop]| a.len() == b.len() && a.iter().all(|x| b.iter().any(|y| x.same(y, tol)));
    (0..halves.len())
        .map(|i| {
            let votes = halves.iter().filter(|h| halves.get(i).is_some_and(|me| same(me, h))).count();
            (i, votes)
        })
        .max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> Loop {
        Loop {
            segs: vec![
                Seg::Line { a: [x0, y0], b: [x1, y0] },
                Seg::Line { a: [x1, y0], b: [x1, y1] },
                Seg::Line { a: [x1, y1], b: [x0, y1] },
                Seg::Line { a: [x0, y1], b: [x0, y0] },
            ],
        }
    }

    #[test]
    fn a_tube_section_keeps_its_right_side() {
        let h = half(&[rect(-20.0, 0.0, -15.0, 40.0), rect(15.0, 0.0, 20.0, 40.0)], 1e-6).unwrap();
        assert_eq!(h.len(), 1);
        assert!(h[0].same(&rect(15.0, 0.0, 20.0, 40.0), 1e-9));
    }

    #[test]
    fn a_rod_section_is_cut_at_the_axis() {
        let h = half(&[rect(-10.0, 0.0, 10.0, 30.0)], 1e-6).unwrap();
        assert_eq!(h.len(), 1);
        assert!((h[0].area() - 300.0).abs() < 1e-9, "{:?}", h[0]);
        assert!(h[0].same(&rect(0.0, 0.0, 10.0, 30.0), 1e-9));
    }

    #[test]
    fn the_majority_ignores_a_hole_seen_at_one_angle() {
        let plain = vec![rect(15.0, 0.0, 20.0, 40.0)];
        let holed = vec![rect(15.0, 0.0, 20.0, 40.0), rect(16.0, 10.0, 19.0, 12.0)];
        let halves = vec![holed.clone(), plain.clone(), plain.clone(), holed, plain];
        assert_eq!(majority(&halves, 1e-6), Some((1, 3)));
    }
}
