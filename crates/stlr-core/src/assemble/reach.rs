//! A join that stands on an edge alone is carried on into the part (decision 9-p16.1).
//!
//! Where a boss's foot is hidden in the part, the STL doesn't show how deep it goes, and it is drawn
//! down to the nearest level the STL has beside it. The tree need not reach that high under the
//! boss: a wall's flat sides stop short of its fully rounded top. The boss then touches the part
//! along a line, and SolidCraft rightly keeps it as a body of its own.

use crate::evaluate::{Prism, Tester, Tri};
use crate::geom::{self, V3};
use crate::mesh::Mesh;
use crate::profile::{Loop, P2};
use crate::program::{Curve, Dimension, DimensionKind, ExtentDirection, Feature, Op, Operation, Plane, Program, Size, words};

/// The share of the points under a foot, and of those in the layer it is carried through, that have
/// to be in the tree and in the STL: a round on an edge takes a few.
const MOST: f64 = 0.9;

/// How far from a side the part is looked for, in mm.
const NEAR: f64 = 0.001;

/// How far a foot is carried on, at most, as a share of the join's own size that way.
const FAR: f64 = 1.0;

/// A side of a join that can be moved out.
#[derive(Clone, Copy)]
enum Side {
    /// The end on its sketch's plane, and the one its extrusion runs to.
    Sketch,
    Far,
    /// A line of its outline, square to both its neighbours: the loop and the curve.
    Line(usize, usize),
}

/// A side's points, and the way out of the join there.
struct Foot {
    side: Side,
    points: Vec<V3>,
    out: V3,
    /// How long the join is that way.
    length: f64,
}

/// Points all over the region the loops bound, `inset` inside its outline.
fn over(loops: &[Loop], curves: &[Vec<Curve>], inset: f64) -> Vec<P2> {
    const N: usize = 6;
    let mut b = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    for q in curves.iter().flatten().flat_map(|c| match c {
        Curve::Circle { center, radius } => [[center[0] - radius, center[1] - radius], [center[0] + radius, center[1] + radius]],
        _ => [c.start(), c.end()],
    }) {
        b = ([0, 1].map(|i| b.0[i].min(q[i])), [0, 1].map(|i| b.1[i].max(q[i])));
    }
    let at = |i: usize, k: usize| match k {
        0 => b.0[i] + 1.01 * inset,
        N => b.1[i] - 1.01 * inset,
        _ => b.0[i] + (b.1[i] - b.0[i]) * k as f64 / N as f64,
    };
    let held = |q: &P2| loops.iter().filter(|l| l.contains(*q)).count() % 2 == 1 && loops.iter().all(|l| l.boundary_distance(*q) >= inset);
    (0..=N).flat_map(|i| (0..=N).map(move |k| (i, k))).map(|(i, k)| [at(0, i), at(1, k)]).filter(held).collect()
}

fn in_world(p: &Prism, q: P2, h: f64) -> V3 {
    geom::add(p.o, geom::add(geom::add(geom::scale(p.x, q[0]), geom::scale(p.y, q[1])), geom::scale(p.n, h)))
}

