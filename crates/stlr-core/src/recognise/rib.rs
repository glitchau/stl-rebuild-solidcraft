//! Ribs against a round post (issue #235, part 11): a flat web between two parallel sides whose
//! inner end lies on a cylinder standing across it. Along the rib's thickness that cylinder is no
//! wall, so `extrude` can't trace it; here it is the straight line the side meets it in, and the
//! outline goes on from there into the post.

use crate::faces::EdgeKind;
use crate::geom::{self, V3};
use crate::profile::{Loop, P2, Seg};
use crate::surface::Surface;

use super::trace::{Run, Trace, trace_loop};
use super::{Candidate, Frame, Kind, Part, Prism, Shape, WALL_SIN, WallSpan};

/// The ribs whose thickness is along `d`.
pub fn ribs(part: &Part, d: V3) -> Vec<Candidate> {
    let frame = Frame::along(d);
    (0..part.model.faces.len() as u32).filter(|&c| part.sharp.kept(c) && part.cap_side(c, frame.normal) == Some(1.0)).filter_map(|c| rib(part, &frame, c)).collect()
}

/// The way in 2D of cylinder `f`'s axis, when it lies across `frame`'s normal.
fn across(part: &Part, frame: &Frame, f: u32) -> Option<P2> {
    match part.surface(f)? {
        Surface::Cylinder { axis, .. } if geom::dot(*axis, frame.normal).abs() <= WALL_SIN => {
            let t = frame.to2(*axis);
            let l = t[0].hypot(t[1]);
            Some([t[0] / l, t[1] / l])
        }
        _ => None,
    }
}

/// The rib whose upper side is `c`.
fn rib(part: &Part, frame: &Frame, c: u32) -> Option<Candidate> {
    let e = frame.normal;
    let tol = part.tol.max(1e-3);
    let [outer] = part.sharp.loops.get(c as usize)?.as_slice() else { return None };
    let mut runs = Vec::new();
    let (mut own, mut met, mut posts) = (Vec::new(), Vec::new(), Vec::new());
    // Whether it stands on nothing but its post, and every edge lies along the post or straight
    // out from it: a lug, which is drawn on the post's round and goes with it (decision 131-p4k.1).
    let mut lug = true;
    for x in &outer.edges {
        if x.other == u32::MAX || !part.sharp.kept(x.other) {
            return None;
        }
        let points: Vec<P2> = x.points.iter().map(|p| frame.to2(*p)).collect();
        let post = if x.kind == EdgeKind::Concave { across(part, frame, x.other) } else { None };
        let trace = match post {
            Some(t) => {
                let line = Trace::Line { p: *points.first()?, t };
                if points.iter().any(|q| line.distance(*q) > tol) {
                    return None;
                }
                posts.push(line);
                line
            }
            None if part.is_wall(x.other, e) => Trace::of(part.surface(x.other)?, frame)?,
            None => return None,
        };
        lug &= x.kind != EdgeKind::Concave || post.is_some();
        let list = if x.kind == EdgeKind::Concave { &mut met } else { &mut own };
        if !list.contains(&x.other) {
            list.push(x.other);
        }
        runs.push(Run { trace, points, own: !x.restored, push: 0.0 });
    }
    if posts.is_empty() || own.is_empty() || own.iter().any(|w| met.contains(w)) {
        return None;
    }
    let squared = |r: &Run| match (r.trace, posts[0]) {
        (Trace::Line { t, .. }, Trace::Line { t: up, .. }) => {
            let (along, out) = ((t[0] * up[0] + t[1] * up[1]).abs(), (t[0] * up[1] - t[1] * up[0]).abs());
            along.min(out) <= WALL_SIN * t[0].hypot(t[1])
        }
        _ => false,
    };
    if lug && runs.iter().all(squared) {
        return None;
    }
    // The other side: it faces the other way and meets the same faces, or others on the same
    // surfaces, in a corner too: a side that runs on into the post's round has material beside the
    // post that isn't there. Where the rib is as high as the post is round, its top is two scraps, one a side.
    let hi = part.level(c, e);
    let twin = |g: u32| {
        let beside = part.sharp.neighbours(g);
        own.iter().all(|w| beside.iter().any(|(o, _)| part.one_surface(*o, *w)))
            && met.iter().all(|w| beside.iter().any(|(o, k)| *k == EdgeKind::Concave && part.one_surface(*o, *w)))
    };
    let other = (0..part.model.faces.len() as u32)
        .filter(|&g| part.sharp.kept(g) && part.cap_side(g, e) == Some(-1.0) && part.level(g, e) < hi - part.same_level() && twin(g))
        .max_by(|a, b| part.level(*a, e).total_cmp(&part.level(*b, e)))?;
    let lo = part.level(other, e);
    let mut outline = trace_loop(&runs, tol, (0.25 * part.size).max(10.0 * part.tol))?;
    for post in &posts {
        let wall = |p: V3, d: V3| super::hole::first_crossing(part, p, d, 0.0, 10.0 * part.tol);
        outline = into_post(frame, &outline, post, 0.5 * (lo + hi), tol, &wall)?;
    }
    // The rib's edges from both sides.
    for (o, k) in part.sharp.neighbours(other) {
        if k == EdgeKind::Convex && !own.contains(&o) && own.iter().any(|w| part.one_surface(*w, o)) {
            own.push(o);
        }
    }
    let walls = own
        .iter()
        .map(|&w| {
            let (a, b) = part.sharp_span(w, e);
            WallSpan { face: w, dir: e, lo: a.max(lo), hi: b.min(hi) }
        })
        .filter(|x| x.hi > x.lo)
        .collect();
    Some(Candidate {
        kind: Kind::Boss,
        shape: Shape::Prism(Prism { frame: *frame, outer: outline, islands: Vec::new(), sketch: lo, to: Some(hi), towards: 1.0, adds: true, face_point: None, taper: 0.0, draft: None }),
        faces: vec![c, other],
        walls,
        needs: met,
        short: Vec::new(),
        confidence: 0.8,
    })
}

