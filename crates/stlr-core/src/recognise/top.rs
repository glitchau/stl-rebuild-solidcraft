//! A cut across a body's whole top (issue #617, part 2): a key's dish, a peg's saddle, a tapered
//! foot cut at a slant. The face runs out over the body's walls all the way round, so no cap shows
//! the outline there, and no side view draws a body whose other walls lean or turn. The body goes up
//! to its highest point, and what is over the face is a cut drawn from the side. A ball's dish or
//! crown there is a turned cut (part 3).

use crate::faces::EdgeKind;
use crate::geom::{self, V3};
use crate::profile::{Loop, P2, Seg};
use crate::surface::Surface;

use super::revolve::RevolveShape;
use super::{Candidate, Frame, Kind, Part, Prism, Shape, spun};

/// The flattest and the steepest slant of a flat top (degrees): less is a square end, more a side.
const SLANT: std::ops::RangeInclusive<f64> = 1.0..=75.0;

/// How the top runs across the body, in `side` and up: a slant, or a round about a point.
enum Curve {
    Slant { level: f64, rise: f64 },
    Round { side: f64, up: f64, r: f64, dish: bool },
}

impl Curve {
    /// Its height at `s` to the side.
    fn at(&self, s: f64) -> f64 {
        match *self {
            Curve::Slant { level, rise } => level + s * rise,
            Curve::Round { side, up, r, dish } => {
                let h = (r * r - (s - side) * (s - side)).max(0.0).sqrt();
                if dish { up - h } else { up + h }
            }
        }
    }
}

/// The cuts across the whole top of the part, along each direction that a body among `found` stands
/// up in, either way. Along any other, the side of a tapered body is a slanted top too. Under a ball's
/// crown, highest where no wall reaches, those bodies go up to the part's highest point.
pub fn tops(part: &Part, found: &mut [Candidate]) -> Vec<Candidate> {
    let mut dirs: Vec<V3> = Vec::new();
    for c in found.iter() {
        if let Shape::Prism(p) = &c.shape
            && p.adds
            && !dirs.iter().any(|d| geom::dot(*d, p.frame.normal).abs() >= super::CAP_COS)
        {
            dirs.push(p.frame.normal);
        }
    }
    let mut out = Vec::new();
    for d in dirs {
        for up in [d, geom::scale(d, -1.0)] {
            for f in 0..part.model.faces.len() as u32 {
                let round = ball(part, f, up);
                if round.is_some() {
                    found.iter_mut().for_each(|c| raised(part, c, up));
                }
                out.extend(top(part, f, up).or(round));
            }
        }
    }
    out
}

/// The body `c` up to the part's highest point, where it runs along `up` and ends under that.
fn raised(part: &Part, c: &mut Candidate, up: V3) {
    let Shape::Prism(p) = &mut c.shape else { return };
    let way = geom::dot(p.frame.normal, up);
    let high = way.signum() * part.extent(up).1;
    let Some(to) = p.to.as_mut().filter(|_| p.adds && p.draft.is_none() && way.abs() >= super::CAP_COS) else { return };
    // Its end, or where its sketch is: a tapered one stays drawn where it is.
    if (*to - p.sketch) * way > 0.0 {
        if (high - *to) * way > 0.0 {
            *to = high;
        }
    } else if p.taper == 0.0 && (high - p.sketch) * way > 0.0 {
        p.sketch = high;
    }
}

