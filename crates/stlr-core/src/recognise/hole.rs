//! Holes (DESIGN.md §4.4): a concave cylinder that goes nearly all the way round, on any axis,
//! with what its two ends meet. An end that meets a face convex is a mouth; a flat floor or a
//! cone met concave ends a blind hole (the cone is a drill point). At the mouth, a cone met
//! convex is a countersink, and a flat ring stepping out to a wider concave cylinder is a
//! counterbore. A hole with a mouth at neither end is left to other features.

use crate::faces::EdgeKind;
use crate::geom::{self, V3};
use crate::surface::Surface;

use super::{Candidate, HoleShape, Kind, Part, Shape};

/// How much of a full turn a hole's cylinder must cover (a slot's round end covers half).
pub(super) const MIN_TURN_DEG: f64 = 330.0;

/// How much of a turn face `f` covers round the axis through `o` along `a`: the largest gap
/// between its vertices' angles, taken from a full turn.
pub(super) fn turn(part: &Part, f: u32, o: V3, a: V3) -> f64 {
    turn_of(part, &[f], o, a)
}

/// How much of a turn the faces `fs` cover together.
fn turn_of(part: &Part, fs: &[u32], o: V3, a: V3) -> f64 {
    let (u, v) = geom::frame(a);
    let mut angles: Vec<f64> = fs.iter().filter_map(|&f| part.verts.get(f as usize)).flatten().map(|p| {
        let w = geom::sub(*p, o);
        geom::dot(w, v).atan2(geom::dot(w, u))
    }).collect();
    if angles.len() < 3 {
        return 0.0;
    }
    angles.sort_by(f64::total_cmp);
    let mut gap = angles[0] + std::f64::consts::TAU - angles[angles.len() - 1];
    for w in angles.windows(2) {
        gap = gap.max(w[1] - w[0]);
    }
    360.0 - gap.to_degrees()
}

/// Whether a cylinder face is a hole's (material outside it): its facets face the axis.
pub(super) fn concave(part: &Part, f: u32, o: V3, a: V3) -> bool {
    let n = part.outward.get(f as usize).copied().unwrap_or([0.0; 3]);
    // The mean outward normal of a whole turn is near zero: use the facets one by one.
    let Some(face) = part.model.faces.get(f as usize) else { return false };
    let mut inward = 0usize;
    let mut total = 0usize;
    for &t in face.triangles.iter().step_by((face.triangles.len() / 64).max(1)) {
        let (Some((nn, _)), Some(c)) = (part.mesh.normal_area(t as usize), part.mesh.corners(t as usize)) else { continue };
        let m = geom::scale(geom::add(geom::add(c[0], c[1]), c[2]), 1.0 / 3.0);
        let w = geom::sub(m, o);
        let radial = geom::sub(w, geom::scale(a, geom::dot(w, a)));
        total += 1;
        if geom::dot(nn, radial) < 0.0 {
            inward += 1;
        }
    }
    let _ = n;
    total > 0 && 2 * inward > total
}

/// What an end of a cylinder meets: the faces across its loop there.
struct End {
    level: f64,
    others: Vec<(u32, EdgeKind)>,
}

fn ends(part: &Part, f: u32, a: V3) -> Vec<End> {
    ends_of(part, &[f], a)
}

/// Whether the faces a bore of radius `r` meets at `end` are all curved pieces that turn in over
/// it, but for slivers the mesh left between them.
fn domed(part: &Part, end: &End, r: f64) -> bool {
    let curved = |f: u32| !matches!(part.surface(f), Some(Surface::Plane { .. } | Surface::Cylinder { .. }));
    let sliver = |f: u32| part.area(f) < 0.05 * r * r;
    end.others.iter().all(|&(f, k)| f != u32::MAX && k == EdgeKind::Concave && (curved(f) || sliver(f))) && end.others.iter().any(|&(f, _)| curved(f))
}

/// The two outermost rims of the faces `fs` (pieces of one wall, cut apart where another hole
/// crosses it) along `a`, lowest first; the rims in between, where other holes cross, are left
/// out. Fewer than two: no rims to read.
fn outer_ends(part: &Part, fs: &[u32], a: V3) -> Vec<End> {
    let mut all = ends_of(part, fs, a);
    if all.len() < 2 {
        return all;
    }
    all.sort_by(|x, y| x.level.total_cmp(&y.level));
    let hi = all.pop();
    let lo = all.into_iter().next();
    lo.into_iter().chain(hi).collect()
}

