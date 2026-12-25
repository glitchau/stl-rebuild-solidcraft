//! The flat left between the round tops of two walls (decision 9-p16e.1).
//!
//! Where two walls with fully rounded tops meet, a rounded inner corner leaves a flat as high as
//! their crests. All of its edges are smooth: it runs into the rounds, so it has no walls to trace
//! an outline from. A boss makes it, from the rounds' middle up: along a crest its outline is the
//! crest itself, and along a fillet the wall the fillet belongs to.

use crate::blends::BlendKind;
use crate::faces::{BoundaryLoop, EdgeKind};
use crate::geom::{self, V3};
use crate::profile::{Loop, P2, Seg};
use crate::surface::Surface;

use super::extrude::inside_point;
use super::trace::{Trace, dist, valid};
use super::{Candidate, Frame, Kind, Part, Prism, Shape, WALL_SIN};

/// The bosses under the part's flats between round tops.
pub fn levels(part: &Part) -> Vec<Candidate> {
    (0..part.model.faces.len() as u32).filter(|&f| part.sharp.kept(f)).filter_map(|f| level(part, f)).collect()
}

/// What the flat runs into along one edge: a round top at its crest, with the round's radius, or a
/// fillet of a wall.
enum Side {
    Crest(f64, Trace),
    Wall(Trace),
}

fn side(part: &Part, frame: &Frame, up: V3, h: f64, f: u32, g: u32) -> Option<Side> {
    if let Some(b) = part.sharp.blend_of.get(g as usize).copied().flatten() {
        let blend = &part.blends.blends[b];
        let wall = *blend.supports.iter().find(|&&s| s != f).filter(|_| matches!(blend.kind, BlendKind::Fillet { .. }) && blend.supports.contains(&f) && blend.convex)?;
        return part.is_wall(wall, up).then(|| Trace::of(part.surface(wall)?, frame).map(Side::Wall)).flatten();
    }
    let Surface::Cylinder { origin, axis, radius } = part.surface(g)? else { return None };
    let lying = geom::dot(*axis, up).abs() <= WALL_SIN && (geom::dot(*origin, up) + radius - h).abs() <= part.tol;
    let t = frame.to2(*axis);
    let l = t[0].hypot(t[1]);
    (lying && geom::dot(part.outward[g as usize], up) > 0.0).then(|| Side::Crest(*radius, Trace::Line { p: frame.to2(*origin), t: [t[0] / l, t[1] / l] }))
}

/// Where the edges `a` and `b` meet, near `q`. A fillet round a corner runs into a crest without a
/// bend, and the mesh's flat ends a little before the two touch.
fn meeting(a: &Side, b: &Side, q: P2, tol: f64) -> P2 {
    let ((Side::Crest(_, line), Side::Wall(Trace::Circle { c, .. })) | (Side::Wall(Trace::Circle { c, .. }), Side::Crest(_, line))) = (a, b) else { return q };
    let touch = line.foot(*c);
    if (dist(*c, q) - dist(*c, touch)).abs() <= tol { touch } else { q }
}

