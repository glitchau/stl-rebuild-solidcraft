//! Shells (DESIGN.md §4.4): a body hollowed to one wall thickness, open at one or more faces.
//!
//! The sharp model's faces pair up across the wall: an outer plane and an inner one facing the
//! other way, `t` further in; an outer cylinder and a coaxial inner one `t` smaller (`t` larger
//! under a dish). The
//! thickness is the `t` most of the inner area pairs at. A face taken away by the shell is a rim:
//! a plane whose inner loop runs only along inner walls, whose outer loop runs only along outer
//! walls that are paired. The inner blends that are the outer blends offset by `t` are the shell's
//! too (a box's R6 corners come out R4 inside).
//!
//! A shell is only read where it is clearly one: three pairs or more (or two with a floor), a
//! wall no thicker than a tenth of the part's size, and a cavity at least four walls deep, so a
//! washer or a plate with a window stays an extrude with a cut.
//!
//! A closed hollow is a shell with no opening: three pairs or more, and nothing inside but the
//! shell's own faces (decision 425-p2.1).

use crate::blends::BlendKind;
use crate::faces::EdgeKind;
use crate::geom::{self, V3};
use crate::surface::Surface;

use super::extrude::inside_point;
use super::hole::concave;
use super::{Candidate, Kind, Part, Shape};

/// A shell found: its thickness, the openings, and the faces on each side of the wall.
#[derive(Debug, Clone)]
pub struct ShellShape {
    pub thickness: f64,
    /// A point on each face the shell takes away (on its rim).
    pub open: Vec<V3>,
    /// The rim faces.
    pub rims: Vec<u32>,
    /// The outer faces paired with an inner one.
    pub outer: Vec<u32>,
    /// The inner blend faces the shell makes from outer ones.
    pub inner_blends: Vec<u32>,
}

/// How an inner face sits against an outer one: `Some(t)`, the wall's thickness, when `b` is `a`
/// moved in by `t` and facing the other way. What stands on `a` takes up `most` of it at most.
fn offset(part: &Part, a: u32, b: u32, most: f64) -> Option<f64> {
    let tol = part.tol.max(1e-3);
    match (part.surface(a)?, part.surface(b)?) {
        (Surface::Plane { point: pa, .. }, Surface::Plane { point: pb, .. }) => {
            let (na, nb) = (part.outward[a as usize], part.outward[b as usize]);
            if geom::dot(na, nb) > -0.9999 {
                return None;
            }
            let t = geom::dot(geom::sub(*pb, *pa), geom::scale(na, -1.0));
            if t <= 2.0 * tol {
                return None;
            }
            // `a` is on the outside: the whole part lies behind its plane, but for feet that stand on it.
            if part.mesh.vertices.iter().any(|p| geom::dot(geom::sub(*p, *pa), na) > tol) && !only_feet(part, a, most) {
                return None;
            }
            // `b` lies over `a`: its vertices, seen along the normal, inside `a`'s box widened by `t`.
            let (amin, amax) = geom::bounds(part.verts[a as usize].iter().copied())?;
            let inside = part.verts[b as usize].iter().all(|p| (0..3).all(|k| na[k].abs() > 0.5 || (p[k] >= amin[k] - t - tol && p[k] <= amax[k] + t + tol)));
            inside.then_some(t)
        }
        (Surface::Cylinder { origin: oa, axis: da, radius: ra }, Surface::Cylinder { origin: ob, axis: db, radius: rb }) => {
            if geom::dot(*da, *db).abs() < 0.9999 {
                return None;
            }
            let w = geom::sub(*ob, *oa);
            let off = geom::norm(geom::sub(w, geom::scale(*da, geom::dot(w, *da))));
            if off > tol {
                return None;
            }
            // The outer convex (facing away from the axis), the inner concave (facing it): by the
            // facets, each where it is. Round a whole turn a face's mean normal is only noise.
            if rb < ra {
                return (!concave(part, a, *oa, *da) && concave(part, b, *ob, *db)).then_some(ra - rb);
            }
            // Under a dish the wall's inside is the larger one. So is the outside of a tube to its bore,
            // but that one doesn't end before the bore does (decision 617-p4.1).
            let t = rb - ra;
            let along = |f: u32| geom::bounds(part.verts[f as usize].iter().map(|p| [geom::dot(*p, *da), 0.0, 0.0]));
            let ((alo, ahi), (blo, bhi)) = (along(a)?, along(b)?);
            (t > 2.0 * tol && blo[0] > alo[0] + 0.5 * t && bhi[0] < ahi[0] - 0.5 * t && concave(part, a, *oa, *da) && !concave(part, b, *ob, *db)).then_some(t)
        }
        // The corners of a drafted box, or a drafted round wall: cones that lean alike about one axis,
        // the inner one moved along it (decision 436-p3.1).
        (Surface::Cone { apex: oa, axis: da, half_angle: ha }, Surface::Cone { apex: ob, axis: db, half_angle: hb }) => {
            if geom::dot(*da, *db) < 0.9999 || (ha - hb).abs() > 1e-3 {
                return None;
            }
            let w = geom::sub(*ob, *oa);
            let along = geom::dot(w, *da);
            if geom::norm(geom::sub(w, geom::scale(*da, along))) > tol {
                return None;
            }
            // Both open along the axis: the one whose tip is further along it is inside the other.
            let t = along * ha.sin();
            (t > 2.0 * tol && !concave(part, a, *oa, *da) && concave(part, b, *ob, *db)).then_some(t)
        }
        _ => None,
    }
}