/// The join's sides, each with points `inset` from its rims.
fn feet(p: &Prism, loops: &[Vec<Curve>], direction: ExtentDirection, inset: f64) -> Vec<Foot> {
    let outlines: Vec<Loop> = loops.iter().map(|l| crate::evaluate::to_loop(l)).collect();
    let face = over(&outlines, loops, inset);
    let (from, to) = if direction == ExtentDirection::Negative { (p.hi, p.lo) } else { (p.lo, p.hi) };
    let along = geom::scale(p.n, (to - from).signum());
    let length = (p.hi - p.lo).abs();
    let end = |side, h: f64, out| Foot { side, points: face.iter().map(|q| in_world(p, *q, h)).collect(), out, length };
    let mut out = vec![end(Side::Sketch, from, geom::scale(along, -1.0)), end(Side::Far, to, along)];
    for (l, curves) in loops.iter().enumerate() {
        for i in 0..curves.len() {
            let (Curve::Line([a, b]), Some((before, after))) = (&curves[i], neighbours(curves, i)) else { continue };
            let run = [b[0] - a[0], b[1] - a[1]];
            let long = run[0].hypot(run[1]);
            let (u, length) = ([run[0] / long, run[1] / long], (before[1][0] - before[0][0]).hypot(before[1][1] - before[0][1]));
            let square = |c: &[P2; 2]| {
                let v = [c[1][0] - c[0][0], c[1][1] - c[0][1]];
                (v[0] * u[0] + v[1] * u[1]).abs() <= 1e-6 * v[0].hypot(v[1])
            };
            if curves.len() < 4 || long <= 2.0 * inset || !square(&before) || !square(&after) {
                continue;
            }
            // Out of the material, whichever way round the loop runs.
            let middle = [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])];
            let mut w = [u[1], -u[0]];
            let beyond = [middle[0] + inset * w[0], middle[1] + inset * w[1]];
            if outlines.iter().filter(|l| l.contains(beyond)).count() % 2 == 1 {
                w = [-w[0], -w[1]];
            }
            let points = (0..=6).flat_map(|i| (0..=4).map(move |k| (f64::from(i) / 6.0, f64::from(k) / 4.0))).map(|(s, t)| {
                let (s, h) = (inset + s * (long - 2.0 * inset), p.lo + inset + t * (p.hi - p.lo - 2.0 * inset));
                in_world(p, [a[0] + s * u[0], a[1] + s * u[1]], h)
            });
            out.push(Foot { side: Side::Line(l, i), points: points.collect(), out: geom::add(geom::scale(p.x, w[0]), geom::scale(p.y, w[1])), length });
        }
    }
    out
}

/// The lines before and after curve `i` of a loop; `None` where one is no line.
fn neighbours(curves: &[Curve], i: usize) -> Option<([P2; 2], [P2; 2])> {
    let n = curves.len();
    match (&curves[(i + n - 1) % n], &curves[(i + 1) % n]) {
        (Curve::Line(a), Curve::Line(b)) => Some((*a, *b)),
        _ => None,
    }
}

/// The levels, along `out`, of the flat faces that the first `upto` features draw square to it.
fn levels(tester: &Tester, program: &Program, upto: usize, out: V3) -> Vec<f64> {
    let mut found = Vec::new();
    for (k, f) in program.features[..upto].iter().enumerate() {
        let (Op::Extrude { sketch, .. }, Some(p)) = (&f.op, tester.prism(k)) else { continue };
        if geom::dot(p.n, out).abs() > 1.0 - 1e-9 {
            found.extend([p.lo, p.hi].into_iter().filter(|h| h.is_finite()).map(|h| geom::dot(in_world(&p, [0.0; 2], h), out)));
            continue;
        }
        for c in sketch.loops.iter().flatten() {
            let Curve::Line([a, b]) = c else { continue };
            let (a, b) = (geom::dot(in_world(&p, *a, 0.0), out), geom::dot(in_world(&p, *b, 0.0), out));
            if (a - b).abs() <= 1e-6 && geom::dot(p.n, out).abs() <= 1e-9 {
                found.push(a);
            }
        }
    }
    found.sort_by(f64::total_cmp);
    found.dedup_by(|a, b| (*a - *b).abs() <= 1e-6);
    found
}

/// Carries each join that touches the part along no more than an edge on to the nearest level where
/// the part is under all of its foot, where the STL has material all the way. Whether any was.
pub(super) fn joins_reach(program: &mut Program, mesh: &Mesh, tol: f64) -> bool {
    let mut changed = false;
    for k in 1..program.features.len() {
        let Some((side, by)) = carried(program, k, mesh, tol) else { continue };
        let mut moved = program.clone();
        if carry(&mut moved, k, side, by).is_some() {
            *program = moved;
            changed = true;
        }
    }
    changed
}