/// Face `f` as the whole top of the part towards `up`.
fn top(part: &Part, f: u32, up: V3) -> Option<Candidate> {
    if !part.sharp.kept(f) {
        return None;
    }
    let out = *part.outward.get(f as usize)?;
    let loops = part.sharp.loops.get(f as usize)?;
    if loops.iter().flat_map(|l| &l.edges).any(|x| x.kind != EdgeKind::Convex) {
        return None;
    }
    // Across the body: the line that the cut runs along.
    let n = match part.surface(f)? {
        Surface::Plane { .. } if SLANT.contains(&geom::dot(out, up).clamp(-1.0, 1.0).acos().to_degrees()) => geom::unit(geom::cross(out, up))?,
        Surface::Cylinder { axis, .. } if geom::dot(*axis, up).abs() <= super::WALL_SIN => *axis,
        _ => return None,
    };
    let n = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].into_iter().find(|w| geom::dot(*w, n).abs() >= super::CAP_COS).unwrap_or(n);
    let side = geom::unit(geom::cross(up, n))?;
    // Between walls that are all seen edge on or face on along that line, the body is drawn from there.
    let walls = loops.iter().find(|l| l.outer)?;
    if walls.edges.iter().all(|x| part.is_wall(x.other, n) || part.cap_side(x.other, n).is_some()) {
        return None;
    }
    // A turned body cut at a slant has its own recogniser ([`super::slanted`]).
    let turned = |g: u32| matches!(part.surface(g), Some(Surface::Cylinder { axis, .. }) if geom::dot(*axis, up).abs() >= super::CAP_COS);
    let curve = match part.surface(f)? {
        Surface::Plane { point, .. } => {
            if walls.edges.iter().all(|x| turned(x.other)) {
                return None;
            }
            let (a, b) = (geom::dot(out, side), geom::dot(out, up));
            Curve::Slant { level: geom::dot(*point, out) / b, rise: -a / b }
        }
        Surface::Cylinder { origin, radius, .. } => Curve::Round { side: snap(part, geom::dot(*origin, side)), up: snap(part, geom::dot(*origin, up)), r: snap(part, *radius), dish: dished(part, f, *origin, up)? },
        _ => return None,
    };
    // Nothing of the part is over it.
    let tol = part.tol.max(1e-3);
    if part.mesh.vertices.iter().any(|v| geom::dot(*v, up) > curve.at(geom::dot(*v, side)) + 2.0 * tol) {
        return None;
    }
    let (s0, s1) = part.extent(side);
    let past = super::flat::past(0.5 * (s1 - s0));
    let high = part.extent(up).1 + past;
    let frame = Frame::along(n);
    let (t0, t1) = part.extent(frame.normal);
    let at = |s: f64, h: f64| frame.to2(geom::add(geom::scale(side, s), geom::scale(up, h)));
    let segs = outline(&curve, (s0 - past, s1 + past), high, &at)?;
    let over = super::flat::past(0.5 * (t1 - t0));
    Some(Candidate {
        kind: Kind::Step,
        shape: Shape::Prism(Prism { frame, outer: Loop { segs }, islands: Vec::new(), sketch: t0 - over, to: Some(t1 + over), towards: 1.0, adds: false, face_point: None, taper: 0.0, draft: None }),
        faces: vec![f],
        walls: Vec::new(),
        needs: Vec::new(),
        short: Vec::new(),
        confidence: 0.9,
    })
}

/// Face `f`, part of a ball, as the whole top of the part towards `up`: what is over it, turned about
/// the line through the ball's middle.
fn ball(part: &Part, f: u32, up: V3) -> Option<Candidate> {
    let Surface::Sphere { centre, radius } = part.surface(f).filter(|_| part.sharp.kept(f))? else { return None };
    let loops = part.sharp.loops.get(f as usize)?;
    if loops.iter().flat_map(|l| &l.edges).any(|x| x.kind != EdgeKind::Convex) {
        return None;
    }
    // A dish in the middle of a flat has its own reading, and a round body's ball end is its profile's.
    let own = |g: u32| part.cap_side(g, up).is_some() || matches!(part.surface(g), Some(Surface::Cylinder { axis, .. } | Surface::Cone { axis, .. }) if geom::dot(*axis, up).abs() >= super::CAP_COS);
    if loops.iter().find(|l| l.outer)?.edges.iter().all(|x| own(x.other)) {
        return None;
    }
    let curve = Curve::Round { side: 0.0, up: snap(part, geom::dot(*centre, up)), r: snap(part, *radius), dish: dished(part, f, *centre, up)? };
    let o = geom::sub(*centre, geom::scale(up, geom::dot(*centre, up))).map(|v| snap(part, v));
    let tol = part.tol.max(1e-3);
    let far = |v: &V3| off(*v, o, up);
    if part.mesh.vertices.iter().any(|v| geom::dot(*v, up) > curve.at(far(v)) + 2.0 * tol) {
        return None;
    }
    let reach = part.mesh.vertices.iter().map(far).fold(0.0, f64::max);
    let past = super::flat::past(reach);
    let segs = outline(&curve, (0.0, reach + past), part.extent(up).1 + past, &|s, h| [s, h])?;
    Some(Candidate {
        kind: Kind::Pocket,
        shape: Shape::Revolve(RevolveShape { adds: false, branch: false, ..spun::shape(&[Loop { segs }], o, up) }),
        faces: vec![f],
        walls: Vec::new(),
        needs: Vec::new(),
        short: Vec::new(),
        confidence: 0.9,
    })
}

/// A size read from a mesh's points, without their rounding.
fn snap(part: &Part, v: f64) -> f64 {
    crate::profile::snap(v, 0.2 * part.tol)
}

