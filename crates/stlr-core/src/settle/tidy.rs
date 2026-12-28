//! Round numbers for the faces found on a rough mesh, where the mesh's error allows it.

/// `v` on the coarsest step that it is on already but for the error.
pub(super) fn typed(v: f64, error: f64) -> f64 {
    // The fit of many points is better than one point: the finest step takes a smaller part of it.
    let steps = [(1.0, 2.5), (0.5, 2.5), (0.25, 1.5), (0.1, 1.5), (0.05, 1.0), (0.01, 0.5)];
    let on = |(step, share): (f64, f64)| Some((v / step).round() * step).filter(|t| (t - v).abs() <= share * error);
    steps.into_iter().find_map(on).unwrap_or(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_goes_to_the_step_it_is_on_but_for_the_error() {
        assert_eq!([3.0065, 9.50079, 36.9936, 12.7031].map(|v| (typed(v, 0.005) * 1e6).round() / 1e6), [3.0, 9.5, 37.0, 12.7]);
        assert!((typed(12.728, 0.005) - 12.73).abs() < 1e-9 && typed(12.728, 0.001) == 12.728);
    }
}
