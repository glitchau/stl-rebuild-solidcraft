//! Round bars between round walls, and the ring they carry (decision 235-p21.1): a handwheel's spokes
//! run from its hub to its rim. A bar like that has no flat end that shows its outline, and the rim is
//! one torus all round, which no other face turns with. The bar is drawn from inside the one wall to
//! inside the other, so that the three stay one body when a size changes.

use crate::faces::EdgeKind;
use crate::geom::{self, V3};
use crate::profile::{Loop, Seg};
use crate::surface::Surface;

use super::hole::{concave, turn};
use super::revolve::ring;
use super::{Candidate, Frame, Kind, Part, Prism, Shape};

/// The bars nothing in `others` makes, and each ring they run into.
pub fn spokes(part: &Part, others: &[Candidate]) -> Vec<Candidate> {
    let n = part.model.faces.len() as u32;
    let made = |f: u32| others.iter().any(|c| c.adds() && (c.faces.contains(&f) || c.walls.iter().any(|w| w.face == f)));
    let mut out: Vec<Candidate> = (0..n).filter(|&f| part.sharp.kept(f) && !made(f)).filter_map(|f| bar(part, f)).collect();
    // One along a world axis first: a pattern of them starts from it, on a world plane.
    let aslant = |c: &Candidate| !matches!(&c.shape, Shape::Prism(p) if p.frame.normal.iter().any(|x| x.abs() >= super::CAP_COS));
    out.sort_by_key(aslant);
    let rims: Vec<Candidate> = (0..n)
        .filter(|&f| !others.iter().any(|c| c.faces.contains(&f)))
        .filter_map(|f| {
            let (surface, vs) = (part.surface(f)?, part.verts.get(f as usize)?);
            let bars: Vec<u32> = out.iter().map(|c| c.faces[0]).filter(|b| part.sharp.neighbours(*b).iter().any(|x| x.0 == f)).collect();
            (!bars.is_empty() && whole(surface, vs)).then(|| ring(part, f, bars)).flatten()
        })
        .collect();
    out.extend(rims);
    out
}

/// Whether the points `vs` of a torus go all the way round its axis, and all round its section.
fn whole(surface: &Surface, vs: &[V3]) -> bool {
    let Surface::Torus { centre, axis, major, .. } = surface else { return false };
    let (u, v) = geom::frame(*axis);
    let (mut about, mut section): (Vec<f64>, Vec<f64>) = vs
        .iter()
        .map(|p| {
            let w = geom::sub(*p, *centre);
            let (x, y, h) = (geom::dot(w, u), geom::dot(w, v), geom::dot(w, *axis));
            (y.atan2(x), h.atan2(x.hypot(y) - major))
        })
        .unzip();
    let widest = |a: &mut Vec<f64>| {
        a.sort_by(f64::total_cmp);
        (0..a.len()).map(|k| (a[(k + 1) % a.len()] - a[k]).rem_euclid(std::f64::consts::TAU)).fold(0.0, f64::max)
    };
    vs.len() >= 9 && widest(&mut about) < 0.6 && widest(&mut section) < 1.2
}