/// The side of feature `k` to move out and how far, where it is a join that hangs on an edge.
fn carried(program: &Program, k: usize, mesh: &Mesh, tol: f64) -> Option<(Side, f64)> {
    let Op::Extrude { sketch, extent, operation: Operation::Join } = &program.features[k].op else { return None };
    let plain = extent.distance.is_some() && extent.taper.is_none() && extent.to.is_none() && extent.distance2.is_none() && !extent.through_all2;
    if !plain || sketch.section || sketch.loops.is_empty() || !sketch.curves.is_empty() || !sketch.regions.is_empty() || extent.direction == ExtentDirection::Symmetric {
        return None;
    }
    // With next to no band: a round's crown a patch away is only microns lower.
    let tester = Tester::new(program, 1e-6).ok()?;
    let p = tester.prism(k)?;
    let feet = feet(&p, &sketch.loops, extent.direction, 2.0 * tol);
    let at = |q: &V3, foot: &Foot, by: f64| geom::add(*q, geom::scale(foot.out, by));
    // What isn't known to be out of the part may hold the join.
    let part = |q: V3| tester.before(k, q);
    // A patch of it, twice the points' inset wide: along a round's crown the part is there too, but
    // hardly wider than a line.
    let patch = |f: &Foot, q: V3| {
        let Some(u) = geom::unit(geom::cross(f.out, if f.out[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] })) else { return true };
        let v = geom::cross(f.out, u);
        [[0.0, 0.0], [1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]].iter().all(|w| part(geom::add(q, geom::scale(geom::add(geom::scale(u, w[0]), geom::scale(v, w[1])), 2.0 * tol))) != Tri::Out)
    };
    let holds = feet.iter().any(|f| f.points.iter().any(|q| [-NEAR, NEAR].iter().any(|by| patch(f, at(q, f, *by)))));
    let inside = feet[0].points.iter().any(|q| (1..4).any(|i| part(at(q, &feet[0], -f64::from(i) / 4.0 * feet[0].length)) != Tri::Out));
    if holds || inside {
        return None;
    }
    let most = |f: &Foot, test: &dyn Fn(&V3) -> bool| !f.points.is_empty() && f.points.iter().filter(|q| test(q)).count() as f64 >= MOST * f.points.len() as f64;
    let mut best: Option<(Side, f64)> = None;
    for f in &feet {
        let here = geom::dot(*f.points.first()?, f.out);
        for by in levels(&tester, program, k, f.out).into_iter().map(|l| l - here).filter(|by| *by > tol && *by <= FAR * f.length) {
            if best.is_some_and(|b| b.1 <= by) || !(0..5).all(|i| most(f, &|q| mesh.contains(at(q, f, by * (0.1 + 0.2 * f64::from(i)))))) {
                break;
            }
            if most(f, &|q| part(at(q, f, by + tol)) == Tri::In) {
                best = Some((f.side, by));
                break;
            }
        }
    }
    best
}