/// `lp` with its line on `post` moved to the middle of the post's material, straight in from both
/// ends: a solid post's axis, or the middle of a tube's wall. `wall(p, d)`: how far the material
/// goes on from `p` along `d`; the thinnest of three places counts (a blind hole down the post).
/// `None` where `lp` has no such line, or the material has no end.
fn into_post(frame: &Frame, lp: &Loop, post: &Trace, middle: f64, tol: f64, wall: &dyn Fn(V3, V3) -> Option<f64>) -> Option<Loop> {
    let i = lp.segs.iter().position(|s| matches!(s, Seg::Line { a, b } if post.distance(*a) <= tol && post.distance(*b) <= tol))?;
    let (a, b) = (lp.segs[i].start(), lp.segs[i].end());
    let l = (b[0] - a[0]).hypot(b[1] - a[1]);
    // Out of the outline: to the right of a counter-clockwise one's line.
    let side = if lp.signed_area() > 0.0 { 1.0 } else { -1.0 };
    let out = [side * (b[1] - a[1]) / l, -side * (b[0] - a[0]) / l];
    let way = geom::sub(frame.to3(out, 0.0), frame.to3([0.0, 0.0], 0.0));
    let mut thick = f64::INFINITY;
    for t in [0.1, 0.5, 0.9] {
        let q = [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])];
        thick = thick.min(wall(frame.to3(q, middle), way)?);
    }
    let moved = |p: P2| [p[0] + 0.5 * thick * out[0], p[1] + 0.5 * thick * out[1]];
    let (a2, b2) = (moved(a), moved(b));
    let mut segs = lp.segs.clone();
    segs.splice(i..=i, [Seg::Line { a, b: a2 }, Seg::Line { a: a2, b: b2 }, Seg::Line { a: b2, b }]);
    // A side that runs straight on into the post is one line.
    let mut out: Vec<Seg> = Vec::new();
    for s in segs {
        if let (Some(Seg::Line { a: p, b: q }), Seg::Line { b: r, .. }) = (out.last_mut(), &s)
            && straight(*p, *q, *r)
        {
            *q = *r;
            continue;
        }
        out.push(s);
    }
    if out.len() > 3
        && let (Some(Seg::Line { a: p, b: q }), Some(Seg::Line { b: r, .. })) = (out.last().cloned(), out.first().cloned())
        && straight(p, q, r)
    {
        out.pop();
        out[0] = Seg::Line { a: p, b: r };
    }
    Some(Loop { segs: out })
}

