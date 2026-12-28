//! The ellipse an outline of arcs follows (decision 435-p4.1).

use crate::fit3d::solve;
use crate::profile::{Loop, P2, Seg};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ellipse {
    pub centre: P2,
    /// The long axis's direction, in degrees from the sketch's x: above -90, up to 90.
    pub angle: f64,
    /// Half the long axis and half the short one.
    pub radii: [f64; 2],
}

/// Points evenly round the ellipse about `centre`, from the end `u` of its long axis on; `b` is
/// half its short one.
pub fn points(centre: P2, u: P2, b: f64) -> Vec<P2> {
    const POINTS: u32 = 180;
    let a = u[0].hypot(u[1]).max(f64::MIN_POSITIVE);
    let v = [-u[1] * b / a, u[0] * b / a];
    (0..POINTS).map(|k| (f64::from(k) * std::f64::consts::TAU / f64::from(POINTS)).sin_cos()).map(|(s, c)| [centre[0] + c * u[0] + s * v[0], centre[1] + c * u[1] + s * v[1]]).collect()
}

impl Ellipse {
    /// About how far `p` is from it: exact on it, and to the first order beside it.
    pub fn distance(&self, p: P2) -> f64 {
        let (s, c) = self.angle.to_radians().sin_cos();
        let d = [p[0] - self.centre[0], p[1] - self.centre[1]];
        let [a, b] = self.radii;
        let (u, v) = ((d[0] * c + d[1] * s) / a, (d[1] * c - d[0] * s) / b);
        let slope = 2.0 * (u / a).hypot(v / b);
        if slope > 0.0 { (u * u + v * v - 1.0).abs() / slope } else { b }
    }

    /// The least squares ellipse through `points`.
    fn through(points: &[P2]) -> Option<Ellipse> {
        let n = points.len() as f64;
        let mid = points.iter().fold([0.0; 2], |m, p| [m[0] + p[0] / n, m[1] + p[1] / n]);
        let size = points.iter().map(|p| (p[0] - mid[0]).hypot(p[1] - mid[1])).fold(0.0, f64::max);
        // a x² + b xy + c y² + d x + e y = 1, about the points' middle and in units of their size.
        let mut m = vec![vec![0.0; 6]; 5];
        for p in points {
            let (x, y) = ((p[0] - mid[0]) / size, (p[1] - mid[1]) / size);
            let row = [x * x, x * y, y * y, x, y, 1.0];
            for (i, r) in m.iter_mut().enumerate() {
                r.iter_mut().zip(row).for_each(|(v, w)| *v += row[i] * w);
            }
        }
        let [a, b, c, d, e] = <[f64; 5]>::try_from(solve(&mut m)?).ok()?;
        let det = 4.0 * a * c - b * b;
        if det <= 0.0 || a <= 0.0 {
            return None;
        }
        let (x, y) = ((b * e - 2.0 * c * d) / det, (b * d - 2.0 * a * e) / det);
        let level = 1.0 + a * x * x + b * x * y + c * y * y;
        // The two curvatures of the form, the smaller along the long axis.
        let (half, turn) = (0.5 * (a + c), 0.5 * (a - c).hypot(b));
        let angle = 0.5 * (-b).atan2(c - a);
        let radii = [level / (half - turn), level / (half + turn)].map(|v| v.sqrt() * size);
        let degrees = angle.to_degrees();
        radii.iter().all(|r| r.is_finite()).then_some(Ellipse { centre: [mid[0] + x * size, mid[1] + y * size], angle: if degrees <= -90.0 { degrees + 180.0 } else { degrees }, radii })
    }

    /// The ellipse that `lp`, drawn in arcs, follows all the way round within `tol`; none for a
    /// circle, or for an outline of a few arcs, which are its own.
    pub fn of(lp: &Loop, tol: f64) -> Option<Ellipse> {
        const FEW: usize = 6;
        // What is left at the end of the walk round can be one short line.
        if lp.segs.iter().filter(|s| matches!(s, Seg::Arc { .. })).count() < FEW {
            return None;
        }
        let ends: Vec<P2> = lp.segs.iter().map(Seg::start).collect();
        let e = Ellipse::through(&ends)?;
        let on = |p: P2| e.distance(p) <= tol;
        (e.radii[0] - e.radii[1] > tol && ends.iter().all(|p| on(*p)) && lp.polygon().into_iter().all(on) && lp.segs.iter().all(|s| !matches!(s, Seg::Line { a, b } if !on([0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])])))).then_some(e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 72 points round an ellipse at `centre`, turned by `angle` degrees.
    fn round(centre: P2, angle: f64, [a, b]: [f64; 2]) -> Vec<P2> {
        let (s, c) = angle.to_radians().sin_cos();
        (0..72).map(|k| (5.0 * k as f64).to_radians()).map(|t| (a * t.cos(), b * t.sin())).map(|(x, y)| [centre[0] + x * c - y * s, centre[1] + x * s + y * c]).collect()
    }

    #[test]
    fn an_ellipse_drawn_in_arcs_is_found_again() {
        for (centre, angle, radii) in [([0.0, 0.0], 0.0, [30.0, 20.0]), ([140.0, -7.5], 90.0, [12.0, 11.0]), ([3.0, 4.0], -35.0, [40.0, 8.0]), ([0.0, 0.0], 0.0, [20.0, 10.0])] {
            let lp = crate::recognise::lettering::drawn(&round(centre, angle, radii), 0.05).expect("drawn");
            let e = Ellipse::of(&lp, 0.05).expect("an ellipse");
            let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
            assert!(near(e.centre[0], centre[0]) && near(e.centre[1], centre[1]) && near(e.radii[0], radii[0]) && near(e.radii[1], radii[1]), "{e:?}");
            assert!(near(e.angle, angle), "{e:?}");
        }
    }

    #[test]
    fn another_oval_is_no_ellipse() {
        // Pushed in by up to 0.4 mm three times round.
        let points: Vec<P2> = round([0.0; 2], 0.0, [30.0, 20.0]).iter().enumerate().map(|(k, p)| p.map(|v| v * (1.0 - 0.01 * (15.0 * k as f64).to_radians().sin()))).collect();
        let lp = crate::recognise::lettering::drawn(&points, 0.05).expect("drawn");
        assert_eq!(Ellipse::of(&lp, 0.05), None);
    }
}
