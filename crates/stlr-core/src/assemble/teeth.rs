//! An outline that repeats round a circle, a gear's or a ratchet's, as a plain disc and one tooth or
//! one gap between teeth in a circular pattern (decision 443-p3.1). Where the outline twists on its
//! way, the tooth does, and the disc stays plain (decision 440-p6.1).

use super::{Tree, add_param, numbered, world_of};
use crate::geom;
use crate::profile::{self, P2};
use crate::program::{self, Curve, Dimension, DimensionKind, Feature, Op, Operation, Pattern, Unit};
use std::f64::consts::TAU;

/// The fewest teeth: a star of five or six points is one sketch, on two circles.
const FEWEST: usize = 8;

/// What the outline is made of, about its middle.
struct Teeth {
    count: usize,
    /// The plain disc's radius: at the tips when gaps are cut from it, at the roots when teeth are joined.
    disc: f64,
    cut: bool,
    /// The tooth or gap, closed, in the sketch's coordinates.
    one: Vec<Curve>,
}

/// Draws the base of `t` as a disc with one tooth or gap in a pattern, where its outline repeats.
pub(super) fn teeth_repeat(t: &mut Tree, tol: f64) {
    let Some(Feature { id, op: Op::Extrude { sketch, extent, operation: Operation::New }, .. }) = t.program.features.first() else { return };
    let plain = sketch.ellipse.is_none() && sketch.free.is_empty() && sketch.curves.is_empty() && sketch.regions.is_empty() && !sketch.section;
    if !plain || extent.taper.is_some() {
        return;
    }
    let (id, extent, plane) = (id.clone(), extent.clone(), sketch.plane.clone());
    let Some((k, about, found)) = sketch.loops.iter().enumerate().find_map(|(k, lp)| {
        let (count, about) = repeats(lp, 0.2 * tol)?;
        // Everything else drawn with it lies inside its roots.
        let others = sketch.loops.iter().enumerate().filter(|(j, _)| *j != k).flat_map(|(_, l)| l).map(|c| reach(c, about)).fold(0.0, f64::max);
        // A twist turns all that is drawn, and a group keeps the shape of it all: only the teeth then.
        // And it turns about their middle, or the disc would not stay where it is.
        let alone = sketch.loops.len() == 1 || (extent.twist.is_none() && !sketch.group);
        if !alone || extent.twist.as_ref().is_some_and(|t| (t.about[0] - about[0]).hypot(t.about[1] - about[1]) > 0.2 * tol) {
            return None;
        }
        Some((k, about, one_of(lp, count, about, others, tol)?))
    }) else {
        return;
    };
    let first: usize = sketch.loops[..k].iter().map(Vec::len).sum();
    let long = sketch.loops[k].len();
    // Sizes of the outline itself would have to be given anew.
    let own = |c: usize| (first..first + long).contains(&c);
    if !sketch.constraints.is_empty() || sketch.dimensions.iter().any(|d| own(d.curve) || d.to.is_some_and(own)) {
        return;
    }
    let level = numbered(&t.program.parameters, &plane);
    let (Some(o), Some(x), Some(y)) = (world_of(&level, about), world_of(&level, [about[0] + 1.0, about[1]]), world_of(&level, [about[0], about[1] + 1.0])) else { return };
    let dir = geom::cross(geom::sub(x, o), geom::sub(y, o)).map(super::round6);

    let name = add_param(&mut t.program.parameters, format!("{}_diameter", id.to_lowercase().replace(' ', "_")), 2.0 * found.disc, "profile.diameter", Unit::Mm);
    let Op::Extrude { sketch, extent: round, .. } = &mut t.program.features[0].op else { return };
    round.twist = None;
    sketch.group = false;
    sketch.loops[k] = vec![Curve::Circle { center: about, radius: found.disc }];
    for d in &mut sketch.dimensions {
        for c in std::iter::once(&mut d.curve).chain(d.to.as_mut()).filter(|c| **c > first) {
            *c -= long - 1;
        }
    }
    sketch.dimensions.push(Dimension { name, kind: DimensionKind::Diameter, curve: first, to: None, along: None });

    let (label, operation, kind) = if found.cut { ("Tooth space 1", Operation::Cut, "cut") } else { ("Tooth 1", Operation::Join, "extrude") };
    let mut one = program::Sketch::new(plane, vec![found.one]);
    one.name = Some(format!("{label} sketch"));
    let feature = |id: String, op: Op| Feature { name: Some(id.clone()), id, after: Vec::new(), op, explains: None, confidence: 1.0 };
    let pattern = Pattern::Circular { axis: program::Axis { origin: o.map(super::round6), dir }, count: found.count as u32, angle: None, counted: None };
    let ring = format!("{label} pattern");
    let made = [
        (feature(label.into(), Op::Extrude { sketch: one, extent, operation }), kind),
        (feature(ring, Op::Pattern(program::Copies { features: vec![label.into()], pattern })), "pattern"),
    ];
    for (i, (f, kind)) in made.into_iter().enumerate() {
        t.kinds.insert((1 + i).min(t.kinds.len()), (f.id.clone(), kind));
        t.program.features.insert(1 + i, f);
    }
}

