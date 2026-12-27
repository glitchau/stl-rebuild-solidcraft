//! Short pins and dimples with slanted sides (decision 9-p21.18): a small round flat, and round it
//! one ring of facets that lean out to a wall. A catch and the dent it snaps into look so. The
//! ring is one facet high, so where a round or a groove runs into it the face model reads scraps
//! of planes and cylinders in place of a cone. The mesh's own vertices still lie on the cone.

use crate::geom::{self, V3};
use crate::profile::{Loop, Seg};
use crate::surface::Surface;

use super::{Candidate, Frame, Kind, Part, Prism, Shape};

/// A ring of fewer facets is a pyramid, not a cone.
const LEAST: usize = 10;

/// The pins and dimples nothing in `others` makes.
pub fn pins(part: &Part, others: &[Candidate]) -> Vec<Candidate> {
    let caps: Vec<(u32, V3, f64)> = (0..part.model.faces.len() as u32).filter_map(|f| round_flat(part, f).map(|(c, r)| (f, c, r))).collect();
    if caps.is_empty() {
        return Vec::new();
    }
    let mut at = vec![Vec::new(); part.mesh.vertices.len()];
    for (t, tri) in part.mesh.triangles.iter().enumerate() {
        for &v in tri {
            at[v as usize].push(t as u32);
        }
    }
    let found = caps.into_iter().filter_map(|(f, c, r)| pin(part, &at, f, c, r));
    found.filter(|c| !others.iter().any(|o| made(c, o) && !straight(o))).collect()
}

/// Whether `by` makes each face of `c`.
fn made(c: &Candidate, by: &Candidate) -> bool {
    c.faces.iter().all(|f| by.faces.contains(f) || by.walls.iter().any(|w| w.face == *f))
}

/// Whether `c` is drawn with a straight side, which no pin has.
fn straight(c: &Candidate) -> bool {
    matches!(&c.shape, Shape::Prism(p) if p.outer.segs.iter().any(|s| matches!(s, Seg::Line { .. })))
}

/// Takes out of `others` what makes one of the `pins` with straight sides. Where a pin hangs over a
/// groove, the piece of it in the groove's corner is an outline of its own: it touches the part
/// along an edge at most, and hid the pin (decision 9-p21.25).
pub fn drop_pieces(others: &mut Vec<Candidate>, pins: &[Candidate]) {
    others.retain(|o| !straight(o) || !pins.iter().any(|p| made(p, o)));
}

/// The centre and radius of the flat face `f` when its one edge is a circle.
fn round_flat(part: &Part, f: u32) -> Option<(V3, f64)> {
    let Surface::Plane { .. } = part.surface(f)? else { return None };
    let [edge] = part.model.loops.get(f as usize)?.as_slice() else { return None };
    let pts: Vec<V3> = edge.edges.iter().flat_map(|e| e.points.iter().copied()).collect();
    if pts.len() < LEAST {
        return None;
    }
    let (lo, hi) = pts.iter().fold(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]), |(l, h), p| (std::array::from_fn(|k| l[k].min(p[k])), std::array::from_fn(|k| h[k].max(p[k]))));
    let c = geom::scale(geom::add(lo, hi), 0.5);
    let d: Vec<f64> = pts.iter().map(|p| geom::norm(geom::sub(*p, c))).collect();
    let r = d.iter().sum::<f64>() / d.len() as f64;
    (r > 2.0 * part.tol && d.iter().all(|x| (x - r).abs() <= part.tol)).then_some((c, r))
}

