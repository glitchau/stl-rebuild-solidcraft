//! Through holes read from their rims (T6, decision 9-p19.6). A mesh can leave the wall of a small
//! hole as scraps that no cylinder or cone fits, while its rims in the flat faces are still clean
//! circles. Two rims on one axis, and every point of the mesh between them on circles round it,
//! give the hole and its countersink.

use crate::faces::EdgeKind;
use crate::geom::{self, V3};
use crate::surface::Surface;

use super::hole::{first_crossing, round_depth};
use super::{CAP_COS, Candidate, HoleShape, Kind, Part, Shape};

/// A rim or a ring of points has at least this many, with no wider gap (radians) between two.
const POINTS: usize = 8;
const GAP: f64 = 1.0;
/// The included angles a countersink can have, in degrees.
const SINK: [f64; 2] = [30.0, 150.0];

/// A circular opening in the flat face `face`, which faces along `out`.
struct Rim {
    face: u32,
    centre: V3,
    out: V3,
    r: f64,
}

/// The mean radius of `ps` round the axis through `o` along `a`, where they all lie on one circle.
fn ring(ps: &[V3], o: V3, a: V3, eps: f64) -> Option<f64> {
    let (x, y) = geom::frame(a);
    let at: Vec<(f64, f64)> = ps.iter().map(|p| geom::sub(*p, o)).map(|d| (geom::dot(d, x), geom::dot(d, y))).collect();
    let r = at.iter().map(|q| q.0.hypot(q.1)).sum::<f64>() / at.len().max(1) as f64;
    let mut turns: Vec<f64> = at.iter().map(|q| q.1.atan2(q.0)).collect();
    turns.sort_by(f64::total_cmp);
    let first = turns.first()? + std::f64::consts::TAU;
    let gap = turns.iter().zip(turns.iter().skip(1).chain([&first])).map(|(a, b)| b - a).fold(0.0, f64::max);
    (ps.len() >= POINTS && gap <= GAP && at.iter().all(|q| (q.0.hypot(q.1) - r).abs() <= eps)).then_some(r)
}

/// The circular openings in flat faces.
fn rims(part: &Part, eps: f64) -> Vec<Rim> {
    let mut out = Vec::new();
    for f in (0..part.model.faces.len() as u32).filter(|&f| part.sharp.kept(f)) {
        let Some(Surface::Plane { normal, .. }) = part.surface(f) else { continue };
        for l in part.model.loops[f as usize].iter().filter(|l| !l.outer && l.edges.iter().all(|e| e.kind == EdgeKind::Convex)) {
            let mut ps: Vec<V3> = l.edges.iter().flat_map(|e| e.points.iter().copied()).collect();
            ps.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            ps.dedup_by(|a, b| geom::norm(geom::sub(*a, *b)) <= 1e-9);
            // The middle of its box: points spread unevenly round a circle don't move it.
            let (x, y) = geom::frame(*normal);
            let middle = |v: V3| {
                let (a, b) = ps.iter().map(|p| geom::dot(*p, v)).fold((f64::INFINITY, f64::NEG_INFINITY), |m, d| (m.0.min(d), m.1.max(d)));
                geom::scale(v, 0.5 * (a + b))
            };
            let centre = geom::add(geom::scale(*normal, part.level(f, *normal)), geom::add(middle(x), middle(y)));
            if let Some(r) = ring(&ps, centre, *normal, eps) {
                out.push(Rim { face: f, centre, out: part.outward[f as usize], r });
            }
        }
    }
    out
}

