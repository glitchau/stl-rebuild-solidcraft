//! Outlines whose corners lie on circles round one middle, as a star's do, in an STL whose points
//! were off (#434 part 7). A corner between two slanted sides settles to within a few microns, and
//! then the sides are no longer equally long: SolidCraft finds nothing that repeats, and the sketch
//! gets a size for every corner.

use crate::profile::{self, Loop, P2, Seg};

/// How many times the mesh's error a corner may be off its place: each of its sides is settled from
/// a handful of points.
const BAND: f64 = 1.0;

/// The step of the angles, in degrees, at which corners are looked for.
const STEP: f64 = 0.5;

/// So many corners lie equally far out, or it is no pattern.
const ALIKE: usize = 3;

/// `lp`, all lines, with each corner where its circle and its angle put it. `error` is how far the
/// mesh's points were off. `None` unless every corner has such a place.
pub fn settled(lp: &Loop, error: f64) -> Option<Loop> {
    let corners: Vec<P2> = lp.segs.iter().map(|s| if let Seg::Line { a, .. } = s { Some(*a) } else { None }).collect::<Option<_>>()?;
    let n = corners.len();
    if error <= 0.0 || n < 5 {
        return None;
    }
    let band = BAND * error;
    // What repeats round a middle has it at the mean of its corners.
    let middle: P2 = std::array::from_fn(|k| corners.iter().map(|q| q[k]).sum::<f64>() / n as f64);
    let middle = middle.map(|v| profile::typed(v, profile::TYPED));
    let out: Vec<(f64, f64)> = corners.iter().map(|q| (q[0] - middle[0], q[1] - middle[1])).map(|(x, y)| (x.hypot(y), y.atan2(x).to_degrees())).collect();
    let mut to = Vec::with_capacity(n);
    for (r, deg) in &out {
        let alike: Vec<f64> = out.iter().map(|o| o.0).filter(|o| (o - r).abs() <= 2.0 * band).collect();
        let whole = (deg / STEP).round() * STEP;
        if alike.len() < ALIKE || (deg - whole).abs().to_radians() * r > band {
            return None;
        }
        let mean = alike.iter().sum::<f64>() / alike.len() as f64;
        let round = profile::typed(mean, profile::TYPED);
        let r = if (round - mean).abs() <= 0.5 * band { round } else { mean };
        let (sin, cos) = whole.to_radians().sin_cos();
        to.push([middle[0] + r * cos, middle[1] + r * sin]);
    }
    Some(Loop { segs: (0..n).map(|i| Seg::Line { a: to[i], b: to[(i + 1) % n] }).collect() })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn outline(pts: &[P2]) -> Loop {
        Loop { segs: (0..pts.len()).map(|k| Seg::Line { a: pts[k], b: pts[(k + 1) % pts.len()] }).collect() }
    }

    /// A star of six points about `middle`, each corner up to `off` from its place.
    fn star(middle: P2, off: f64) -> Loop {
        let corner = |i: usize| {
            let (r, a) = (if i.is_multiple_of(2) { 40.0 } else { 22.0 }, (30.0 * i as f64).to_radians());
            let shift = off * [1.0, -0.6, 0.3, -1.0][i % 4];
            [middle[0] + r * a.cos() + shift, middle[1] + r * a.sin() - 0.5 * shift]
        };
        outline(&(0..12).map(corner).collect::<Vec<_>>())
    }

    #[test]
    fn a_rounded_stars_corners_go_back_onto_their_circles() {
        for middle in [[0.0, 0.0], [12.5, -7.25]] {
            let lp = settled(&star(middle, 0.002), 0.005).unwrap();
            assert!(lp.same(&star(middle, 0.0), 1e-9), "{lp:?}");
        }
    }

    #[test]
    fn an_outline_off_its_circles_or_from_an_exact_mesh_is_left_alone() {
        // One corner drawn elsewhere.
        let mut pts: Vec<P2> = star([0.0, 0.0], 0.0).segs.iter().map(Seg::start).collect();
        pts[3][0] += 0.4;
        assert!(settled(&outline(&pts), 0.005).is_none());
        assert!(settled(&star([0.0, 0.0], 0.002), 0.0).is_none());
        // A plate with its corners on no common circle.
        assert!(settled(&outline(&[[0.0, 0.0], [40.0, 0.0], [47.0, 13.0], [30.0, 25.0], [0.0, 25.0]]), 0.005).is_none());
    }
}
