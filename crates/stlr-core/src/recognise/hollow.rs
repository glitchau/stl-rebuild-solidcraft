//! A turned tube or cup with tube branches, read as a person draws it (decision 9-p17.2): the base
//! turned solid, the branches joined solid, then the cavity turned out of them all and each
//! branch's bore cut into it. Turned with its cavity, the base's hollow is blocked by the
//! branches; and a shell makes it only where every wall is as thick, with no cone or floor of its
//! own inside.

use crate::geom::{self, V3};
use crate::profile::{Loop, Seg};
use crate::program::Plane;
use crate::surface::Surface;

use super::revolve::{RevolveShape, seg_distance};
use super::{Candidate, Kind, Part, Prism, Shape};

/// A branch leaves the base at more than about 25 degrees to its axis.
const BRANCH_COS: f64 = 0.9;

/// The profile's corners are fitted: a few microns apart.
const EPS: f64 = 1e-3;

/// A whole turn's half profile (radius, height), split into the solid's and the cavity's.
struct Split {
    solid: Vec<Seg>,
    cavity: Vec<Seg>,
    /// The thinnest and the thickest wall, from the middle of each of the cavity's lines out.
    wall: [f64; 2],
}

/// The profile `lp`'s chain on the axis's side and its outer one, each closed to the axis: the
/// cavity's and the solid's. The chains part at the flat ends of a tube; in a cup, at the flat rim
/// and where the floor meets the axis. `None` where it has no such ends. `solid(q)` says whether the
/// part has material somewhere round the axis at `q`.
/// `chamfered(s)` says whether a chamfer feature makes the line `s`.
fn split(lp: &Loop, solid: &dyn Fn([f64; 2]) -> bool, chamfered: &dyn Fn(&Seg) -> bool) -> Option<Split> {
    let n = lp.segs.len();
    let line = |i: usize| if let Seg::Line { a, b } = &lp.segs[i] { Some((*a, *b)) } else { None };
    let level = |h: f64| (0..n).find(|&i| line(i).is_some_and(|(a, b)| (a[1] - h).abs() <= EPS && (b[1] - h).abs() <= EPS && a[0].min(b[0]) > EPS));
    let (lo, hi) = lp.segs.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), s| (l.min(s.start()[1]), h.max(s.start()[1])));
    let floor = (0..n).find(|&i| line(i).is_some_and(|(a, b)| a[0].abs() <= EPS && b[0].abs() <= EPS));
    let run = |from: usize, to: usize| -> Vec<Seg> { (1..n).map(|k| (from + k) % n).take_while(|&i| i != to).map(|i| lp.segs[i].clone()).collect() };
    let (rim, other) = match floor {
        None => (level(lo)?, level(hi)?),
        Some(f) => (level(hi).or_else(|| level(lo))?, f),
    };
    let (one, two) = (run(rim, other), run(other, rim));
    // The inner chain: nearer the axis on the whole; in a cup, the one that meets the axis nearer
    // the rim's height.
    let first = match floor {
        None => {
            let mean = |c: &[Seg]| c.iter().map(|s| s.start()[0] + s.end()[0]).sum::<f64>() / c.len().max(1) as f64;
            mean(&one) < mean(&two)
        }
        Some(_) => {
            let at = lp.segs[rim].start()[1];
            (one.last()?.end()[1] - at).abs() < (two.first()?.start()[1] - at).abs()
        }
    };
    let (mut inner, mut outer) = if first { (one, two) } else { (two, one) };
    let wall = inner.iter().fold([f64::INFINITY, 0.0], |[l, h]: [f64; 2], s| {
        let m = [0.5 * (s.start()[0] + s.end()[0]), 0.5 * (s.start()[1] + s.end()[1])];
        let d = outer.iter().map(|o| seg_distance(o, m)).fold(f64::INFINITY, f64::min);
        [l.min(d), h.max(d)]
    });
    if floor.is_none() {
        for _ in 0..2 {
            floored(&mut inner, solid);
            inner = Loop { segs: inner }.reversed().segs;
        }
    }
    for chain in [&mut inner, &mut outer] {
        for _ in 0..2 {
            sharp_end(chain, chamfered);
            *chain = Loop { segs: std::mem::take(chain) }.reversed().segs;
        }
    }
    let closed = |mut c: Vec<Seg>| -> Option<Vec<Seg>> {
        let (s, e) = (c.first()?.start(), c.last()?.end());
        for (a, b) in [(e, [0.0, e[1]]), ([0.0, e[1]], [0.0, s[1]]), ([0.0, s[1]], s)] {
            if (a[0] - b[0]).hypot(a[1] - b[1]) > EPS {
                c.push(Seg::Line { a, b });
            }
        }
        Some(c)
    };
    Some(Split { solid: closed(outer)?, cavity: closed(inner)?, wall })
}

