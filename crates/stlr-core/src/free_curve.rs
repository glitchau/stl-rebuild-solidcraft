//! The runs of an outline's arcs that are one free curve (decision 435-p5.1).

use crate::program::{Curve, FreeCurve, P2};

/// A joint that turns more than this is a corner: neighbouring arcs of one curve turn a few degrees
/// at most, by how far each may leave the STL's points.
const CORNER: f64 = 20.0;
/// As many arcs are still drawn as arcs.
const FEW: usize = 4;

fn arc_sweep(center: P2, start: P2, end: P2, ccw: bool) -> f64 {
    let at = |p: P2| (p[1] - center[1]).atan2(p[0] - center[0]);
    let turn = if ccw { at(end) - at(start) } else { at(start) - at(end) };
    turn.rem_euclid(std::f64::consts::TAU)
}

fn length(c: &Curve) -> f64 {
    match c {
        Curve::Line([a, b]) => (b[0] - a[0]).hypot(b[1] - a[1]),
        Curve::Arc { center, radius, start, end, ccw } => radius * arc_sweep(*center, *start, *end, *ccw),
        Curve::Circle { radius, .. } => std::f64::consts::TAU * radius,
    }
}

/// The free curves in the outline `lp`, the loop `at` of its sketch: more than [`FEW`] arcs that run
/// smoothly on into each other. A straight piece no longer than the arc beside it is one of them, and
/// so is one of twice that length with an arc on either side, where the curve turns the other way.
pub fn runs(lp: &[Curve], at: usize) -> Vec<FreeCurve> {
    longer(lp, at, FEW)
}

/// As [`runs`], of more than `few` arcs.
pub fn longer(lp: &[Curve], at: usize, few: usize) -> Vec<FreeCurve> {
    let n = lp.len();
    let arc = |i: usize| matches!(lp[i % n], Curve::Arc { .. });
    let smooth = |i: usize| {
        let (Some((_, a)), Some((b, _))) = (lp[i % n].tangents(), lp[(i + 1) % n].tangents()) else { return false };
        a[0] * b[0] + a[1] * b[1] >= CORNER.to_radians().cos()
    };
    // How long an arc runs smoothly on from `i` at that joint.
    let beside = |k: usize, joint: usize| if arc(k) && smooth(joint) { length(&lp[k % n]) } else { 0.0 };
    let bent = |i: usize| {
        let (before, after) = (beside(i + n - 1, i + n - 1), beside(i + 1, i));
        let most = if before > 0.0 && after > 0.0 { 2.0 * before.max(after) } else { before.max(after) };
        arc(i) || length(&lp[i % n]) <= most
    };
    let joined = |i: usize| bent(i) && bent(i + 1) && smooth(i);
    if (0..n).filter(|&i| arc(i)).count() <= few {
        return Vec::new();
    }
    // From a joint that ends a run, or round and round.
    let Some(from) = (0..n).find(|&i| !joined(i)) else { return vec![FreeCurve { of: at, first: 0, count: n }] };
    let mut out = Vec::new();
    let mut i = from + 1;
    while i <= from + n {
        let mut count = 1;
        while i + count <= from + n && joined(i + count - 1) {
            count += 1;
        }
        if (i..i + count).filter(|&k| arc(k)).count() > few {
            out.push(FreeCurve { of: at, first: i % n, count });
        }
        i += count;
    }
    out
}

/// Points along `curves`, close enough together for a spline through them to keep to the arcs.
pub fn points(curves: &[Curve]) -> Vec<P2> {
    const STEP: f64 = 20.0;
    let mut out: Vec<P2> = curves.first().map(Curve::start).into_iter().collect();
    for c in curves {
        if let Curve::Arc { center, radius, start, end, ccw } = c {
            let sweep = arc_sweep(*center, *start, *end, *ccw);
            let n = (sweep.to_degrees() / STEP).ceil().max(2.0) as u32;
            let from = (start[1] - center[1]).atan2(start[0] - center[0]);
            out.extend((1..n).map(|k| from + sweep * f64::from(k) / f64::from(n) * if *ccw { 1.0 } else { -1.0 }).map(|t| [center[0] + radius * t.cos(), center[1] + radius * t.sin()]));
        }
        out.push(c.end());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The outline through `ps` in lines and arcs, as a sketch has it.
    fn outline(ps: &[P2]) -> Vec<Curve> {
        crate::assemble::curves(&crate::recognise::lettering::drawn(ps, 0.05).expect("drawn"))
    }

    fn wave(k: usize) -> P2 {
        let t = k as f64 / 40.0;
        [30.0 - 60.0 * t, 20.0 + 4.0 * (std::f64::consts::TAU * t).sin()]
    }

    #[test]
    fn a_plates_wavy_side_is_one_free_curve_between_its_corners() {
        let mut ps: Vec<P2> = (0..=40).map(wave).collect();
        ps.extend([[-30.0, -20.0], [30.0, -20.0]]);
        let lp = outline(&ps);
        let found = runs(&lp, 3);
        assert_eq!(found.len(), 1, "{lp:?}");
        let f = &found[0];
        assert!(f.of == 3 && f.count == lp.len() - 3, "{f:?} of {}", lp.len());
        let near = |a: P2, b: P2| (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-9;
        let run: Vec<Curve> = (f.first..f.first + f.count).map(|k| lp[k % lp.len()].clone()).collect();
        let along = points(&run);
        assert!([along[0], along[along.len() - 1]].iter().all(|p| near(*p, wave(0)) || near(*p, wave(40))), "{along:?}");
        // The points keep to the wave.
        assert!(along.iter().all(|p| (p[1] - 20.0 - 4.0 * (std::f64::consts::TAU * (30.0 - p[0]) / 60.0).sin()).abs() < 0.03), "{along:?}");
    }

    #[test]
    fn a_smooth_outline_is_a_free_curve_all_round_and_a_slot_is_none() {
        let ps: Vec<P2> = (0..90).map(|k| (4.0 * k as f64).to_radians()).map(|t| (t, 20.0 + 2.0 * (3.0 * t).cos())).map(|(t, r)| [1.5 * r * t.cos(), r * t.sin()]).collect();
        let lp = outline(&ps);
        assert_eq!(runs(&lp, 0), [FreeCurve { of: 0, first: 0, count: lp.len() }]);
        let side = |y: f64, s: f64| Curve::Line([[-10.0 * s, y], [10.0 * s, y]]);
        let end = |x: f64, s: f64| Curve::Arc { center: [x, 0.0], radius: 5.0, start: [x, -5.0 * s], end: [x, 5.0 * s], ccw: true };
        assert!(runs(&[side(-5.0, 1.0), end(10.0, 1.0), side(5.0, -1.0), end(-10.0, -1.0)], 0).is_empty());
    }
}
