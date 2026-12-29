//! Trapezoidal threads (ISO 2901 to 2904), as a lead screw has: flanks that lean 15 degrees, and
//! flats a little over a third of the pitch wide on the crest and in the floor (decision 422-p5.1).

use super::trim;

/// How far a flank's normal is from square to the axis, as |n·d|: cos 15 degrees is 0.966.
pub(super) const FLANK: std::ops::Range<f64> = 0.955..0.976;
/// The tangent of the most a trapezoid's flanks lean: halfway between its 15 degrees and a V's 30.
pub(super) const STEEPEST: f64 = 0.414;
/// Most grooves side by side: a Tr8x8(P2) has four.
pub(super) const MAX_STARTS: u32 = 4;
/// The groove's mouth over the pitch: what the crest's flat leaves.
pub(super) const MOUTH: f64 = 0.634;

/// The usual nominal diameters and pitches (ISO 2904's first two choices, and the small ones that
/// lead screws have).
const DIAMETERS: &[f64] = &[8.0, 9.0, 10.0, 11.0, 12.0, 14.0, 16.0, 18.0, 20.0, 22.0, 24.0, 26.0, 28.0, 30.0, 32.0, 36.0, 40.0, 44.0, 48.0, 50.0, 52.0, 55.0, 60.0];
const PITCHES: &[f64] = &[1.5, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 12.0];

/// What a lead screw climbs in a turn, past the metric pitches.
pub(super) const LEADS: [f64; 5] = [7.0, 8.0, 9.0, 10.0, 12.0];

/// The nominal diameter and the name of the standard size with this major diameter and pitch. A
/// nut's groove is deeper than its screw's crest by the clearance ISO 2904 gives.
pub(super) fn designation(major: f64, pitch: f64, starts: u32, internal: bool) -> Option<(f64, String)> {
    let nominal = if internal { major - 2.0 * clear(pitch) } else { major };
    let pitch = PITCHES.iter().copied().find(|p| (p - pitch).abs() < 1e-3 * pitch)?;
    let d = DIAMETERS.iter().copied().find(|d| (d - nominal).abs() <= 0.1 + 0.05 * pitch)?;
    Some((d, format!("Tr{}x{}", trim(d), turns(pitch, starts))))
}

/// Every usual size of this pitch: its nominal diameter and its name.
pub(super) fn sizes(pitch: f64, starts: u32) -> Vec<(f64, String)> {
    let pitch = PITCHES.iter().copied().find(|p| (p - pitch).abs() < 1e-3 * pitch);
    pitch.map_or(Vec::new(), |p| DIAMETERS.iter().map(|&d| (d, format!("Tr{}x{}", trim(d), turns(p, starts)))).collect())
}

/// The diameters of a size's crest and root, a screw's, or of its floor and crest, a nut's.
pub(super) fn diameters(nominal: f64, pitch: f64, internal: bool) -> (f64, f64) {
    let clear = 2.0 * clear(pitch);
    if internal { (nominal + clear, nominal - pitch) } else { (nominal, nominal - pitch - clear) }
}

/// How far a nut's floor is from its screw's crest, and the other way round (ISO 2904).
fn clear(pitch: f64) -> f64 {
    if pitch < 1.75 { 0.15 } else if pitch < 5.5 { 0.25 } else { 0.5 }
}

/// The lead in a size's name, and with several starts the pitch too, as ISO 2904 writes them.
pub(super) fn turns(pitch: f64, starts: u32) -> String {
    if starts > 1 { format!("{}(P{})", trim(pitch * f64::from(starts)), trim(pitch)) } else { trim(pitch) }
}

#[cfg(test)]
mod tests {
    use super::super::along;
    use crate::{mesh::Mesh, stl::Soup};

    /// A screw's side, `turns` pitches long, or a nut's: rows along the helix, so that every edge of its
    /// profile is an edge of the mesh.
    fn side(major: f64, pitch: f64, starts: f64, internal: bool) -> Mesh {
        // Height over the pitch and depth over the pitch: flanks of 15 degrees.
        let deep = 0.125 / 15f64.to_radians().tan();
        let profile = [(0.0, deep), (0.1875, deep), (0.3125, 0.0), (0.6875, 0.0), (0.8125, deep)];
        let (m, rows) = (72usize, 5 * 14);
        let v = |i: usize, j: usize| {
            let turn = i as f64 / m as f64;
            let (up, down) = profile[j % 5];
            let (r, t) = (0.5 * major - down * pitch, std::f64::consts::TAU * turn);
            [r * t.cos(), r * t.sin(), pitch * ((j / 5) as f64 + up + starts * turn)]
        };
        let mut soup = Soup::default();
        let mut tri = |a, b, c| soup.triangles.push(if internal { [a, c, b] } else { [a, b, c] });
        for i in 0..m * 2 {
            for j in 0..rows - 1 {
                tri(v(i, j), v(i + 1, j), v(i + 1, j + 1));
                tri(v(i, j), v(i + 1, j + 1), v(i, j + 1));
            }
        }
        Mesh::weld(&soup, 1e-6)
    }

    #[test]
    fn a_lead_screw_and_its_nut_have_their_iso_sizes() {
        for (major, pitch, starts, internal, name) in [(12.0, 3.0, 1.0, false, "Tr12x3"), (12.5, 3.0, 1.0, true, "Tr12x3"), (16.0, 4.0, 2.0, false, "Tr16x8(P4)"), (13.0, 3.0, 1.0, false, "Custom Tr13x3")] {
            let found = along(&side(major, pitch, starts, internal), [0.0, 0.0, 1.0], 0.05);
            assert_eq!(found.iter().map(|t| (t.spec(), t.internal, t.trapezoidal)).collect::<Vec<_>>(), [(name.to_string(), internal, true)]);
        }
    }
}