/// Whether `p`, `q`, `r` lie on one line in that order.
fn straight(p: P2, q: P2, r: P2) -> bool {
    let (u, v) = ([q[0] - p[0], q[1] - p[1]], [r[0] - q[0], r[1] - q[1]]);
    (u[0] * v[1] - u[1] * v[0]).abs() <= 1e-6 * u[0].hypot(u[1]) * v[0].hypot(v[1]) && u[0] * v[0] + u[1] * v[1] > 0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A disc 60 across and 6 thick with a post 24 across up to z 36, and three ribs 2 thick
    /// from the disc at 26 from the axis up to the post at z 28. `bore`: the radius of a hole
    /// through it all, 0 for none.
    fn ribbed(bore: f64) -> crate::mesh::Mesh {
        const N: usize = 36;
        let third = std::f64::consts::TAU / 3.0;
        // Column 0 of each third is the rib, its sides 1 from the middle at every radius.
        let at = |j: usize, r: f64, z: f64| -> V3 {
            let (q, k) = ((j / 12) as f64, j % 12);
            let half = if r > 11.0 { (1.0 / r).asin() } else { (1.0f64 / 12.0).asin() };
            let a = q * third + if k == 0 { -half } else { half + (third - 2.0 * half) * (k - 1) as f64 / 11.0 };
            [r * a.cos(), r * a.sin(), z]
        };
        let mut soup = crate::stl::Soup::default();
        for j in 0..N {
            let mut quad = |p: [f64; 2], q: [f64; 2]| {
                let (a, b, c, d) = (at(j % N, p[0], p[1]), at((j + 1) % N, p[0], p[1]), at((j + 1) % N, q[0], q[1]), at(j % N, q[0], q[1]));
                if p[0] > 0.0 {
                    soup.triangles.push([a, b, c]);
                }
                if q[0] > 0.0 {
                    soup.triangles.push([a, c, d]);
                }
            };
            quad([bore, 0.0], [30.0, 0.0]);
            quad([30.0, 0.0], [30.0, 6.0]);
            quad([30.0, 6.0], [26.0, 6.0]);
            if j % 12 == 0 {
                quad([26.0, 6.0], [12.0, 28.0]);
            } else {
                quad([26.0, 6.0], [12.0, 6.0]);
                quad([12.0, 6.0], [12.0, 28.0]);
            }
            quad([12.0, 28.0], [12.0, 36.0]);
            quad([12.0, 36.0], [bore, 36.0]);
            if bore > 0.0 {
                quad([bore, 36.0], [bore, 0.0]);
            }
            if j % 12 == 0 {
                let side = |j: usize| [at(j, 12.0, 6.0), at(j, 26.0, 6.0), at(j, 12.0, 28.0)];
                let [a, b, c] = side(j + 1);
                soup.triangles.extend([side(j), [a, c, b]]);
            }
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    /// A post 24 across and 36 high with three lugs 2 thick on its side, from z 10 up to z 16 and
    /// out to 14 from the axis, their tops at z `slant` higher against the post.
    fn lugged(slant: f64) -> crate::mesh::Mesh {
        const N: usize = 36;
        let third = std::f64::consts::TAU / 3.0;
        let at = |j: usize, r: f64, z: f64| -> V3 {
            let (q, k) = ((j / 12) as f64, j % 12);
            let half = if r > 11.0 { (1.0 / r).asin() } else { (1.0f64 / 12.0).asin() };
            let a = q * third + if k == 0 { -half } else { half + (third - 2.0 * half) * (k - 1) as f64 / 11.0 };
            [r * a.cos(), r * a.sin(), z]
        };
        let top = 16.0 + slant;
        let mut soup = crate::stl::Soup::default();
        for j in 0..N {
            let mut outline = vec![[0.0, 0.0], [12.0, 0.0], [12.0, 10.0]];
            if j % 12 == 0 {
                outline.extend([[14.0, 10.0], [14.0, 16.0]]);
            }
            outline.extend([[12.0, top], [12.0, 36.0], [0.0, 36.0]]);
            for w in outline.windows(2) {
                let (p, q) = (w[0], w[1]);
                let (a, b, c, d) = (at(j % N, p[0], p[1]), at((j + 1) % N, p[0], p[1]), at((j + 1) % N, q[0], q[1]), at(j % N, q[0], q[1]));
                if p[0] > 0.0 {
                    soup.triangles.push([a, b, c]);
                }
                if q[0] > 0.0 {
                    soup.triangles.push([a, c, d]);
                }
            }
            if j % 12 == 0 {
                let side = |j: usize| [at(j, 12.0, 10.0), at(j, 14.0, 10.0), at(j, 14.0, 16.0), at(j, 12.0, top)];
                let ([a, b, c, d], [e, f, g, h]) = (side(j), side(j + 1));
                soup.triangles.extend([[a, b, c], [a, c, d], [e, g, f], [e, h, g]]);
            }
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    /// A hinge's leaf: 30 long and 3 thick, its underside level with that of its knuckle 8 across.
    fn leaf() -> crate::mesh::Mesh {
        const N: usize = 48;
        let start = -std::f64::consts::FRAC_PI_2;
        // Round the knuckle from its underside to where the leaf's top meets it, then out and back.
        let turn = (0.25f64).acos() - std::f64::consts::TAU;
        let mut section: Vec<P2> = (0..=N).map(|k| start + turn * k as f64 / N as f64).map(|a| [4.0 * a.cos(), 4.0 + 4.0 * a.sin()]).collect();
        section.extend([[30.0, 3.0], [30.0, 0.0]]);
        section.reverse();
        let mut soup = crate::stl::Soup::default();
        for (i, p) in section.iter().enumerate() {
            let q = section[(i + 1) % section.len()];
            let at = |v: P2, x: f64| -> V3 { [x, v[0], v[1]] };
            let (a, b, c, d) = (at(*p, 0.0), at(q, 0.0), at(q, 50.0), at(*p, 50.0));
            soup.triangles.extend([[a, b, c], [a, c, d], [at([2.0, 1.5], 0.0), b, a], [at([2.0, 1.5], 50.0), d, c]]);
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    fn found(mesh: &crate::mesh::Mesh) -> Vec<(Prism, usize, usize)> {
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let model = crate::faces::faces_within(mesh, u64::MAX);
        let blends = crate::blends::blends(mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let part = Part::new(mesh, &model, &sharp, &blends, 0.05);
        let all = super::super::directions(&part).into_iter().flat_map(|d| ribs(&part, d));
        all.map(|c| match c.shape {
            Shape::Prism(p) => (p, c.needs.len(), c.walls.len()),
            _ => panic!("no prism"),
        })
        .collect()
    }

    #[test]
    fn a_rib_against_a_round_post_goes_on_to_its_axis() {
        let ribs = found(&ribbed(0.0));
        assert_eq!(ribs.len(), 3, "{ribs:?}");
        for (p, needs, walls) in &ribs {
            // On the disc and the post, its sloping edge its own.
            assert_eq!((*needs, *walls), (2, 1));
            assert!((p.to.unwrap_or(0.0) - p.sketch - 2.0).abs() < 1e-6, "{p:?}");
            // 22 high at the post, sloping down 14.1 out from it, and level with its top as far as
            // the axis.
            let (at, foot) = (143f64.sqrt(), 675f64.sqrt());
            assert_eq!(p.outer.segs.len(), 4, "{p:?}");
            assert!((p.outer.area() - (22.0 * at + 11.0 * (foot - at))).abs() < 0.1, "{} {p:?}", p.outer.area());
        }
    }

    #[test]
    fn a_rib_against_a_tube_ends_in_the_middle_of_its_wall() {
        let ribs = found(&ribbed(8.0));
        assert_eq!(ribs.len(), 3, "{ribs:?}");
        for (p, ..) in &ribs {
            let (at, foot) = (143f64.sqrt(), 675f64.sqrt());
            let inside = p.outer.area() - 11.0 * (foot - at);
            assert!((inside / 22.0 - 2.0).abs() < 0.1, "{inside} {p:?}");
        }
    }

    #[test]
    fn a_leaf_level_with_the_underside_of_its_knuckle_is_no_rib() {
        // Its side goes on into the knuckle's round: carried on straight, it would fill the corner
        // under the knuckle.
        let ribs = found(&leaf());
        assert!(ribs.is_empty(), "{ribs:?}");
    }

    #[test]
    fn a_lug_on_a_posts_side_is_no_rib() {
        // Golden end-cap-drain: one of the flange's twelve grips was read across, by its thickness,
        // with numbers of its own, and a wider flange swallowed it.
        assert!(found(&lugged(0.0)).is_empty(), "{:?}", found(&lugged(0.0)));
        // A gusset, its top slanting down from the post, can only be read across.
        assert_eq!(found(&lugged(3.0)).len(), 3);
    }

    #[test]
    fn the_whole_part_is_its_disc_and_post_and_one_rib_with_its_pattern() {
        let (t, off, _) = crate::assemble::search::search_tree(&ribbed(0.0), 0.05, u64::MAX, crate::assemble::search::WORK, "Foot");
        assert!(off < 0.01 && t.gaps.is_empty(), "{off} {:?}", t.gaps);
        assert!(t.kinds.iter().filter(|k| k.1 == "pattern").count() == 1 && t.kinds.len() <= 4, "{:?}", t.kinds);
    }
}
