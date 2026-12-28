//! Outlines that follow a curve (#435).
//!
//! A wall along an ellipse or a free curve is no plane and no cylinder: it is read as many small
//! pieces, and no outline can be traced from their surfaces. As for lettering, the outline is drawn
//! along the edge of the flat they meet, in the fewest lines and arcs that stay on it.

use std::collections::HashSet;

use crate::faces::EdgeKind;
use crate::geom::{self, V3};

use super::extrude::{inside_point, past};
use super::lettering::{Lettering, drawn};
use super::{Candidate, Frame, Kind, Part, Prism, Shape, WallSpan};
use crate::profile::{Loop, Seg};

/// Marks a candidate whose outline is drawn. Its arcs are no sizes of anybody's, so its sketch is one
/// group that keeps its shape (decision 435-p1.2).
pub(crate) const CONFIDENCE: f64 = 0.88;

/// How much of a wall may be amiss, in area.
const CRUMBS: f64 = 0.01;

/// The walls round one edge of a flat, and where they end.
struct Walls {
    faces: Vec<u32>,
    outline: Loop,
    /// The level of their other end.
    to: f64,
    /// The flats at that end that turn in from the walls (a floor, or the face a boss stands on).
    on: Vec<u32>,
}

/// Whether `f` can be a wall along `e`. A facet of a curved wall leans where its points are at three
/// heights, so this only leaves out what is clearly none; [`walls`] looks at the points.
fn upright(part: &Part, f: u32, e: V3) -> bool {
    const LEAN: f64 = 0.17;
    let (mut all, mut off) = (0.0, 0.0);
    for (n, a) in part.model.faces[f as usize].triangles.iter().filter_map(|&t| part.mesh.normal_area(t as usize)) {
        all += a;
        off += if geom::dot(n, e).abs() > LEAN { a } else { 0.0 };
    }
    off <= 0.05 * all
}

/// Whether every wall that [`walls`] could go round the loop `l` of the flat `c` is in `known`: then its
/// outline is no new one, and isn't drawn. A sieve has hundreds of such loops (decision 437-p4.1).
fn all_known(part: &Part, e: V3, (c, l): (u32, usize), known: &HashSet<u32>, seen: &mut HashSet<u32>) -> bool {
    seen.clear();
    let mut faces: Vec<u32> = part.model.loops[c as usize][l].edges.iter().map(|x| x.other).collect();
    while let Some(f) = faces.pop() {
        if f == u32::MAX || !seen.insert(f) {
            continue;
        }
        if !known.contains(&f) && part.sharp.kept(f) {
            return false;
        }
        faces.extend(part.model.loops[f as usize].iter().flat_map(|l| &l.edges).map(|x| x.other).filter(|&g| g != u32::MAX && !seen.contains(&g) && part.cap_side(g, e).is_none() && upright(part, g, e)));
    }
    true
}

/// The walls of the loop `l` of the flat `c`, which faces `s` along the frame's normal at level `h`.
fn walls(part: &Part, frame: &Frame, (c, s, h): (u32, f64, f64), l: usize) -> Option<Walls> {
    let e = frame.normal;
    let same = part.same_level();
    let edge = &part.model.loops.get(c as usize)?.get(l)?.edges;
    let mut faces: Vec<u32> = Vec::new();
    for x in edge {
        if x.kind != EdgeKind::Convex || x.other == u32::MAX || !upright(part, x.other, e) {
            return None;
        }
        if !faces.contains(&x.other) {
            faces.push(x.other);
        }
    }
    let points: Vec<_> = edge.iter().flat_map(|x| x.points.iter().map(|p| frame.to2(*p))).collect();
    let outline = drawn(&points, part.tol.max(1e-3))?;
    // Straight up from the outline: a wall that leans, or bulges, has points beside it.
    let on_it = |w: u32| part.verts[w as usize].iter().all(|p| outline.boundary_distance(frame.to2(*p)) <= part.tol);
    if !faces.iter().all(|w| on_it(*w)) {
        return None;
    }
    // A piece can end half way, where another goes on.
    let mut i = 0;
    while let Some(&w) = faces.get(i) {
        for g in part.model.loops[w as usize].iter().flat_map(|l| &l.edges).map(|x| x.other) {
            if g != u32::MAX && !faces.contains(&g) && part.cap_side(g, e).is_none() && upright(part, g, e) && on_it(g) {
                faces.push(g);
            }
        }
        i += 1;
    }
    let end = |w: u32| if s > 0.0 { part.span(w, e).0 } else { part.span(w, e).1 };
    let to = faces.iter().map(|w| end(*w)).fold(h, |a: f64, b| if s > 0.0 { a.min(b) } else { a.max(b) });
    // All the way round and all the way up, with no window in it and no step at its end.
    let whole = length(&outline) * (to - h).abs();
    let area: f64 = faces.iter().map(|w| part.area(*w)).sum();
    if (to - h).abs() <= same || (area - whole).abs() > CRUMBS * whole {
        return None;
    }
    let mut on: Vec<u32> = Vec::new();
    for x in faces.iter().flat_map(|w| &part.model.loops[*w as usize]).flat_map(|l| &l.edges) {
        if x.kind == EdgeKind::Concave && x.other != u32::MAX && part.cap_side(x.other, e) == Some(s) && (part.level(x.other, e) - to).abs() <= same && !on.contains(&x.other) {
            on.push(x.other);
        }
    }
    Some(Walls { outline, faces, to, on })
}