/// The through holes that nothing in `known` makes.
pub fn rim_holes(part: &Part, known: &[Candidate]) -> Vec<Candidate> {
    let eps = 2.0 * part.tol.max(1e-3);
    let rims = rims(part, eps);
    let beside = |p: V3, o: V3, a: V3| {
        let d = geom::sub(p, o);
        geom::norm(geom::sub(d, geom::scale(a, geom::dot(d, a))))
    };
    let mut out = Vec::new();
    for (i, m) in rims.iter().enumerate() {
        let into = geom::scale(m.out, -1.0);
        let depth = |n: &Rim| geom::dot(geom::sub(n.centre, m.centre), into);
        // The rim at its other end: the nearest one across from it.
        let far = rims.iter().enumerate().filter(|(_, n)| geom::dot(n.out, m.out) <= -CAP_COS && depth(n) > part.tol && beside(n.centre, m.centre, into) <= eps).min_by(|a, b| depth(a.1).total_cmp(&depth(b.1)));
        // Each pair once.
        let Some((_, n)) = far.filter(|(j, _)| *j > i) else { continue };
        let made = |c: &Candidate| matches!(&c.shape, Shape::Hole(h) if geom::dot(h.into, into).abs() >= CAP_COS && beside(h.at, m.centre, into) <= m.r.min(n.r));
        if !known.iter().any(made) {
            out.extend(hole(part, m, n, eps));
        }
    }
    out
}

