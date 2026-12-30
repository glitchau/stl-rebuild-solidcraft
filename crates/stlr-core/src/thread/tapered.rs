//! Tapered pipe threads: NPT (ASME B1.20.1) and BSPT (ISO 7-1), which get 1 mm narrower with each
//! 16 mm of depth (decision 422-p3.2).

use super::{Thread, flanked, polar_at};
use crate::geom::{self, V3};
use crate::mesh::Mesh;

/// How much a radius changes with each mm along the axis.
const TAPER: f64 = 1.0 / 32.0;
/// A straight thread's phase leaves less than this share of the radii's spread, but for a coarse
/// mesh's: a tapered one read as straight leaves 0.015 to 0.09, the shorter the less.
pub(super) const DOUBTFUL: f64 = 0.005;
/// How far a diameter at the free end may be off its size's (mm).
const NEAR: f64 = 0.15;
/// How far past its length a thread's flank reaches where it stops within the wall, in pitches.
const STOPS: f64 = 0.48;
/// How far the length read may be off the one that was typed, in pitches: the flank's last points say
/// no more (decision 422-p3.3).
const LENGTH: f64 = 0.15;

/// NPT sizes, in inches: the name, the pipe's outside diameter, the threads per inch, and the pitch
/// diameters at the pipe's end and at the hole's mouth, and the length of the thread.
const NPT: &[(&str, f64, f64, f64, f64, f64)] = &[
    ("1/16", 0.3125, 27.0, 0.271_18, 0.281_18, 0.2611), ("1/8", 0.405, 27.0, 0.363_51, 0.373_60, 0.2639), ("1/4", 0.540, 18.0, 0.477_39, 0.491_63, 0.4018),
    ("3/8", 0.675, 18.0, 0.612_01, 0.627_01, 0.4078), ("1/2", 0.840, 14.0, 0.758_43, 0.778_43, 0.5337), ("3/4", 1.050, 14.0, 0.967_68, 0.988_87, 0.5457),
    ("1", 1.315, 11.5, 1.213_63, 1.238_63, 0.6828), ("1 1/4", 1.660, 11.5, 1.557_13, 1.583_38, 0.7068), ("1 1/2", 1.900, 11.5, 1.796_09, 1.822_34, 0.7235),
    ("2", 2.375, 11.5, 2.269_02, 2.296_27, 0.7565),
];

/// BSPT sizes: the name, the major diameter in mm at the gauge plane (a hole's mouth), the threads per
/// inch, how far that plane is from the pipe's end, and the length of the thread in mm.
const BSPT: &[(&str, f64, f64, f64, f64)] = &[
    ("1/16", 7.723, 28.0, 4.0, 6.5), ("1/8", 9.728, 28.0, 4.0, 6.5), ("1/4", 13.157, 19.0, 6.0, 9.7), ("3/8", 16.662, 19.0, 6.4, 10.1), ("1/2", 20.955, 14.0, 8.2, 13.2),
    ("3/4", 26.441, 14.0, 9.5, 14.5), ("1", 33.249, 11.0, 10.4, 16.8), ("1 1/4", 41.910, 11.0, 12.7, 19.1), ("1 1/2", 47.803, 11.0, 12.7, 19.1), ("2", 59.614, 11.0, 15.9, 23.4),
];

/// The size's name, the diameter of the pipe it is cut on and its length, for a thread of this pitch whose crest
/// (a hole's floor) is `major` across at its free end.
fn designation(major: f64, pitch: f64, internal: bool) -> Option<(String, f64, f64)> {
    let fits = |tpi: f64| (25.4 / tpi - pitch).abs() < 3e-3 * pitch;
    let npt = NPT.iter().filter(|s| fits(s.2)).map(|&(name, od, tpi, pipe, hole, length)| {
        let at = 25.4 * (if internal { hole } else { pipe } + 0.8 / tpi);
        ((at - major).abs(), format!("{name}-{tpi} NPT"), 25.4 * od, 25.4 * length)
    });
    let bspt = BSPT.iter().filter(|s| fits(s.2)).map(|&(name, d, _, gauge, length)| {
        let at = if internal { d } else { d - 2.0 * TAPER * gauge };
        ((at - major).abs(), format!("{} {name}", if internal { "Rc" } else { "R" }), d, length)
    });
    npt.chain(bspt).filter(|s| s.0 < NEAR).min_by(|a, b| a.0.total_cmp(&b.0)).map(|s| (s.1, s.2, s.3))
}