fn length(lp: &Loop) -> f64 {
    let one = |s: &Seg| match s {
        Seg::Arc { r, .. } => r * s.sweep().abs(),
        _ => super::trace::dist(s.start(), s.end()),
    };
    lp.segs.iter().map(one).sum()
}

/// The bases, bosses and cuts along `d` whose outline follows a curve and that neither `found` nor the
/// lettering has.
pub fn along(part: &Part, d: V3, found: &[Candidate], letters: &[Lettering]) -> Vec<Candidate> {
    let frame = Frame::along(d);
    let e = frame.normal;
    let same = part.same_level();
    let known: HashSet<u32> = found.iter().filter(|c| !traced_curve(c)).flat_map(|c| c.walls.iter().map(|w| w.face).chain(c.faces.iter().copied())).chain(letters.iter().flat_map(|l| l.faces.iter().copied())).collect();
    let ids = 0..part.model.faces.len() as u32;
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for c in ids.clone().filter(|&c| part.sharp.kept(c)) {
        let Some(s) = part.cap_side(c, e) else { continue };
        let h = part.level(c, e);
        for (i, l) in part.model.loops[c as usize].iter().enumerate() {
            if all_known(part, e, (c, i), &known, &mut seen) {
                continue;
            }
            let Some(w) = walls(part, &frame, (c, s, h), i) else { continue };
            // A corner's round is a Fillet's. A noisy STL has crumbs beside it that nothing explains.
            let new: f64 = w.faces.iter().filter(|f| !known.contains(f) && part.sharp.kept(**f)).map(|f| part.area(*f)).sum();
            if new <= CRUMBS * w.faces.iter().map(|f| part.area(*f)).sum::<f64>() {
                continue;
            }
            let (lo, hi) = (h.min(w.to), h.max(w.to));
            let spans = w.faces.iter().map(|&face| WallSpan { face, dir: e, lo, hi }).collect();
            let ends: Vec<u32> = ids.clone().filter(|&g| part.sharp.kept(g) && part.cap_side(g, e) == Some(-s) && (part.level(g, e) - w.to).abs() <= same && part.verts[g as usize].iter().all(|p| near(&w.outline, frame.to2(*p), part.tol))).collect();
            let prism = |sketch: f64, to: Option<f64>, towards: f64, adds: bool, on: Option<u32>| {
                Shape::Prism(Prism { frame, outer: w.outline.clone(), islands: Vec::new(), sketch, to, towards, adds, face_point: on.and_then(|g| inside_point(part, g)), taper: 0.0, draft: None })
            };
            let (kind, shape, faces, needs) = if !l.outer {
                // A cut from the flat: down to its floor, or right through.
                if !w.on.is_empty() {
                    (Kind::Pocket, prism(h, Some(w.to), -s, false, Some(c)), w.on.clone(), vec![c])
                } else if s > 0.0 {
                    let (bottom, _) = part.extent(e);
                    let beyond = w.to - bottom;
                    let to = (beyond > same).then(|| w.to - past(part).min(0.5 * beyond));
                    (Kind::Through, prism(h, to, -s, false, Some(c)), Vec::new(), vec![c])
                } else {
                    continue;
                }
            } else if !w.on.is_empty() {
                (Kind::Boss, prism(w.to, Some(h), 1.0, true, w.on.first().copied()), vec![c], w.on.clone())
            } else if s > 0.0 && !ends.is_empty() {
                (Kind::Prism, prism(lo, Some(hi), 1.0, true, None), [vec![c], ends].concat(), Vec::new())
            } else {
                continue;
            };
            out.push(Candidate { kind, shape, faces, walls: spans, needs, short: Vec::new(), confidence: CONFIDENCE });
        }
    }
    out
}