/// How far from `about` a curve goes.
fn reach(c: &Curve, about: P2) -> f64 {
    let from = |p: P2| (p[0] - about[0]).hypot(p[1] - about[1]);
    match c {
        Curve::Line([a, b]) => from(*a).max(from(*b)),
        Curve::Arc { center, radius, .. } | Curve::Circle { center, radius } => from(*center) + radius,
    }
}

fn turned(p: P2, about: P2, by: f64) -> P2 {
    let ((s, c), x, y) = (by.sin_cos(), p[0] - about[0], p[1] - about[1]);
    [about[0] + c * x - s * y, about[1] + s * x + c * y]
}

/// How many times the outline repeats round its middle, and that middle: the most times it does.
/// A plain polygon has one side to each turn, and is none.
fn repeats(lp: &[Curve], same: f64) -> Option<(usize, P2)> {
    let n = lp.len();
    let sum = lp.iter().fold([0.0; 2], |s, c| [s[0] + c.start()[0], s[1] + c.start()[1]]);
    let about = sum.map(|v| profile::typed(v / n as f64, same.max(0.5 * profile::TYPED)));
    let area: f64 = lp.iter().map(|c| c.start()[0] * c.end()[1] - c.end()[0] * c.start()[1]).sum();
    let near = |p: P2, q: P2| (p[0] - q[0]).hypot(p[1] - q[1]) <= same;
    (FEWEST..=n / 2).rev().filter(|count| n.is_multiple_of(*count)).find_map(|count| {
        let step = (TAU / count as f64).copysign(area);
        let on = |p: P2| turned(p, about, step);
        let all = (0..n).all(|i| match (&lp[i], &lp[(i + n / count) % n]) {
            (Curve::Line([a, b]), Curve::Line([c, d])) => near(on(*a), *c) && near(on(*b), *d),
            (Curve::Arc { center, radius, start, end, ccw }, Curve::Arc { center: o, radius: r, start: c, end: d, ccw: way }) => ccw == way && (radius - r).abs() <= same && near(on(*center), *o) && near(on(*start), *c) && near(on(*end), *d),
            _ => false,
        });
        all.then_some((count, about))
    })
}

/// One gap or tooth of the outline `lp` that repeats `count` times. `inside`: how far out the other
/// loops of the sketch reach. Only straight flanks, with at most a flat or an arc about the middle
/// between them.
fn one_of(lp: &[Curve], count: usize, about: P2, inside: f64, tol: f64) -> Option<Teeth> {
    let (n, m, same) = (lp.len(), lp.len() / count, 0.2 * tol);
    let from = |p: P2| (p[0] - about[0]).hypot(p[1] - about[1]);
    let radii: Vec<f64> = lp.iter().map(|c| from(c.start())).collect();
    let (low, high) = radii.iter().fold((f64::INFINITY, 0.0_f64), |(l, h), r| (l.min(*r), h.max(*r)));
    if high - low < (10.0 * tol).max(0.02 * high) || inside > low - tol {
        return None;
    }
    let arc_at = |i: usize, r: f64| matches!(&lp[i % n], Curve::Arc { center, radius, .. } if from(*center) <= same && (radius - r).abs() <= same);
    if (0..m).any(|i| matches!(lp[i], Curve::Arc { .. }) && !arc_at(i, low) && !arc_at(i, high)) {
        return None;
    }
    let only = |is: &dyn Fn(usize) -> bool| -> Option<usize> {
        let mut at = (0..m).filter(|i| is(*i));
        at.next().filter(|_| at.next().is_none())
    };
    // From the tip's arc or point to the next; else, where the tips are flat, from root to root.
    let (cut, sharp, first, long) = if let Some(i) = only(&|i| arc_at(i, high)) {
        (true, false, i + 1, m - 1)
    } else if let Some(i) = only(&|i| radii[i] >= high - same) {
        (true, true, i, m)
    } else {
        (false, false, only(&|i| arc_at(i, low))? + 1, m - 1)
    };
    let disc = 0.5 * profile::typed(2.0 * if cut { high } else { low }, tol);
    let step = {
        let (a, b) = (lp[first % n].start(), lp[(first + m) % n].start());
        let turn = (b[1] - about[1]).atan2(b[0] - about[0]) - (a[1] - about[1]).atan2(a[0] - about[0]);
        (turn + TAU / 2.0).rem_euclid(TAU) - TAU / 2.0
    };
    // The one nearest numbers a person types; of those alike, the one nearest the sketch's x axis.
    (0..count)
        .filter_map(|k| {
            let own: Vec<&Curve> = (0..long).map(|i| &lp[(first + k * m + i) % n]).collect();
            let (one, off) = drawn(&own, cut, sharp, step, disc, about, tol)?;
            let mid = own.iter().fold([0.0; 2], |s, c| [s[0] + c.start()[0] - about[0], s[1] + c.start()[1] - about[1]]);
            Some(((off / 5e-3).round(), mid[1].atan2(mid[0]).abs(), one))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)))
        .map(|(_, _, one)| Teeth { count, disc, cut, one })
}