fn level(part: &Part, f: u32) -> Option<Candidate> {
    let up = part.outward[f as usize];
    let frame = Frame::along(up);
    let s = part.cap_side(f, frame.normal)?;
    let h = part.level(f, up);
    let [BoundaryLoop { edges, .. }] = &part.model.loops.get(f as usize)?[..] else { return None };
    let mut sides = Vec::with_capacity(edges.len());
    for e in edges {
        if e.kind != EdgeKind::Tangent {
            return None;
        }
        sides.push(side(part, &frame, up, h, f, e.other)?);
    }
    // Between crests alone it is their crossing, and rounds of several sizes have no one middle.
    let crests: Vec<(u32, f64)> = edges.iter().zip(&sides).filter_map(|(e, s)| if let Side::Crest(r, _) = s { Some((e.other, *r)) } else { None }).collect();
    let &(crest, r) = crests.first()?;
    if crests.len() == sides.len() || crests.iter().any(|c| (c.1 - r).abs() > part.tol) {
        return None;
    }
    // Each edge's run in the outline.
    let n = sides.len();
    let mut runs: Vec<Seg> = Vec::with_capacity(n);
    for (i, e) in edges.iter().enumerate() {
        let a = meeting(&sides[(i + n - 1) % n], &sides[i], frame.to2(*e.points.first()?), part.tol);
        let b = meeting(&sides[i], &sides[(i + 1) % n], frame.to2(*e.points.last()?), part.tol);
        if dist(a, b) <= part.tol {
            return None;
        }
        runs.push(match &sides[i] {
            Side::Crest(..) => Seg::Line { a, b },
            Side::Wall(t @ Trace::Line { .. }) => Seg::Line { a: t.foot(a), b: t.foot(b) },
            Side::Wall(t @ Trace::Circle { c, r }) => {
                let m = frame.to2(e.points[e.points.len() / 2]);
                let turn = (a[0] - c[0]) * (m[1] - c[1]) - (a[1] - c[1]) * (m[0] - c[0]);
                Seg::Arc { c: *c, r: *r, a: t.foot(a), b: t.foot(b), ccw: turn > 0.0 }
            }
        });
    }
    // Across the fillet's width where a fillet's run ends and a crest's begins.
    let mut segs = Vec::with_capacity(2 * runs.len());
    for (i, run) in runs.iter().enumerate() {
        let next = runs[(i + 1) % runs.len()].start();
        segs.push(run.clone());
        if dist(run.end(), next) > 1e-6 {
            segs.push(Seg::Line { a: run.end(), b: next });
        }
    }
    let outer = Loop { segs };
    let foot = h - r;
    let under = inside_point(part, f).map(|p| geom::sub(p, geom::scale(up, r)))?;
    if !valid(&outer, part.tol) || !part.mesh.contains(under) {
        return None;
    }
    Some(Candidate {
        kind: Kind::Boss,
        shape: Shape::Prism(Prism { frame, outer, islands: Vec::new(), sketch: s * foot, to: Some(s * h), towards: s, adds: true, face_point: None, taper: 0.0, draft: None }),
        faces: vec![f],
        walls: Vec::new(),
        needs: vec![crest],
        short: Vec::new(),
        confidence: 0.9,
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::mesh::Mesh;
    use crate::stl::Soup;

    const ROUND: usize = 10;
    const TURN: usize = 24;

    /// Two walls 4 thick and 23 high that meet square, their tops full rounds of 2, the corner
    /// between them rounded to 15 inside and sharp outside. Each runs on for `long`.
    pub(crate) fn corner(long: f64) -> Mesh {
        let half = std::f64::consts::FRAC_PI_2;
        let step = |k: usize| half * k as f64 / ROUND as f64;
        // One section, from the inside to the outside: over the fillet, the flat, the outer round.
        let ray = |turn: f64, on: [f64; 2]| -> Vec<V3> {
            let (s, c) = turn.sin_cos();
            // How far out the outer sides are, along the ray.
            let square = c.max(s);
            let at = |r: f64, z: f64| [r * c + on[0], r * s + on[1], z];
            let inner = (0..=ROUND).map(|k| at(17.0 - 2.0 * step(k).cos(), 21.0 + 2.0 * step(k).sin()));
            let outer = (0..=ROUND).map(|k| at((17.0 + 2.0 * step(k).sin()) / square, 21.0 + 2.0 * step(k).cos()));
            inner.chain(outer).collect()
        };
        let mut rows: Vec<Vec<V3>> = vec![ray(0.0, [0.0, -long])];
        rows.extend((0..=TURN).map(|k| ray(half * k as f64 / TURN as f64, [0.0, 0.0])));
        rows.push(ray(half, [-long, 0.0]));
        let mut soup = Soup::default();
        let low = |p: V3| [p[0], p[1], 0.0];
        for w in rows.windows(2) {
            let last = w[0].len() - 1;
            let mut quad = |a: V3, b: V3, c: V3, d: V3| soup.triangles.extend([[a, b, c], [a, c, d]]);
            for k in 0..last {
                quad(w[0][k], w[0][k + 1], w[1][k + 1], w[1][k]);
                quad(low(w[0][k]), low(w[1][k]), low(w[1][k + 1]), low(w[0][k + 1]));
            }
            quad(low(w[0][0]), w[0][0], w[1][0], low(w[1][0]));
            quad(low(w[0][last]), low(w[1][last]), w[1][last], w[0][last]);
        }
        for (row, there) in [(&rows[0], true), (&rows[rows.len() - 1], false)] {
            for w in row.windows(2) {
                let mut face = [[low(w[0]), low(w[1]), w[1]], [low(w[0]), w[1], w[0]]];
                if !there {
                    face.iter_mut().for_each(|t| t.swap(0, 1));
                }
                soup.triangles.extend(face);
            }
        }
        Mesh::weld(&soup, 1e-9)
    }

    fn found(mesh: &Mesh) -> Vec<Candidate> {
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let model = crate::faces::faces_within(mesh, u64::MAX);
        let blends = crate::blends::blends(mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        levels(&Part::new(mesh, &model, &sharp, &blends, 0.05))
    }

    #[test]
    fn the_flat_where_two_round_topped_walls_meet_is_a_boss() {
        let all = found(&corner(25.0));
        let [c] = &all[..] else { panic!("{} flats", all.len()) };
        let Shape::Prism(p) = &c.shape else { panic!("{:?}", c.shape) };
        assert!((p.sketch - 21.0).abs() < 1e-3 && p.to.is_some_and(|t| (t - 23.0).abs() < 1e-6), "{} to {:?}", p.sketch, p.to);
        // Out to the crests, and in to the wall's own round of 15.
        let area = 17.0 * 17.0 - 0.25 * std::f64::consts::PI * 225.0;
        assert!((p.outer.area() - area).abs() < 0.2, "{} for {area}: {:?}", p.outer.area(), p.outer);
    }

    #[test]
    fn a_corner_with_no_wall_beside_it_is_a_block_with_fillets() {
        assert!(found(&corner(0.0)).is_empty());
    }
}