fn ends_of(part: &Part, fs: &[u32], a: V3) -> Vec<End> {
    fs.iter()
        .filter_map(|&f| part.sharp.loops.get(f as usize))
        .flatten()
        .map(|l| {
            let pts: Vec<V3> = l.edges.iter().flat_map(|e| e.points.iter().copied()).collect();
            let level = pts.iter().map(|p| geom::dot(*p, a)).sum::<f64>() / pts.len().max(1) as f64;
            let mut others: Vec<(u32, EdgeKind)> = Vec::new();
            for e in &l.edges {
                if !others.iter().any(|(o, _)| *o == e.other) {
                    others.push((e.other, e.kind));
                }
            }
            End { level, others }
        })
        .collect()
}

/// How far a drill of radius `r` from `p` along `dir` goes before it meets the part's surface,
/// past `skip`: the nearest crossing of the mesh by the axis and four lines round it at 0.9 of
/// the radius. `None`: the drill leaves the part without meeting it (decision 9-p3a.1).
pub(crate) fn first_crossing(part: &Part, p: V3, dir: V3, r: f64, skip: f64) -> Option<f64> {
    let (u, v) = geom::frame(dir);
    let starts = [p, geom::add(p, geom::scale(u, 0.9 * r)), geom::sub(p, geom::scale(u, 0.9 * r)), geom::add(p, geom::scale(v, 0.9 * r)), geom::sub(p, geom::scale(v, 0.9 * r))];
    let mut best: Option<f64> = None;
    for t in 0..part.mesh.triangles.len() {
        let Some([a, b, c]) = part.mesh.corners(t) else { continue };
        let (e1, e2) = (geom::sub(b, a), geom::sub(c, a));
        let h = geom::cross(dir, e2);
        let det = geom::dot(e1, h);
        if det.abs() < 1e-12 {
            continue;
        }
        for s in &starts {
            // Moller and Trumbore's test: the crossing's place in the triangle and along the line.
            let w = geom::sub(*s, a);
            let bu = geom::dot(w, h) / det;
            if !(0.0..=1.0).contains(&bu) {
                continue;
            }
            let q = geom::cross(w, e1);
            let bv = geom::dot(dir, q) / det;
            if bv < 0.0 || bu + bv > 1.0 {
                continue;
            }
            let d = geom::dot(e2, q) / det;
            if d > skip && best.is_none_or(|x| d < x) {
                best = Some(d);
            }
        }
    }
    best
}

/// A blind hole's depth, from `from` to somewhere in the empty run `gap` long beyond it: the
/// roundest number in the run's middle half, nearest its middle (decision 9-p3a.1).
pub(super) fn round_depth(from: f64, gap: f64) -> f64 {
    let (lo, hi, mid) = (from + 0.25 * gap, from + 0.75 * gap, from + 0.5 * gap);
    for step in [1.0, 0.5, 0.1, 0.01] {
        let d = (mid / step).round() * step;
        if (lo..=hi).contains(&d) {
            return (d * 1e9).round() / 1e9;
        }
    }
    mid
}

pub(super) fn coaxial(s: &Surface, o: V3, a: V3, eps: f64) -> bool {
    let on_axis = |p: V3| {
        let w = geom::sub(p, o);
        geom::norm(geom::sub(w, geom::scale(a, geom::dot(w, a)))) <= eps
    };
    match s {
        Surface::Cylinder { origin, axis, .. } => geom::dot(*axis, a).abs() >= super::CAP_COS && on_axis(*origin),
        Surface::Cone { apex, axis, .. } => geom::dot(*axis, a).abs() >= super::CAP_COS && on_axis(*apex),
        Surface::Plane { normal, .. } => geom::dot(*normal, a).abs() >= super::CAP_COS,
        _ => false,
    }
}

