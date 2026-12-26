//! Where a rounded edge is picked (decision 9-p22.16): at its middle, or in the middle of each half
//! where two cuts make a full round and the edge runs over both.

use crate::blends::Blend;
use crate::geom::{self, V3};
use crate::program::Program;
use crate::recognise::Part;
use crate::recognise::full_round::is_full_round;

/// The points at which the sharp edge of `b` is picked on the solid that `prog` makes so far.
pub(super) fn picks(part: &Part, prog: &Program, b: &Blend) -> Vec<V3> {
    let cuts = |f: u32| prog.features.iter().filter(|x| x.explains.as_ref().is_some_and(|e| e.faces.contains(&f))).count();
    let halved = b.supports.iter().any(|&f| cuts(f) >= 2 && is_full_round(part, f));
    let shares: &[f64] = if halved { &[0.25, 0.75] } else { &[0.5] };
    shares.iter().map(|&s| along(&b.sharp_edge, s)).collect()
}

/// The point `share` of the way along a polyline, by length.
fn along(pts: &[V3], share: f64) -> V3 {
    let total: f64 = pts.windows(2).map(|w| geom::norm(geom::sub(w[1], w[0]))).sum();
    let mut acc = 0.0;
    for w in pts.windows(2) {
        let l = geom::norm(geom::sub(w[1], w[0]));
        if acc + l >= share * total && l > 0.0 {
            return geom::add(w[0], geom::scale(geom::sub(w[1], w[0]), (share * total - acc) / l));
        }
        acc += l;
    }
    pts.first().copied().unwrap_or([0.0; 3])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_point_is_found_by_its_share_of_the_length() {
        let line = [[0.0, 0.0, 0.0], [2.0, 0.0, 0.0], [2.0, 6.0, 0.0]];
        assert_eq!(along(&line, 0.25), [2.0, 0.0, 0.0]);
        assert_eq!(along(&line, 0.5), [2.0, 2.0, 0.0]);
        assert_eq!(along(&line, 0.75), [2.0, 4.0, 0.0]);
    }
}