/// The round bar whose side is the face `f`: solid, all the way round, and at each end inside
/// another wall, at least one of them round.
fn bar(part: &Part, f: u32) -> Option<Candidate> {
    let Surface::Cylinder { origin, axis, radius } = *part.surface(f)? else { return None };
    let near = part.sharp.neighbours(f);
    if near.is_empty() || near.iter().any(|(g, k)| *k != EdgeKind::Concave || part.surface(*g).is_none()) || concave(part, f, origin, axis) || turn(part, f, origin, axis) < super::hole::MIN_TURN_DEG {
        return None;
    }
    let frame = Frame::along(axis);
    let e = frame.normal;
    let on = |level: f64| geom::add(origin, geom::scale(e, level - geom::dot(origin, e)));
    let (lo, hi) = part.span(f, e);
    let mid = 0.5 * (lo + hi);
    // Each end: the wall it runs into, and how far into it the bar is drawn.
    let mut ends = [None; 2];
    for l in part.sharp.loops.get(f as usize)? {
        let ps: Vec<V3> = l.edges.iter().flat_map(|x| x.points.iter().copied()).collect();
        let level = ps.iter().map(|p| geom::dot(*p, e)).sum::<f64>() / ps.len().max(1) as f64;
        let [first, rest @ ..] = &l.edges[..] else { return None };
        let end = &mut ends[usize::from(level > mid)];
        if end.is_some() || rest.iter().any(|x| x.other != first.other) {
            return None;
        }
        *end = Some((first.other, into(part, first.other, on(level), if level > mid { e } else { geom::scale(e, -1.0) })?));
    }
    let [Some((g0, p0)), Some((g1, p1))] = ends else { return None };
    let flat = |g: u32| matches!(part.surface(g), Some(Surface::Plane { .. }));
    let (from, to) = (geom::dot(p0, e), geom::dot(p1, e));
    if flat(g0) && flat(g1) || to - from <= part.tol {
        return None;
    }
    // The part is there all across each end.
    let there = |level: f64, g: u32| flat(g) || (0..8).map(|k| std::f64::consts::FRAC_PI_4 * f64::from(k)).all(|t| {
        let q = geom::add(geom::scale(frame.x, 0.95 * radius * t.cos()), geom::scale(frame.y, 0.95 * radius * t.sin()));
        part.mesh.contains(geom::add(on(level), q))
    });
    if !there(from, g0) || !there(to, g1) {
        return None;
    }
    // Sketched in the wall it stands on: a ring is carried by its bars, so the other one.
    let carried = |g: u32| matches!(part.surface(g), Some(Surface::Torus { .. }));
    let (foot, sketch, far) = if carried(g0) { (g1, to, from) } else { (g0, from, to) };
    Some(Candidate {
        kind: Kind::Boss,
        shape: Shape::Prism(Prism {
            frame,
            outer: Loop { segs: vec![Seg::Circle { c: frame.to2(origin), r: radius }] },
            islands: Vec::new(),
            sketch,
            to: Some(far),
            towards: (far - sketch).signum(),
            adds: true,
            face_point: None,
            taper: 0.0,
            draft: None,
        }),
        faces: vec![f],
        walls: Vec::new(),
        needs: vec![foot],
        short: Vec::new(),
        confidence: 0.9,
    })
}

