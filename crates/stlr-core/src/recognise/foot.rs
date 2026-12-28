//! A boss's foot under a round (decision 426-p1.1). A boss is read to where its own wall ends. With a
//! round at its foot that is the round's upper edge, above what the boss stands on: where that falls
//! away, on a pipe or a slope, part of the foot hangs in the air and there is no edge to round.
//! Such a boss starts deeper, where a person would draw it from: the axis of the round body it stands
//! on, the flat bottom of the part, or else far enough down for its whole foot to be inside.

use crate::geom::{self, V3};
use crate::profile::P2;
use crate::surface::Surface;

use super::{Candidate, Kind, Part, Prism, Shape};

/// The base's axis is level with the boss's foot, or nearly: about 3 degrees.
const LEVEL: f64 = 0.05;

/// Starts each boss of `all` that hangs over the low side of a round at its foot deeper.
pub fn root(part: &Part, all: &mut [Candidate]) {
    let deeper: Vec<(usize, Prism)> = all.iter().enumerate().filter_map(|(i, c)| Some((i, rooted(part, all, c)?))).collect();
    for (i, p) in deeper {
        if let Some(c) = all.get_mut(i) {
            c.shape = Shape::Prism(p);
        }
    }
}

/// The boss `c` from where its foot is wholly inside what it stands on, when it isn't yet.
fn rooted(part: &Part, all: &[Candidate], c: &Candidate) -> Option<Prism> {
    let Shape::Prism(p) = &c.shape else { return None };
    if !p.adds || p.taper != 0.0 || p.draft.is_some() || !matches!(c.kind, Kind::Prism | Kind::Boss) {
        return None;
    }
    let tol = part.tol.max(1e-3);
    let to = p.to?;
    let own = |f: u32| c.faces.contains(&f) || c.walls.iter().any(|w| w.face == f);
    // The rounds in the corner between a wall of it and another face, each at the end it is nearer to.
    let middle = 0.5 * (p.sketch + to);
    let (mut lowest, mut highest) = (f64::INFINITY, f64::NEG_INFINITY);
    let mut feet: [Option<(f64, Vec<u32>)>; 2] = [None, None];
    for b in part.blends.blends.iter().filter(|b| !b.convex) {
        let under = match b.supports.map(own) {
            [true, false] => b.supports[1],
            [false, true] => b.supports[0],
            _ => continue,
        };
        let (lo, hi) = b.sharp_edge.iter().map(|q| p.frame.level(*q)).fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| (l.min(v), h.max(v)));
        if lo > hi || lo < middle && hi > middle {
            continue;
        }
        lowest = lowest.min(lo);
        highest = highest.max(hi);
        let (k, deepest) = if hi <= middle { (0, lo) } else { (1, hi) };
        if let Some(foot) = feet.get_mut(k) {
            let (d, on) = foot.get_or_insert((deepest, Vec::new()));
            *d = if k == 0 { d.min(deepest) } else { d.max(deepest) };
            on.push(under);
        }
    }
    // One foot: a web between two walls has its own rules.
    let (up, (deepest, on)) = match feet {
        [Some(f), None] => (1.0, f),
        [None, Some(f)] => (-1.0, f),
        _ => return None,
    };
    let (foot, end) = if (p.sketch < to) == (up > 0.0) { (p.sketch, to) } else { (to, p.sketch) };
    // All at one height, it is read to there already.
    if (foot - deepest) * up <= 2.0 * tol || highest - lowest <= 2.0 * tol {
        return None;
    }
    let level = axis_of(part, all, p, &on, up, deepest).or_else(|| bottom(part, p, up, deepest)).unwrap_or_else(|| {
        // To a whole or half millimetre of its height, so that equal bosses stay equal.
        end - up * 0.5 * (2.0 * (end - deepest).abs() - 0.01).ceil()
    });
    let (sketch, to) = if foot == p.sketch { (level, to) } else { (p.sketch, level) };
    Some(Prism { sketch, to: Some(to), face_point: if foot == p.sketch { None } else { p.face_point }, ..p.clone() })
}

/// The level of the axis of the solid round bar that a boss stands square on, where the boss's own axis
/// meets it: the bar's bore is cut later, through both.
fn axis_of(part: &Part, all: &[Candidate], p: &Prism, on: &[u32], up: f64, deepest: f64) -> Option<f64> {
    let (centre, radius) = p.outer.circle()?;
    let &[bar] = on else { return None };
    let Some(Surface::Cylinder { origin, axis, .. }) = part.surface(bar) else { return None };
    let solid = |c: &Candidate| matches!(&c.shape, Shape::Prism(b) if b.adds && b.islands.is_empty() && b.outer.circle().is_some_and(|(_, r)| r > radius)) && c.walls.iter().any(|w| w.face == bar);
    if geom::dot(*axis, p.frame.normal).abs() > LEVEL || !all.iter().any(solid) {
        return None;
    }
    let level = p.frame.level(*origin);
    let across = geom::unit(geom::cross(*axis, p.frame.normal))?;
    let apart = geom::dot(geom::sub(p.frame.to3(centre, level), *origin), across).abs();
    (apart <= 2.0 * part.tol.max(1e-3) && (deepest - level) * up > 0.0).then_some(level)
}