fn traced_curve(c: &Candidate) -> bool {
    matches!(&c.shape, Shape::Prism(p) if c.confidence != CONFIDENCE && follows_curve(&p.outer))
}

/// Takes out of `all` each traced outline that follows a curve and that one of `drawn` goes round.
pub fn drop_traced(all: &mut Vec<Candidate>, drawn: &[Candidate]) {
    let round = |c: &Candidate, d: &Candidate| c.adds() == d.adds() && c.walls.iter().all(|w| d.walls.iter().any(|x| x.face == w.face));
    all.retain(|c| !(traced_curve(c) && drawn.iter().any(|d| round(c, d))));
}

/// Whether `lp` follows a curve: many arcs one after another, each of another radius. A traced
/// outline does where the curve's wall was read in clean pieces. Two such pieces hardly turn from one
/// to the next, so where they cross is poorly known, and the traced arcs don't meet.
pub(super) fn follows_curve(lp: &Loop) -> bool {
    const MANY: usize = 6;
    let r = |i: usize| if let Seg::Arc { r, .. } = lp.segs[i % lp.segs.len()] { r } else { f64::NAN };
    let n = lp.segs.len();
    n >= MANY && (0..n).any(|i| (i..i + MANY - 1).all(|k| (r(k) - r(k + 1)).abs() > 1e-3))
}

fn near(lp: &Loop, p: crate::profile::P2, tol: f64) -> bool {
    lp.contains(p) || lp.boundary_distance(p) <= tol
}

#[cfg(test)]
mod tests {
    use crate::mesh::Mesh;
    use crate::program::Op;
    use crate::stl::Soup;

    const POINTS: usize = 64;

    /// Bands between rings of points and fans at both ends: an oval of 30 by 20, 6 high, `lean`
    /// wider at its top, and with a second ring half way up when `ring`.
    fn oval(lean: f64, ring: bool) -> Mesh {
        let at = |k: usize, r: f64, z: f64| {
            let a = std::f64::consts::TAU * (k % POINTS) as f64 / POINTS as f64;
            [(30.0 + r) * a.cos(), (20.0 + r) * a.sin(), z]
        };
        let levels: &[f64] = if ring { &[0.0, 3.0, 6.0] } else { &[0.0, 6.0] };
        let mut soup = Soup::default();
        for k in 0..POINTS {
            for z in levels.windows(2) {
                let (a, b) = (lean * z[0] / 6.0, lean * z[1] / 6.0);
                soup.triangles.push([at(k, a, z[0]), at(k + 1, a, z[0]), at(k + 1, b, z[1])]);
                soup.triangles.push([at(k, a, z[0]), at(k + 1, b, z[1]), at(k, b, z[1])]);
            }
            soup.triangles.push([at(k + 1, 0.0, 0.0), at(k, 0.0, 0.0), [0.0; 3]]);
            soup.triangles.push([at(k, lean, 6.0), at(k + 1, lean, 6.0), [0.0, 0.0, 6.0]]);
        }
        Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn an_oval_plate_is_one_extrude_of_few_arcs() {
        for ring in [false, true] {
            let mesh = oval(0.0, ring);
            assert!(mesh.stats().closed(), "{:?}", mesh.stats());
            let (tree, _, _) = crate::assemble::tree_and_candidates(&mesh, 0.05, u64::MAX, "Part");
            let [f] = &tree.program.features[..] else { panic!("{:?}", tree.program.features.iter().map(|f| &f.id).collect::<Vec<_>>()) };
            let Op::Extrude { sketch, .. } = &f.op else { panic!("no extrude") };
            let e = sketch.ellipse.as_ref().expect("an ellipse");
            assert!(e.center == [0.0; 2] && e.angle == 0.0 && sketch.loops[0].len() <= 24, "{e:?}");
            let value = |n: &str| tree.program.parameters.iter().find(|p| p.name == n).map(|p| p.value);
            assert_eq!([value("base_length"), value("base_width")], [Some(60.0), Some(40.0)]);
            assert!(tree.gaps.is_empty() && tree.explained > 0.999, "{:?} {}", tree.gaps, tree.explained);
        }
    }

    #[test]
    fn an_oval_whose_wall_leans_has_no_drawn_outline() {
        let mesh = oval(0.5, false);
        assert!(mesh.stats().closed());
        let read = crate::assemble::Reading::new(&mesh, 0.05, u64::MAX);
        assert!(!read.candidates.iter().any(|c| c.confidence == super::CONFIDENCE), "{:?}", read.candidates);
    }
}