/// How far `p` is from the line through `o` along `d`.
fn off(p: V3, o: V3, d: V3) -> f64 {
    let w = geom::sub(p, o);
    geom::norm(geom::sub(w, geom::scale(d, geom::dot(w, d))))
}

/// Whether the round face `f` has its middle over it, as a dish has, or under it, a crown. `None` where
/// it has both, or looks away from `up` anywhere.
fn dished(part: &Part, f: u32, middle: V3, up: V3) -> Option<bool> {
    let (mut over, mut under) = (false, false);
    for &t in &part.model.faces[f as usize].triangles {
        let (Some((nrm, _)), Some(c)) = (part.mesh.normal_area(t as usize), part.mesh.corners(t as usize)) else { continue };
        if geom::dot(nrm, up) <= 0.0 {
            return None;
        }
        if geom::dot(geom::sub(c[0], middle), up) > 0.0 { under = true } else { over = true }
    }
    (over != under).then_some(over)
}

/// What is over the curve from `s0` to `s1`, up to `high`; `None` where the curve passes that.
fn outline(curve: &Curve, (s0, s1): (f64, f64), high: f64, at: &dyn Fn(f64, f64) -> P2) -> Option<Vec<Seg>> {
    let line = |a: P2, b: P2| Seg::Line { a, b };
    let (pts, first) = match *curve {
        Curve::Slant { .. } => {
            let high = high.max(curve.at(s0)).max(curve.at(s1)) + 1.0;
            let (a, b) = (at(s0, curve.at(s0)), at(s1, curve.at(s1)));
            (vec![b, at(s1, high), at(s0, high), a], line(a, b))
        }
        Curve::Round { side, up, r, dish } => {
            // No farther than the round goes: a crown's cut goes on flat from there.
            let (a, b) = (s0.max(side - r), s1.min(side + r));
            if b - a <= 1e-6 {
                return None;
            }
            // Which way the round turns, by its point halfway: its lowest or highest can be an end.
            let half = 0.5 * (a + b);
            let (p, q, mid) = (at(a, curve.at(a)), at(b, curve.at(b)), at(half, curve.at(half)));
            let high = high.max(curve.at(a)).max(curve.at(b)) + 1.0;
            let turn = (mid[0] - p[0]) * (q[1] - mid[1]) - (mid[1] - p[1]) * (q[0] - mid[0]);
            let arc = Seg::Arc { c: at(side, up), r, a: p, b: q, ccw: turn > 0.0 };
            let mut pts = vec![q];
            if !dish && b < s1 {
                pts.push(at(s1, up));
            }
            let (left, right) = if dish { (a, b) } else { (s0, s1) };
            pts.extend([at(right, high), at(left, high)]);
            if !dish && a > s0 {
                pts.push(at(s0, up));
            }
            pts.push(p);
            (pts, arc)
        }
    };
    let mut segs = vec![first];
    segs.extend(pts.windows(2).map(|w| line(w[0], w[1])));
    Some(segs)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tapered block 20 x 16 at its foot, its four sides leaning `lean` in per mm, with its top at
    /// `h(x)` over each point.
    fn topped(lean: f64, h: &dyn Fn(f64) -> f64) -> crate::mesh::Mesh {
        const N: usize = 48;
        // The height where the side at `x`, `y` on the foot meets the top.
        let meet = |x: f64, y: f64, out: [f64; 2]| {
            let mut z = 8.0;
            for _ in 0..60 {
                z = h(x - lean * z * out[0]);
            }
            [x - lean * z * out[0], y - lean * z * out[1], z]
        };
        // Each corner's height first, so the sides' columns run between them.
        let corner = |sx: f64, sy: f64| meet(10.0 * sx, 8.0 * sy, [sx, sy]);
        let along = |a: V3, b: V3, t: f64| {
            let x = a[0] + t * (b[0] - a[0]);
            let z = h(x);
            [x, a[1].signum() * (8.0 - lean * z), z]
        };
        let (a, b, c, d) = (corner(-1.0, -1.0), corner(1.0, -1.0), corner(1.0, 1.0), corner(-1.0, 1.0));
        let front: Vec<V3> = (0..=N).map(|i| along(a, b, i as f64 / N as f64)).collect();
        let back: Vec<V3> = (0..=N).map(|i| along(d, c, i as f64 / N as f64)).collect();
        let foot = [[-10.0, -8.0, 0.0], [10.0, -8.0, 0.0], [10.0, 8.0, 0.0], [-10.0, 8.0, 0.0]];
        let mut soup = crate::stl::Soup::default();
        for i in 0..N {
            soup.triangles.extend([[front[i], front[i + 1], back[i + 1]], [front[i], back[i + 1], back[i]]]);
            soup.triangles.extend([[foot[0], front[i + 1], front[i]], [foot[3], back[i], back[i + 1]]]);
        }
        soup.triangles.extend([[foot[0], foot[1], front[N]], [foot[3], back[N], foot[2]]]);
        soup.triangles.extend([[foot[1], foot[2], back[N]], [foot[1], back[N], front[N]]]);
        soup.triangles.extend([[foot[3], foot[0], front[0]], [foot[3], front[0], back[0]]]);
        soup.triangles.extend([[foot[0], foot[2], foot[1]], [foot[0], foot[3], foot[2]]]);
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    /// A square block 18 wide, its top a ball of 30 about `middle` on its axis.
    fn balled(middle: f64, dish: bool) -> crate::mesh::Mesh {
        const N: usize = 24;
        let at = |i: usize, j: usize| -> V3 {
            let (x, y) = (18.0 * i as f64 / N as f64 - 9.0, 18.0 * j as f64 / N as f64 - 9.0);
            let h = (900.0 - x * x - y * y).sqrt();
            [x, y, if dish { middle - h } else { middle + h }]
        };
        let foot = |p: V3| [p[0], p[1], 0.0];
        let mut soup = crate::stl::Soup::default();
        for i in 0..N {
            for j in 0..N {
                let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
                soup.triangles.extend([[a, b, c], [a, c, d], [foot(a), foot(c), foot(b)], [foot(a), foot(d), foot(c)]]);
            }
            for (p, q) in [(at(i, 0), at(i + 1, 0)), (at(N, i), at(N, i + 1)), (at(i + 1, N), at(i, N)), (at(0, i + 1), at(0, i))] {
                soup.triangles.extend([[foot(p), foot(q), q], [foot(p), q, p]]);
            }
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    /// What is over the round from its middle out, as a ball's dish or crown is turned: the long way
    /// round has the same ends, and SolidCraft refuses it (it crosses the axis).
    #[test]
    fn a_round_that_starts_at_its_middle_runs_the_short_way() {
        for dish in [true, false] {
            let curve = Curve::Round { side: 0.0, up: if dish { 38.0 } else { -20.0 }, r: 30.0, dish };
            for turned in [1.0, -1.0] {
                let segs = outline(&curve, (0.0, 14.0), 13.0, &|s, h| [s, turned * h]).unwrap();
                let top = segs.iter().map(|g| turned * g.start()[1]).fold(f64::NEG_INFINITY, f64::max);
                let over: f64 = (0..1400).map(|k| 0.01 * (top - curve.at(0.01 * f64::from(k) + 0.005))).sum();
                assert!((Loop { segs }.area() - over).abs() < 0.01, "{dish} {turned}");
            }
        }
    }

    #[test]
    fn a_balls_dish_or_crown_over_a_block_is_a_turned_cut() {
        for (name, mesh) in [("dish", balled(38.0, true)), ("crown", balled(-20.0, false))] {
            let (off, kinds) = read(&mesh);
            assert!(off < 0.01 && kinds.len() == 2 && kinds[0] == "extrude", "{name}: {off} {kinds:?}");
        }
    }

    fn read(mesh: &crate::mesh::Mesh) -> (f64, Vec<&'static str>) {
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (t, off, _) = crate::assemble::search::search_tree(mesh, 0.05, u64::MAX, crate::assemble::search::WORK, "Key");
        (off, t.kinds.iter().map(|k| k.1).collect())
    }

    #[test]
    fn a_tapered_blocks_dish_crown_or_slant_is_one_cut() {
        let dish = |x: f64| 37.0 - (900.0 - x * x).sqrt();
        let crown = |x: f64| (900.0 - x * x).sqrt() - 21.0;
        let slant = |x: f64| 7.0 + 0.2 * x;
        for (name, h) in [("dish", &dish as &dyn Fn(f64) -> f64), ("crown", &crown), ("slant", &slant)] {
            let (off, kinds) = read(&topped(0.25, h));
            assert!(off < 0.005 && kinds == ["extrude", "cut"], "{name}: {off} {kinds:?}");
        }
    }

    #[test]
    fn a_straight_blocks_dish_is_still_drawn_from_the_side() {
        let (off, kinds) = read(&topped(0.0, &|x| 37.0 - (900.0 - x * x).sqrt()));
        assert!(off < 0.005 && kinds == ["extrude"], "{off} {kinds:?}");
    }
}