/// The most of a face that what stands on it may take up and still be feet.
const FEET: f64 = 0.1;

/// Whether only feet stand on the flat face `a` of the outside: they rise from inside its outline and
/// take up `most` of it at most, a little (decision 235-p21.1).
fn only_feet(part: &Part, a: u32, most: f64) -> bool {
    let na = part.outward[a as usize];
    let frame = super::Frame::along(na);
    let Some(loops) = part.sharp.loops.get(a as usize) else { return false };
    let mut taken = 0.0;
    for l in loops {
        let concave = l.edges.iter().filter(|e| e.kind == EdgeKind::Concave).count();
        if concave == 0 {
            continue;
        }
        if l.outer || concave < l.edges.len() {
            return false;
        }
        let ps: Vec<[f64; 2]> = l.edges.iter().flat_map(|e| e.points.iter().map(|p| frame.to2(*p))).collect();
        taken += 0.5 * (0..ps.len()).map(|i| ps[i][0] * ps[(i + 1) % ps.len()][1] - ps[(i + 1) % ps.len()][0] * ps[i][1]).sum::<f64>().abs();
    }
    taken > 0.0 && taken <= most * part.area(a)
}

/// Whether blend face `inner` is blend face `outer` offset in by `t`.
fn blend_offset(part: &Part, outer: u32, inner: u32, t: f64) -> bool {
    let tol = part.tol.max(1e-3);
    let close = |a: f64, b: f64| (a - b).abs() <= 2.0 * tol;
    let near = |a: V3, b: V3| geom::norm(geom::sub(a, b)) <= 2.0 * tol;
    match (part.surface(outer), part.surface(inner)) {
        (Some(Surface::Cylinder { origin: oa, axis: da, radius: ra }), Some(Surface::Cylinder { origin: ob, radius: rb, .. })) => {
            let w = geom::sub(*ob, *oa);
            geom::norm(geom::sub(w, geom::scale(*da, geom::dot(w, *da)))) <= 2.0 * tol && close(*rb, ra - t)
        }
        (Some(Surface::Torus { centre: ca, major: ma, minor: ra, .. }), Some(Surface::Torus { centre: cb, major: mb, minor: rb, .. })) => near(*ca, *cb) && close(*ma, *mb) && close(*rb, ra - t),
        (Some(Surface::Sphere { centre: ca, radius: ra }), Some(Surface::Sphere { centre: cb, radius: rb })) => near(*ca, *cb) && close(*rb, ra - t),
        (Some(Surface::Plane { point: pa, .. }), Some(Surface::Plane { point: pb, .. })) => {
            let (na, nb) = (part.outward[outer as usize], part.outward[inner as usize]);
            geom::dot(na, nb) < -0.9999 && close(geom::dot(geom::sub(*pb, *pa), geom::scale(na, -1.0)), t)
        }
        _ => false,
    }
}