/// Whether a face with the corners `at` makes the line `s`: they are all beside its run, and some at
/// each of its ends. Lugs flush with a rim's chamfer make one face with it, which goes on past the
/// line's end.
fn makes(s: &Seg, at: &[[f64; 2]], tol: f64) -> bool {
    let (a, b) = (s.start(), s.end());
    let [x, y] = [b[0] - a[0], b[1] - a[1]];
    let beside = |q: &[f64; 2]| ((q[0] - a[0]) * y - (q[1] - a[1]) * x).abs() / x.hypot(y).max(EPS);
    at.iter().all(|q| beside(q) <= tol) && [a, b].iter().all(|e| at.iter().any(|q| (q[0] - e[0]).hypot(q[1] - e[1]) <= tol))
}

/// Takes a rim's chamfer off the last end of the chain `c` when a chamfer feature makes it: its
/// wall runs on to the rim. A narrow rim keeps its chamfer in the turned profile, so it would be
/// made twice, the second time beside the first (decision 9-p17.16).
fn sharp_end(c: &mut Vec<Seg>, chamfered: &dyn Fn(&Seg) -> bool) {
    let [.., Seg::Line { a, b }, end] = &mut c[..] else { return };
    if (a[0] - b[0]).abs() > EPS || !matches!(end, Seg::Line { .. }) || !chamfered(end) {
        return;
    }
    let h = end.end()[1];
    if (h - b[1]) * (b[1] - a[1]) > 0.0 {
        b[1] = h;
        c.pop();
    }
}

/// Ends the cavity's chain `c` on the flat step nearest its last end, when the part has material
/// under that step nearer the axis: a hub or spokes, so the step is a floor with holes through it,
/// and the turned opening is only what those holes leave all the way round (decision 9-p17.9).
fn floored(c: &mut Vec<Seg>, solid: &dyn Fn([f64; 2]) -> bool) {
    let Some(end) = c.last().map(|s| s.end()[1]) else { return };
    let step = |s: &Seg| match s {
        Seg::Line { a, b } if (a[1] - b[1]).abs() <= EPS && b[0] < a[0] && (b[1] - end).abs() > EPS => Some(*b),
        _ => None,
    };
    let Some((i, [r, h])) = c.iter().enumerate().rev().find_map(|(i, s)| Some((i, step(s)?))) else { return };
    if (1..24).any(|k| solid([r * f64::from(k) / 24.0, h + 0.1 * (end - h)])) {
        c.truncate(i + 1);
        // To the axis in one line.
        if let Seg::Line { b, .. } = &mut c[i] {
            b[0] = 0.0;
        }
    }
}

/// Between the sketch plane of revolve `r` and (radius, height) about its axis.
fn to_rh(r: &RevolveShape, q: [f64; 2]) -> [f64; 2] {
    if let Plane::World { .. } = r.plane {
        let p = geom::add(geom::scale(r.x, q[0]), geom::scale(r.y, q[1]));
        let w = geom::sub(p, r.origin);
        [geom::dot(w, r.radial), geom::dot(w, r.dir)]
    } else {
        q
    }
}

fn from_rh(r: &RevolveShape, q: [f64; 2]) -> [f64; 2] {
    if let Plane::World { .. } = r.plane {
        let p = geom::add(r.origin, geom::add(geom::scale(r.radial, q[0]), geom::scale(r.dir, q[1])));
        [geom::dot(p, r.x), geom::dot(p, r.y)]
    } else {
        q
    }
}