/// Moves a side of feature `k` out by `by`, with the sizes it is drawn from. `None`: another feature
/// or dimension is drawn from one of them too.
fn carry(program: &mut Program, k: usize, side: Side, by: f64) -> Option<()> {
    let mut longer: Vec<String> = Vec::new();
    let feature = &mut program.features[k];
    let Op::Extrude { sketch, extent, .. } = &mut feature.op else { return None };
    // The point was on the face the foot stood on, or on one the outline no longer fits.
    sketch.face = None;
    match side {
        Side::Sketch | Side::Far => {
            match extent.distance.as_mut()? {
                Size::Number(d) => *d += by,
                Size::Expr(e) => longer.push(e.clone()),
            }
            if matches!(side, Side::Sketch) {
                let back = if extent.direction == ExtentDirection::Negative { by } else { -by };
                match &mut sketch.plane {
                    Plane::World { offset: Size::Number(o), .. } | Plane::Moved { offset: Size::Number(o), .. } => *o += back,
                    Plane::Frame { origin, x_dir, y_dir } => *origin = geom::add(*origin, geom::scale(geom::unit(geom::cross(*x_dir, *y_dir))?, back)),
                    _ => return None,
                }
            }
        }
        Side::Line(l, i) => {
            let first: usize = sketch.loops[..l].iter().map(Vec::len).sum();
            let curves = &mut sketch.loops[l];
            let n = curves.len();
            let (before, after) = ((i + n - 1) % n, (i + 1) % n);
            let ends = neighbours(curves, i)?.0;
            let long = (ends[1][0] - ends[0][0]).hypot(ends[1][1] - ends[0][1]);
            // The line before runs to it from inside, so it goes on the same way.
            let v = [0, 1].map(|c| (ends[1][c] - ends[0][c]) / long * by);
            let moved = |q: P2| [q[0] + v[0], q[1] + v[1]];
            for (j, end) in [(before, 1), (i, 0), (i, 1), (after, 0)] {
                let Curve::Line(c) = &mut curves[j] else { return None };
                c[end] = moved(c[end]);
            }
            for d in &sketch.dimensions {
                let on = |c: usize| [before, after].iter().any(|j| first + j == c);
                match d {
                    Dimension { kind: DimensionKind::Length, to: None, curve, .. } if *curve == first + i => {}
                    Dimension { kind: DimensionKind::Length, to: None, curve, name, .. } if on(*curve) => longer.push(name.clone()),
                    _ if on(d.curve) || d.curve == first + i || d.to.is_some_and(|t| on(t) || t == first + i) => return None,
                    _ => {}
                }
            }
        }
    }
    for name in longer {
        if uses(program, &name) != 1 {
            return None;
        }
        program.parameters.iter_mut().find(|p| p.name == name)?.value += by;
    }
    Some(())
}