/// Whether the faces `inner` and `blends` are all there is of the surface they are on: a hollow that
/// nothing leads into.
fn closed(part: &Part, inner: &[u32], blends: &[u32]) -> bool {
    let own = |f: u32| inner.contains(&f) || blends.contains(&f);
    let faces = || inner.iter().chain(blends);
    faces().all(|&f| part.model.loops.get(f as usize).is_some_and(|ls| ls.iter().flat_map(|l| &l.edges).all(|e| own(e.other))))
}

/// The bodies among `found` whose walls all end at one round face of the `shell`'s inside, as bosses on
/// it, drawn from their own flat end: a key cap's stem on its dished ceiling (decision 617-p4.4).
pub fn stems(part: &Part, shell: &Candidate, found: &[Candidate]) -> Vec<Candidate> {
    let round = |g: &u32| !matches!(part.surface(*g), Some(Surface::Plane { .. }));
    found
        .iter()
        .filter_map(|c| {
            let Shape::Prism(p) = &c.shape else { return None };
            // Flat at one end only, and as deep as its deepest wall.
            let side = part.cap_side(*c.faces.first()?, p.frame.normal)?;
            if c.kind != Kind::Prism || !p.adds || c.walls.is_empty() || !c.short.is_empty() || c.faces.iter().any(|&f| part.cap_side(f, p.frame.normal) != Some(side)) {
                return None;
            }
            let meets = |g: &u32| c.walls.iter().all(|w| part.sharp.neighbours(w.face).iter().any(|(o, k)| o == g && *k == EdgeKind::Concave));
            let on = shell.faces.iter().copied().filter(round).find(meets)?;
            Some(Candidate { kind: Kind::Boss, needs: vec![on], ..c.clone() })
        })
        .collect()
}

/// The shell, if the part is one.
///
/// Where the STL has a closed hollow, more than feet may stand on the outside: an eye on a float's
/// end, a boss on a tank. The hollow shows by itself what the outside was without it (decision
/// 582-p1.1).
pub fn shell(part: &Part) -> Option<Candidate> {
    with_feet(part, FEET).or_else(|| {
        let hollow = part.mesh.bodies().iter().any(|b| b.hollows > 0);
        with_feet(part, if hollow { f64::INFINITY } else { return None }).filter(|c| matches!(&c.shape, Shape::Shell(s) if s.rims.is_empty()))
    })
}

