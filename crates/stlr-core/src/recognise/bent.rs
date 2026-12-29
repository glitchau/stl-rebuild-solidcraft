//! Bent sheets (issue #541): a flat that goes round a bend into another, all of one thickness.
//!
//! A bend's two rounds share their centre, and their radii differ by the sheet's thickness. A
//! designer draws the sheet's edge, arcs included, and pushes it along the bend. Read as blocks with
//! two fillets, the rounds lose their edges as soon as a width changes. A tab bent up from a wider
//! plate is the same outline, pushed as far as the tab is wide and joined to the plate.

use crate::blends::BlendKind;
use crate::geom::{self, V3};
use crate::profile::{Loop, P2, Seg};
use crate::surface::Surface;

use super::trace::{dist, valid};
use super::{CAP_COS, Candidate, Frame, Kind, Part, Prism, Shape, WallSpan};

/// How much of a flat has to lie in the part, by points along its middle: the rest is holes.
const MOST: f64 = 0.8;

/// A bend: its round on the outside and the one on the inside.
struct Bend {
    outer: u32,
    inner: u32,
    /// For each of the two flats it joins, the face the outside runs into and the inside's.
    flats: [[u32; 2]; 2],
    axis: V3,
    centre: V3,
    /// The inside radius, and from where to where it goes along `axis`.
    radius: f64,
    span: (f64, f64),
}

/// Every bend: a fillet outside and one inside about the same line, between two flats of one
/// thickness.
fn bends(part: &Part) -> Vec<Bend> {
    let tol = part.tol;
    let rounds: Vec<(&crate::blends::Blend, V3, V3, f64)> = (part.blends.blends.iter())
        .filter_map(|b| match (&b.kind, part.surface(b.face)?) {
            (BlendKind::Fillet { r }, Surface::Cylinder { origin, axis, .. }) => Some((b, *origin, *axis, *r)),
            _ => None,
        })
        .collect();
    let gap = |a: u32, b: u32| -> Option<f64> {
        let (Surface::Plane { point: p, .. }, Surface::Plane { point: q, .. }) = (part.surface(a)?, part.surface(b)?) else { return None };
        let (m, n) = (part.outward[a as usize], part.outward[b as usize]);
        (geom::dot(m, n) <= -CAP_COS).then(|| geom::dot(geom::sub(*p, *q), m))
    };
    let mut out = Vec::new();
    for (a, _, axis, r) in rounds.iter().filter(|x| x.0.convex) {
        let axis = Frame::along(*axis).normal;
        for (b, o, e, q) in rounds.iter().filter(|x| !x.0.convex) {
            let thick = r - q;
            let beside = geom::sub(*o, part.verts[a.face as usize][0]);
            if thick <= 2.0 * tol || geom::dot(*e, axis).abs() < CAP_COS {
                continue;
            }
            // The outside round lies its radius from the inside one's line.
            let across = geom::norm(geom::sub(beside, geom::scale(axis, geom::dot(beside, axis))));
            let (s, t) = (part.span(a.face, axis), part.span(b.face, axis));
            if (across - r).abs() > tol || (s.0 - t.0).abs() > tol || (s.1 - t.1).abs() > tol {
                continue;
            }
            let pair = |f: u32| b.supports.iter().copied().find(|&g| gap(f, g).is_some_and(|w| (w - thick).abs() <= tol)).map(|g| [f, g]);
            if let (Some(x), Some(y)) = (pair(a.supports[0]), pair(a.supports[1]))
                && x[1] != y[1]
            {
                out.push(Bend { outer: a.face, inner: b.face, flats: [x, y], axis, centre: *o, radius: *q, span: s });
            }
        }
    }
    out
}

