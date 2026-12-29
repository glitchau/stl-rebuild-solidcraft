//! How a loft through three sections or more runs between them (decision 441-p4.1): every point of
//! the outline goes along one cubic B-spline through its places on the sections. All points share the
//! spline's parameter: the mean of what the way between the sections is at each corner, where the corner
//! before the first one counts twice. The knots inside are means of three parameters. Measured on
//! SolidCraft's lofts through three to five sections, to 0.01 mm.

use crate::profile::{Loop, P2};

/// Points along each piece of an outline, its corners among them.
pub const PER: usize = 4;
/// Points round a circle.
const ROUND: usize = 16;

/// Points along `l`, in its order: `fine` times [`PER`] for each piece, or [`ROUND`] for a circle.
pub fn points(l: &Loop, fine: usize) -> Vec<P2> {
    crate::evaluate::corner_points(l, fine * if l.circle().is_some() { ROUND } else { PER })
}

/// Which of an outline's [`points`] the way between the sections is measured at, when it is drawn from
/// the corner `start`.
pub fn measured(l: &Loop, fine: usize, start: usize) -> Vec<usize> {
    if l.circle().is_some() {
        return (0..ROUND).chain([0]).map(|k| k * fine).collect();
    }
    let n = l.segs.len();
    (0..n).chain([(start + n - 1) % n]).map(|k| k * fine * PER).collect()
}

/// The spline of a loft: what each section counts for at a height.
#[derive(Debug, Clone)]
pub struct Skin {
    knots: Vec<f64>,
    degree: usize,
    /// The inverse of the spline's values at the sections' parameters.
    inverse: Vec<Vec<f64>>,
    heights: Vec<f64>,
}

impl Skin {
    /// The loft through sections at `heights`, each with the same points in the same order, those at the
    /// places `measured` as [`measured`] gives them. `None`: two sections are at one place, or it doesn't go one
    /// way.
    pub fn new(heights: &[f64], points: &[Vec<P2>], measured: &[usize]) -> Option<Skin> {
        let n = heights.len();
        if n < 2 || points.len() != n || points.iter().any(|p| p.is_empty() || p.len() != points[0].len()) {
            return None;
        }
        if heights.windows(2).any(|w| (w[1] - w[0]).abs() < 1e-9) {
            return None;
        }
        let mut at = vec![0.0; n];
        for &i in measured {
            let far = |k: usize| (points[k][i][0] - points[k - 1][i][0]).hypot(points[k][i][1] - points[k - 1][i][1]).hypot(heights[k] - heights[k - 1]);
            let whole: f64 = (1..n).map(far).sum();
            let mut way = 0.0;
            for (k, t) in at.iter_mut().enumerate().skip(1) {
                way += far(k);
                *t += way / whole / measured.len() as f64;
            }
        }
        at[n - 1] = 1.0;
        let degree = (n - 1).min(3);
        let mut knots = vec![0.0; degree + 1];
        knots.extend((1..n - degree).map(|j| at[j..j + degree].iter().sum::<f64>() / degree as f64));
        knots.extend(vec![1.0; degree + 1]);
        let mut skin = Skin { knots, degree, inverse: Vec::new(), heights: heights.to_vec() };
        skin.inverse = inverse(at.iter().map(|&t| skin.basis(t)).collect())?;
        let rises = heights[n - 1] > heights[0];
        let along: Vec<f64> = (0..=64).map(|i| skin.height(f64::from(i) / 64.0)).collect();
        along.windows(2).all(|w| w[1] != w[0] && (w[1] > w[0]) == rises).then_some(skin)
    }

    /// The spline's basis at `t`, one value for each section.
    fn basis(&self, t: f64) -> Vec<f64> {
        let (p, u) = (self.degree, &self.knots);
        let n = u.len() - p - 1;
        let k = (p..n).rev().find(|&i| u[i] <= t).unwrap_or(p);
        let mut own = vec![1.0];
        for d in 1..=p {
            let mut next = vec![0.0; d + 1];
            for r in 0..d {
                let (a, b) = (u[k + r + 1 - d], u[k + 1 + r]);
                let w = own[r] / (b - a);
                next[r] += w * (b - t);
                next[r + 1] += w * (t - a);
            }
            own = next;
        }
        let mut out = vec![0.0; n];
        out[k - p..=k].copy_from_slice(&own);
        out
    }

    /// What each section counts for at `t`.
    fn shares(&self, t: f64) -> Vec<f64> {
        let own = self.basis(t);
        (0..own.len()).map(|j| own.iter().zip(&self.inverse).map(|(b, row)| b * row[j]).sum()).collect()
    }