/// Where a bar that reaches the wall `g` near `p`, going along `d`, is drawn to: the flat wall itself,
/// the middle of a rim's section, or a post's axis. In a tube, the middle of its wall.
fn into(part: &Part, g: u32, p: V3, d: V3) -> Option<V3> {
    match *part.surface(g)? {
        Surface::Plane { point, normal } => {
            let along = geom::dot(d, normal);
            (along.abs() >= super::CAP_COS).then(|| geom::add(p, geom::scale(d, geom::dot(geom::sub(point, p), normal) / along)))
        }
        Surface::Torus { centre, axis, major, .. } => {
            // Where the bar's axis comes nearest the middle circle, for a bar that points at the axis.
            let w = geom::sub(p, centre);
            let flat = geom::sub(w, geom::scale(axis, geom::dot(w, axis)));
            let r = geom::norm(flat);
            let out = geom::dot(geom::unit(flat)?, d);
            (out.abs() > 0.99 && geom::dot(w, axis).abs() <= part.tol).then(|| geom::add(p, geom::scale(d, (major - r) * out.signum())))
        }
        Surface::Cylinder { origin, axis, radius } if !concave(part, g, origin, axis) => {
            let w = geom::sub(p, origin);
            let flat = geom::sub(w, geom::scale(axis, geom::dot(w, axis)));
            if geom::dot(axis, d).abs() > super::WALL_SIN || geom::dot(geom::unit(flat)?, d) > -0.99 {
                return None;
            }
            let bore = (0..part.model.faces.len() as u32)
                .filter_map(|h| match part.surface(h) {
                    Some(s @ Surface::Cylinder { origin: o, axis: a, radius: r }) if super::hole::coaxial(s, origin, axis, part.tol) && concave(part, h, *o, *a) => Some(*r),
                    _ => None,
                })
                .filter(|r| *r < radius)
                .fold(0.0, f64::max);
            let stop = if bore > 0.0 { 0.5 * (radius + bore) } else { 0.0 };
            Some(geom::add(p, geom::scale(d, geom::norm(flat) - stop)))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A wheel: a hub 26 across and 24 high, four round bars 8 thick, and a rim 12 thick on a circle
    /// of 88. Every vertex is on its surface.
    fn wheel() -> crate::mesh::Mesh {
        const N: usize = 48;
        const M: usize = 14;
        let mut soup = crate::stl::Soup::default();
        let angle = |j: usize| std::f64::consts::TAU * (j % N) as f64 / N as f64;
        // The outline of a sector, a square of side 2 in its own coordinates.
        let edge = |j: usize| { let (c, s) = (angle(j).cos(), angle(j).sin()); let k = c.abs().max(s.abs()); [c, s].map(|v| if v.abs() > k * (1.0 - 1e-12) { v.signum() } else { v / k }) };
        let quarter = std::f64::consts::FRAC_PI_4;
        for sector in 0..4 {
            let (sin, cos) = (2.0 * quarter * f64::from(sector)).sin_cos();
            let turned = |p: V3| [cos * p[0] - sin * p[1], sin * p[0] + cos * p[1], p[2]];
            let mut quad = |q: [V3; 4]| soup.triangles.extend([[q[0], q[1], q[2]], [q[0], q[2], q[3]]].map(|t| t.map(turned)));
            let bar = |j: usize| [4.0 * angle(j).cos(), 4.0 * angle(j).sin()];
            // Hub and rim by (angle round the wheel, height or angle round the rim's section).
            let hub = |[a, z]: [f64; 2]| [13.0 * a.cos(), 13.0 * a.sin(), z];
            let rim = |[a, b]: [f64; 2]| { let r = 44.0 - 6.0 * b.cos(); [r * a.cos(), r * a.sin(), 6.0 * b.sin()] };
            let on_hub = |j: usize| { let [y, z] = bar(j); [(y / 13.0).asin(), z] };
            let on_rim = |j: usize| { let [y, z] = bar(j); let b = (z / 6.0).asin(); [(y / (44.0 - 6.0 * b.cos())).asin(), b] };
            let between = |a: [f64; 2], b: [f64; 2], i: usize| [0, 1].map(|k| a[k] + (b[k] - a[k]) * i as f64 / M as f64);
            for j in 0..N {
                let k = (j + 1) % N;
                let (h, r) = (|j: usize| { let [x, y] = edge(j); [quarter * x, 12.0 * y] }, |j: usize| { let [x, y] = edge(j); [quarter * x, std::f64::consts::PI * y] });
                for i in 0..M {
                    quad([hub(between(on_hub(j), h(j), i)), hub(between(on_hub(j), h(j), i + 1)), hub(between(on_hub(k), h(k), i + 1)), hub(between(on_hub(k), h(k), i))]);
                    quad([rim(between(on_rim(k), r(k), i)), rim(between(on_rim(k), r(k), i + 1)), rim(between(on_rim(j), r(j), i + 1)), rim(between(on_rim(j), r(j), i))]);
                }
                quad([hub(on_hub(j)), hub(on_hub(k)), rim(on_rim(k)), rim(on_rim(j))]);
                // The hub's top and bottom.
                let (p, q) = (hub(h(j)), hub(h(k)));
                if p[2] == q[2] {
                    quad([q, p, [0.0, 0.0, p[2]], [0.0, 0.0, p[2]]]);
                }
            }
        }
        soup.triangles.retain(|t| t[0] != t[1] && t[1] != t[2] && t[2] != t[0]);
        let mesh = crate::mesh::Mesh::weld(&soup, 1e-9);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        mesh
    }

    #[test]
    fn a_wheel_is_its_hub_one_bar_with_its_pattern_and_its_rim() {
        let (tree, off, _) = crate::assemble::search::search_tree(&wheel(), 0.05, u64::MAX, crate::assemble::search::WORK, "Wheel");
        let kinds: Vec<&str> = tree.kinds.iter().map(|k| k.1).collect();
        assert!(off < 0.02 && tree.gaps.is_empty() && kinds == ["extrude", "extrude", "pattern", "revolve"], "{off} {kinds:?} {:?}", tree.gaps);
        // The bar is drawn on a world plane, from the hub's axis to the middle of the rim.
        let crate::program::Op::Extrude { sketch, .. } = &tree.program.features[1].op else { panic!() };
        assert!(matches!(sketch.plane, crate::program::Plane::World { .. }), "{:?}", sketch.plane);
        let length = tree.program.parameters.iter().find(|p| p.name == "boss_1_height").map(|p| p.value);
        assert!(length.is_some_and(|l| (l - 44.0).abs() < 1e-3), "{:?}", tree.program.parameters);
    }
}