/// The bore of the solid round branch `c`, where it opens into the
/// cavity: `in_cavity(p)` says whether a point is inside it. The edge between them is often rounded, so
/// the bore's own wall can end short of the cavity's.
fn bore_of(part: &Part, c: &Candidate, base: V3, in_cavity: &dyn Fn(V3) -> bool) -> Option<Candidate> {
    let Shape::Prism(p) = &c.shape else { return None };
    let (centre, radius) = p.outer.circle()?;
    let n = p.frame.normal;
    if c.kind != Kind::Prism || !p.adds || !p.islands.is_empty() || p.taper != 0.0 || p.draft.is_some() || geom::dot(n, base).abs() >= BRANCH_COS {
        return None;
    }
    let tol = part.tol.max(1e-3);
    let axis = p.frame.to3(centre, 0.0);
    // The branch's walls inside it about its own axis, and how far along they run.
    let mut bore: Option<(f64, Vec<u32>, f64, f64)> = None;
    for f in (0..part.model.faces.len() as u32).filter(|&f| part.sharp.kept(f)) {
        let Some(Surface::Cylinder { origin, axis: d, radius: r }) = part.surface(f) else { continue };
        let w = geom::sub(*origin, axis);
        let apart = geom::norm(geom::sub(w, geom::scale(n, geom::dot(w, n))));
        if geom::dot(*d, n).abs() < 1.0 - 1e-6 || apart > tol || *r > radius - 2.0 * tol {
            continue;
        }
        let (lo, hi) = part.verts[f as usize].iter().map(|q| p.frame.level(*q)).fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| (l.min(v), h.max(v)));
        match &mut bore {
            Some((r0, faces, l, h)) if (*r0 - r).abs() <= tol => {
                faces.push(f);
                (*l, *h) = (l.min(lo), h.max(hi));
            }
            // The widest straight bore: a narrower one is a lug's face or a step of its own.
            Some((r0, ..)) if *r0 > *r => {}
            _ => bore = Some((*r, vec![f], lo, hi)),
        }
    }
    let (r, faces, lo, hi) = bore?;
    // The end it is open at, and the one in the cavity.
    let to = p.to?;
    let (end, mouth, foot) = if in_cavity(p.frame.to3(centre, lo)) { (p.sketch.max(to), hi, lo) } else { (p.sketch.min(to), lo, hi) };
    if !in_cavity(p.frame.to3(centre, foot)) || in_cavity(p.frame.to3(centre, end)) || (end - mouth).abs() > radius - r + tol {
        return None;
    }
    // Cut on until the whole of its round is in the cavity: short of that it would leave a lip. To a
    // whole or half millimetre, so that equal branches, read a hair apart, have equal bores.
    let way = (foot - end).signum();
    let first = (2.0 * (foot - end).abs() - 0.1).ceil();
    let round = |level: f64| {
        (0..32).map(move |k| {
            let (s, c) = (f64::from(k) * std::f64::consts::TAU / 32.0).sin_cos();
            p.frame.to3([centre[0] + (r - tol) * c, centre[1] + (r - tol) * s], level)
        })
    };
    let to = (0..60).map(|k| end + 0.5 * way * (first + f64::from(k))).find(|&l| round(l).all(in_cavity)).filter(|&l| !round(l).any(|q| part.mesh.contains(q)))?;
    Some(Candidate {
        kind: Kind::Hollow,
        shape: Shape::Prism(Prism { outer: Loop { segs: vec![Seg::Circle { c: centre, r }] }, islands: Vec::new(), sketch: end, to: Some(to), towards: (to - end).signum(), adds: false, face_point: None, ..p.clone() }),
        faces,
        walls: Vec::new(),
        needs: branch_walls(c),
        short: Vec::new(),
        confidence: 0.9,
    })
}

