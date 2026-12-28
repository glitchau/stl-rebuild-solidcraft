//! The unit an STL was likely written in (decision 427-p1.1). An STL's numbers have no unit, and are
//! taken for millimetres. Read in the wrong one a part's sizes are odd numbers, and in the right one
//! most of them are round.

use crate::faces::FaceModel;
use crate::geom::{self, V3};
use crate::surface::Surface;

/// The units an STL may be in besides millimetres: the name the form gives one, what it is called,
/// its size in mm, and the largest part it is looked for in, in mm. Ten times any size of two decimals
/// is round, so centimetres are looked for only where the part would be tiny in millimetres.
const UNITS: [(&str, &str, f64, f64); 3] = [("in", "inches", 25.4, 2000.0), ("cm", "centimetres", 10.0, 200.0), ("m", "metres", 1000.0, 2000.0)];
/// The smallest part a unit is looked for in, in mm.
const SMALLEST: f64 = 2.0;
/// The fewest sizes that can speak for a unit.
const FEWEST: usize = 4;
/// A round size is a whole number of these (mm), as near as the fits come.
const ROUND: f64 = 0.5;
const NEAR: f64 = 0.01;
/// In the right unit this share of the sizes is round at least, and this much more than in mm.
const SHARE: f64 = 0.75;
const MORE: f64 = 0.5;

/// A unit that the sizes speak for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Likely {
    /// As the form's `units` field has it.
    pub unit: &'static str,
    pub called: &'static str,
    /// Millimetres in one.
    pub mm: f64,
}

/// The unit `sizes` (a part's, see [`sizes`]) were likely written in, when it isn't millimetres.
pub fn likely(sizes: &[f64]) -> Option<Likely> {
    if sizes.len() < FEWEST {
        return None;
    }
    let share = |mm: f64| sizes.iter().map(|s| s * mm).filter(|s| *s > 0.5 * ROUND && (s - (s / ROUND).round() * ROUND).abs() <= NEAR).count() as f64 / sizes.len() as f64;
    let across = sizes.iter().copied().fold(0.0, f64::max);
    let own = share(1.0);
    let fits = UNITS.iter().filter(|u| (SMALLEST..=u.3).contains(&(across * u.2))).map(|u| (share(u.2), u)).filter(|(s, _)| *s >= SHARE && s - own >= MORE);
    // Of two as good, the first: inches.
    fits.fold(None::<(f64, &(&'static str, &'static str, f64, f64))>, |best, x| if best.is_none_or(|b| x.0 > b.0) { Some(x) } else { best }).map(|(_, u)| Likely { unit: u.0, called: u.1, mm: u.2 })
}

/// The part's own sizes, each once: how far apart its parallel flat faces are, from the outermost and
/// from the next, and its diameters.
pub fn sizes(model: &FaceModel) -> Vec<f64> {
    let mut found: Vec<f64> = Vec::new();
    let mut levels: Vec<(V3, Vec<f64>)> = Vec::new();
    for f in &model.faces {
        match &f.surface {
            Some(Surface::Plane { point, normal }) => {
                let at = levels.iter().position(|(n, _)| geom::dot(*n, *normal).abs() > 1.0 - 1e-8);
                let (n, on) = match at.and_then(|i| levels.get_mut(i)) {
                    Some(l) => l,
                    None => {
                        levels.push((*normal, Vec::new()));
                        let Some(l) = levels.last_mut() else { continue };
                        l
                    }
                };
                on.push(geom::dot(*n, *point));
            }
            Some(Surface::Cylinder { radius, .. }) => found.push(2.0 * radius),
            _ => {}
        }
    }
    for (_, on) in &mut levels {
        on.sort_by(f64::total_cmp);
        let first = on.first().copied().unwrap_or(0.0);
        found.extend(on.iter().map(|l| l - first));
        found.extend(on.windows(2).map(|w| w[1] - w[0]));
    }
    found.sort_by(f64::total_cmp);
    let largest = found.last().copied().unwrap_or(0.0);
    found.retain(|s| *s > 1e-4 * largest);
    found.dedup_by(|a, b| *a - *b <= 1e-4 * *b);
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_parts_sizes_tell_its_unit() {
        // A flanged bushing's sizes, in mm.
        let part = [2.5, 4.5, 5.0, 19.0, 25.0, 30.0, 34.0, 44.0];
        for (unit, mm) in [("in", 25.4), ("cm", 10.0), ("m", 1000.0)] {
            // As an STL holds them.
            let written: Vec<f64> = part.iter().map(|v| f64::from((v / mm) as f32)).collect();
            let found = likely(&written);
            assert!(found.is_some_and(|l| l.unit == unit && l.mm == mm), "{unit}: {found:?}");
        }
        assert_eq!(likely(&part), None);
        // Millimetres to a tenth and a twentieth, which ten times as large would all be round, and an
        // inch part written in millimetres.
        assert_eq!(likely(&[1.05, 3.45, 6.35, 12.7, 25.15, 41.5]), None);
        assert_eq!(likely(&[3.175, 6.35, 12.7, 19.05, 44.45]), None);
        // Too few to tell.
        assert_eq!(likely(&[0.984_252, 1.732_283]), None);
    }

    #[test]
    fn a_parts_sizes_are_between_its_flat_faces() {
        let steps = |s: f64| crate::mesh::tests::cells([&[0.0, 10.0 * s, 44.0 * s], &[0.0, 25.0 * s], &[0.0, 5.0 * s, 17.5 * s]], &|[i, _, k]| i == 0 || k == 0, &|p| p);
        for (s, unit) in [(1.0, None), (1.0 / 25.4, Some("in"))] {
            let found = sizes(&crate::faces::faces_within(&steps(s), u64::MAX));
            // Along X 10, 34 and 44, along Y 25, along Z 5, 12.5 and 17.5.
            let want = [5.0, 10.0, 12.5, 17.5, 25.0, 34.0, 44.0].map(|v| v * s);
            assert!(found.len() == want.len() && found.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-6), "{found:?}");
            assert_eq!(likely(&found).map(|l| l.unit), unit);
        }
    }
}
