//! Flared notches (T6, decision 9-p19.4): a U cut into the edge of a wall, wider on one side of the
//! wall than on the other. Its two sides lean alike towards each other, and its round bottom is a
//! cone, which a mesh of few facets leaves as scraps. One cut makes it: the U on the wall's side
//! where it is wide, drafted.

use crate::faces::EdgeKind;
use crate::geom::{self, V3};
use crate::profile::{Loop, P2, Seg};
use crate::surface::Surface;

use super::extrude::past;
use super::{CAP_COS, Candidate, Frame, Kind, Part, Prism, Shape, WallSpan};

/// The least and the most a side leans, as the sine of its angle to the way through the wall.
const LEAN: [f64; 2] = [0.05, 0.9];

/// Every flared notch.
pub fn notches(part: &Part) -> Vec<Candidate> {
    let n = part.model.faces.len() as u32;
    let planes: Vec<u32> = (0..n).filter(|&f| part.sharp.kept(f) && matches!(part.surface(f), Some(Surface::Plane { .. }))).collect();
    let mut out = Vec::new();
    for (i, &a) in planes.iter().enumerate() {
        out.extend(planes[i + 1..].iter().filter_map(|&b| notch(part, a, b)));
    }
    out
}

/// The notch whose two straight sides are `a` and `b`.
fn notch(part: &Part, a: u32, b: u32) -> Option<Candidate> {
    let (na, nb) = (part.outward[a as usize], part.outward[b as usize]);
    // The way across is from side to side; the wall's own direction is what both lean along.
    let across = geom::unit(geom::sub(na, nb))?;
    let sum = geom::add(na, nb);
    let sin = 0.5 * geom::norm(sum);
    if !(LEAN[0]..=LEAN[1]).contains(&sin) {
        return None;
    }
    let wide = geom::unit(sum)?;
    // The wall's two sides, both beside both sides of the notch, and facing apart along `wide`.
    let beside = |f: u32, s: f64| part.sharp.neighbours(f).into_iter().filter(|(g, k)| *k == EdgeKind::Convex && part.surface(*g).is_some_and(|x| matches!(x, Surface::Plane { .. })) && s * geom::dot(part.outward[*g as usize], wide) >= CAP_COS).map(|x| x.0).collect::<Vec<_>>();
    let (front, back) = (beside(a, -1.0), beside(a, 1.0));
    let level = |g: u32| part.level(g, wide);
    let same = |l: f64, of: &[u32]| of.iter().any(|&g| (level(g) - l).abs() <= part.tol);
    let near = front.iter().map(|&g| level(g)).find(|&l| same(l, &beside(b, -1.0)))?;
    let far = back.iter().map(|&g| level(g)).find(|&l| same(l, &beside(b, 1.0)))?;
    if far - near <= part.tol {
        return None;
    }
    // Open at one end of the sides, with a cap there each; round at the other.
    let along = geom::unit(geom::cross(across, wide))?;
    let open = |s: f64| [a, b].iter().all(|&f| part.sharp.neighbours(f).iter().any(|(g, k)| *k == EdgeKind::Convex && part.cap_side(*g, along) == Some(s)));
    let up = match (open(1.0), open(-1.0)) {
        (true, false) => along,
        (false, true) => geom::scale(along, -1.0),
        _ => return None,
    };
    let ((a0, a1), (b0, b1)) = (part.span(a, up), part.span(b, up));
    if (a0 - b0).abs() > part.tol || (a1 - b1).abs() > part.tol {
        return None;
    }
    // Half its width on the wide side, and its middle.
    let on = |f: u32| -> Option<f64> {
        let Surface::Plane { point, .. } = part.surface(f)? else { return None };
        let o = part.outward[f as usize];
        // The point of the plane across from the origin at the wide side's level, `up` being 0.
        Some((geom::dot(*point, o) - far * geom::dot(wide, o)) / geom::dot(across, o))
    };
    let (xa, xb) = (on(a)?, on(b)?);
    // Side `a` faces along `across`, so `b` lies further that way.
    let (half, middle) = (0.5 * (xb - xa), 0.5 * (xa + xb));
    let slope = sin / (1.0 - sin * sin).sqrt();
    let narrow = half - slope * (far - near);
    if narrow <= part.tol {
        return None;
    }
    // Round at its bottom on both sides of the wall: points of the mesh on the lower half of each
    // circle, and none inside it.
    let round = |l: f64, r: f64| {
        let d = |v: &V3| (geom::dot(*v, across) - middle, geom::dot(*v, up) - a0);
        let at: Vec<(f64, f64)> = part.mesh.vertices.iter().filter(|v| (geom::dot(**v, wide) - l).abs() <= part.tol).map(d).collect();
        let below = |x: &&(f64, f64)| x.1 < -part.tol;
        let rim: Vec<_> = at.iter().filter(below).filter(|x| (x.0.hypot(x.1) - r).abs() <= 2.0 * part.tol).collect();
        rim.len() >= 5 && rim.iter().any(|x| x.1 < -0.9 * r) && !at.iter().filter(below).any(|x| x.0.hypot(x.1) < r - 2.0 * part.tol)
    };
    if !round(far, half) || !round(near, narrow) {
        return None;
    }
    let frame = Frame::along(wide);
    let origin = geom::add(geom::scale(across, middle), geom::scale(up, a0));
    let (c, x, y) = (frame.to2(origin), frame.to2(across), frame.to2(up));
    let at = |p: f64, q: f64| -> P2 { [c[0] + p * x[0] + q * y[0], c[1] + p * x[1] + q * y[1]] };
    // Past its open end by as much as it narrows on the way, and more.
    let top = a1 - a0 + past(part) + half - narrow;
    let q = [at(half, 0.0), at(half, top), at(-half, top), at(-half, 0.0)];
    let mut segs: Vec<Seg> = (0..3).map(|i| Seg::Line { a: q[i], b: q[i + 1] }).collect();
    segs.push(Seg::Arc { c, r: half, a: q[3], b: q[0], ccw: x[0] * y[1] - x[1] * y[0] > 0.0 });
    let flip = geom::dot(frame.normal, wide);
    // A little past the narrow side, still well short of the cone's tip.
    let beyond = past(part).min(0.1 * narrow / slope);
    Some(Candidate {
        kind: Kind::Step,
        shape: Shape::Prism(Prism {
            frame,
            outer: Loop { segs },
            islands: Vec::new(),
            sketch: far * flip,
            to: Some((near - beyond) * flip),
            towards: -flip.signum(),
            adds: false,
            face_point: None,
            taper: -slope.atan().to_degrees(),
            draft: None,
        }),
        faces: vec![a, b],
        walls: Vec::<WallSpan>::new(),
        needs: Vec::new(),
        short: Vec::new(),
        confidence: 0.9,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Mesh;
    use crate::mesh::tests::cells;

    /// A wall 40 x 4 x 20 with a U 10 deep in its top, 4 in radius in front and `back` behind.
    fn wall(back: f64) -> Mesh {
        const N: usize = 24;
        let turn = |j: usize| std::f64::consts::PI * j as f64 / N as f64;
        // Across the notch the grid counts its columns; each is moved to its place on the U.
        let x: Vec<f64> = (0..=N + 2).map(|i| i as f64).collect();
        let to = |p: V3| -> V3 {
            let r = 4.0 + (back - 4.0) * p[1] / 4.0;
            let i = p[0] as usize;
            let (cx, cz) = if i == 0 { (0.0, 10.0) } else if i == N + 2 { (40.0, 10.0) } else { (20.0 - r * turn(i - 1).cos(), 10.0 - r * turn(i - 1).sin()) };
            [cx, p[1], if p[2] == 10.0 { cz } else { p[2] }]
        };
        cells([&x, &[0.0, 4.0], &[0.0, 10.0, 20.0]], &|[i, _, k]| !((1..=N).contains(&i) && k == 1), &to)
    }

    fn found(mesh: &Mesh) -> Vec<Candidate> {
        let (_, model, _) = crate::assemble::tree_and_candidates(mesh, 0.05, u64::MAX, "Part");
        let blends = crate::blends::blends(mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        notches(&Part::new(mesh, &model, &sharp, &blends, 0.05))
    }

    #[test]
    fn a_u_wider_behind_than_in_front_is_one_tapered_cut() {
        let mesh = wall(6.0);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let cuts = found(&mesh);
        assert_eq!(cuts.len(), 1);
        let Shape::Prism(p) = &cuts[0].shape else { panic!("a prism") };
        // 2 narrower over 4 of depth, drawn where it is wide.
        assert!((p.taper.abs() - 0.5f64.atan().to_degrees()).abs() < 0.2, "{}", p.taper);
        assert!(p.outer.segs.iter().any(|s| matches!(s, Seg::Arc { r, .. } if (r - 6.0).abs() < 0.05)));
        assert!(found(&wall(4.0)).is_empty(), "straight through is no flare");
    }
}