/// The pin or dimple whose end is the flat `f`, a circle of radius `r` about `c`. `at`: each
/// vertex's triangles.
fn pin(part: &Part, at: &[Vec<u32>], f: u32, c: V3, r: f64) -> Option<Candidate> {
    let n = *part.outward.get(f as usize)?;
    let own = &part.model.faces.get(f as usize)?.triangles;
    let corners = |t: u32| part.mesh.triangles[t as usize];
    let on_flat: std::collections::HashSet<u32> = own.iter().flat_map(|&t| corners(t)).collect();
    let ring: std::collections::HashSet<u32> = on_flat.iter().flat_map(|&v| &at[v as usize]).copied().filter(|t| !own.contains(t)).collect();
    // The ring's other vertices, by height over the flat and distance from its axis.
    let mut far: Vec<u32> = ring.iter().flat_map(|&t| corners(t)).filter(|v| !on_flat.contains(v)).collect();
    far.sort_unstable();
    far.dedup();
    let seen = |v: u32| {
        let d = geom::sub(part.mesh.vertices[v as usize], c);
        let h = geom::dot(d, n);
        (h, geom::norm(geom::sub(d, geom::scale(n, h))))
    };
    let mut heights: Vec<f64> = far.iter().map(|&v| seen(v).0).collect();
    heights.sort_by(f64::total_cmp);
    let h = *heights.get(heights.len() / 2)?;
    let rim: Vec<u32> = far.iter().copied().filter(|&v| (seen(v).0 - h).abs() <= part.same_level()).collect();
    let wide = rim.iter().map(|&v| seen(v).1).sum::<f64>() / rim.len() as f64;
    let slope = (wide - r) / h.abs();
    // Every vertex is on the one cone, at least half of them on the wall it stands on.
    // A round over the wall's edge cuts the others lower.
    let cone = far.iter().all(|&v| {
        let (z, d) = seen(v);
        z * h > 0.0 && (d - r - slope * z.abs()).abs() <= part.tol
    });
    if rim.len() < LEAST || 2 * rim.len() < far.len() || h.abs() <= 2.0 * part.tol || wide - r <= 2.0 * part.tol || !cone {
        return None;
    }
    let frame = Frame::along(n);
    let s = part.cap_side(f, frame.normal)?;
    let level = frame.level(c);
    let mouth = level + s * h;
    let same = part.same_level();
    let wall = (0..part.model.faces.len() as u32).find(|&g| {
        g != f && part.cap_side(g, frame.normal) == Some(s) && (part.level(g, frame.normal) - mouth).abs() <= same
            && part.model.faces[g as usize].triangles.iter().any(|&t| corners(t).iter().any(|v| rim.contains(v)))
    })?;
    // The flat, and each face that is a piece of the ring.
    let mut faces = vec![f];
    faces.extend((0..part.model.faces.len() as u32).filter(|&g| {
        let ts = &part.model.faces[g as usize].triangles;
        !ts.is_empty() && ts.iter().all(|t| ring.contains(t))
    }));
    let adds = h < 0.0;
    Some(Candidate {
        kind: if adds { Kind::Boss } else { Kind::Pocket },
        shape: Shape::Prism(Prism {
            frame,
            outer: Loop { segs: vec![Seg::Circle { c: frame.to2(c), r: wide }] },
            islands: Vec::new(),
            sketch: mouth,
            to: Some(level),
            towards: (level - mouth).signum(),
            adds,
            face_point: None,
            taper: -slope.atan().to_degrees(),
            draft: None,
        }),
        faces,
        walls: Vec::new(),
        needs: if adds { vec![wall] } else { Vec::new() },
        short: Vec::new(),
        confidence: 0.9,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Mesh;

    /// A block 20 x 20 x 10. In the middle of its top, a cone's frustum from radius 2.5 at the top
    /// to `r` at height 10 + `h`.
    fn block(r: f64, h: f64) -> Mesh {
        const N: usize = 24;
        let mut soup = crate::stl::Soup::default();
        let ring = |i: usize, r: f64, z: f64| -> V3 {
            let a = std::f64::consts::TAU * (i % N) as f64 / N as f64;
            [r * a.cos(), r * a.sin(), z]
        };
        let corner = |q: usize, z: f64| -> V3 { [[10.0, 10.0, z], [-10.0, 10.0, z], [-10.0, -10.0, z], [10.0, -10.0, z]][q % 4] };
        for i in 0..N {
            let q = 4 * i / N;
            soup.triangles.push([ring(i, 2.5, 10.0), corner(q, 10.0), ring(i + 1, 2.5, 10.0)]);
            if (i + 1) % (N / 4) == 0 {
                soup.triangles.push([ring(i + 1, 2.5, 10.0), corner(q, 10.0), corner(q + 1, 10.0)]);
            }
            soup.triangles.push([ring(i, 2.5, 10.0), ring(i + 1, 2.5, 10.0), ring(i + 1, r, 10.0 + h)]);
            soup.triangles.push([ring(i, 2.5, 10.0), ring(i + 1, r, 10.0 + h), ring(i, r, 10.0 + h)]);
            soup.triangles.push([[0.0, 0.0, 10.0 + h], ring(i, r, 10.0 + h), ring(i + 1, r, 10.0 + h)]);
        }
        for q in 0..4 {
            soup.triangles.push([corner(q, 0.0), corner(q + 1, 0.0), corner(q + 1, 10.0)]);
            soup.triangles.push([corner(q, 0.0), corner(q + 1, 10.0), corner(q, 10.0)]);
        }
        soup.triangles.extend([[corner(0, 0.0), corner(2, 0.0), corner(1, 0.0)], [corner(0, 0.0), corner(3, 0.0), corner(2, 0.0)]]);
        Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_pin_and_a_dimple_with_slanted_sides_are_one_extrude_each() {
        for (r, h) in [(1.3, 1.2), (0.5, -2.0)] {
            let found = super::super::tests::seen(&block(r, h), |part| pins(part, &[]));
            assert_eq!(found.len(), 1, "{found:?}");
            let Shape::Prism(p) = &found[0].shape else { panic!("no prism") };
            assert_eq!(p.adds, h > 0.0);
            let z = p.frame.normal[2];
            assert!((p.sketch * z - 10.0).abs() < 1e-6 && p.to.is_some_and(|t| (t * z - 10.0 - h).abs() < 1e-6), "{p:?}");
            assert!((p.taper + ((2.5 - r) / h.abs()).atan().to_degrees()).abs() < 1e-6, "{}", p.taper);
            // The offline tester agrees with the whole tree.
            let (tree, _, _) = crate::assemble::tree_and_candidates(&block(r, h), 0.05, u64::MAX, "Block");
            let (score, _) = crate::evaluate::score(&tree.program, &block(r, h), 0.05).expect("a score");
            assert!(tree.gaps.is_empty() && score.surface_share.max(score.volume_share) <= 5e-3, "{score:?} {:?}", tree.gaps);
        }
    }

    #[test]
    fn a_pin_replaces_the_piece_of_it_with_straight_sides() {
        let (pins, left) = super::super::tests::seen(&block(1.3, 1.2), |part| {
            let pin = pins(part, &[]).remove(0);
            let mut piece = pin.clone();
            let Shape::Prism(p) = &mut piece.shape else { panic!("no prism") };
            p.outer.segs = vec![Seg::Line { a: [0.0, 0.0], b: [1.0, 0.0] }, Seg::Line { a: [1.0, 0.0], b: [0.0, 1.0] }, Seg::Line { a: [0.0, 1.0], b: [0.0, 0.0] }];
            let mut others = vec![piece];
            let found = pins(part, &others);
            drop_pieces(&mut others, &found);
            // A round boss that makes the same faces is the pin itself.
            assert!(pins(part, &[pin]).is_empty());
            (found.len(), others.len())
        });
        assert_eq!((pins, left), (1, 0));
    }

    #[test]
    fn a_chamfered_end_without_a_wall_round_it_is_no_pin() {
        // A post of radius 2.5, its end chamfered to 1.3: no wall lies round the ring's foot.
        const N: usize = 24;
        let mut soup = crate::stl::Soup::default();
        let rings = [(2.5, 0.0), (2.5, 10.0), (1.3, 11.2)];
        let at = |i: usize, (r, z): (f64, f64)| -> V3 {
            let a = std::f64::consts::TAU * (i % N) as f64 / N as f64;
            [r * a.cos(), r * a.sin(), z]
        };
        for i in 0..N {
            for w in rings.windows(2) {
                soup.triangles.push([at(i, w[0]), at(i + 1, w[0]), at(i + 1, w[1])]);
                soup.triangles.push([at(i, w[0]), at(i + 1, w[1]), at(i, w[1])]);
            }
            soup.triangles.push([[0.0, 0.0, 11.2], at(i, rings[2]), at(i + 1, rings[2])]);
            soup.triangles.push([[0.0; 3], at(i + 1, rings[0]), at(i, rings[0])]);
        }
        assert!(super::super::tests::seen(&Mesh::weld(&soup, 1e-9), |part| pins(part, &[])).is_empty());
    }
}