/// The gap or tooth `own` closed past the disc, on numbers with two decimals, and how far its
/// corners moved for that.
fn drawn(own: &[&Curve], cut: bool, sharp: bool, step: f64, disc: f64, about: P2, tol: f64) -> Option<(Vec<Curve>, f64)> {
    let (Curve::Line([a, a1]), Curve::Line([b1, b])) = (*own.first()?, *own.last()?) else { return None };
    if own.len() < 2 {
        return None;
    }
    let from = |p: P2| (p[0] - about[0]).hypot(p[1] - about[1]);
    let to = |p: P2| p.map(|v| profile::typed(v, tol));
    let (a, a1, b, b1) = (*a, *a1, *b, *b1);
    // A flank goes on in line: a step where it meets the disc would leave a sliver there.
    let on = |p: P2, q: P2, r: f64| -> Option<P2> {
        let (u, w) = ([p[0] - q[0], p[1] - q[1]], [p[0] - about[0], p[1] - about[1]]);
        let l = u[0].hypot(u[1]);
        let along = (u[0] * w[0] + u[1] * w[1]) / l;
        let under = along * along - (w[0] * w[0] + w[1] * w[1]) + r * r;
        // Outwards the way out, inwards the first way in.
        let s = if cut { -along + under.max(0.0).sqrt() } else { -along - under.max(0.0).sqrt() };
        (under >= 0.0 && s > 0.0 && if cut { along > 0.0 } else { along < 0.0 }).then(|| [p[0] + u[0] / l * s, p[1] + u[1] / l * s])
    };
    let ends = if cut {
        // Far enough out for the straight line between them to pass the disc.
        (1..=40).find_map(|k| {
            let r = disc * (1.0 + 0.05 * f64::from(k));
            let (p, q) = (to(on(a, a1, r)?), to(on(b, b1, r)?));
            (nearest(p, q, about) > disc + tol).then_some((p, q))
        })?
    } else {
        let r = 0.95 * disc;
        (to(on(a, a1, r)?), to(on(b, b1, r)?))
    };
    // Corners between straight lines on two decimals; one on an arc is where the flank meets it.
    let corners: Vec<P2> = own[1..].iter().map(|c| c.start()).collect();
    let arc = |i: usize| match own.get(i) {
        Some(Curve::Arc { radius, ccw, .. }) => Some((0.5 * profile::typed(2.0 * radius, tol), *ccw)),
        _ => None,
    };
    let placed: Vec<P2> = corners
        .iter()
        .enumerate()
        .map(|(i, c)| match arc(i).or(arc(i + 1)) {
            Some((r, _)) => {
                let [x, y] = [c[0] - about[0], c[1] - about[1]];
                let k = usize::from(x.abs() > y.abs());
                let v = profile::typed([x, y][k], tol);
                let w = (r * r - v * v).max(0.0).sqrt().copysign([x, y][1 - k]);
                if k == 1 { [about[0] + w, about[1] + v] } else { [about[0] + v, about[1] + w] }
            }
            None => to(*c),
        })
        .collect();
    let (p1, q1) = (*placed.first()?, *placed.last()?);
    let (mut p, mut q) = ends;
    if sharp {
        // Where two gaps meet is the tip: past the disc, it would leave a sliver of its edge.
        let tip = |p: P2, q: P2| crossing(p1, p, turned(q1, about, -step), turned(q, about, -step)).map_or(f64::INFINITY, from);
        let near = |v: P2| (-2..=2).flat_map(move |i| (-2..=2).map(move |j| [v[0] + profile::TYPED * f64::from(i), v[1] + profile::TYPED * f64::from(j)].map(|v| profile::typed(v, 1.0))));
        let moved = |v: P2, w: P2| (v[0] - w[0]).hypot(v[1] - w[1]);
        (p, q) = near(p)
            .flat_map(|s| near(q).map(move |r| (s, r)))
            .filter(|(s, r)| (disc - 0.4 * tol..=disc).contains(&tip(*s, *r)))
            .min_by(|x, y| (moved(x.0, p) + moved(x.1, q)).total_cmp(&(moved(y.0, p) + moved(y.1, q))))?;
    }
    let off = |c: P2, v: P2, w: P2| ((w[0] - v[0]) * (c[1] - v[1]) - (w[1] - v[1]) * (c[0] - v[0])).abs() / (w[0] - v[0]).hypot(w[1] - v[1]);
    let far = placed.iter().zip(&corners).map(|(v, c)| (v[0] - c[0]).hypot(v[1] - c[1])).chain([off(a, p1, p), off(b, q1, q)]).fold(0.0, f64::max);
    if far > 0.5 * tol {
        return None;
    }
    let mut one = vec![Curve::Line([p, p1])];
    for (i, w) in placed.windows(2).enumerate() {
        one.push(match arc(i + 1) {
            Some((radius, ccw)) => Curve::Arc { center: about, radius, start: w[0], end: w[1], ccw },
            None => Curve::Line([w[0], w[1]]),
        });
    }
    one.extend([Curve::Line([q1, q]), Curve::Line([q, p])]);
    Some((one, far))
}

