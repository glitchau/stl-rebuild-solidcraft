//! Lofts (issue #9, part 7c; decision 9-p7c.1): a ring of side faces between two planar section
//! loops, square to one direction, that no prism, tapered prism or revolve makes. The ring is the
//! faces that are not caps of the direction, connected through the mesh's edges; its two open
//! ends are the sections, each read as lines, arcs or a circle.

use std::collections::{BTreeMap, HashMap};

use crate::geom::{self, V3};
use crate::profile::Loop;
use crate::surface::Surface;

use super::{Candidate, Frame, Kind, Part, Shape};

/// The faces a mesh edge borders, each with the edge's way round in it: `(face, from, to)`.
type EdgeUses = Vec<(u32, u32, u32)>;

/// The most curves a loft's section has.
const MAX_CURVES: usize = 32;

/// The least a hole or a round across the loft turns (30°), in radians.
const MIN_TURN: f64 = std::f64::consts::FRAC_PI_6;

/// A loft through sections on planes square to the frame's normal.
#[derive(Debug, Clone)]
pub struct LoftShape {
    pub frame: Frame,
    /// The sections' levels along the normal, lowest first, and their loops.
    pub levels: Vec<f64>,
    pub loops: Vec<Loop>,
    /// Whether it adds material (else it cuts).
    pub adds: bool,
}

/// Rings of faces, the edges of all of them, and which faces may be in a ring.
type Rings = (Vec<Vec<u32>>, HashMap<(u32, u32), EdgeUses>, Vec<bool>);

/// The faces that are no caps of `d`, in rings of those that share an edge.
fn rings(part: &Part, d: V3) -> Rings {
    let mesh = part.mesh;
    let n = part.model.faces.len();
    // Faces the sharp model takes for blends count too: on a curved loft some patches read as
    // rounds, and leaving them out would hole the ring.
    let side: Vec<bool> = (0..n as u32).map(|f| part.cap_side(f, d).is_none()).collect();
    // Each mesh edge of a side face's triangles: the faces it borders, and its way round.
    let mut face_of = vec![u32::MAX; mesh.triangles.len()];
    for (f, face) in part.model.faces.iter().enumerate() {
        for &t in &face.triangles {
            face_of[t as usize] = f as u32;
        }
    }
    let mut edges: HashMap<(u32, u32), EdgeUses> = HashMap::new();
    for (t, tri) in mesh.triangles.iter().enumerate() {
        let f = face_of[t];
        if f == u32::MAX || !side[f as usize] {
            continue;
        }
        for k in 0..3 {
            let (a, b) = (tri[k], tri[(k + 1) % 3]);
            edges.entry((a.min(b), a.max(b))).or_default().push((f, a, b));
        }
    }
    // Side faces sharing an edge are one ring.
    let rings = joined(n, &side, &edges, |_, _, _, _| true);
    (rings, edges, side)
}

/// The directions from one flat end of the part to another, with all of it between them.
pub fn ends(part: &Part) -> Vec<V3> {
    let flats: Vec<(V3, V3)> = (0..part.model.faces.len()).filter_map(|f| if let Some(Surface::Plane { point, .. }) = part.surface(f as u32) { Some((part.outward[f], *point)) } else { None }).collect();
    let outside = |(n, p): &(V3, V3)| part.mesh.vertices.iter().all(|v| geom::dot(geom::sub(*v, *p), *n) <= part.tol);
    let mut out: Vec<V3> = Vec::new();
    for (i, a) in flats.iter().enumerate() {
        if flats[i + 1..].iter().any(|b| geom::dot(a.0, b.0) <= -super::CAP_COS && outside(a) && outside(b)) && !out.iter().any(|d| geom::dot(*d, a.0).abs() >= super::CAP_COS) {
            let k = (0..3).max_by(|&i, &j| a.0[i].abs().total_cmp(&a.0[j].abs())).unwrap_or(0);
            let d = if a.0[k] < 0.0 { geom::scale(a.0, -1.0) } else { a.0 };
            out.push([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].into_iter().find(|w| geom::dot(*w, d) >= super::CAP_COS).unwrap_or(d));
        }
    }
    out
}

