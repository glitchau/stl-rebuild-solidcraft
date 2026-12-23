//! A groove that runs out through its lug's end is drawn past that end (decision 129-p11.1).
//!
//! The two ends are one plane in the part, but each angle is typed on its own, so the drawn ends lie
//! a hair apart. That leaves a wall of no use standing across the groove's mouth, too thin for the
//! tester's points and plain to see in SolidCraft's body.

use super::same_axis;
use crate::evaluate::{rotate, to_loop};
use crate::geom::{self, V3};
use crate::program::{Curve, Feature, Op, Operation, Pattern, Plane, Program, Size, Sketch, words};
use std::collections::HashMap;

/// How far apart, in degrees, a groove's end and its lug's may be drawn and still be one end: more
/// than typing the two angles moves them.
const SAME_END: f64 = 0.1;

/// How far past its lug's end a groove is drawn, in degrees: the first of these over which the
/// part has nothing to cut.
const PAST: [f64; 2] = [1.0, 0.5];

/// A part turn drawn either side of its sketch's plane, which holds the axis.
struct Turned<'a> {
    origin: V3,
    dir: V3,
    /// The middle of the turn, square to the axis.
    middle: V3,
    /// Half the turn, in degrees.
    half: f64,
    sketch: &'a Sketch,
}

impl Turned<'_> {
    /// The box round its profile: the least corner, and the greatest.
    fn bounds(&self) -> ([f64; 2], [f64; 2]) {
        let mut b = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        for q in self.sketch.loops.iter().flatten().flat_map(|c| [c.start(), c.end()]) {
            for i in 0..2 {
                b.0[i] = b.0[i].min(q[i]);
                b.1[i] = b.1[i].max(q[i]);
            }
        }
        b
    }

    /// Whether the two turn about one axis, the same way round, with profiles that overlap.
    fn meets(&self, other: &Turned) -> bool {
        let one = same_axis(self.origin, self.dir, other.origin, other.dir) && geom::dot(self.dir, other.dir) > 0.0 && geom::norm(geom::sub(self.origin, other.origin)) <= 1e-6;
        let ((a, b), (c, d)) = (self.bounds(), other.bounds());
        one && (0..2).all(|i| b[i].min(d[i]) - a[i].max(c[i]) > 1e-3)
    }
}

/// How many copies `features` make of the feature `id` round the axis of `turn`, itself among them.
fn copies(features: &[Feature], id: &str, turn: &Turned) -> u32 {
    let of = |f: &Feature| match &f.op {
        Op::Pattern(c) if c.features.iter().any(|x| x == id) => match &c.pattern {
            Pattern::Circular { axis, count, angle: None } if same_axis(axis.origin, axis.dir, turn.origin, turn.dir) => Some(*count),
            _ => None,
        },
        _ => None,
    };
    features.iter().find_map(of).unwrap_or(1).max(1)
}

/// Points all over the profile of `cut`, `inset` inside its outline, as (across the axis, along it).
fn over_profile(cut: &Turned, inset: f64) -> Vec<[f64; 2]> {
    const N: usize = 6;
    let loops: Vec<crate::profile::Loop> = cut.sketch.loops.iter().map(|l| to_loop(l)).collect();
    let (lo, hi) = cut.bounds();
    // The middles of a grid's cells, and its rim, just inside the box.
    let at = |i: usize, k: usize| match k {
        0 => lo[i] + 1.01 * inset,
        N => hi[i] - 1.01 * inset,
        _ => lo[i] + (hi[i] - lo[i]) * k as f64 / N as f64,
    };
    let held = |q: &[f64; 2]| loops.iter().filter(|l| l.contains(*q)).count() % 2 == 1 && loops.iter().all(|l| l.boundary_distance(*q) >= inset);
    (0..=N).flat_map(|i| (0..=N).map(move |k| (i, k))).map(|(i, k)| [at(0, i), at(1, k)]).filter(held).collect()
}

/// `f` as a part turn made by `operation`, its angle by the parameters' `values`.
fn turned<'a>(f: &'a Feature, operation: Operation, values: &HashMap<&str, f64>) -> Option<Turned<'a>> {
    let Op::Revolve { sketch, axis, angle: Some(angle), symmetric: true, operation: made } = &f.op else { return None };
    let Plane::Frame { origin, x_dir, y_dir } = &sketch.plane else { return None };
    let angle = match angle {
        Size::Number(v) => *v,
        Size::Expr(e) => crate::evaluate::expression(e, values).ok()?,
    };
    let holds_axis = geom::norm(geom::sub(*origin, axis.origin)) <= 1e-6 && geom::dot(*y_dir, axis.dir) > 1.0 - 1e-9;
    // The profile is on the side of the axis the plane's x points to.
    let ahead = sketch.loops.iter().flatten().all(|c| c.start()[0] > -1e-6);
    (*made == operation && holds_axis && ahead).then_some(Turned { origin: axis.origin, dir: axis.dir, middle: *x_dir, half: 0.5 * angle, sketch })
}