/// The branch `c` started deep enough that its foot is wholly inside the solid base, when `inside(p)`
/// says it isn't yet. Read to where its wall ends, at the round it meets the base with, the lowest
/// part of its foot stands out of the base as a flat, and the round stops there (decision
/// 9-p17.17). The cavity takes away what reaches into it.
fn rooted(c: &Candidate, tol: f64, inside: &dyn Fn(V3) -> bool) -> Option<Candidate> {
    let Shape::Prism(p) = &c.shape else { return None };
    let ([x, y], radius) = p.outer.circle()?;
    let to = p.to?;
    let round = |level: f64| {
        (0..32).all(|k| {
            let (s, c) = (f64::from(k) * std::f64::consts::TAU / 32.0).sin_cos();
            inside(p.frame.to3([x + (radius + tol) * c, y + (radius + tol) * s], level))
        })
    };
    // The foot is the end whose middle is in the base.
    let middle = |level: f64| inside(p.frame.to3([x, y], level));
    let (foot, end) = match (middle(p.sketch), middle(to)) {
        (true, false) => (p.sketch, to),
        (false, true) => (to, p.sketch),
        _ => return None,
    };
    if round(foot) {
        return None;
    }
    // To a whole or half millimetre, so that equal branches stay equal.
    let first = (2.0 * (foot - end).abs()).ceil();
    let deep = (0..60).map(|k| end + 0.5 * (foot - end).signum() * (first + f64::from(k))).find(|&l| round(l))?;
    let (sketch, to) = if foot == p.sketch { (deep, to) } else { (p.sketch, deep) };
    Some(Candidate { shape: Shape::Prism(Prism { sketch, to: Some(to), face_point: None, ..p.clone() }), ..c.clone() })
}

/// The walls of the branch `c`: its bore names them as what it needs.
pub fn branch_walls(c: &Candidate) -> Vec<u32> {
    c.walls.iter().map(|w| w.face).collect()
}