/// The tapered thread that `straight`, a doubtful reading, is: the mesh with the taper taken out of it,
/// one way or the other, reads as a clean thread there, of a standard size.
pub(super) fn read(mesh: &Mesh, frame @ (x, y, d): (V3, V3, V3), tol: f64, straight: &Thread) -> Option<Thread> {
    let reach = 0.5 * straight.major + 2.0 * straight.pitch;
    let found = [TAPER, -TAPER].into_iter().filter_map(|k| {
        let out = |p: &V3| {
            let (z, r) = polar_at(*p, straight.origin, frame);
            if r < 1e-6 || r > reach {
                return *p;
            }
            let q = geom::sub(*p, straight.origin);
            geom::add(*p, geom::scale(geom::sub(q, geom::scale(d, z)), k * z / r))
        };
        let plain = mesh.moved(mesh.vertices.iter().map(out).collect());
        let same = |t: &Thread| geom::norm(geom::sub(t.origin, straight.origin)) < 0.25 * straight.pitch && t.residual < 0.25 * straight.residual && t.starts == 1;
        let t = flanked(&plain, frame, tol, false).into_iter().filter(same).min_by(|a, b| a.residual.total_cmp(&b.residual))?;
        // A pipe is narrowest at its end, and a hole is widest at its mouth.
        let up = (k > 0.0) != t.internal;
        let at = if up { t.end } else { t.start };
        let (name, od, length) = designation(t.major - 2.0 * k * at, t.pitch, t.internal)?;
        Some((t, k, up, name, od, length))
    });
    let (t, k, up, name, od, length) = found.min_by(|a, b| a.0.residual.total_cmp(&b.0.residual))?;
    let polar: Vec<(f64, f64)> = mesh.vertices.iter().map(|v| polar_at(*v, t.origin, (x, y, d))).collect();
    let real = |r: f64| [t.start, t.end].map(|z| r - k * z);
    let (root, crest) = (real(0.5 * t.minor).into_iter().fold(f64::INFINITY, f64::min), real(0.5 * t.major).into_iter().fold(0.0, f64::max));
    // The hole as it is drilled, seen where the crests stop or just past them: SolidCraft makes it the
    // size's own.
    let plain = if t.internal {
        let least = polar.iter().filter(|p| p.0 > t.start - 1.5 * t.pitch && p.0 < t.end + 1.5 * t.pitch && p.1 > root - 0.25 * t.pitch).map(|p| p.1).fold(f64::INFINITY, f64::min);
        crate::profile::snap(2.0 * least, 0.2 * tol)
    } else {
        od
    };
    let (major, minor) = if t.internal { (2.0 * crest, plain) } else { (plain, 2.0 * root) };
    // From the free end, a chamfer there included, to where the thread stops: within the wall, or with it.
    let way = if up { 1.0 } else { -1.0 };
    let (near, far) = if up { (t.end, t.start) } else { (t.start, t.end) };
    let past = |z: f64, from: f64| (z - from) * way;
    let free = polar.iter().filter(|p| p.1 <= 0.5 * major + tol && past(p.0, near) > 0.0 && past(p.0, near) < t.pitch).map(|p| p.0).fold(near, |a, z| if past(z, a) > 0.0 { z } else { a });
    let wall = polar.iter().any(|p| (p.1 - 0.5 * plain).abs() <= tol && past(p.0, far) < -0.25 * t.pitch);
    // SolidCraft winds it from there, so a length a little off turns every tooth: the size's own, or a
    // round one.
    let read = past(free, far) - STOPS * t.pitch;
    let near = |l: f64| (l - read).abs() <= LENGTH * t.pitch;
    let typed = Some(length).filter(|l| near(*l)).or_else(|| [1.0, 0.5].into_iter().map(|s: f64| (read / s).round() * s).find(|l| near(*l)));
    let stop = if wall { free - way * typed.unwrap_or(read) } else { far };
    Some(Thread { major, minor, cut: [free, stop], designation: Some(name), clearance: 0.0, diameter: plain, groove: None, taper: Some((k, 0.5 * t.major)), trapezoidal: false, out: None, ..t })
}

/// The least and the largest diameter a tapered size's teeth or grooves reach, cut into a shaft or hole
/// of `diameter`: `None` for a straight one.
pub(crate) fn reach(size: &str, diameter: f64, pitch: f64, length: f64) -> Option<(f64, f64)> {
    if !(size.ends_with(" NPT") || size.starts_with("R ") || size.starts_with("Rc ")) {
        return None;
    }
    let across = 1.6 * pitch + 2.0 * TAPER * length.max(10.0 * pitch) + 0.1;
    let pipe = size.starts_with("R ") || NPT.iter().any(|s| (25.4 * s.1 - diameter).abs() < 0.01);
    Some(if pipe { (diameter - across, diameter) } else { (diameter, diameter + across) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tapered_thread_is_named_by_its_free_end() {
        // As SolidCraft makes them.
        let named = |major, pitch, internal| designation(major, pitch, internal).map(|s| s.0);
        assert_eq!(named(20.716, 1.8143, false).as_deref(), Some("1/2-14 NPT"));
        assert_eq!(named(13.618, 1.4111, true).as_deref(), Some("1/4-18 NPT"));
        assert_eq!(named(12.785, 1.3368, false).as_deref(), Some("R 1/4"));
        assert_eq!(named(13.157, 1.3368, true).as_deref(), Some("Rc 1/4"));
        // The straight G1/4's pitch at no tapered size's diameter.
        assert_eq!(named(15.0, 1.3368, false), None);
    }
}