/// The bent sheets of the part, each from one free end to the other.
pub fn sheets(part: &Part) -> Vec<Candidate> {
    let bends = bends(part);
    let mut used = vec![false; bends.len()];
    let mut out = Vec::new();
    for first in 0..bends.len() {
        if used[first] {
            continue;
        }
        // Along the sheet both ways: each step a bend and the flat it is come to from.
        let mut chain = vec![(first, 0)];
        used[first] = true;
        for forwards in [true, false] {
            loop {
                let &(k, from) = if forwards { &chain[chain.len() - 1] } else { &chain[0] };
                let ahead = bends[k].flats[if forwards { 1 - from } else { from }];
                let same = |f: &[u32; 2]| *f == ahead || [f[1], f[0]] == ahead;
                let alike = |b: &Bend| geom::dot(b.axis, bends[k].axis) >= CAP_COS && (b.span.0 - bends[k].span.0).abs() <= part.tol && (b.span.1 - bends[k].span.1).abs() <= part.tol;
                let next = (0..bends.len()).filter(|&j| !used[j] && alike(&bends[j])).find_map(|j| bends[j].flats.iter().position(same).map(|s| (j, s)));
                let Some((j, s)) = next else { break };
                used[j] = true;
                if forwards { chain.push((j, s)) } else { chain.insert(0, (j, 1 - s)) }
            }
        }
        let steps: Vec<(&Bend, usize)> = chain.iter().map(|&(k, from)| (&bends[k], from)).collect();
        out.extend(sheet(part, &steps));
    }
    out
}

/// Whether `c` is one of `sheets` drawn with sharp bends: between the same ends, with the same flats.
pub fn sharp_form(c: &Candidate, sheets: &[Candidate], tol: f64) -> bool {
    let faces = |c: &Candidate| c.walls.iter().map(|w| w.face).collect::<std::collections::BTreeSet<_>>();
    let ends = |p: &Prism| p.to.map(|t| (p.sketch.min(t), p.sketch.max(t)));
    let Shape::Prism(p) = &c.shape else { return false };
    sheets.iter().any(|s| {
        let Shape::Prism(q) = &s.shape else { return false };
        let level = ends(p).zip(ends(q)).is_some_and(|(a, b)| (a.0 - b.0).abs() <= tol && (a.1 - b.1).abs() <= tol);
        p.adds && level && geom::dot(p.frame.normal, q.frame.normal) >= CAP_COS && faces(c) == faces(s)
    })
}