/// The level of the part's flat bottom under a boss, where there is only material between them.
fn bottom(part: &Part, p: &Prism, up: f64, deepest: f64) -> Option<f64> {
    let tol = part.tol.max(1e-3);
    let n = p.frame.normal;
    let (lo, hi) = part.extent(n);
    let level = if up > 0.0 { lo } else { hi };
    let flat = |f: u32| {
        let facing = part.outward.get(f as usize).is_some_and(|o| geom::dot(*o, n) * up < -0.9999);
        facing && matches!(part.surface(f), Some(Surface::Plane { .. })) && (part.level(f, n) - level).abs() <= tol
    };
    if (deepest - level) * up <= tol || !(0..part.model.faces.len() as u32).any(|f| part.sharp.kept(f) && flat(f)) {
        return None;
    }
    let ring: Vec<P2> = p.outer.polygon();
    let step = ring.len().div_ceil(24).max(1);
    let at = |q: &P2, k: f64| -> V3 { p.frame.to3(*q, level + k * (deepest - level)) };
    let whole = ring.iter().step_by(step).all(|q| [0.05, 0.35, 0.65, 0.95].iter().all(|&k| part.mesh.contains(at(q, k))));
    whole.then_some(level)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Mesh;

    /// A boss of radius 8 round Z up to 35, on a block 60 x 60 whose top slopes from 10 to 25 (or is
    /// level at 17.5), with a round of `r` at its foot.
    fn on_a_slope(r: f64, slope: f64) -> Mesh {
        const M: usize = 96;
        const N: usize = 12;
        let top = |x: f64| 17.5 + slope * x;
        let turn = |k: usize| std::f64::consts::TAU * (k % M) as f64 / M as f64;
        // A ball of `r` rolled round the foot: from where it touches the wall to where it touches the top.
        let round = |k: usize, j: usize| -> V3 {
            let (s, c) = turn(k).sin_cos();
            let l = slope.hypot(1.0);
            let ball = [(8.0 + r) * c, (8.0 + r) * s, top((8.0 + r) * c) + r * l];
            let (a, b) = ([-c, -s, 0.0], [slope / l, 0.0, -1.0 / l]);
            let w = geom::dot(a, b).acos();
            let t = w * j as f64 / N as f64;
            geom::add(ball, geom::scale(geom::add(geom::scale(a, (w - t).sin()), geom::scale(b, t.sin())), r / w.sin()))
        };
        let mut soup = crate::stl::Soup::default();
        let mut quad = |a: V3, b: V3, c: V3, d: V3| soup.triangles.extend([[a, b, c], [a, c, d]]);
        // The block's outline seen from above, a point for each angle, through its corners.
        let edge = |k: usize, z: Option<f64>| -> V3 {
            let (s, c) = turn(k).sin_cos();
            let q = 1.0 / (c.abs() / 30.0).max(s.abs() / 30.0);
            [q * c, q * s, z.unwrap_or(top(q * c))]
        };
        for k in 0..M {
            let wall = |k: usize, z: f64| [8.0 * turn(k).cos(), 8.0 * turn(k).sin(), z];
            quad(round(k, 0), round(k + 1, 0), wall(k + 1, 35.0), wall(k, 35.0));
            quad(wall(k, 35.0), wall(k + 1, 35.0), [0.0, 0.0, 35.0], [0.0, 0.0, 35.0]);
            for j in 0..N {
                quad(round(k, j + 1), round(k + 1, j + 1), round(k + 1, j), round(k, j));
            }
            quad(edge(k, None), edge(k + 1, None), round(k + 1, N), round(k, N));
            quad(edge(k, Some(0.0)), edge(k + 1, Some(0.0)), edge(k + 1, None), edge(k, None));
            quad([0.0, 0.0, 0.0], edge(k + 1, Some(0.0)), edge(k, Some(0.0)), [0.0, 0.0, 0.0]);
        }
        soup.triangles.retain(|t| t[0] != t[1] && t[1] != t[2] && t[2] != t[0]);
        Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_boss_on_a_slope_starts_at_the_parts_bottom() {
        let span = |mesh: &Mesh| {
            crate::recognise::tests::seen(mesh, |part| {
                crate::recognise::candidates(part, 6).into_iter().filter(|c| c.walls.len() == 1).find_map(|c| if let Shape::Prism(p) = c.shape { p.outer.circle().filter(|(_, r)| (r - 8.0).abs() < 0.01).and(Some([p.sketch.min(p.to?), p.sketch.max(p.to?)])) } else { None })
            })
        };
        let found = span(&on_a_slope(3.0, 0.25));
        assert!(found.is_some_and(|[a, b]| a.abs() < 1e-6 && (b - 35.0).abs() < 1e-6), "{found:?}");
        // On a level top its whole foot is at one height, and it stands there.
        let found = span(&on_a_slope(3.0, 0.0));
        assert!(found.is_some_and(|[a, b]| a > 17.0 && (b - 35.0).abs() < 1e-6), "{found:?}");
    }
}