/// The lofts along `d`.
pub fn along(part: &Part, d: V3) -> Vec<Candidate> {
    let frame = Frame::along(d);
    let (mut rings, edges, side) = rings(part, d);
    let level = |v: u32| frame.level(part.mesh.vertices[v as usize]);
    // A straight collar on the end of a loft shares the loft's ring, and is no part of it: where a
    // wall that runs along `d` meets one that leans, at one level all the way, the ring is read in
    // two parts as well.
    let folds = |f: u32, g: u32, a: u32, b: u32| part.is_wall(f, d) != part.is_wall(g, d) && (level(a) - level(b)).abs() <= part.same_level();
    let parts = joined(side.len(), &side, &edges, |f, g, a, b| !folds(f, g, a, b));
    rings.extend(parts.into_iter().filter(|r| !rings.contains(r)).collect::<Vec<_>>());
    let mut out = Vec::new();
    for ring in rings {
        // The faces it explains: those the sharp model keeps.
        let faces: Vec<u32> = ring.iter().copied().filter(|&f| part.sharp.kept(f)).collect();
        // A cylinder across `d` and no wider than the ring is long, such as a hole or a round
        // across the part, is no wall of a loft along it. The face model reads a loft's gently
        // curved walls as patches of cylinders too, but those lean less from `d`, are far wider, or
        // turn only a little of their circle, as no hole and no round does (decision 129-p8c.1).
        let length = faces.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &f| {
            let (a, b) = part.span(f, d);
            (lo.min(a), hi.max(b))
        });
        let across = |f: u32| match part.surface(f) {
            Some(Surface::Cylinder { origin, axis, radius }) => geom::dot(*axis, d).abs() < 0.5 && *radius < length.1 - length.0 && super::sweep::turn(&part.verts[f as usize], *origin, *axis) >= MIN_TURN,
            _ => false,
        };
        // Walls a prism makes, drafted or not, and surfaces a revolve makes, are theirs.
        // But a wall that bends on its way through three sections is read in pieces of such surfaces.
        // Nor does a slanted wall between two circles stop being one where each piece looks like a round.
        let rounds = faces.is_empty();
        let faces = if rounds { ring.clone() } else { faces };
        if faces.iter().all(|&f| part.is_wall(f, d)) {
            continue;
        }
        // Straight walls and one piece of a ball: a block with a ball's dish or crown over its whole top
        // ([`super::top`], decision 617-p3.1).
        let balls = faces.iter().filter(|&&f| matches!(part.surface(f), Some(Surface::Sphere { .. }))).count();
        if balls == 1 && faces.iter().filter(|&&f| part.is_wall(f, d)).count() + 1 == faces.len() {
            continue;
        }
        let theirs = faces.iter().any(|&f| across(f)) || faces.iter().all(|&f| part.lean(f, d).is_some()) || faces.iter().all(|&f| matches!(part.surface(f), Some(Surface::Cylinder { .. } | Surface::Cone { .. } | Surface::Sphere { .. } | Surface::Torus { .. })));
        // The ring's open ends: edges of its triangles used once, chained the way they run.
        let mut next: BTreeMap<u32, u32> = BTreeMap::new();
        for uses in edges.values() {
            let mut own = uses.iter().filter(|u| ring.binary_search(&u.0).is_ok());
            if let (Some((_, a, b)), None) = (own.next(), own.next()) {
                next.insert(*a, *b);
            }
        }
        let Some(ends) = chains(next) else { continue };
        let Some(c) = loft(part, &frame, &faces, &ring, &ends, theirs || rounds) else { continue };
        if !rounds || matches!(&c.shape, Shape::Loft(l) if l.levels.len() == 2) {
            out.push(c);
        }
    }
    out
}