/// The holes of the part.
pub fn holes(part: &Part) -> Vec<Candidate> {
    let eps = (0.5 * part.tol).max(1e-3);
    let mut out = Vec::new();
    let mut used: Vec<u32> = Vec::new();
    // Narrowest first: a counterbore's wide cylinder is taken with its hole.
    let mut cyls: Vec<(u32, V3, V3, f64)> = (0..part.model.faces.len() as u32)
        .filter(|&f| part.sharp.kept(f))
        .filter_map(|f| match part.surface(f) {
            Some(Surface::Cylinder { origin, axis, radius }) => Some((f, *origin, *axis, *radius)),
            _ => None,
        })
        .collect();
    cyls.sort_by(|x, y| x.3.total_cmp(&y.3));
    for &(f, o, a, r) in &cyls {
        if used.contains(&f) || turn(part, f, o, a) < MIN_TURN_DEG || !concave(part, f, o, a) {
            continue;
        }
        // The other pieces of this wall: coaxial, the same radius, concave.
        let pieces: Vec<u32> = cyls
            .iter()
            .filter(|&&(g, _, _, rg)| g == f || (!used.contains(&g) && (rg - r).abs() <= eps && part.surface(g).is_some_and(|s| coaxial(s, o, a, eps)) && concave(part, g, o, a)))
            .map(|x| x.0)
            .collect();
        let es = outer_ends(part, &pieces, a);
        if es.len() != 2 || (es[1].level - es[0].level).abs() <= part.same_level() {
            continue;
        }
        let mut faces = pieces.clone();
        used.extend(pieces.iter().copied());
        // Each end: a mouth (with what is round it) or a bottom.
        #[derive(Debug)]
        enum Kind2 {
            Mouth { face: Option<u32>, level: f64, sink: Option<(f64, f64, u32)>, bore: Option<(f64, f64, u32, u32, f64)> },
            Flat(u32),
            Point(u32, f64),
            Unknown,
        }
        let read = |end: &End, other_level: f64| -> Kind2 {
            if end.others.len() != 1 {
                // A mouth on several faces (across an edge): a mouth all the same when all are
                // convex.
                if end.others.iter().all(|(_, k)| *k == EdgeKind::Convex) {
                    return Kind2::Mouth { face: None, level: end.level, sink: None, bore: None };
                }
                return Kind2::Unknown;
            }
            let (g, k) = end.others[0];
            let Some(s) = part.surface(g) else { return Kind2::Unknown };
            let outward = if end.level > other_level { 1.0 } else { -1.0 };
            match (s, k) {
                (Surface::Cone { half_angle, .. }, EdgeKind::Concave) if coaxial(s, o, a, eps) => Kind2::Point(g, 2.0 * half_angle.to_degrees()),
                (Surface::Cone { half_angle, .. }, EdgeKind::Convex) if coaxial(s, o, a, eps) => {
                    // A countersink: the cone's other end meets a face, convex.
                    let ce = ends(part, g, a);
                    let top = ce.iter().max_by(|x, y| (outward * x.level).total_cmp(&(outward * y.level)));
                    match top {
                        Some(t) if t.others.iter().all(|(_, k)| *k == EdgeKind::Convex) => {
                            let level = t.level;
                            let dia = 2.0 * (r + (level - end.level).abs() * half_angle.tan());
                            Kind2::Mouth { face: t.others.first().map(|x| x.0), level, sink: Some((dia, 2.0 * half_angle.to_degrees(), g)), bore: None }
                        }
                        // The bottom of a wider hole, its drill point: this one goes on from there
                        // (decision 9-p22.5).
                        Some(t) if t.others.iter().any(|(h, k)| *k == EdgeKind::Concave && matches!(part.surface(*h), Some(c @ Surface::Cylinder { radius, .. }) if *radius > r + eps && coaxial(c, o, a, eps)) && concave(part, *h, o, a)) => {
                            Kind2::Mouth { face: None, level: end.level, sink: None, bore: None }
                        }
                        _ => Kind2::Unknown,
                    }
                }
                (Surface::Plane { .. }, EdgeKind::Concave) if coaxial(s, o, a, eps) => Kind2::Flat(g),
                (Surface::Plane { .. }, EdgeKind::Convex) if coaxial(s, o, a, eps) => {
                    // A ring stepping out to a wider coaxial cylinder: a counterbore.
                    // The wider wall goes round the hole, slits or not: jaws or lugs that stand round
                    // it on the same circle leave wide openings between them (decision 235-p17.1).
                    let ring = part.sharp.neighbours(g);
                    let of = |h: u32| match part.surface(h) {
                        Some(c @ Surface::Cylinder { radius, .. }) if *radius > r + eps && coaxial(c, o, a, eps) => Some(*radius),
                        _ => None,
                    };
                    let round = |rb: f64| turn_of(part, &ring.iter().filter(|(h, k)| *k == EdgeKind::Concave && of(*h).is_some_and(|x| (x - rb).abs() <= eps)).map(|x| x.0).collect::<Vec<_>>(), o, a) >= MIN_TURN_DEG;
                    let wider = ring.iter().find(|(h, k)| *k == EdgeKind::Concave && of(*h).is_some_and(round));
                    if let Some(&(cb, _)) = wider
                        && let Some(Surface::Cylinder { radius: rb, .. }) = part.surface(cb)
                        && concave(part, cb, o, a)
                    {
                        let ce = ends(part, cb, a);
                        if let Some(t) = ce.iter().max_by(|x, y| (outward * x.level).total_cmp(&(outward * y.level)))
                            && t.others.iter().all(|(_, k)| *k == EdgeKind::Convex)
                        {
                            // Slits down from the rim lower the rim's mean level: the wall's own top counts
                            // (decision 235-p13.1).
                            let (lo, hi) = part.span(cb, a);
                            let level = if outward > 0.0 { hi.max(t.level) } else { lo.min(t.level) };
                            // Of the faces round it, the one the drill starts on: a slit's floor is lower.
                            let on = |g: u32| part.surface(g).is_some_and(|s| matches!(s, Surface::Plane { .. }) && coaxial(s, o, a, eps)) && (part.level(g, a) - level).abs() <= part.same_level();
                            let face = t.others.iter().map(|x| x.0).find(|&g| on(g)).or(t.others.first().map(|x| x.0));
                            return Kind2::Mouth { face, level, sink: None, bore: Some((2.0 * rb, (level - end.level).abs(), cb, g, end.level)) };
                        }
                        return Kind2::Unknown;
                    }
                    Kind2::Mouth { face: Some(g), level: end.level, sink: None, bore: None }
                }
                (_, EdgeKind::Convex) => Kind2::Mouth { face: Some(g), level: end.level, sink: None, bore: None },
                _ => Kind2::Unknown,
            }
        };
        // A chamfer round the mouth as wide as half the hole's radius is a countersink (the
        // blend finder takes any cone between two faces for a chamfer).
        let sunk = |end: &End, other_level: f64, k: Kind2| -> Kind2 {
            let Kind2::Mouth { face, sink: None, bore: None, .. } = k else { return k };
            let Some(loops) = part.model.loops.get(f as usize) else { return k };
            for l in loops {
                let level = l.edges.iter().flat_map(|e| e.points.iter()).map(|p| geom::dot(*p, a)).sum::<f64>() / l.edges.iter().map(|e| e.points.len()).sum::<usize>().max(1) as f64;
                if (level - end.level).abs() > 0.5 * r.max(part.same_level()) {
                    continue;
                }
                for e in &l.edges {
                    let g = e.other;
                    let Some(Surface::Cone { half_angle, .. }) = part.surface(g) else { continue };
                    if part.sharp.blend_of.get(g as usize).copied().flatten().is_none() || !coaxial(part.surface(g).unwrap_or(&Surface::Sphere { centre: [0.0; 3], radius: 0.0 }), o, a, eps) {
                        continue;
                    }
                    let (lo, hi) = part.span(g, a);
                    let outward = if end.level > other_level { 1.0 } else { -1.0 };
                    let top = if outward > 0.0 { hi } else { lo };
                    let width = (top - level).abs() * half_angle.tan();
                    if width >= 0.5 * r {
                        return Kind2::Mouth { face, level: top, sink: Some((2.0 * (r + width), 2.0 * half_angle.to_degrees(), g)), bore: None };
                    }
                }
            }
            k
        };
        let k0 = sunk(&es[0], es[1].level, read(&es[0], es[1].level));
        let k1 = sunk(&es[1], es[0].level, read(&es[1], es[0].level));
        // The axis point at a level along it.
        let along = |l: f64| geom::add(o, geom::scale(a, l - geom::dot(o, a)));
        let skip = part.tol.max(1e-3);
        let lo = pieces.iter().map(|&g| part.span(g, a).0).fold(f64::INFINITY, f64::min);
        let hi = pieces.iter().map(|&g| part.span(g, a).1).fold(f64::NEG_INFINITY, f64::max);
        // The mouth to drill from: the one with a counterbore or countersink; else the one a
        // drill reaches from outside the part (a hole through one wall of a tube opens into the
        // bore at its other end: decision 9-p3a.1); else the one on a flat, as nothing of a curved
        // face is left on the hole's axis to start from (decision 235-p33.2); else the first that
        // faces up most along the axis.
        let (mouth, bottom, bottom_level) = match (&k0, &k1) {
            (Kind2::Mouth { .. }, Kind2::Mouth { .. }) => {
                let fancy = |k: &Kind2| matches!(k, Kind2::Mouth { sink: Some(_), .. } | Kind2::Mouth { bore: Some(_), .. });
                let up = |l: f64| geom::dot(a, [0.0, 0.0, 1.0]) * l + geom::dot(a, [0.0, 1.0, 0.0]) * l * 1e-3 + geom::dot(a, [1.0, 0.0, 0.0]) * l * 1e-6;
                // `es` is lowest first: end 0 opens at `lo`, end 1 at `hi`.
                let open0 = first_crossing(part, along(lo), geom::scale(a, -1.0), r, skip).is_none();
                let open1 = first_crossing(part, along(hi), a, r, skip).is_none();
                let flat = |k: &Kind2| matches!(k, Kind2::Mouth { face: Some(g), .. } if matches!(part.surface(*g), Some(Surface::Plane { normal, .. }) if geom::dot(*normal, a).abs() >= super::CAP_COS));
                let second = if fancy(&k1) != fancy(&k0) { fancy(&k1) } else if open0 != open1 { open1 } else if flat(&k1) != flat(&k0) { flat(&k1) } else { up(es[1].level) > up(es[0].level) };
                if second { (k1, k0, es[0].level) } else { (k0, k1, es[1].level) }
            }
            (Kind2::Mouth { .. }, _) => (k0, k1, es[1].level),
            (_, Kind2::Mouth { .. }) => (k1, k0, es[0].level),
            _ => continue,
        };
        let Kind2::Mouth { face: mouth_face, level, sink, bore } = mouth else { continue };
        let into = if bottom_level > level { a } else { geom::scale(a, -1.0) };
        // On a curved face the mouth's level is where the wall reaches furthest out.
        let level = match mouth_face.and_then(|g| part.surface(g)) {
            Some(Surface::Plane { point, normal }) if geom::dot(*normal, a).abs() >= super::CAP_COS => geom::dot(*point, a),
            _ => {
                if geom::dot(into, a) > 0.0 { lo.min(level) } else { hi.max(level) }
            }
        };
        let at = along(level);
        let spans: Vec<(f64, f64)> = pieces.iter().map(|&g| part.span(g, a)).collect();
        let wall_end = if geom::dot(into, a) > 0.0 { spans.iter().map(|x| x.1).fold(f64::NEG_INFINITY, f64::max) } else { spans.iter().map(|x| x.0).fold(f64::INFINITY, f64::min) };
        let (depth, tip) = match bottom {
            // Open at both ends: through, unless a drill carried on past the far end would meet
            // the part again (the far wall of a tube). Then it stops in the empty run between.
            Kind2::Mouth { .. } => match first_crossing(part, along(wall_end), into, r, skip) {
                Some(gap) => (Some(round_depth((wall_end - level).abs(), gap)), None),
                None => (None, None),
            },
            Kind2::Flat(g) => {
                // The floor is the hole's when it is a disc with this one loop.
                if part.sharp.loops.get(g as usize).is_some_and(|ls| ls.len() == 1) {
                    faces.push(g);
                }
                (Some((bottom_level - level).abs()), None)
            }
            Kind2::Point(g, angle) => {
                faces.push(g);
                (Some((wall_end - level).abs()), Some(angle))
            }
            // A bore closed by a dome of curved pieces ends flat where its straight wall does; the
            // dome past it stays a gap (decision 9-p14.2).
            Kind2::Unknown if domed(part, if geom::dot(into, a) > 0.0 { &es[1] } else { &es[0] }, r) && first_crossing(part, along(wall_end), into, 0.0, skip).is_some() => {
                (Some((bottom_level - level).abs()), None)
            }
            Kind2::Unknown => continue,
        };
        let mut shape = HoleShape { at, into, diameter: 2.0 * r, depth, counterbore: None, countersink: None, tip_angle: tip, mouth_face };
        if let Some((d, ang, g)) = sink {
            shape.countersink = Some((d, ang));
            faces.push(g);
        }
        if let Some((d, depth, cb, ring, _)) = bore {
            shape.counterbore = Some((d, depth));
            faces.extend([cb, ring]);
            used.push(cb);
        }
        out.push(Candidate { kind: Kind::Hole, shape: Shape::Hole(shape), faces, walls: Vec::new(), needs: Vec::new(), short: Vec::new(), confidence: 1.0 });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 40 x 40 x 30 block with a bore up from its bottom, of the profile `bore`: (radius, height)
    /// from the bottom to the axis.
    fn bored(bore: &[(f64, f64)]) -> crate::mesh::Mesh {
        const N: usize = 96;
        let turn = |j: usize| std::f64::consts::TAU * (j % N) as f64 / N as f64;
        let at = |j: usize, (r, z): (f64, f64)| [r * turn(j).cos(), r * turn(j).sin(), z];
        let square = |j: usize, z: f64| {
            let (c, s) = (turn(j).cos(), turn(j).sin());
            let k = 20.0 / c.abs().max(s.abs());
            [k * c, k * s, z]
        };
        let mut soup = crate::stl::Soup::default();
        for j in 0..N {
            for w in bore.windows(2) {
                let (a, b, c, d) = (at(j, w[0]), at(j + 1, w[0]), at(j + 1, w[1]), at(j, w[1]));
                soup.triangles.push([a, c, b]);
                if w[1].0 > 1e-9 {
                    soup.triangles.push([a, d, c]);
                } else {
                    soup.triangles.pop();
                    soup.triangles.push([a, d, b]);
                }
            }
            let (a, b, c, d) = (at(j, bore[0]), at(j + 1, bore[0]), square(j + 1, 0.0), square(j, 0.0));
            soup.triangles.extend([[a, b, c], [a, c, d]]);
            let (e, f) = (square(j, 30.0), square(j + 1, 30.0));
            soup.triangles.extend([[d, c, f], [d, f, e], [[0.0, 0.0, 30.0], e, f]]);
        }
        let mesh = crate::mesh::Mesh::weld(&soup, 1e-9);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        mesh
    }

    #[test]
    fn a_hole_through_a_troughs_floor_starts_on_the_flat_side() {
        // A block of 30 square with a round trough of 20 along its top, 8 deep at the middle, and a
        // hole of 4 down through its lowest line. Its upper end is on the trough's floor.
        const N: usize = 96;
        let at = |j: usize, r: f64, top: bool| {
            let a = std::f64::consts::TAU * (j % N) as f64 / N as f64;
            let (c, s) = (a.cos(), a.sin());
            let k = 2.0 + r * (15.0 / c.abs().max(s.abs()) - 2.0);
            let (x, y) = (k * c, k * s);
            [x, y, if top { 24.0 - (400.0 - x * x).sqrt() } else { 0.0 }]
        };
        let mut soup = crate::stl::Soup::default();
        let mut quad = |[a, b, c, d]: [V3; 4]| soup.triangles.extend([[a, b, c], [a, c, d]]);
        for j in 0..N {
            let k = j + 1;
            for i in 0..24u32 {
                let (r, q) = (f64::from(i) / 24.0, f64::from(i + 1) / 24.0);
                quad([at(j, r, true), at(j, q, true), at(k, q, true), at(k, r, true)]);
                quad([at(j, r, false), at(k, r, false), at(k, q, false), at(j, q, false)]);
            }
            quad([at(j, 0.0, false), at(j, 0.0, true), at(k, 0.0, true), at(k, 0.0, false)]);
            quad([at(j, 1.0, false), at(k, 1.0, false), at(k, 1.0, true), at(j, 1.0, true)]);
        }
        let mesh = crate::mesh::Mesh::weld(&soup, 1e-9);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let read = crate::assemble::Reading::new(&mesh, 0.05, u64::MAX);
        let holes: Vec<(f64, f64)> = read.candidates.iter().filter_map(|c| if let Shape::Hole(h) = &c.shape { Some((h.at[2], h.into[2])) } else { None }).collect();
        assert!(!holes.is_empty() && holes.iter().all(|h| h.0.abs() < 1e-6 && h.1 > 0.99), "{holes:?}");
    }

    #[test]
    fn a_bore_closed_by_a_dome_is_a_hole_as_deep_as_its_straight_wall() {
        // A bore of 14, 15 deep from below, closed by a cap of a sphere of radius 8.
        let edge = (7.0f64 / 8.0).asin();
        let mut bore = vec![(7.0, 0.0), (7.0, 15.0)];
        bore.extend((0..8).rev().map(|k| edge * f64::from(k) / 8.0).map(|a| (8.0 * a.sin(), 15.0 + 8.0 * (a.cos() - edge.cos()))));
        let mesh = bored(&bore);
        let read = crate::assemble::Reading::new(&mesh, 0.05, u64::MAX);
        let holes: Vec<Option<f64>> = read.candidates.iter().filter_map(|c| if let Shape::Hole(h) = &c.shape { Some(h.depth) } else { None }).collect();
        assert!(holes.len() == 1 && holes[0].is_some_and(|d| (d - 15.0).abs() < 0.05), "{holes:?}");
    }

    #[test]
    fn a_hole_that_goes_on_from_a_wider_ones_drill_point_is_a_hole_of_its_own() {
        // A bore of 7, 4 deep with a drill point of 90 degrees, and a hole of 3 from there to 28.
        let mesh = bored(&[(3.5, 0.0), (3.5, 4.0), (1.5, 6.0), (1.5, 28.0), (0.0, 28.0)]);
        let read = crate::assemble::Reading::new(&mesh, 0.05, u64::MAX);
        let mut holes: Vec<(f64, f64, f64)> = read.candidates.iter().filter_map(|c| if let Shape::Hole(h) = &c.shape { Some((h.diameter, h.at[2], h.depth.unwrap_or(f64::INFINITY))) } else { None }).collect();
        holes.sort_by(|a, b| a.0.total_cmp(&b.0));
        let near = |(a, b, c): (f64, f64, f64), (x, y, z): (f64, f64, f64)| (a - x).abs() < 0.02 && (b - y).abs() < 0.02 && (c - z).abs() < 0.02;
        assert!(holes.len() == 2 && near(holes[0], (3.0, 6.0, 22.0)) && near(holes[1], (7.0, 0.0, 4.0)), "{holes:?}");
        // The wide one is drilled first, though the narrow one explains more.
        let t = read.tree(None, "Block", &[]).0;
        let wide = t.program.parameters.iter().find(|p| p.name == "hole_1_diameter").map(|p| p.value);
        assert!(wide.is_some_and(|d| (d - 7.0).abs() < 0.02), "{:?}", t.program.parameters);
    }

    #[test]
    fn jaws_round_a_bores_mouth_are_no_counterbore() {
        // A bore of 10 in a block, and round its mouth three jaws, each 30 degrees wide, whose inner
        // sides are on one circle of 18.
        let mesh = with_jaws(&[0.0, 120.0, 240.0], 30.0);
        let read = crate::assemble::Reading::new(&mesh, 0.05, u64::MAX);
        let holes: Vec<&HoleShape> = read.candidates.iter().filter_map(|c| if let Shape::Hole(h) = &c.shape { Some(h) } else { None }).collect();
        assert!(holes.len() == 1 && holes[0].counterbore.is_none() && (holes[0].diameter - 10.0).abs() < 0.02 && (holes[0].at[2] - 20.0).abs() < 1e-6, "{holes:?}");
    }

    /// A round block of 40, 20 high, with a bore of 10 through it, and jaws 8 high on its top from a
    /// radius of 9 out to its side, each `wide` degrees, their first sides at `at`.
    fn with_jaws(at: &[f64], wide: f64) -> crate::mesh::Mesh {
        let p = |j: usize, r: f64| { let t = (5.0 * j as f64).to_radians(); [r * t.cos(), r * t.sin()] };
        let jaw = |j: usize| at.iter().any(|a| (0.0..wide).contains(&(5.0 * j as f64 + 2.5 - a)));
        let cells = (0..72).flat_map(|j| [(5.0, 9.0, 20.0), (9.0, 20.0, if jaw(j) { 28.0 } else { 20.0 })].map(|(a, b, top)| ([p(j, a), p(j, b), p((j + 1) % 72, b), p((j + 1) % 72, a)], [0.0, top])));
        let mesh = crate::recognise::tests::stepped(&cells.collect::<Vec<_>>());
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        mesh
    }
}