/// The hollow reading of the first turned base that has one: its solid, its cavity, and the bores
/// of the branches that open into it, then the branches that need a deeper foot. None without such a
/// branch.
pub fn hollowed(part: &Part, all: &[Candidate]) -> Vec<Candidate> {
    let tol = part.tol.max(1e-3);
    for base in all.iter().filter(|c| c.kind == Kind::Revolve) {
        let Shape::Revolve(r) = &base.shape else { continue };
        if r.branch || !r.adds || r.angle.is_some() {
            continue;
        }
        let Some(lp) = r.loops.iter().max_by(|a, b| a.area().total_cmp(&b.area())) else { continue };
        let side = geom::cross(r.dir, r.radial);
        let solid = |q: [f64; 2]| {
            (0..72).any(|k| {
                let (s, c) = (f64::from(k) * std::f64::consts::TAU / 72.0).sin_cos();
                let out = geom::add(geom::scale(r.radial, c), geom::scale(side, s));
                part.mesh.contains(geom::add(r.origin, geom::add(geom::scale(out, q[0]), geom::scale(r.dir, q[1]))))
            })
        };
        let rh = |p: V3| {
            let w = geom::sub(p, r.origin);
            let h = geom::dot(w, r.dir);
            [geom::norm(geom::sub(w, geom::scale(r.dir, h))), h]
        };
        let on_all = |s: &Seg, f: u32| makes(s, &part.verts[f as usize].iter().map(|p| rh(*p)).collect::<Vec<_>>(), 2.0 * tol);
        let chamfer = |f: u32| part.sharp.blend_of[f as usize].is_some_and(|b| matches!(part.blends.blends[b].kind, crate::blends::BlendKind::Chamfer { .. }));
        let chamfered = |s: &Seg| (0..part.model.faces.len() as u32).any(|f| chamfer(f) && on_all(s, f));
        let Some(split) = split(&super::revolve::mapped(lp, &|q| to_rh(r, q)), &solid, &chamfered) else { continue };
        // A shell makes a wall as thick everywhere, in one feature.
        if split.wall[1] - split.wall[0] <= 2.0 * tol {
            continue;
        }
        let hollow = Loop { segs: split.cavity.clone() };
        let on = |segs: &[Seg], p: V3| segs.iter().any(|s| seg_distance(s, rh(p)) <= 2.0 * tol);
        // One for each branch: two proposals can be the same branch.
        let mut bores: Vec<Candidate> = Vec::new();
        let solid = Loop { segs: split.solid.clone() };
        let mut branches: Vec<Candidate> = Vec::new();
        for (c, b) in all.iter().filter_map(|c| Some((c, bore_of(part, c, r.dir, &|p| hollow.contains(rh(p)))?))) {
            if !bores.iter().any(|x| x.faces == b.faces) {
                bores.push(b);
                branches.extend(rooted(c, tol, &|p| solid.contains(rh(p))));
            }
        }
        if bores.is_empty() {
            continue;
        }
        let made = |segs: Vec<Seg>, adds: bool, faces: Vec<u32>| Candidate {
            kind: Kind::Hollow,
            shape: Shape::Revolve(RevolveShape { loops: vec![super::revolve::mapped(&Loop { segs }, &|q| from_rh(r, q))], adds, ..r.clone() }),
            faces,
            ..base.clone()
        };
        // Every face that lies on the outside or in the cavity, also one the turned base left out
        // because grooves, holes or branches take much of its turn.
        let lies = |segs: &[Seg], f: u32| {
            let middle = |t: &u32| part.mesh.corners(*t as usize).map(|c| geom::scale(geom::add(geom::add(c[0], c[1]), c[2]), 1.0 / 3.0));
            part.verts[f as usize].iter().all(|p| on(segs, *p)) && part.model.faces[f as usize].triangles.iter().filter_map(middle).all(|p| on(segs, p))
        };
        let (mut outside, mut inside) = (Vec::new(), Vec::new());
        for f in (0..part.model.faces.len() as u32).filter(|&f| part.sharp.kept(f)) {
            if lies(&split.solid, f) {
                outside.push(f);
            } else if lies(&split.cavity, f) {
                inside.push(f);
            }
        }
        return [made(split.solid, true, outside), made(split.cavity, false, inside)].into_iter().chain(bores).chain(branches).collect();
    }
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(pts: &[[f64; 2]]) -> Loop {
        Loop { segs: (0..pts.len()).map(|i| Seg::Line { a: pts[i], b: pts[(i + 1) % pts.len()] }).collect() }
    }

    fn area(segs: &[Seg]) -> f64 {
        Loop { segs: segs.to_vec() }.area()
    }

    #[test]
    fn a_tubes_profile_is_a_solid_less_its_cavity() {
        // A tube with a cone inside, either way round.
        let pts = [[20.0, 0.0], [30.0, 0.0], [30.0, 100.0], [28.0, 100.0], [28.0, 10.0]];
        for lp in [profile(&pts), profile(&pts).reversed()] {
            let s = split(&lp, &|_| false, &|_| false).expect("a tube");
            assert!((area(&s.solid) - 3000.0).abs() < 1e-6 && s.solid.len() == 4, "{:?}", s.solid);
            assert!((area(&s.cavity) - (24.0 * 10.0 + 28.0 * 90.0)).abs() < 1e-6 && s.cavity.len() == 5, "{:?}", s.cavity);
            assert!((s.wall[0] - 2.0).abs() < 1e-6 && s.wall[1] > 5.0, "{:?}", s.wall);
        }
    }

    #[test]
    fn a_rims_chamfer_with_its_own_feature_is_not_turned_too() {
        // A rim too narrow for its chamfer to be taken out of the profile, at the top end only.
        let lp = profile(&[[8.0, 0.0], [10.0, 0.0], [10.0, 40.0], [9.8, 40.0], [8.0, 38.2]]);
        let slope = |s: &Seg| (s.start()[0] - s.end()[0]).abs() > 1.0 && (s.start()[1] - s.end()[1]).abs() > 1.0;
        for lp in [lp.clone(), lp.reversed()] {
            let turned = split(&lp, &|_| false, &|_| false).expect("a tube");
            assert!((area(&turned.cavity) - (320.0 + 0.5 * 1.8 * 1.8)).abs() < 1e-9);
            let sharp = split(&lp, &|_| false, &slope).expect("a tube");
            assert!((area(&sharp.cavity) - 320.0).abs() < 1e-9, "{:?}", sharp.cavity);
            assert!((area(&sharp.solid) - 400.0).abs() < 1e-9);
        }
    }

    #[test]
    fn a_chamfer_with_lugs_flush_with_it_makes_its_line() {
        let rim = Seg::Line { a: [55.3, 134.8], b: [57.0, 136.5] };
        assert!(makes(&rim, &[[55.3, 134.8], [57.0, 136.5]], 0.1));
        // The lugs' tops go on down its cone.
        assert!(makes(&rim, &[[50.85, 130.35], [55.3, 134.8], [57.0, 136.5]], 0.1));
        // Another cone, and a face that is on its run but not on it.
        assert!(!makes(&rim, &[[55.3, 134.8], [57.0, 135.5]], 0.1));
        assert!(!makes(&rim, &[[50.85, 130.35], [55.3, 134.8]], 0.1));
    }

    #[test]
    fn a_cups_cavity_ends_at_its_floor() {
        for (floor, rim) in [(0.0, 50.0), (50.0, 0.0)] {
            let inside = if rim > floor { 3.0 } else { 47.0 };
            let pts = [[0.0, floor], [30.0, floor], [30.0, rim], [28.0, rim], [28.0, inside], [0.0, inside]];
            for lp in [profile(&pts), profile(&pts).reversed()] {
                let s = split(&lp, &|_| false, &|_| false).expect("a cup");
                assert!((area(&s.solid) - 1500.0).abs() < 1e-6 && s.solid.len() == 4, "{:?}", s.solid);
                assert!((area(&s.cavity) - 28.0 * 47.0).abs() < 1e-6 && s.cavity.len() == 4, "{:?}", s.cavity);
            }
        }
        // A solid shaft has no rim.
        assert!(split(&profile(&[[0.0, 0.0], [10.0, 0.0], [10.0, 40.0], [0.0, 40.0]]), &|_| false, &|_| false).is_none());
    }

    #[test]
    fn a_step_with_a_hub_under_it_is_the_cavitys_floor() {
        // A tube with a step 4 high round its foot, open to radius 20 all the way round.
        let pts = [[20.0, 0.0], [30.0, 0.0], [30.0, 50.0], [28.0, 50.0], [28.0, 4.0], [20.0, 4.0]];
        let upside_down = pts.map(|p| [p[0], 50.0 - p[1]]);
        for (pts, from) in [(pts, 0.0), (upside_down, 50.0)] {
            // A hub of radius 6 as high as the step.
            let hub = |q: [f64; 2]| q[0] < 6.0 && (q[1] - from).abs() < 4.0;
            for lp in [profile(&pts), profile(&pts).reversed()] {
                let with = split(&lp, &hub, &|_| false).expect("a tube");
                assert!((area(&with.cavity) - 28.0 * 46.0).abs() < 1e-6 && with.cavity.len() == 4, "{:?}", with.cavity);
                let without = split(&lp, &|_| false, &|_| false).expect("a tube");
                assert!((area(&without.cavity) - 28.0 * 46.0 - 80.0).abs() < 1e-6, "{:?}", without.cavity);
            }
        }
    }

    #[test]
    fn a_branch_is_rooted_inside_its_solid_base() {
        // A branch of radius 5 at 45 degrees out of a rod of radius 20, 100 long: its whole foot is
        // in the rod up to 13 or so along its axis.
        let frame = super::super::Frame::along(geom::unit([1.0, 0.0, 1.0]).expect("a direction"));
        let inside = |p: V3| p[0].hypot(p[1]) <= 20.0 && p[2].abs() <= 50.0;
        let branch = |sketch: f64, to: f64| Candidate {
            kind: Kind::Prism,
            shape: Shape::Prism(Prism { frame, outer: Loop { segs: vec![Seg::Circle { c: [0.0, 0.0], r: 5.0 }] }, islands: Vec::new(), sketch, to: Some(to), towards: (to - sketch).signum(), adds: true, face_point: None, taper: 0.0, draft: None }),
            faces: vec![0],
            walls: Vec::new(),
            needs: Vec::new(),
            short: Vec::new(),
            confidence: 1.0,
        };
        let ends = |c: Option<Candidate>| c.and_then(|c| if let Shape::Prism(p) = c.shape { Some((p.sketch, p.to?)) } else { None });
        // The foot at 26 stands out of the rod on one side; it goes back to where all of it is in.
        let (foot, end) = ends(rooted(&branch(26.0, 60.0), 0.05, &inside)).expect("a deeper foot");
        assert_eq!(end, 60.0);
        assert!((21.5..=23.5).contains(&foot), "{foot}");
        // The same drawn from its other end.
        assert_eq!(ends(rooted(&branch(60.0, 26.0), 0.05, &inside)), Some((60.0, foot)));
        assert!(rooted(&branch(10.0, 60.0), 0.05, &inside).is_none(), "deep enough already");
    }
}