/// The outline of the sheet through `steps`, pushed along its bends.
fn sheet(part: &Part, steps: &[(&Bend, usize)]) -> Option<Candidate> {
    let tol = part.tol;
    let (first, last) = (steps.first()?, steps.last()?);
    let axis = first.0.axis;
    let span = first.0.span;
    let frame = Frame::along(axis);
    // Where `p` comes to on the plane of face `f`, in the sketch.
    let foot = |f: u32, p: V3| -> Option<P2> {
        let Surface::Plane { point, normal } = part.surface(f)? else { return None };
        Some(frame.to2(geom::sub(p, geom::scale(*normal, geom::dot(geom::sub(p, *point), *normal)))))
    };
    // The line the bend turns about, as far from both of the inside's flats.
    let centre = |b: &Bend| -> V3 {
        let mut c = b.centre;
        for _ in 0..20 {
            for f in b.flats {
                if let Some(Surface::Plane { point, .. }) = part.surface(f[1]) {
                    let n = part.outward[f[1] as usize];
                    c = geom::add(c, geom::scale(n, b.radius - geom::dot(geom::sub(c, *point), n)));
                }
            }
        }
        c
    };
    // The end of the flat `f` away from the bend `b`: a wide plate's tab goes as far as the plate.
    let end = |b: &Bend, f: [u32; 2], other: [u32; 2]| -> Option<(V3, f64)> {
        let c = centre(b);
        let n = part.outward[f[0] as usize];
        let way = geom::unit(geom::cross(axis, n))?;
        // The other flat lies on the bend's far side, whichever way it turns.
        let there = geom::dot(geom::sub(part.verts[other[0] as usize].iter().fold([0.0; 3], |s, p| geom::add(s, geom::scale(*p, 1.0 / part.verts[other[0] as usize].len() as f64))), c), way);
        let way = if there > 0.0 { geom::scale(way, -1.0) } else { way };
        let (a, z) = (part.span(f[0], way).1, part.span(f[1], way).1);
        let from = geom::dot(c, way);
        if (a - z).abs() > tol || a - from <= tol {
            return None;
        }
        // Solid all the way along, but for holes.
        let mid = 0.5 * (part.level(f[0], n) + part.level(f[1], n));
        let base = geom::add(c, geom::scale(n, mid - geom::dot(c, n)));
        let (mut held, mut all) = (0, 0);
        for i in 0..24 {
            for j in 0..7 {
                let (u, v) = ((f64::from(i) + 0.5) / 24.0, (f64::from(j) + 0.5) / 7.0);
                let p = geom::add(base, geom::scale(way, u * (a - from)));
                let p = geom::add(p, geom::scale(axis, span.0 + v * (span.1 - span.0) - geom::dot(p, axis)));
                all += 1;
                held += usize::from(part.mesh.contains(p));
            }
        }
        (held as f64 >= MOST * f64::from(all)).then_some((way, a))
    };
    let start = end(first.0, first.0.flats[first.1], first.0.flats[1 - first.1])?;
    let stop = end(last.0, last.0.flats[1 - last.1], last.0.flats[last.1])?;
    // The point at the free end of a flat's face.
    let tip = |f: u32, (way, to): (V3, f64), b: &Bend| foot(f, geom::add(b.centre, geom::scale(way, to - geom::dot(b.centre, way))));
    // Down one side of the sheet and back up the other.
    let mut left = first.0.flats[first.1][0];
    let ends = first.0.flats[first.1];
    let mut sides: [Vec<Seg>; 2] = [Vec::new(), Vec::new()];
    let mut at = [tip(ends[0], start, first.0)?, tip(ends[1], start, first.0)?];
    for (b, from) in steps {
        let (come, go) = (b.flats[*from], b.flats[1 - from]);
        let c = centre(b);
        let c2 = frame.to2(c);
        let swap = usize::from(come[0] != left);
        for (k, side) in sides.iter_mut().enumerate() {
            let which = k ^ swap;
            let (p, q) = (foot(come[which], c)?, foot(go[which], c)?);
            if dist(at[k], p) > 1e-6 {
                side.push(Seg::Line { a: at[k], b: p });
            }
            let turn = (p[0] - c2[0]) * (q[1] - c2[1]) - (p[1] - c2[1]) * (q[0] - c2[0]);
            side.push(Seg::Arc { c: c2, r: dist(c2, p), a: p, b: q, ccw: turn > 0.0 });
            at[k] = q;
        }
        left = go[swap];
    }
    let far = last.0.flats[1 - last.1];
    let swap = usize::from(far[0] != left);
    let tips = [tip(far[swap], stop, last.0)?, tip(far[1 - swap], stop, last.0)?];
    let [mut segs, back] = sides;
    segs.push(Seg::Line { a: at[0], b: tips[0] });
    segs.push(Seg::Line { a: tips[0], b: tips[1] });
    segs.push(Seg::Line { a: tips[1], b: at[1] });
    segs.extend(back.iter().rev().map(Seg::reversed));
    segs.push(Seg::Line { a: segs[segs.len() - 1].end(), b: segs[0].start() });
    let outer = Loop { segs };
    if !valid(&outer, tol) {
        return None;
    }
    // Its two sides are whole faces of the part, where nothing wider runs on from them.
    let n = part.model.faces.len() as u32;
    let inside = |f: u32| part.verts[f as usize].iter().all(|p| outer.contains(frame.to2(*p)) || outer.boundary_distance(frame.to2(*p)) <= tol);
    let at_end = |f: u32| part.cap_side(f, axis).is_some_and(|s| (part.level(f, axis) - if s > 0.0 { span.1 } else { span.0 }).abs() <= tol);
    let caps: Vec<u32> = (0..n).filter(|&f| part.sharp.kept(f) && at_end(f) && inside(f)).collect();
    let mut flats: Vec<u32> = steps.iter().flat_map(|(b, _)| b.flats.concat()).collect();
    flats.sort_unstable();
    flats.dedup();
    // The free ends' own faces.
    let tipped = |f: u32| part.sharp.kept(f) && [start, stop].iter().any(|(way, to)| part.cap_side(f, *way) == Some(1.0) && (part.level(f, *way) - to).abs() <= tol) && part.sharp.neighbours(f).iter().any(|(g, _)| flats.contains(g));
    let ends: Vec<u32> = (0..n).filter(|&f| tipped(f)).collect();
    // A flat wider than the bend is a plate the sheet is joined to.
    let wide: Vec<u32> = flats.iter().copied().filter(|&f| part.span(f, axis).0 < span.0 - tol || part.span(f, axis).1 > span.1 + tol).collect();
    let walls = flats.iter().chain(&ends).map(|&face| WallSpan { face, dir: axis, lo: span.0, hi: span.1 }).collect();
    let rounds = steps.iter().flat_map(|(b, _)| [b.outer, b.inner]);
    Some(Candidate {
        kind: if wide.is_empty() { Kind::Prism } else { Kind::Boss },
        shape: Shape::Prism(Prism { frame, outer, islands: Vec::new(), sketch: span.0, to: Some(span.1), towards: 1.0, adds: true, face_point: None, taper: 0.0, draft: None }),
        faces: caps.into_iter().chain(rounds).collect(),
        walls,
        needs: wide,
        short: Vec::new(),
        confidence: 0.9,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Mesh;
    use crate::mesh::tests::cells;

    /// A sheet 1.5 thick: 30 long, then round a quarter bend of 2 inside, and up another 20. It is 40
    /// wide up to the bend where `plate`, and 12 from there. `outside`: the outside round's radius.
    fn sheet_of(plate: bool, outside: f64) -> Mesh {
        const N: usize = 16;
        let steps: Vec<f64> = (0..=N + 2).map(|i| i as f64).collect();
        let to = |p: V3| -> V3 {
            let (i, up) = (p[0] as usize, p[2]);
            let (x, z) = match i {
                0 => (0.0, up),
                i if i == N + 2 => (30.0 + 3.5 - up, 3.5 + 20.0),
                i => {
                    let turn = std::f64::consts::FRAC_PI_2 * (i - 1) as f64 / N as f64;
                    // The inside round's middle, and the outside's, as far from both of its flats.
                    let (r, c) = if up > 0.0 { (2.0, 3.5) } else { (outside, outside) };
                    (33.5 - c + r * turn.sin(), c - r * turn.cos())
                }
            };
            [x, p[1], z]
        };
        cells([&steps, &[-20.0, -6.0, 6.0, 20.0], &[0.0, 1.5]], &|[i, j, _]| j == 1 || (plate && i == 0), &to)
    }

    fn tree(mesh: &Mesh) -> crate::assemble::Tree {
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        crate::assemble::tree_and_candidates(mesh, 0.05, u64::MAX, "Part").0
    }

    #[test]
    fn a_bent_strip_is_one_outline() {
        let t = tree(&sheet_of(false, 3.5));
        assert_eq!(t.kinds.iter().map(|k| k.1).collect::<Vec<_>>(), ["extrude"]);
        let value = |name: &str| t.program.parameters.iter().find(|p| p.name == name).map(|p| p.value);
        assert_eq!([value("base_radius"), value("base_thickness")], [Some(2.0), Some(1.5)], "{:?}", t.program.parameters);
    }

    #[test]
    fn a_tab_bent_up_from_a_plate_is_the_plate_and_one_outline() {
        let mesh = sheet_of(true, 3.5);
        let t = tree(&mesh);
        assert_eq!(t.kinds.iter().map(|k| k.1).collect::<Vec<_>>(), ["extrude", "extrude"], "{:?}", t.program.parameters);
        let (off, _) = crate::evaluate::score(&t.program, &mesh, 0.05).expect("a score");
        assert!(off.surface_share < 0.01 && off.volume_share < 0.01, "{off:?}");
    }

    #[test]
    fn rounds_about_two_lines_are_fillets() {
        let t = tree(&sheet_of(false, 1.5));
        assert!(t.kinds.iter().any(|k| k.1 == "fillet"), "{:?}", t.kinds);
    }
}