/// How near the straight line from `p` to `q` passes `about`.
fn nearest(p: P2, q: P2, about: P2) -> f64 {
    let (u, w) = ([q[0] - p[0], q[1] - p[1]], [about[0] - p[0], about[1] - p[1]]);
    let s = ((u[0] * w[0] + u[1] * w[1]) / (u[0] * u[0] + u[1] * u[1])).clamp(0.0, 1.0);
    (w[0] - s * u[0]).hypot(w[1] - s * u[1])
}

/// Where the lines through `a`, `b` and through `c`, `d` cross.
fn crossing(a: P2, b: P2, c: P2, d: P2) -> Option<P2> {
    let (u, v) = ([b[0] - a[0], b[1] - a[1]], [d[0] - c[0], d[1] - c[1]]);
    let det = u[0] * v[1] - u[1] * v[0];
    let s = ((c[0] - a[0]) * v[1] - (c[1] - a[1]) * v[0]) / det;
    (det.abs() > 1e-9).then(|| [a[0] + s * u[0], a[1] + s * u[1]])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A line from each place, as radius and degrees, to the next, `count` times round; `arcs`: those
    /// that are arcs about the middle.
    fn wheel(tooth: &[(f64, f64)], arcs: &[usize], count: usize) -> Vec<Curve> {
        let (m, step) = (tooth.len(), 360.0 / count as f64);
        let at = |i: usize| {
            let (r, a) = tooth[i % m];
            let a = (a + step * (i / m) as f64).to_radians();
            [r * a.cos(), r * a.sin()]
        };
        let n = m * count;
        (0..n)
            .map(|i| {
                let (start, end) = (at(i), if i + 1 == n { at(0) } else { at(i + 1) });
                if arcs.contains(&(i % m)) { Curve::Arc { center: [0.0; 2], radius: tooth[i % m].0, start, end, ccw: true } } else { Curve::Line([start, end]) }
            })
            .collect()
    }

    fn read(lp: &[Curve]) -> Option<Teeth> {
        let (count, about) = repeats(lp, 0.01)?;
        one_of(lp, count, about, 0.0, 0.05)
    }

    fn typed(lines: &[Curve]) -> bool {
        lines.iter().flat_map(|c| [c.start(), c.end()]).flatten().all(|v| (v * 100.0 - (v * 100.0).round()).abs() < 1e-7)
    }

    #[test]
    fn a_ratchet_is_a_disc_with_one_gap_cut_round_it() {
        let t = read(&wheel(&[(25.0, 0.0), (21.0, 3.0)], &[], 12)).unwrap();
        assert_eq!((t.count, t.disc, t.cut, t.one.len()), (12, 25.0, true, 3));
        assert!(typed(&t.one), "{:?}", t.one);
        // Two gaps meet in a point of the disc's edge or just inside it, and are open past it.
        let (Curve::Line([p, p1]), Curve::Line([q1, q])) = (&t.one[0], &t.one[1]) else { panic!() };
        let tip = crossing(*p1, *p, turned(*q1, [0.0; 2], -TAU / 12.0), turned(*q, [0.0; 2], -TAU / 12.0)).unwrap();
        assert!((24.98..=25.0).contains(&tip[0].hypot(tip[1])), "{tip:?}");
        assert!(nearest(*q, *p, [0.0; 2]) > 25.0);
    }

    #[test]
    fn a_gear_with_flat_tips_is_a_disc_with_one_tooth_joined_round_it() {
        let t = read(&wheel(&[(22.0, -2.5), (22.0, 2.5), (17.5, 5.121), (17.5, 12.879)], &[2], 20)).unwrap();
        assert_eq!((t.count, t.disc, t.cut, t.one.len()), (20, 17.5, false, 4));
        assert!(typed(&t.one), "{:?}", t.one);
        // It starts inside the disc.
        assert!(reach(&t.one[3], [0.0; 2]) < 17.5);
    }

    #[test]
    fn a_gear_with_round_tips_has_one_gap_with_its_floor() {
        let t = read(&wheel(&[(22.0, -2.5), (22.0, 2.5), (17.5, 5.0), (17.5, 13.0)], &[0, 2], 20)).unwrap();
        assert_eq!((t.count, t.disc, t.cut, t.one.len()), (20, 22.0, true, 4));
        assert!(matches!(t.one[1], Curve::Arc { radius, .. } if radius == 17.5), "{:?}", t.one);
    }

    #[test]
    fn a_twisted_gear_is_a_plain_disc_with_one_twisted_tooth() {
        let json = r#"{"schema": "stl-rebuild.program/1", "body_name": "gear", "parameters": [{"name": "turn", "value": 15, "unit": "deg"}],
          "features": [{"id": "Base", "kind": "extrude", "operation": "new",
            "sketch": {"plane": {"world": "XY", "offset": 0}, "loops": [[{"circle": {"center": [0, 0], "radius": 1}}]], "group": true},
            "extent": {"distance": 10, "direction": "positive", "twist": {"angle": "turn", "about": [0, 0]}}}]}"#;
        let gear = |about: P2| {
            let mut program = program::Program::from_json(json).unwrap();
            let Op::Extrude { sketch, extent, .. } = &mut program.features[0].op else { panic!() };
            sketch.loops = vec![wheel(&[(22.0, -2.5), (22.0, 2.5), (17.5, 5.121), (17.5, 12.879)], &[2], 20)];
            extent.twist.as_mut().unwrap().about = about;
            let mut t = Tree { program, gaps: Vec::new(), explained: 1.0, kinds: vec![("Base".into(), "extrude")], chosen: Vec::new() };
            teeth_repeat(&mut t, 0.05);
            t.program
        };
        let p = gear([0.0; 2]);
        let drawn = |k: usize| if let Op::Extrude { sketch, extent, .. } = &p.features[k].op { (sketch.loops[0].len(), sketch.group, extent.twist.is_some()) } else { panic!() };
        assert_eq!((p.features.len(), drawn(0), drawn(1)), (3, (1, false, false), (4, false, true)));
        assert_eq!(p.check(), Ok(()));
        // One that turns about another point is no disc.
        assert_eq!(gear([1.0, 0.0]).features.len(), 1);
    }

    #[test]
    fn a_polygon_a_star_of_six_and_one_a_little_off_have_no_teeth() {
        assert!(read(&wheel(&[(20.0, 0.0)], &[], 16)).is_none());
        // Its corners cut off.
        assert!(read(&wheel(&[(20.0, -5.0), (20.0, 5.0)], &[], 16)).is_none());
        assert!(read(&wheel(&[(20.0, 0.0), (9.0, 30.0)], &[], 6)).is_none());
        let mut star = wheel(&[(25.0, 0.0), (21.0, 15.0)], &[], 12);
        assert!(read(&star).is_some());
        let Curve::Line([_, b]) = &mut star[4] else { panic!() };
        b[0] += 0.1;
        let to = *b;
        let Curve::Line([a, _]) = &mut star[5] else { panic!() };
        *a = to;
        assert!(read(&star).is_none());
    }
}