/// Draws each groove past the ends of the lugs it runs out through, where the part has nothing
/// beyond for it to cut: `material` says whether the STL holds a point, and `tol` is how near its
/// surface that can't be told. Whether any was changed.
pub(super) fn past_open_ends(program: &mut Program, material: &dyn Fn(V3) -> bool, tol: f64) -> bool {
    let values: HashMap<&str, f64> = program.parameters.iter().map(|p| (p.name.as_str(), p.value)).collect();
    // Each groove to redraw: its feature, its new middle and its new angle.
    let mut redrawn: Vec<(usize, V3, f64)> = Vec::new();
    for (k, f) in program.features.iter().enumerate() {
        let Some(cut) = turned(f, Operation::Cut, &values) else { continue };
        // Whether it ends where a lug does, before its middle and after it.
        let mut open = [false; 2];
        for (j, g) in program.features[..k].iter().enumerate() {
            let Some(lug) = turned(g, Operation::Join, &values).filter(|l| cut.meets(l)) else { continue };
            // The lug, then its copies round the axis.
            let count = copies(&program.features[j + 1..k], &g.id, &lug);
            for i in 0..count {
                let turn = std::f64::consts::TAU * f64::from(i) / f64::from(count);
                let middle = rotate(lug.middle, [0.0; 3], lug.dir, turn);
                let apart = geom::dot(geom::cross(cut.middle, middle), cut.dir).atan2(geom::dot(cut.middle, middle)).to_degrees();
                for (side, sign) in [-1.0, 1.0].into_iter().enumerate() {
                    open[side] |= (apart + sign * (lug.half - cut.half)).abs() <= SAME_END;
                }
            }
        }
        if open == [false; 2] {
            continue;
        }
        // Past each open end the groove and its own copies have to find nothing.
        let (count, points) = (copies(&program.features[k + 1..], &f.id, &cut), over_profile(&cut, tol));
        let nothing = |sign: f64, past: f64| {
            // From just past where the two ends may differ.
            let mut turns = (0..count).flat_map(|i| (0..5).map(move |s| (i, 2.0 * SAME_END + (past - 2.0 * SAME_END) * f64::from(s) / 4.0)));
            !points.is_empty()
                && turns.all(|(i, a)| {
                    let turn = std::f64::consts::TAU * f64::from(i) / f64::from(count) + (sign * (cut.half + a)).to_radians();
                    let out = rotate(cut.middle, [0.0; 3], cut.dir, turn);
                    points.iter().all(|q| !material(geom::add(cut.origin, geom::add(geom::scale(out, q[0]), geom::scale(cut.dir, q[1])))))
                })
        };
        let past = |side: usize, sign: f64| if open[side] { PAST.into_iter().find(|&p| nothing(sign, p)).unwrap_or(0.0) } else { 0.0 };
        let (before, after) = (past(0, -1.0), past(1, 1.0));
        let angle = 2.0 * cut.half + before + after;
        if before + after > 0.0 && angle < 359.0 {
            redrawn.push((k, rotate(cut.middle, [0.0; 3], cut.dir, (0.5 * (after - before)).to_radians()), angle));
        }
    }
    let mut changed = false;
    for (k, middle, wider) in redrawn {
        // An angle another feature is drawn from too stays.
        let name = match &program.features[k].op {
            Op::Revolve { angle: Some(Size::Expr(e)), .. } => Some(e.clone()),
            _ => None,
        };
        if let Some(name) = &name {
            let uses = program.features.iter_mut().flat_map(Feature::sizes_mut).filter(|s| matches!(s, Size::Expr(e) if words(e).contains(&name.as_str()))).count();
            match program.parameters.iter_mut().find(|p| p.name == *name) {
                Some(p) if uses == 1 => p.value = wider,
                _ => continue,
            }
        }
        if let Op::Revolve { sketch, angle, .. } = &mut program.features[k].op {
            if name.is_none() {
                *angle = Some(Size::Number(wider));
            }
            if let Plane::Frame { x_dir, .. } = &mut sketch.plane {
                *x_dir = middle;
            }
            changed = true;
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program::{Axis, Copies};

    const Z: V3 = [0.0, 0.0, 1.0];

    /// A part turn about Z of a box from radius `r` and height `h`, from `from` to `to` degrees.
    fn part_turn(id: &str, operation: Operation, r: [f64; 2], h: [f64; 2], from: f64, to: f64) -> Feature {
        let middle = (0.5 * (from + to)).to_radians();
        let corners = [[r[0], h[0]], [r[1], h[0]], [r[1], h[1]], [r[0], h[1]]];
        let lines = (0..4).map(|i| Curve::Line([corners[i], corners[(i + 1) % 4]])).collect();
        let sketch = Sketch::new(Plane::Frame { origin: [0.0; 3], x_dir: [middle.cos(), middle.sin(), 0.0], y_dir: Z }, vec![lines]);
        let op = Op::Revolve { sketch, axis: Axis { origin: [0.0; 3], dir: Z }, angle: Some(Size::Number(to - from)), symmetric: true, operation };
        Feature { id: id.into(), name: None, after: Vec::new(), op, explains: None, confidence: 1.0 }
    }

    /// Three lugs, the first from 0 to 90.002 degrees, and a groove in the lug a third of a turn on.
    fn grooved(h: [f64; 2], from: f64, to: f64) -> Program {
        let mut p = Program::new("Part");
        p.features.push(part_turn("Lug 1", Operation::Join, [10.0, 13.0], [0.0, 8.0], 0.0, 90.002));
        let pattern = Pattern::Circular { axis: Axis { origin: [0.0; 3], dir: Z }, count: 3, angle: None };
        p.features.push(Feature { op: Op::Pattern(Copies { features: vec!["Lug 1".into()], pattern }), ..part_turn("Lug 1 pattern", Operation::Join, [1.0; 2], [0.0; 2], 0.0, 1.0) });
        p.features.push(part_turn("Slot 1", Operation::Cut, [11.0, 13.0], h, from, to));
        p
    }

    /// Where the groove starts and ends, in degrees.
    fn ends(p: &Program) -> [f64; 2] {
        let slot = turned(&p.features[2], Operation::Cut, &HashMap::new()).expect("a groove");
        let middle = slot.middle[1].atan2(slot.middle[0]).to_degrees();
        [middle - slot.half, middle + slot.half]
    }

    #[test]
    fn a_groove_that_runs_out_through_its_lugs_end_is_drawn_past_it() {
        for (from, to, want) in [(125.0, 210.0, [125.0, 211.0]), (120.0, 200.0, [119.0, 200.0]), (120.0, 210.0, [119.0, 211.0])] {
            let mut p = grooved([2.0, 6.0], from, to);
            assert!(past_open_ends(&mut p, &|_| false, 0.05));
            // The middle of a turn past 180 degrees reads as negative.
            let got = ends(&p).map(|a| a.rem_euclid(360.0));
            assert!((0..2).all(|i| (got[i] - want[i]).abs() < 1e-9), "{got:?}, not {want:?}");
        }
    }

    #[test]
    fn a_groove_that_stops_inside_its_lug_or_misses_it_stays() {
        for (h, from, to) in [([2.0, 6.0], 125.0, 205.0), ([8.0, 9.0], 125.0, 210.0)] {
            let mut p = grooved(h, from, to);
            let before = p.clone();
            assert!(!past_open_ends(&mut p, &|_| false, 0.05) && p == before);
        }
    }

    #[test]
    fn a_groove_takes_less_or_nothing_where_the_part_goes_on() {
        // Something stands beside the lug's end from `from` degrees, at the groove's floor alone.
        let beside = |from: f64| move |p: V3| (p[1].atan2(p[0]).to_degrees().rem_euclid(360.0) >= from) && p[0].hypot(p[1]) < 11.4;
        for (from, want) in [(210.7, 210.5), (210.3, 210.0)] {
            let mut p = grooved([2.0, 6.0], 125.0, 210.0);
            past_open_ends(&mut p, &beside(from), 0.05);
            let got = ends(&p)[1].rem_euclid(360.0);
            assert!((got - want).abs() < 1e-9, "{got}, not {want}");
        }
    }

    #[test]
    fn a_groove_is_not_drawn_past_an_end_where_one_of_its_copies_meets_the_part() {
        let mut p = grooved([2.0, 6.0], 125.0, 210.0);
        let pattern = Pattern::Circular { axis: Axis { origin: [0.0; 3], dir: Z }, count: 3, angle: None };
        p.features.push(Feature { op: Op::Pattern(Copies { features: vec!["Slot 1".into()], pattern }), ..part_turn("Slot 1 pattern", Operation::Cut, [1.0; 2], [0.0; 2], 0.0, 1.0) });
        // Beside the next lug's end, at 330 degrees.
        let beside = |p: V3| (330.0..340.0).contains(&p[1].atan2(p[0]).to_degrees().rem_euclid(360.0));
        assert!(!past_open_ends(&mut p, &beside, 0.05) && past_open_ends(&mut p, &|_| false, 0.05));
    }

    #[test]
    fn a_grooves_named_angle_grows_with_it_unless_another_feature_uses_it() {
        let named = |shared: bool| {
            let mut p = grooved([2.0, 6.0], 125.0, 210.0);
            p.parameters.push(crate::program::Parameter { name: "slot_angle".into(), value: 85.0, unit: crate::program::Unit::Deg, role: String::new(), comment: String::new() });
            for k in if shared { vec![0, 2] } else { vec![2] } {
                if let Op::Revolve { angle, .. } = &mut p.features[k].op {
                    *angle = Some(Size::Expr("slot_angle".into()));
                }
            }
            p
        };
        let mut p = named(false);
        assert!(past_open_ends(&mut p, &|_| false, 0.05) && p.parameters[0].value == 86.0, "{:?}", p.parameters);
        let mut p = named(true);
        assert!(!past_open_ends(&mut p, &|_| false, 0.05) && p.parameters[0].value == 85.0);
    }
}