/// The hole from rim `m` to rim `n`.
fn hole(part: &Part, m: &Rim, n: &Rim, eps: f64) -> Option<Candidate> {
    let into = geom::scale(m.out, -1.0);
    let length = geom::dot(geom::sub(n.centre, m.centre), into);
    let wide = m.r.max(n.r) + eps;
    let place = |p: V3| {
        let d = geom::sub(p, m.centre);
        let l = geom::dot(d, into);
        (l, geom::norm(geom::sub(d, geom::scale(into, l))))
    };
    // Every point of the mesh between the two, in rings.
    let mut inside: Vec<(f64, V3)> = part.mesh.vertices.iter().map(|v| (place(*v), *v)).filter(|((l, r), _)| *l > part.tol && *l < length - part.tol && *r <= wide).map(|((l, _), v)| (l, v)).collect();
    inside.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut rings = vec![(0.0, m.r)];
    for g in inside.chunk_by(|a, b| b.0 - a.0 <= part.tol) {
        let ps: Vec<V3> = g.iter().map(|x| x.1).collect();
        rings.push((g.iter().map(|x| x.0).sum::<f64>() / g.len() as f64, ring(&ps, m.centre, into, eps)?));
    }
    rings.push((length, n.r));
    // One radius all along, or wider at one end only: a countersink there.
    let r = m.r.min(n.r);
    let wall: Vec<bool> = rings.iter().map(|x| (x.1 - r).abs() <= eps).collect();
    let sink = match (wall[0], wall[wall.len() - 1], wall[1..wall.len() - 1].iter().all(|w| *w)) {
        (true, true, true) => None,
        (false, true, true) if rings.len() > 2 => Some((m, rings[1].0)),
        (true, false, true) if rings.len() > 2 => Some((n, length - rings[rings.len() - 2].0)),
        _ => return None,
    };
    let straight: Vec<f64> = rings.iter().zip(&wall).filter(|x| *x.1).map(|x| x.0.1).collect();
    // A mean of scraps: its digits past hundredths of the diameter say nothing.
    let r = 0.5 * (200.0 * straight.iter().sum::<f64>() / straight.len() as f64).round() / 100.0;
    let countersink = match sink {
        Some((at, deep)) => Some((2.0 * at.r, 2.0 * ((at.r - r) / deep).atan().to_degrees())).filter(|s| (SINK[0]..=SINK[1]).contains(&s.1)).map(Some)?,
        None => None,
    };
    // Drilled from the countersunk end, else from the one a drill reaches from outside.
    let skip = part.tol.max(1e-3);
    let from_n = sink.map_or_else(|| first_crossing(part, m.centre, m.out, r, skip).is_some(), |s| s.0.face == n.face);
    let (mouth, end) = if from_n { (n, m) } else { (m, n) };
    let into = geom::scale(mouth.out, -1.0);
    let depth = first_crossing(part, end.centre, into, r, skip).map(|gap| round_depth(length, gap));
    let of_it = |f: &u32| {
        let vs = &part.verts[*f as usize];
        !vs.is_empty() && vs.iter().map(|v| place(*v)).all(|(l, d)| l >= -part.tol && l <= length + part.tol && d <= wide)
    };
    Some(Candidate {
        kind: Kind::Hole,
        shape: Shape::Hole(HoleShape { at: mouth.centre, into, diameter: 2.0 * r, depth, counterbore: None, countersink, tip_angle: None, mouth_face: Some(mouth.face) }),
        faces: (0..part.model.faces.len() as u32).filter(of_it).collect(),
        walls: Vec::new(),
        needs: Vec::new(),
        short: Vec::new(),
        confidence: 0.9,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Mesh;

    /// A plate 30 x 30 x 6 with a hole through its middle along z, its wall through circles of the
    /// given radii and heights, bottom first.
    fn plate(wall: &[(f64, f64)]) -> Mesh {
        const N: usize = 32;
        let turn = |j: usize| std::f64::consts::TAU * (j % N) as f64 / N as f64;
        let at = |j: usize, (r, z): (f64, f64)| [r * turn(j).cos(), r * turn(j).sin(), z];
        let square = |j: usize, z: f64| {
            let (c, s) = (turn(j).cos(), turn(j).sin());
            let k = 15.0 / c.abs().max(s.abs());
            [k * c, k * s, z]
        };
        let mut soup = crate::stl::Soup::default();
        let mut quad = |a: V3, b: V3, c: V3, d: V3| soup.triangles.extend([[a, b, c], [a, c, d]]);
        for j in 0..N {
            for w in wall.windows(2) {
                quad(at(j, w[0]), at(j, w[1]), at(j + 1, w[1]), at(j + 1, w[0]));
            }
            let (low, high) = (wall[0], wall[wall.len() - 1]);
            quad(at(j, low), at(j + 1, low), square(j + 1, low.1), square(j, low.1));
            quad(at(j, high), square(j, high.1), square(j + 1, high.1), at(j + 1, high));
            quad(square(j, low.1), square(j + 1, low.1), square(j + 1, high.1), square(j, high.1));
        }
        Mesh::weld(&soup, 1e-9)
    }

    fn found(mesh: &Mesh) -> (Vec<HoleShape>, usize) {
        let (_, model, cands) = crate::assemble::tree_and_candidates(mesh, 0.05, u64::MAX, "Plate");
        let blends = crate::blends::blends(mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let part = Part::new(mesh, &model, &sharp, &blends, 0.05);
        let holes = rim_holes(&part, &[]).into_iter().filter_map(|c| if let Shape::Hole(h) = c.shape { Some(h) } else { None }).collect();
        (holes, rim_holes(&part, &cands).len())
    }

    #[test]
    fn a_hole_and_its_countersink_are_read_from_its_rims() {
        let mesh = plate(&[(2.0, 0.0), (2.0, 4.0), (4.0, 6.0)]);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (holes, more) = found(&mesh);
        // Its wall is whole here, so the cylinder shows it already.
        assert_eq!((holes.len(), more), (1, 0));
        let (d, angle) = holes[0].countersink.unwrap();
        assert!((holes[0].diameter - 4.0).abs() < 1e-6 && (d - 8.0).abs() < 1e-6 && (angle - 90.0).abs() < 1e-6, "{:?}", holes[0]);
        assert!(holes[0].at[2] == 6.0 && holes[0].into[2] == -1.0 && holes[0].depth.is_none(), "{:?}", holes[0]);
        // A plain hole has no sink; a waist, or a cone from rim to rim, is no drilled hole.
        assert!(found(&plate(&[(2.0, 0.0), (2.0, 6.0)])).0[0].countersink.is_none());
        assert!(found(&plate(&[(3.0, 0.0), (2.0, 3.0), (3.0, 6.0)])).0.is_empty());
        assert!(found(&plate(&[(2.0, 0.0), (4.0, 6.0)])).0.is_empty());
    }
}