/// The Shell that hollows a loft among `found`, where the wall inside it runs at one distance from its
/// own (decision 441-p3.1): open at the ends that both reach, and with a floor as thick as the wall
/// where the inner one stops short.
pub fn hollow(part: &Part, found: &[Candidate]) -> Option<Candidate> {
    let tol = part.tol.max(1e-3);
    found.iter().filter_map(|c| if let Shape::Loft(l) = &c.shape { Some((c, l)) } else { None }).filter(|(_, l)| l.adds).find_map(|(solid, outer)| {
        let d = outer.frame.normal;
        let ends = [outer.levels[0], outer.levels[outer.levels.len() - 1]];
        let outside: Vec<u32> = solid.faces.iter().copied().filter(|&f| part.cap_side(f, d).is_none()).collect();
        let corners = |faces: &[u32]| -> Vec<[V3; 3]> { faces.iter().flat_map(|f| &part.model.faces[*f as usize].triangles).filter_map(|t| part.mesh.corners(*t as usize)).collect() };
        let tree = crate::deviation::Tree::new(corners(&outside));
        rings(part, d).0.into_iter().filter(|r| !r.iter().any(|f| outside.contains(f))).find_map(|ring| {
            // The wall under the middles and the corners of the inner facets, but where the nearest
            // point of the outer wall is on its edge.
            let own = corners(&ring);
            let middles = own.iter().step_by(own.len() / 400 + 1).flat_map(|c| [geom::scale(geom::add(c[0], geom::add(c[1], c[2])), 1.0 / 3.0), c[0]]);
            let on_edge = |p: V3| ends.iter().any(|h| (geom::dot(p, d) - h).abs() <= tol);
            let mut wall: Vec<f64> = middles.filter_map(|p| tree.nearest(p)).filter(|(_, q)| !on_edge(*q)).map(|n| n.0).collect();
            wall.sort_by(f64::total_cmp);
            let t = *wall.get(wall.len() / 2)?;
            // Chords lie inside the outer wall and outside the inner one's.
            if t <= 2.0 * tol || t > 0.1 * part.size || wall.len() < 12 || wall[0] < t - part.tol || wall[wall.len() - 1] > t + part.tol {
                return None;
            }
            let (lo, hi) = own.iter().flatten().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), p| (l.min(geom::dot(*p, d)), h.max(geom::dot(*p, d))));
            let open = [(lo - ends[0]).abs() <= tol, (hi - ends[1]).abs() <= tol];
            // A face of the ring's that faces along the loft: a rim beside an open end, or the floor.
            let flat = |facing: f64, level: f64| -> Vec<u32> {
                let near = |f: u32| ring.iter().any(|&r| part.model.edges.iter().any(|e| e.faces == [f, r] || e.faces == [r, f]));
                (0..part.model.faces.len() as u32).filter(|&f| part.cap_side(f, d) == Some(facing) && (part.level(f, d) - level).abs() <= tol && near(f)).collect()
            };
            let (mut rims, mut faces) = (Vec::new(), ring.clone());
            for (e, (level, out)) in [(lo, -1.0), (hi, 1.0)].into_iter().enumerate() {
                if open[e] {
                    rims.extend(flat(out, ends[e]));
                } else {
                    let floor = flat(-out, level);
                    if ((level - ends[e]).abs() - t).abs() > 2.0 * tol || floor.is_empty() {
                        return None;
                    }
                    faces.extend(floor);
                }
            }
            if rims.is_empty() || rims.len() != open.iter().filter(|o| **o).count() {
                return None;
            }
            let open = rims.iter().filter_map(|f| super::extrude::inside_point(part, *f)).collect();
            let shape = super::shell::ShellShape { thickness: t, open, rims, outer: outside.clone(), inner_blends: Vec::new() };
            Some(Candidate { kind: Kind::Shell, shape: Shape::Shell(shape), faces, walls: Vec::new(), needs: Vec::new(), short: Vec::new(), confidence: 0.9 })
        })
    })
}

/// The `n` faces that are `side` faces, in rings of those that share an edge (each face's edges in
/// `edges`) that `joins` them: two faces and the edge's two vertices. By their first face, each in
/// order: a map's own order changes from run to run.
fn joined(n: usize, side: &[bool], edges: &HashMap<(u32, u32), EdgeUses>, joins: impl Fn(u32, u32, u32, u32) -> bool) -> Vec<Vec<u32>> {
    let mut parent: Vec<u32> = (0..n as u32).collect();
    fn root(p: &mut [u32], mut x: u32) -> u32 {
        while p[x as usize] != x {
            p[x as usize] = p[p[x as usize] as usize];
            x = p[x as usize];
        }
        x
    }
    for (&(a, b), uses) in edges {
        for w in uses.windows(2).filter(|w| w[0].0 == w[1].0 || joins(w[0].0, w[1].0, a, b)) {
            let (x, y) = (root(&mut parent, w[0].0), root(&mut parent, w[1].0));
            parent[x as usize] = y;
        }
    }
    let mut rings: HashMap<u32, Vec<u32>> = HashMap::new();
    for f in (0..n as u32).filter(|&f| side[f as usize]) {
        rings.entry(root(&mut parent, f)).or_default().push(f);
    }
    let mut rings: Vec<Vec<u32>> = rings.into_values().collect();
    rings.sort_unstable();
    rings
}