/// The shell of a part whose outer flat faces carry feet that take up `most` of each at most.
fn with_feet(part: &Part, most: f64) -> Option<Candidate> {
    let n = part.model.faces.len() as u32;
    let tol = part.tol.max(1e-3);
    let kept: Vec<u32> = (0..n).filter(|&f| part.sharp.kept(f)).collect();
    // Every pair across a wall.
    let mut pairs: Vec<(u32, u32, f64)> = Vec::new();
    for &a in &kept {
        for &b in &kept {
            if a != b
                && let Some(t) = offset(part, a, b, most)
            {
                pairs.push((a, b, t));
            }
        }
    }
    // A dish and the wall's inside behind it look like a bore and its outside too, the other way round.
    let radius = |f: u32| if let Some(Surface::Cylinder { radius, .. }) = part.surface(f) { *radius } else { 0.0 };
    let dishes: Vec<(u32, u32)> = pairs.iter().filter(|x| radius(x.1) > radius(x.0)).map(|x| (x.1, x.0)).collect();
    pairs.retain(|x| !dishes.contains(&(x.0, x.1)));
    // The thickness most inner area pairs at.
    let mut best: Option<(f64, f64)> = None;
    for &(_, _, t) in &pairs {
        let mut inner: Vec<u32> = pairs.iter().filter(|x| (x.2 - t).abs() <= 2.0 * tol).map(|x| x.1).collect();
        inner.sort_unstable();
        inner.dedup();
        let area: f64 = inner.iter().map(|&f| part.area(f)).sum();
        if best.is_none_or(|(_, a)| area > a + 1e-9) {
            best = Some((t, area));
        }
    }
    let dbg = std::env::var("STLR_DEBUG").is_ok();
    if dbg {
        eprintln!("shell pairs {:?} best {:?}", pairs, best);
    }
    let (t0, _) = best?;
    let at: Vec<&(u32, u32, f64)> = pairs.iter().filter(|x| (x.2 - t0).abs() <= 2.0 * tol).collect();
    let t = at.iter().map(|x| x.2).sum::<f64>() / at.len() as f64;
    if t > 0.1 * part.size {
        return None;
    }
    let mut outer: Vec<u32> = at.iter().map(|x| x.0).collect();
    outer.sort_unstable();
    outer.dedup();
    let mut inner: Vec<u32> = at.iter().map(|x| x.1).collect();
    inner.sort_unstable();
    inner.dedup();
    // A face both outer and inner (a rib's side against another) is neither.
    let both: Vec<u32> = outer.iter().copied().filter(|f| inner.contains(f)).collect();
    outer.retain(|f| !both.contains(f));
    inner.retain(|f| !both.contains(f));
    // A cavity's faces meet each other, the rims and what stands inside, never the outside: a
    // flange's top beside its hub, or a bore running out of the bottom, is no shell's inside.
    inner.retain(|&f| !part.sharp.neighbours(f).iter().any(|(o, _)| outer.contains(o)));
    let at: Vec<&(u32, u32, f64)> = at.into_iter().filter(|x| inner.contains(&x.1)).collect();
    outer.retain(|f| at.iter().any(|x| x.0 == *f));
    if outer.len() < 2 || inner.is_empty() {
        return None;
    }
    // The openings: rims whose inner loop runs along inner walls only and whose outer loop along
    // outer walls only.
    let mut rims: Vec<u32> = Vec::new();
    for &f in &kept {
        if !matches!(part.surface(f), Some(Surface::Plane { .. })) || inner.contains(&f) || outer.contains(&f) {
            continue;
        }
        let Some(loops) = part.sharp.loops.get(f as usize) else { continue };
        let Some(out) = loops.iter().find(|l| l.outer) else { continue };
        let holes: Vec<_> = loops.iter().filter(|l| !l.outer).collect();
        let along = |l: &crate::sharp::SharpLoop, set: &[u32], kind: EdgeKind| l.edges.iter().all(|e| set.contains(&e.other) && e.kind == kind);
        if !holes.is_empty() && along(out, &outer, EdgeKind::Convex) && holes.iter().any(|l| along(l, &inner, EdgeKind::Convex)) {
            rims.push(f);
        }
    }
    if dbg {
        eprintln!("shell t {t} outer {outer:?} inner {inner:?} rims {rims:?}");
    }
    // Clearly a shell: enough pairs (two with a floor facing the opening's way), and a cavity at
    // least four walls deep below the opening.
    let pair_n = at.iter().map(|x| x.0).collect::<std::collections::BTreeSet<_>>().len();
    let deep = |n: V3| {
        let (lo, hi) = part.extent(n);
        hi - lo >= 4.0 * t
    };
    match rims.first().and_then(|&r| part.outward.get(r as usize)) {
        Some(&rim_n) => {
            let floor = at.iter().any(|x| geom::dot(part.outward[x.1 as usize], rim_n) > 0.9999);
            if pair_n < 3 && !(pair_n >= 2 && floor) || !deep(rim_n) {
                return None;
            }
        }
        // With no opening it is a closed hollow, or nothing (below).
        None if pair_n < 3 || ![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].into_iter().all(deep) => return None,
        None => {}
    }
    // Inner blends that are outer ones offset in.
    let blends = &part.blends.blends;
    let mut inner_blends: Vec<u32> = Vec::new();
    for bi in blends.iter().filter(|b| !b.convex) {
        if !bi.supports.iter().all(|s| inner.contains(s) || part.sharp.blend_of.get(*s as usize).is_some_and(Option::is_some)) {
            continue;
        }
        let same_kind = |b: &crate::blends::Blend| matches!((&b.kind, &bi.kind), (BlendKind::Fillet { .. }, BlendKind::Fillet { .. }) | (BlendKind::Chamfer { .. }, BlendKind::Chamfer { .. }));
        if blends.iter().any(|bo| bo.convex && same_kind(bo) && blend_offset(part, bo.face, bi.face, t)) {
            inner_blends.push(bi.face);
        }
    }
    // A hollow with no opening has nothing but the shell's own faces inside, each the outside's less
    // the wall: whatever else stood in there would show nowhere.
    if rims.is_empty() && !closed(part, &inner, &inner_blends) {
        return None;
    }
    let open: Vec<V3> = rims.iter().filter_map(|&f| inside_point(part, f)).collect();
    let mut faces = inner.clone();
    faces.extend(inner_blends.iter().copied());
    Some(Candidate {
        kind: Kind::Shell,
        shape: Shape::Shell(ShellShape { thickness: t, open, rims, outer, inner_blends }),
        faces,
        walls: Vec::new(),
        needs: Vec::new(),
        short: Vec::new(),
        confidence: 0.9,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{blends, faces, mesh::Mesh, sharp, stl::Soup};

    /// A cup of radius 10 and 8, 40 high with a floor of 2, its walls one row of long strips.
    fn cup() -> Mesh {
        let at = |k: usize, r: f64, z: f64| {
            let t = std::f64::consts::TAU * (k % 48) as f64 / 48.0;
            [r * t.cos(), r * t.sin(), z]
        };
        let profile = [(0.0, 0.0), (10.0, 0.0), (10.0, 40.0), (8.0, 40.0), (8.0, 2.0), (0.0, 2.0)];
        let mut soup = Soup::default();
        for k in 0..48 {
            for w in profile.windows(2) {
                let [(r, z), (s, y)] = [w[0], w[1]];
                let (a, b, c, d) = (at(k, r, z), at(k + 1, r, z), at(k + 1, s, y), at(k, s, y));
                soup.triangles.extend([[a, b, c], [a, c, d]].into_iter().filter(|t| t[0] != t[1] && t[1] != t[2] && t[2] != t[0]));
            }
        }
        Mesh::weld(&soup, 1e-9)
    }

    /// A square cap 18 wide at its foot whose walls lean in 0.294 for 1, with a dish of 30 across its
    /// whole top, hollowed from below to a wall of 1.5.
    fn cap() -> Mesh {
        const N: usize = 30;
        let lean: f64 = 0.294;
        let wall = 1.5 * (1.0 + lean * lean).sqrt();
        // The top at (i, j): where the dish of `r` is, in from walls that start at `half`.
        let top = |half: f64, r: f64, i: usize, j: usize| -> V3 {
            let (u, v) = (2.0 * i as f64 / N as f64 - 1.0, 2.0 * j as f64 / N as f64 - 1.0);
            let mut h = 36.0 - r;
            for _ in 0..40 {
                h = 36.0 - (r * r - (u * (half - lean * h)).powi(2)).sqrt();
            }
            [u * (half - lean * h), v * (half - lean * h), h]
        };
        let mut soup = Soup::default();
        let mut quad = |a: V3, b: V3, c: V3, d: V3| soup.triangles.extend([[a, b, c], [a, c, d]]);
        for (half, r, out) in [(9.0, 30.0, true), (9.0 - wall, 31.5, false)] {
            let mut put = |a: V3, b: V3, c: V3, d: V3| if out { quad(a, b, c, d) } else { quad(d, c, b, a) };
            let foot = |k: usize| half * (2.0 * k as f64 / N as f64 - 1.0);
            for i in 0..N {
                for j in 0..N {
                    put(top(half, r, i, j), top(half, r, i + 1, j), top(half, r, i + 1, j + 1), top(half, r, i, j + 1));
                }
                let (p, q) = (foot(i), foot(i + 1));
                put([p, -half, 0.0], [q, -half, 0.0], top(half, r, i + 1, 0), top(half, r, i, 0));
                put([half, p, 0.0], [half, q, 0.0], top(half, r, N, i + 1), top(half, r, N, i));
                put([q, half, 0.0], [p, half, 0.0], top(half, r, i, N), top(half, r, i + 1, N));
                put([-half, q, 0.0], [-half, p, 0.0], top(half, r, 0, i), top(half, r, 0, i + 1));
            }
        }
        // The rim, looking down.
        for k in 0..N {
            let at = |half: f64, k: usize| half * (2.0 * k as f64 / N as f64 - 1.0);
            let (o, i) = (9.0, 9.0 - wall);
            quad([at(o, k + 1), -o, 0.0], [at(o, k), -o, 0.0], [at(i, k), -i, 0.0], [at(i, k + 1), -i, 0.0]);
            quad([o, at(o, k + 1), 0.0], [o, at(o, k), 0.0], [i, at(i, k), 0.0], [i, at(i, k + 1), 0.0]);
            quad([at(o, k), o, 0.0], [at(o, k + 1), o, 0.0], [at(i, k + 1), i, 0.0], [at(i, k), i, 0.0]);
            quad([-o, at(o, k), 0.0], [-o, at(o, k + 1), 0.0], [-i, at(i, k + 1), 0.0], [-i, at(i, k), 0.0]);
        }
        Mesh::weld(&soup, 1e-9)
    }

    /// Its walls are no loft from one side of a wall to the other, its ceiling is the larger cylinder,
    /// and the dish is cut before the hollow (issue #617).
    #[test]
    fn a_dished_cap_is_hollowed_after_its_dish() {
        let mesh = cap();
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (t, off, _) = crate::assemble::search::search_tree(&mesh, 0.05, u64::MAX, crate::assemble::search::WORK, "Cap");
        assert!(off < 0.01 && t.kinds.iter().map(|k| k.1).eq(["extrude", "cut", "shell"]), "{off} {:?}", t.kinds);
    }

    #[test]
    fn a_whole_turns_mean_normal_does_not_say_which_side_is_out() {
        let mesh = cup();
        let model = faces::faces(&mesh);
        let blends = blends::blends(&mesh, &model);
        let sharp = sharp::sharp(&model, &blends, 0.05);
        let mut part = Part::new(&mesh, &model, &sharp, &blends, 0.05);
        // Rounding alone leaves it one way or the other: goldens tower-segment-ports and
        // three-way-hub lost their shell to it on strip meshes.
        for x in [1.0, -1.0] {
            for f in 0..model.faces.len() {
                if matches!(model.faces[f].surface, Some(Surface::Cylinder { .. })) {
                    part.outward[f] = [x, 0.0, 0.0];
                }
            }
            let found = shell(&part).expect("a shell");
            let Shape::Shell(s) = found.shape else { panic!() };
            assert!((s.thickness - 2.0).abs() < 1e-6 && s.rims.len() == 1, "{s:?}");
        }
    }

    #[test]
    fn a_closed_hollow_is_a_shell_with_no_opening() {
        let seen = |mesh: &Mesh| crate::recognise::tests::seen(mesh, |part| shell(part).map(|c| match c.shape { Shape::Shell(s) => (s.thickness, s.open.len(), s.outer.len()), _ => unreachable!() }));
        let found = seen(&crate::recognise::tests::closed_tube(20.0, 50.0, 2.0));
        assert!(found.is_some_and(|(t, open, outer)| (t - 2.0).abs() < 1e-3 && open == 0 && outer == 3), "{found:?}");
        // A box 60 x 40 x 20 hollow inside with walls of 2; and the same with a post in the hollow,
        // from its floor half way up, that no shell makes.
        for (post, shelled) in [(false, true), (true, false)] {
            let solid = |[i, j, k]: [usize; 3]| i == 0 || i == 4 || j == 0 || j == 4 || k == 0 || k == 3 || post && i == 2 && j == 2 && k == 1;
            let mesh = crate::mesh::tests::cells([&[0.0, 2.0, 20.0, 30.0, 58.0, 60.0], &[0.0, 2.0, 15.0, 25.0, 38.0, 40.0], &[0.0, 2.0, 10.0, 18.0, 20.0]], &solid, &|p| p);
            assert_eq!(seen(&mesh).is_some_and(|(t, open, outer)| (t - 2.0).abs() < 1e-6 && open == 0 && outer == 6), shelled, "{post}");
        }
        // An eye on the lid of the box, 48 by 10 of its 60 by 40: more than a foot, and still a shell.
        let eye = |[i, j, k]: [usize; 3]| if k == 4 { (i == 2 || i == 3) && j == 2 } else { i == 0 || i == 4 || j == 0 || j == 4 || k == 0 || k == 3 };
        let mesh = crate::mesh::tests::cells([&[0.0, 2.0, 10.0, 30.0, 58.0, 60.0], &[0.0, 2.0, 15.0, 25.0, 38.0, 40.0], &[0.0, 2.0, 10.0, 18.0, 20.0, 30.0]], &eye, &|p| p);
        assert!(seen(&mesh).is_some_and(|(t, open, outer)| (t - 2.0).abs() < 1e-6 && open == 0 && outer == 6));
        // It joins after the shell, which would hollow it too.
        let (tree, off, _) = crate::assemble::search::search_tree(&mesh, 0.05, u64::MAX, crate::assemble::search::WORK, "Box");
        let ops: Vec<_> = tree.program.features.iter().map(|f| &f.op).collect();
        assert!(off <= 1e-3 && matches!(ops[..], [crate::program::Op::Extrude { .. }, crate::program::Op::Shell(_), crate::program::Op::Extrude { .. }]), "{off} {ops:?}");
        // The tree is the block and the shell, with one wall thickness.
        let (tree, off, _) = crate::assemble::search::search_tree(&crate::recognise::tests::closed_tube(20.0, 50.0, 2.0), 0.05, u64::MAX, crate::assemble::search::WORK, "Tube");
        assert!(off <= 1e-3 && tree.gaps.is_empty() && matches!(tree.program.features.iter().map(|f| &f.op).collect::<Vec<_>>().as_slice(), [_, crate::program::Op::Shell(s)] if s.faces.is_empty()), "{off} {:?}", tree.program.features);
    }

    #[test]
    fn a_tray_on_feet_is_a_shell() {
        // A tray 60 x 40 x 20 with walls and a floor of 2, on two feet of 6 x 6. As wide as the tray,
        // one foot is no foot: what the tray is hollowed out of is then another shape.
        for (foot, tray) in [(1, true), (3, false)] {
            let solid = |[i, j, k]: [usize; 3]| match k {
                0 => (1..=foot).contains(&i) && (1..=3).contains(&j) && (foot == 3 || j != 2),
                1 => true,
                _ => i == 0 || i == 4 || j == 0 || j == 4,
            };
            let mesh = crate::mesh::tests::cells([&[0.0, 2.0, 8.0, 50.0, 58.0, 60.0], &[0.0, 2.0, 8.0, 32.0, 38.0, 40.0], &[-3.0, 0.0, 2.0, 20.0]], &solid, &|p| p);
            let found = crate::recognise::tests::seen(&mesh, |part| shell(part).map(|c| match c.shape { Shape::Shell(s) => (s.thickness, s.outer.len()), _ => unreachable!() }));
            assert_eq!(found.is_some_and(|(t, outer)| (t - 2.0).abs() < 1e-6 && outer == 5), tray, "{found:?}");
        }
    }
}