    fn height(&self, t: f64) -> f64 {
        self.shares(t).iter().zip(&self.heights).map(|(s, h)| s * h).sum()
    }

    /// What each section counts for at the height `h`: they add up to 1.
    pub fn at(&self, h: f64) -> Vec<f64> {
        let rises = self.heights[self.heights.len() - 1] > self.heights[0];
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..32 {
            let t = 0.5 * (lo + hi);
            if (self.height(t) < h) == rises { lo = t } else { hi = t }
        }
        self.shares(0.5 * (lo + hi))
    }
}

/// The points of the sections `points`, mixed by `shares`.
pub fn mixed(points: &[Vec<P2>], shares: &[f64]) -> Vec<P2> {
    (0..points[0].len()).map(|i| points.iter().zip(shares).fold([0.0, 0.0], |s, (p, w)| [s[0] + w * p[i][0], s[1] + w * p[i][1]])).collect()
}

/// The inverse of the square matrix `a`, by its rows.
fn inverse(mut a: Vec<Vec<f64>>) -> Option<Vec<Vec<f64>>> {
    let n = a.len();
    let mut out: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| f64::from(u8::from(i == j))).collect()).collect();
    for i in 0..n {
        let p = (i..n).max_by(|&x, &y| a[x][i].abs().total_cmp(&a[y][i].abs()))?;
        if a[p][i].abs() < 1e-12 {
            return None;
        }
        a.swap(i, p);
        out.swap(i, p);
        let by = 1.0 / a[i][i];
        a[i].iter_mut().chain(&mut out[i]).for_each(|v| *v *= by);
        for r in (0..n).filter(|&r| r != i) {
            let f = a[r][i];
            for c in 0..n {
                a[r][c] -= f * a[i][c];
                out[r][c] -= f * out[i][c];
            }
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The corners of a rectangle `w` by `l` about `c`, counter-clockwise.
    fn corners(w: f64, l: f64, c: P2) -> Vec<P2> {
        [[-0.5, -0.5], [0.5, -0.5], [0.5, 0.5], [-0.5, 0.5]].iter().map(|k| [c[0] + w * k[0], c[1] + l * k[1]]).collect()
    }

    #[test]
    fn a_loft_through_three_uneven_rectangles_runs_as_solidcraft_makes_it() {
        // Points on the four edges of SolidCraft's own loft, read from its STL.
        let sections = [corners(40.0, 30.0, [0.0, 0.0]), corners(30.0, 40.0, [20.0, 5.0]), corners(50.0, 20.0, [0.0, 10.0])];
        let skin = Skin::new(&[0.0, 25.0, 70.0], &sections, &[0, 1, 2, 3, 3]).unwrap();
        for (corner, x, y, z) in [
            (1, 30.424, -15.947, 13.482),
            (1, 36.263, -12.927, 35.627),
            (1, 32.38, -6.581, 55.243),
            (2, 29.853, 21.462, 12.485),
            (2, 36.214, 25.982, 33.418),
            (0, -0.898, -15.924, 14.484),
            (0, -6.85, -6.581, 55.243),
            (3, 5.64, 25.982, 33.418),
        ] {
            let p = mixed(&sections, &skin.at(z))[corner];
            assert!((p[0] - x).hypot(p[1] - y) < 0.02, "corner {corner} at {z}: {p:?}, not {x} {y}");
        }
    }

    #[test]
    fn a_loft_goes_through_its_sections_and_its_shares_add_up() {
        let heights = [0.0, 15.0, 45.0, 60.0, 90.0];
        let sections: Vec<Vec<P2>> = [40.0, 56.0, 30.0, 36.0, 24.0].iter().map(|w| corners(*w, *w, [0.0, 0.0])).collect();
        let skin = Skin::new(&heights, &sections, &[0, 1, 2, 3]).unwrap();
        for (k, h) in heights.iter().enumerate() {
            let own = skin.at(*h);
            assert!(own.iter().enumerate().all(|(j, s)| (s - f64::from(u8::from(j == k))).abs() < 1e-6), "{h}: {own:?}");
        }
        assert!((0..=30).all(|i| (skin.at(3.0 * f64::from(i)).iter().sum::<f64>() - 1.0).abs() < 1e-9));
        assert!(Skin::new(&[0.0, 0.0, 10.0], &sections[..3], &[0]).is_none(), "two sections at one height");
    }
}