/// The closed chains of `next` (each vertex to the one after it), or `None` where one doesn't close.
/// Each starts at its lowest vertex, so one mesh always gives one sketch.
fn chains(mut next: BTreeMap<u32, u32>) -> Option<Vec<Vec<u32>>> {
    let mut out = Vec::new();
    while let Some(&start) = next.keys().next() {
        let mut chain = vec![start];
        let mut at = next.remove(&start)?;
        while at != start {
            chain.push(at);
            at = next.remove(&at)?;
        }
        out.push(chain);
    }
    Some(out)
}

/// The loft of a ring whose open ends are `ends`: two closed loops, each on one level, the levels
/// apart. `faces`: the ring's faces the sharp model keeps. `theirs`: another kind of feature has such
/// walls, unless they bend through a section between the ends.
fn loft(part: &Part, frame: &Frame, faces: &[u32], ring: &[u32], ends: &[Vec<u32>], theirs: bool) -> Option<Candidate> {
    let [a, b] = ends else { return None };
    let tol = part.tol.max(1e-6);
    // Each end's level: its lowest point at the lower end, its highest at the upper one, where the
    // cap it meets lies. The face model can hand a cap a few slivers of the wall next to it, so
    // the end may climb a little off its cap; its points on the cap draw the section.
    let height = |v: u32| frame.level(part.mesh.vertices[v as usize]);
    let span = |chain: &[u32]| chain.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), &v| (l.min(height(v)), h.max(height(v))));
    let ((a0, a1), (b0, b1)) = (span(a), span(b));
    let (low, high) = if a0 + a1 < b0 + b1 { ((a, a0, a1), (b, b1, b0)) } else { ((b, b0, b1), (a, a1, a0)) };
    let (l0, l1) = (low.1, high.1);
    if l1 - l0 <= 10.0 * tol {
        return None;
    }
    let on = |(chain, level, other): (&Vec<u32>, f64, f64)| -> Option<Vec<u32>> {
        let kept: Vec<u32> = chain.iter().copied().filter(|&v| (height(v) - level).abs() <= tol).collect();
        ((other - level).abs() <= 0.25 * (l1 - l0) && 2 * kept.len() >= chain.len()).then_some(kept)
    };
    let (c0, c1) = (on(low)?, on(high)?);
    // A straight wall (along the direction) of a loft runs from one section to the other. Walls
    // that stop partway, such as a block's sides under a chamfer, belong to features stacked
    // along the direction, not to a loft. Leaning walls aren't held to this: the face model can
    // read a curved wall as many small flat patches.
    let reach = 2.0 * tol;
    let partway = faces.iter().any(|&f| {
        let (lo, hi) = part.sharp_span(f, frame.normal);
        part.is_wall(f, frame.normal) && (lo > l0 + reach || hi < l1 - reach)
    });
    let flat = |chain: &[u32]| -> Vec<[f64; 2]> { chain.iter().map(|&v| frame.to2(part.mesh.vertices[v as usize])).collect() };
    let (p0, p1) = (flat(&c0), flat(&c1));
    let loops = [crate::slice::read_loop(&p0, tol), crate::slice::read_loop(&p1, tol)];
    // A section is a profile a designer draws: a few lines and arcs. Read as many short lines,
    // its shape wasn't found.
    if loops.iter().any(|l| l.segs.is_empty() || l.segs.len() > MAX_CURVES || l.area() <= tol * tol) {
        return None;
    }
    let wall = part.mesh.with(ring.iter().flat_map(|&f| &part.model.faces[f as usize].triangles).filter_map(|&t| part.mesh.triangles.get(t as usize)).copied().collect());
    let read = super::between::sections(&wall, frame, [l0, l1], &loops, tol);
    // Straight walls between two circles that aren't on one axis are no cone's or cylinder's, though
    // pieces of them look like one.
    let oblique = read.is_some() && loops[0].circle().zip(loops[1].circle()).is_some_and(|((a, _), (b, _))| (a[0] - b[0]).hypot(a[1] - b[1]) > 2.0 * tol);
    let (between, start) = read.unwrap_or_default();
    let straight = between.is_empty();
    if straight && !oblique && (theirs || partway) {
        return None;
    }
    // Two sections alike, one over the other, make an extrude, not a loft.
    let bounds = |ps: &[[f64; 2]]| ps.iter().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |b, q| [b[0].min(q[0]), b[1].min(q[1]), b[2].max(q[0]), b[3].max(q[1])]);
    let (b0, b1) = (bounds(&p0), bounds(&p1));
    if straight && (0..4).all(|k| (b0[k] - b1[k]).abs() <= tol) && (loops[0].area() - loops[1].area()).abs() <= tol * (loops[0].area().sqrt() + loops[1].area().sqrt()) {
        return None;
    }
    // Flat walls that all lean the same way, in or out, make a tapered extrude, or an extrude
    // and a Draft (decision 6-p8b.1); a loft between polygons has walls leaning both ways. The cones
    // round a tapered extrude's corners lean as its walls do (decision 436-p1.1).
    let leans: Vec<f64> = faces.iter().filter(|&&f| part.blends.drafted.contains(&f) || matches!(part.surface(f), Some(Surface::Plane { .. }))).map(|&f| geom::dot(part.outward[f as usize], frame.normal)).collect();
    if straight && !oblique && leans.len() == faces.len() && !(leans.iter().any(|&s| s > 1e-3) && leans.iter().any(|&s| s < -1e-3)) {
        return None;
    }
    // Two circles on one axis make a cone: a revolve's or a tapered extrude's (decision 200).
    if let (Some((c0, _)), Some((c1, _))) = (loops[0].circle(), loops[1].circle())
        && (c0[0] - c1[0]).hypot(c0[1] - c1[1]) <= tol
        && between.iter().all(|(_, l)| l.circle().is_some_and(|(c, _)| (c0[0] - c[0]).hypot(c0[1] - c[1]) <= tol))
    {
        return None;
    }
    // It adds when its faces look away from the middle of its sections.
    let mid = p0.iter().chain(&p1).fold([0.0, 0.0], |s, q| [s[0] + q[0], s[1] + q[1]]);
    let mid = [mid[0] / (p0.len() + p1.len()) as f64, mid[1] / (p0.len() + p1.len()) as f64];
    let mut away = 0.0;
    for &f in faces {
        for &t in &part.model.faces[f as usize].triangles {
            let (Some((nrm, area)), Some(c)) = (part.mesh.normal_area(t as usize), part.mesh.corners(t as usize)) else { continue };
            let q = frame.to2(geom::scale(geom::add(c[0], geom::add(c[1], c[2])), 1.0 / 3.0));
            let m = frame.to2(nrm);
            away += area * (m[0] * (q[0] - mid[0]) + m[1] * (q[1] - mid[1]));
        }
    }
    let adds = away > 0.0;
    // The caps it makes: next to the ring at its ends, facing out of it. The faces it stands on:
    // next to it at an end, facing the other way.
    let d = frame.normal;
    let (mut caps, mut needs) = (Vec::new(), Vec::new());
    // The mesh's own neighbours too: the sharp model puts a freeform wall aside as a round it can't
    // size, with its edges.
    let rims: std::collections::HashSet<(u32, u32)> = ends.iter().flat_map(|c| (0..c.len()).map(|i| (c[(i + 1) % c.len()], c[i]))).collect();
    let borders = |f: &u32| part.model.faces[*f as usize].triangles.iter().filter_map(|&t| part.mesh.triangles.get(t as usize)).any(|t| (0..3).any(|k| rims.contains(&(t[k], t[(k + 1) % 3]))));
    let beside: Vec<u32> = (0..part.model.faces.len() as u32).filter(|&f| (!straight || part.sharp.kept(f)) && part.cap_side(f, d).is_some() && borders(&f)).collect();
    for g in faces.iter().flat_map(|&f| part.sharp.neighbours(f)).map(|n| n.0).chain(beside) {
        let Some(side) = part.cap_side(g, d) else { continue };
        let at = part.level(g, d);
        let end = if (at - l0).abs() <= tol { -1.0 } else if (at - l1).abs() <= tol { 1.0 } else { continue };
        let list = if (side == end) == adds { &mut caps } else { &mut needs };
        if !list.contains(&g) {
            list.push(g);
        }
    }
    let [mut first, last] = loops;
    if !straight {
        // The corner it starts at says how the wall runs ([`crate::skin`]).
        if first.signed_area() < 0.0 {
            first = first.reversed();
        }
        first.segs.rotate_left(start);
    }
    let (mut levels, mut loops) = (vec![l0], vec![first]);
    for (h, l) in between {
        levels.push(h);
        loops.push(l);
    }
    levels.push(l1);
    loops.push(last);
    // It explains the patches of its walls read as blends too: no blend is there to build.
    let mut explained = ring.to_vec();
    explained.extend(caps);
    Some(Candidate {
        kind: Kind::Loft,
        shape: Shape::Loft(LoftShape { frame: *frame, levels, loops, adds }),
        faces: explained,
        walls: Vec::new(),
        needs,
        short: Vec::new(),
        confidence: 0.8,
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A solid through rectangles centred on Z, each `(half width in x, half width in y, z)`,
    /// with flat ends: the side faces between each rectangle and the next are quads.
    pub(crate) fn stacked(sections: &[(f64, f64, f64)]) -> crate::mesh::Mesh {
        let corners = |&(hx, hy, z): &(f64, f64, f64)| [[-hx, -hy, z], [hx, -hy, z], [hx, hy, z], [-hx, hy, z]];
        let rings: Vec<[V3; 4]> = sections.iter().map(corners).collect();
        let mut soup = crate::stl::Soup::default();
        // Each quad split in two, its corners counter-clockwise seen from outside.
        let mut quad = |q: [V3; 4]| {
            soup.triangles.push([q[0], q[1], q[2]]);
            soup.triangles.push([q[0], q[2], q[3]]);
        };
        let (low, high) = (rings[0], rings[rings.len() - 1]);
        quad([low[0], low[3], low[2], low[1]]);
        quad([high[0], high[1], high[2], high[3]]);
        for w in rings.windows(2) {
            for i in 0..4 {
                let j = (i + 1) % 4;
                quad([w[0][i], w[0][j], w[1][j], w[1][i]]);
            }
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_loft_with_walls_no_surface_fits_still_has_its_ends() {
        // From a circle of radius 20 to a square of 25, 30 up, in small facets: most of its wall is
        // one freeform face, which the scraps beside it make look like a round.
        const ROUND: usize = 96;
        const UP: usize = 24;
        let at = |k: usize, l: usize| {
            let (sin, cos) = (std::f64::consts::TAU * (k % ROUND) as f64 / ROUND as f64).sin_cos();
            let square = 12.5 / sin.abs().max(cos.abs());
            let t = l as f64 / UP as f64;
            let r = 20.0 + (square - 20.0) * t * t * (3.0 - 2.0 * t);
            [r * cos, r * sin, 30.0 * t]
        };
        let mut soup = crate::stl::Soup::default();
        for k in 0..ROUND {
            soup.triangles.push([[0.0; 3], at(k + 1, 0), at(k, 0)]);
            soup.triangles.push([[0.0, 0.0, 30.0], at(k, UP), at(k + 1, UP)]);
            for l in 0..UP {
                soup.triangles.push([at(k, l), at(k + 1, l), at(k + 1, l + 1)]);
                soup.triangles.push([at(k, l), at(k + 1, l + 1), at(k, l + 1)]);
            }
        }
        let mesh = crate::mesh::Mesh::weld(&soup, 1e-9);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (_, model, _) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Part");
        let found = lofts(&mesh);
        let [c] = found.as_slice() else { panic!("{} lofts", found.len()) };
        assert_eq!(c.faces.len(), model.faces.len(), "every face is the loft's");
    }

    #[test]
    fn a_loft_is_drawn_the_same_every_time() {
        // Each run used to start the sections' loops at a corner of its own.
        let program = || serde_json::to_string(&crate::assemble::tree_and_candidates(&lofted_block(), 0.05, u64::MAX, "Part").0.program).unwrap();
        let first = program();
        assert!((0..12).all(|_| program() == first));
    }

    /// A block lofted 25 high from a 40 x 20 rectangle to a 20 x 30 one: its side walls lean out
    /// on two sides and in on the other two, and two of them further than a taper's 15°.
    pub(crate) fn lofted_block() -> crate::mesh::Mesh {
        stacked(&[(20.0, 10.0, 0.0), (10.0, 15.0, 25.0)])
    }

    /// The lofts along Z that the recogniser proposes on `mesh`.
    fn lofts(mesh: &crate::mesh::Mesh) -> Vec<Candidate> {
        lofts_with(mesh, |_| {})
    }

    /// [`lofts`], with the face model changed by `change` first.
    fn lofts_with(mesh: &crate::mesh::Mesh, change: impl Fn(&mut crate::faces::FaceModel)) -> Vec<Candidate> {
        let (_, mut model, _) = crate::assemble::tree_and_candidates(mesh, 0.05, u64::MAX, "Part");
        change(&mut model);
        let blends = crate::blends::blends(mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let part = Part::new(mesh, &model, &sharp, &blends, 0.05);
        along(&part, [0.0, 0.0, 1.0])
    }

    /// A block 60 x 60 x 30 with a duct through it: straight, 40 x 20, up to z 5, and from there
    /// narrowing and widening to 20 x 30 at the top.
    fn ducted_block() -> crate::mesh::Mesh {
        let corners = |hx: f64, hy: f64, z: f64| [[-hx, -hy, z], [hx, -hy, z], [hx, hy, z], [-hx, hy, z]];
        let rings: [[V3; 4]; 5] = [corners(30.0, 30.0, 0.0), corners(30.0, 30.0, 30.0), corners(10.0, 15.0, 30.0), corners(20.0, 10.0, 5.0), corners(20.0, 10.0, 0.0)];
        let mut soup = crate::stl::Soup::default();
        // Outside up, across the top, down the duct, and across the bottom.
        for k in 0..5 {
            let (from, to) = (rings[k], rings[(k + 1) % 5]);
            for i in 0..4 {
                let j = (i + 1) % 4;
                soup.triangles.extend([[from[i], from[j], to[j]], [from[i], to[j], to[i]]]);
            }
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_loft_with_a_straight_collar_is_read_without_it() {
        // The collar's four walls and the loft's share an edge at z 5 and make one ring.
        for (mesh, adds, features) in [(stacked(&[(20.0, 10.0, 0.0), (20.0, 10.0, 5.0), (10.0, 15.0, 30.0)]), true, 2), (ducted_block(), false, 3)] {
            assert!(mesh.stats().closed(), "{:?}", mesh.stats());
            let found = lofts(&mesh);
            let [Candidate { shape: Shape::Loft(l), .. }] = found.as_slice() else { panic!("{found:?}") };
            assert!(l.adds == adds && (l.levels[0] - 5.0).abs() < 1e-6 && (l.levels[1] - 30.0).abs() < 1e-6, "{:?}", l.levels);
            let (tree, off, _) = crate::assemble::search::search_tree(&mesh, 0.05, u64::MAX, crate::assemble::search::WORK, "Duct");
            let made: Vec<&String> = tree.program.features.iter().map(|f| &f.id).collect();
            assert!(off <= 1e-3 && tree.gaps.is_empty() && made.len() == features, "{off} {made:?}");
        }
    }

    #[test]
    fn a_ring_between_two_unlike_rectangles_is_a_loft_that_adds() {
        let found = lofts(&lofted_block());
        assert_eq!(found.len(), 1, "{found:?}");
        let Shape::Loft(l) = &found[0].shape else { panic!("{:?}", found[0].shape) };
        assert!(l.adds && (l.levels[0] - 0.0).abs() < 1e-9 && (l.levels[1] - 25.0).abs() < 1e-9, "{l:?}");
        assert!((l.loops[0].area() - 800.0).abs() < 1e-6 && (l.loops[1].area() - 600.0).abs() < 1e-6);
        // Its four sides and both ends.
        assert_eq!(found[0].faces.len(), 6);
    }

    #[test]
    fn a_scrap_of_the_wall_read_as_a_narrow_cylinder_keeps_the_loft() {
        // One wall's top 5 mm, given a cylinder along Y through its two edges. On 20 mm it turns 16
        // degrees, as a scrap of a curved wall does; on 4 mm it turns 89, as a round does.
        let mesh = stacked(&[(20.0, 10.0, 0.0), (12.5, 14.0, 20.0), (10.0, 15.0, 25.0)]);
        let with = |radius: f64| {
            lofts_with(&mesh, |model| {
                let (a, b): ([f64; 2], [f64; 2]) = ([12.5, 20.0], [10.0, 25.0]);
                let long = (b[0] - a[0]).hypot(b[1] - a[1]);
                let deep = (radius * radius - 0.25 * long * long).sqrt() / long;
                let origin = [0.5 * (a[0] + b[0]) - deep * (b[1] - a[1]), 0.0, 0.5 * (a[1] + b[1]) + deep * (b[0] - a[0])];
                let top = |t: u32| mesh.corners(t as usize).unwrap().iter().all(|p| p[0] > 9.0 && p[2] > 19.0) && mesh.normal_area(t as usize).unwrap().0[0] > 0.5;
                let wall = model.faces.iter_mut().find(|f| f.triangles.iter().all(|&t| top(t))).expect("the wall's top");
                wall.surface = Some(Surface::Cylinder { origin, axis: [0.0, 1.0, 0.0], radius });
            })
            .iter()
            .map(|c| if let Shape::Loft(l) = &c.shape { l.levels.len() } else { 0 })
            .collect::<Vec<_>>()
        };
        // The round's is only taken with sections between the ends, which the wall's own points show: it
        // bends by half a mm. Straight from end to end it would be the round's.
        let (scrap, round) = (with(20.0), with(4.0));
        assert!(scrap.len() == 1 && round.len() == 1 && round[0] > 2, "{scrap:?} {round:?}");
    }

    #[test]
    fn a_tapered_block_is_left_to_the_tapered_extrude() {
        // Every side leans about 11°, inside a taper's 15°.
        assert!(lofts(&stacked(&[(20.0, 10.0, 0.0), (18.0, 8.0, 10.0)])).is_empty());
    }

    #[test]
    fn a_cone_between_two_circles_is_no_loft() {
        // A frustum from 20 across to 10 across, 20 high, its wall in 48 flat strips.
        let ring = |r: f64, z: f64| (0..48).map(|k| { let a = k as f64 * std::f64::consts::TAU / 48.0; [r * a.cos(), r * a.sin(), z] }).collect::<Vec<V3>>();
        let (low, high) = (ring(10.0, 0.0), ring(5.0, 20.0));
        let mut soup = crate::stl::Soup::default();
        for i in 0..48 {
            let j = (i + 1) % 48;
            soup.triangles.push([[0.0, 0.0, 0.0], low[j], low[i]]);
            soup.triangles.push([[0.0, 0.0, 20.0], high[i], high[j]]);
            soup.triangles.push([low[i], low[j], high[j]]);
            soup.triangles.push([low[i], high[j], high[i]]);
        }
        assert!(lofts(&crate::mesh::Mesh::weld(&soup, 1e-9)).is_empty());
    }

    #[test]
    fn a_block_whose_walls_all_lean_in_is_no_loft() {
        // From 40 x 20 to 20 x 10 in 5: every wall leans in 45° or more, as a drafted extrude's do.
        assert!(lofts(&stacked(&[(20.0, 10.0, 0.0), (10.0, 5.0, 5.0)])).is_empty());
    }

    #[test]
    fn a_block_with_a_chamfered_top_is_no_loft() {
        // The walls stop at the chamfer, 2 below the top: each face runs only part of the way.
        assert!(lofts(&stacked(&[(20.0, 10.0, 0.0), (20.0, 10.0, 8.0), (18.0, 8.0, 10.0)])).is_empty());
    }

    /// A duct through [`lofted_block`]'s two rectangles, its wall `t` thick.
    fn hollow_block(t: f64) -> crate::mesh::Mesh {
        // The half width of the inner wall at `z`: the outer one's plane, moved in by `t`.
        let inner = |from: f64, to: f64, z: f64| {
            let lean = (to - from) / 25.0;
            from + lean * z - t * lean.hypot(1.0)
        };
        let ring = |hx: f64, hy: f64, z: f64| [[-hx, -hy, z], [hx, -hy, z], [hx, hy, z], [-hx, hy, z]];
        let rings: [[V3; 4]; 4] = [ring(20.0, 10.0, 0.0), ring(10.0, 15.0, 25.0), ring(inner(20.0, 10.0, 25.0), inner(10.0, 15.0, 25.0), 25.0), ring(inner(20.0, 10.0, 0.0), inner(10.0, 15.0, 0.0), 0.0)];
        let mut soup = crate::stl::Soup::default();
        for k in 0..4 {
            let (from, to) = (rings[k], rings[(k + 1) % 4]);
            for i in 0..4 {
                let j = (i + 1) % 4;
                soup.triangles.extend([[from[i], from[j], to[j]], [from[i], to[j], to[i]]]);
            }
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_hollow_loft_is_the_loft_and_a_shell() {
        let mesh = hollow_block(2.0);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (tree, off, _) = crate::assemble::search::search_tree(&mesh, 0.05, u64::MAX, crate::assemble::search::WORK, "Duct");
        let made: Vec<&String> = tree.program.features.iter().map(|f| &f.id).collect();
        // At the rims the tester doesn't see how thick a leaning wall is, for want of a wall beyond the end.
        assert!(off <= 0.02 && made.len() == 2, "{off} {made:?}");
        let size = |n: &str| tree.program.parameters.iter().find(|p| p.name == n).map(|p| p.value);
        assert_eq!((size("wall_thickness"), size("base_height")), (Some(2.0), Some(25.0)), "{:?}", tree.program.parameters);
    }
}