/// How many sizes and dimensions are drawn from the parameter `name`.
fn uses(program: &mut Program, name: &str) -> usize {
    let of = |e: &str| words(e).contains(&name);
    let sketched = |f: &Feature| match &f.op {
        Op::Extrude { sketch, .. } | Op::Revolve { sketch, .. } => sketch.dimensions.iter().filter(|d| of(&d.name)).count(),
        Op::Loft(l) => l.sections.iter().flat_map(|s| &s.dimensions).filter(|d| of(&d.name)).count(),
        Op::Sweep(s) => s.sketch.dimensions.iter().chain(s.paths().flat_map(|p| &p.dimensions)).filter(|d| of(&d.name)).count(),
        Op::Coil(c) => c.sketch.dimensions.iter().filter(|d| of(&d.name)).count(),
        _ => 0,
    };
    let drawn: usize = program.features.iter().map(sketched).sum();
    drawn + program.features.iter_mut().flat_map(Feature::sizes_mut).filter(|s| matches!(s, Size::Expr(e) if of(e))).count()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::tests::box_soup;
    use crate::program::{Extent, Parameter, Sketch, WorldPlane};

    fn block(id: &str, world: WorldPlane, offset: f64, lo: P2, hi: P2, length: Size, operation: Operation) -> Feature {
        let c = [lo, [hi[0], lo[1]], hi, [lo[0], hi[1]]];
        let lines = (0..4).map(|i| Curve::Line([c[i], c[(i + 1) % 4]])).collect();
        let sketch = Sketch::new(Plane::World { world, offset: Size::Number(offset) }, vec![lines]);
        let extent = Extent { distance: Some(length), ..Extent::default() };
        Feature { id: id.into(), name: None, after: Vec::new(), op: Op::Extrude { sketch, extent, operation }, explains: None, confidence: 1.0 }
    }

    /// A rail along Y, 4 wide, its flat sides up to 21 and its fully round top to 23.
    fn rail() -> Feature {
        let c = [[1.5, 0.0], [5.5, 0.0], [5.5, -21.0], [1.5, -21.0]];
        let round = Curve::Arc { center: [3.5, -21.0], radius: 2.0, start: c[2], end: c[3], ccw: false };
        let sketch = Sketch::new(Plane::World { world: WorldPlane::XZ, offset: Size::Number(0.0) }, vec![vec![Curve::Line([c[0], c[1]]), Curve::Line([c[1], c[2]]), round, Curve::Line([c[3], c[0]])]]);
        let extent = Extent { distance: Some(Size::Number(40.0)), ..Extent::default() };
        Feature { op: Op::Extrude { sketch, extent, operation: Operation::Join }, ..on_end(0.0) }
    }

    /// A slab 21 high and beside a post's foot a piece up to 23; the post stands on 23.
    fn notched(post: Feature) -> Program {
        let mut p = Program::new("Part");
        p.features.push(block("Base", WorldPlane::XY, 0.0, [0.0, 0.0], [30.0, 8.0], Size::Number(21.0), Operation::New));
        p.features.push(block("Boss 1", WorldPlane::XY, 3.0, [7.0, 0.0], [20.0, 8.0], Size::Number(20.0), Operation::Join));
        p.features.push(Feature { id: "Branch 1".into(), ..rail() });
        p.features.push(post);
        for (name, value) in [("post_height", 10.0), ("post_length", 7.0)] {
            p.parameters.push(Parameter { name: name.into(), value, role: String::new(), comment: String::new(), unit: Default::default() });
        }
        p
    }

    fn solid(lo: V3, hi: V3) -> Mesh {
        Mesh::weld(&box_soup(lo, hi), 1e-9)
    }

    fn on_end(d: f64) -> Feature {
        block("Boss 2", WorldPlane::XY, d, [0.0, 0.0], [7.0, 8.0], "post_height".into(), Operation::Join)
    }

    /// The same post drawn from its side, its height a dimension of the outline.
    fn on_side() -> Feature {
        let mut f = block("Boss 2", WorldPlane::YZ, 0.0, [0.0, 23.0], [8.0, 33.0], "post_length".into(), Operation::Join);
        if let Op::Extrude { sketch, .. } = &mut f.op {
            sketch.dimensions.push(Dimension { name: "post_height".into(), kind: DimensionKind::Length, curve: 1, to: None, along: None });
        }
        f
    }

    #[test]
    fn a_post_that_stands_on_an_edge_goes_down_to_the_part() {
        let part = solid([0.0; 3], [7.0, 8.0, 33.0]);
        for post in [on_end(23.0), on_side()] {
            let mut p = notched(post);
            let gap = [0.7, 4.0, 22.0];
            assert_eq!(Tester::new(&p, 1e-3).expect("a tester").classify(gap), Tri::Out);
            assert!(joins_reach(&mut p, &part, 0.05));
            assert_eq!(p.check(), Ok(()));
            assert!((p.parameters[0].value - 12.0).abs() < 1e-9 && (p.parameters[1].value - 7.0).abs() < 1e-9, "{:?}", p.parameters);
            let t = Tester::new(&p, 1e-3).expect("a tester");
            assert_eq!([gap, [0.7, 4.0, 32.9], [0.7, 4.0, 33.1]].map(|q| t.classify(q)), [Tri::In, Tri::In, Tri::Out]);
            // Once it reaches the part it stays.
            assert!(!joins_reach(&mut p, &part, 0.05));
        }
    }

    #[test]
    fn a_post_stays_where_the_part_has_nothing_under_it_or_it_already_stands() {
        // Open under the post: the STL has a real gap there.
        let mut p = notched(on_end(23.0));
        let as_it_was = p.clone();
        assert!(!joins_reach(&mut p, &solid([0.0, 0.0, 23.0], [7.0, 8.0, 33.0]), 0.05));
        // On the slab already.
        let mut stands = notched(on_end(21.0));
        assert!(!joins_reach(&mut stands, &solid([0.0; 3], [7.0, 8.0, 33.0]), 0.05));
        // Its height is another feature's too.
        let mut shared = notched(on_end(23.0));
        shared.features.push(block("Boss 3", WorldPlane::XY, 21.0, [25.0, 0.0], [30.0, 8.0], "post_height".into(), Operation::Join));
        let before = shared.clone();
        assert!(!joins_reach(&mut shared, &solid([0.0; 3], [7.0, 8.0, 33.0]), 0.05));
        assert!(p == as_it_was && shared == before);
    }
}
