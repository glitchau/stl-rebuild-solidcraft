//! Sizes that follow the wall a feature stands on (issue #131). A designer draws a lug by how far
//! it stands out of its tube's wall, not by a diameter of its own: a wider tube then takes the lug
//! with it.

use std::collections::HashMap;

use super::{same_axis, world_of};
use crate::geom::{self, V3};
use crate::program::{self, Axis, Constraint, Curve, Dimension, DimensionKind, Extent, ExtentDirection, Feature, Op, Operation, Parameter, Program, Size, Unit};

/// How near two radii are to be one.
const SAME: f64 = 1e-4;

/// A turned radius: a point of its axis and the axis's direction, the radius, and the size that
/// gives it (`base_diameter / 2 - base_wall`).
pub(super) type Radius = (V3, V3, f64, String);

/// A turned wall: its axis, its radius and the size that gives it, a number where nothing names it.
#[derive(Debug, Clone)]
struct Wall {
    origin: V3,
    dir: V3,
    r: f64,
    by: String,
    /// The ends of the line a revolve's wall is drawn by.
    ends: Option<[V3; 2]>,
}

/// `v` without an STL's rounding: to a hundredth of a mm where it is that near one, else a millionth.
fn tidy(v: f64) -> f64 {
    let short = (v * 100.0).round() / 100.0;
    if (v - short).abs() <= SAME { short } else { (v * 1e6).round() / 1e6 }
}

/// A length as a size's text.
fn text(v: f64) -> String {
    format!("{}", tidy(v))
}

/// The size `by` with the size `n` added or taken away: a size taken away before is not added again.
fn stepped(by: &str, out: bool, n: &str) -> String {
    let (sign, back) = if out { ("+", "-") } else { ("-", "+") };
    let undone = format!(" {back} {n}");
    match by.match_indices(&undone).map(|m| m.0).find(|at| by[at + undone.len()..].chars().next().is_none_or(|c| c == ' ')) {
        Some(at) => format!("{}{}", &by[..at], &by[at + undone.len()..]),
        None => format!("{by} {sign} {n}"),
    }
}

fn named(w: &Wall) -> bool {
    !program::words(&w.by).is_empty()
}

/// How far `p` is from `axis`.
fn off_axis(p: V3, axis: (V3, V3)) -> f64 {
    let q = geom::sub(p, axis.0);
    geom::norm(geom::sub(q, geom::scale(axis.1, geom::dot(q, axis.1))))
}

/// Each radius the dimensions of a revolve give, by `value` (an expression's value).
pub(super) fn turned_walls(f: &Feature, value: &dyn Fn(&str) -> Option<f64>) -> Vec<Radius> {
    let mut own: Vec<Radius> = Vec::new();
    let Op::Revolve { sketch, axis, .. } = &f.op else { return own };
    let curves: Vec<&Curve> = sketch.loops.iter().flatten().collect();
    let radius = |q: [f64; 2]| Some(off_axis(world_of(&sketch.plane, q)?, (axis.origin, axis.dir)));
    let sizes = || sketch.dimensions.iter().filter(|d| d.kind == DimensionKind::Distance && !program::words(&d.name).is_empty());
    // Whether a dimension is measured across the axis: one along it is no radius and no step.
    let across = |d: &Dimension| {
        d.along.is_none_or(|a| {
            let q = if a == program::SketchAxis::XAxis { [1.0, 0.0] } else { [0.0, 1.0] };
            world_of(&sketch.plane, [0.0; 2]).zip(world_of(&sketch.plane, q)).is_some_and(|(o, q)| geom::dot(geom::sub(q, o), axis.dir).abs() < 1e-6)
        })
    };
    // From the axis, then a wall from one of those.
    for d in sizes().filter(|d| d.to.is_none() && across(d)) {
        if let (Some(c), Some(v)) = (curves.get(d.curve), value(&d.name))
            && let Some(r) = radius(c.end())
            // An axis at a slant is written to six places: 100 mm along it, a wall's line is a few
            // hundred-thousandths of a mm nearer it or further off.
            && (r - v).abs() <= SAME
        {
            // By the size itself: the curve has the STL's rounding.
            own.push((axis.origin, axis.dir, v, d.name.clone()));
        }
    }
    // Two radii a size apart: across the axis, or the ends of a slope at 45°, whose run along the
    // axis is its rise (a spigot's shoulder).
    let mut steps: Vec<(f64, f64, &str)> = Vec::new();
    for d in sizes() {
        let (Some(c), Some(from), Some(v)) = (curves.get(d.curve), d.to.and_then(|t| curves.get(t)), value(&d.name)) else { continue };
        let slope = sketch.dimensions.iter().any(|a| a.curve == d.curve && a.kind == DimensionKind::Angle && value(&a.name) == Some(45.0));
        let apart = |r: Option<f64>, s: Option<f64>| r.zip(s).filter(|(r, s)| ((r - s).abs() - v).abs() <= 1e-6);
        if let Some((r, s)) = apart(radius(c.end()), radius(from.end())).filter(|_| across(d)).or_else(|| apart(radius(c.start()), radius(c.end())).filter(|_| slope)) {
            steps.push((r, s, &d.name));
        }
    }
    // The length of a line across the axis: the floor between a tube's bore and its spigot.
    for d in sketch.dimensions.iter().filter(|d| d.kind == DimensionKind::Length && !program::words(&d.name).is_empty()) {
        let (Some(c @ Curve::Line(_)), Some(v)) = (curves.get(d.curve), value(&d.name)) else { continue };
        if let Some((r, s)) = radius(c.start()).zip(radius(c.end())).filter(|(r, s)| ((r - s).abs() - v).abs() <= 1e-6) {
            steps.push((r, s, &d.name));
        }
    }
    loop {
        let known = |r: f64| own.iter().find(|w| (w.2 - r).abs() <= 1e-6).map(|w| w.3.clone());
        let next = steps.iter().flat_map(|(r, s, n)| [(*r, *s, *n), (*s, *r, *n)]).find_map(|(r, from, n)| known(from).filter(|_| known(r).is_none()).map(|by| stepped(&by, r > from, n)).map(|by| (value(&by).unwrap_or(r), by)));
        let Some((r, by)) = next else { break };
        own.push((axis.origin, axis.dir, r, by));
    }
    own
}

/// Names a swept rod's path: the length of each leg and the radius of the bends, one name for equal
/// ones (decision 439-p6.1). Only in the last plane it runs in, since what comes after a leg moves
/// with it; and only where nothing but rounds and chamfers follows, which go with their edges.
pub(super) fn path_sizes(program: &mut Program) {
    const MOST: usize = 9;
    let Some((base, rest)) = program.features.split_first_mut() else { return };
    let Op::Sweep(sw) = &mut base.op else { return };
    if sw.operation != Operation::New || !rest.iter().all(|f| matches!(f.op, Op::Fillet(_) | Op::Chamfer(_))) {
        return;
    }
    let Some(path) = sw.paths_mut().last().filter(|p| p.curves.len() <= MOST && p.dimensions.is_empty()) else { return };
    let mut bends: Vec<(f64, String)> = Vec::new();
    let mut legs = 0;
    for (curve, c) in path.curves.iter().enumerate() {
        let (name, kind) = match c {
            Curve::Line([a, b]) => {
                legs += 1;
                let length = (b[0] - a[0]).hypot(b[1] - a[1]);
                (super::add_param(&mut program.parameters, format!("base_leg_{legs}"), length, "sweep.leg", program::Unit::Mm), DimensionKind::Length)
            }
            Curve::Arc { radius, .. } => {
                let name = bends.iter().find(|b| (b.0 - radius).abs() <= SAME).map(|b| b.1.clone()).unwrap_or_else(|| {
                    let name = if bends.is_empty() { "base_bend_radius".to_string() } else { format!("base_bend_{}_radius", bends.len() + 1) };
                    super::add_param(&mut program.parameters, name, *radius, "sweep.bend", program::Unit::Mm)
                });
                bends.push((*radius, name.clone()));
                (name, DimensionKind::Radius)
            }
            Curve::Circle { .. } => return,
        };
        path.dimensions.push(Dimension { name, kind, curve, to: None, along: None });
    }
}

/// Names how high each section of a first loft is, and how far its far end is to the side (decision 441-p2.1). Only
/// where nothing but its Shell, rounds and chamfers follows, which go with its faces and edges.
pub(super) fn loft_sizes(program: &mut Program) {
    let Some((first, rest)) = program.features.split_first_mut() else { return };
    let Op::Loft(l) = &mut first.op else { return };
    if !rest.iter().all(|f| matches!(f.op, Op::Shell(_) | Op::Fillet(_) | Op::Chamfer(_))) {
        return;
    }
    let level = |s: &program::Sketch| if let program::Plane::World { world, offset: Size::Number(v) } = &s.plane { Some((*world, *v)) } else { None };
    let Some((world, from)) = l.sections.first().and_then(level) else { return };
    let Some(levels) = l.sections[1..].iter().map(|s| level(s).filter(|x| x.0 == world && x.1 > from).map(|x| x.1)).collect::<Option<Vec<f64>>>() else { return };
    let last = levels.len();
    for (k, to) in levels.into_iter().enumerate() {
        let name = match k + 1 {
            n if n == last => "base_height".to_string(),
            _ if last == 2 => "base_middle_height".to_string(),
            n => format!("base_middle_{n}_height"),
        };
        let name = super::add_param(&mut program.parameters, name, super::round6(to - from), "loft.height", program::Unit::Mm);
        l.sections[k + 1].plane = program::Plane::World { world, offset: Size::Expr(if from.abs() < 1e-9 { name } else { format!("{} + {name}", text(from)) }) };
    }
    let [low, high] = l.sections.as_mut_slice() else { return };
    // Two circles, one straight to a side of the other, which is on the origin.
    let middle = |s: &program::Sketch| if let [l] = s.loops.as_slice() && let [Curve::Circle { center, .. }] = l.as_slice() { Some(*center) } else { None };
    if let (Some(a), Some(b)) = (middle(low), middle(high))
        && a[0].hypot(a[1]) < 1e-9
        && b[0].abs().min(b[1].abs()) < 1e-9
        && b[0].hypot(b[1]) > 1e-9
    {
        let name = super::add_param(&mut program.parameters, "base_end_offset".to_string(), super::round6(b[0].hypot(b[1])), "loft.offset", program::Unit::Mm);
        high.dimensions.push(Dimension { name, kind: DimensionKind::Distance, curve: 0, to: None, along: None });
    }
}

/// The axes of a sweep's straight legs, and of its bends' ends: a point and a direction each.
pub(super) fn leg_axes(sw: &program::Swept) -> Vec<(V3, V3)> {
    let mut lines: Vec<(&program::Plane, [f64; 2], [f64; 2])> = Vec::new();
    for (plane, c) in sw.paths().flat_map(|p| p.curves.iter().map(move |c| (&p.plane, c))) {
        match c {
            Curve::Line([a, b]) => lines.push((plane, *a, *b)),
            Curve::Arc { center, start, end, .. } => lines.extend([start, end].map(|p| (plane, *p, [p[0] - (p[1] - center[1]), p[1] + (p[0] - center[0])]))),
            Curve::Circle { .. } => {}
        }
    }
    lines
        .iter()
        .filter_map(|(plane, a, b)| {
            let (a, b) = (world_of(plane, *a)?, world_of(plane, *b)?);
            let d = geom::sub(b, a);
            Some((a, geom::scale(d, 1.0 / geom::norm(d).max(1e-12))))
        })
        .collect()
}

/// The round walls of an extruded circle that a size gives: a cap or a disc is as round as a turned
/// one (decision 235-p10.1). By the circles' diameters: axis, radius and `base_diameter / 2`.
pub(super) fn round_walls(f: &Feature, value: &dyn Fn(&str) -> Option<f64>) -> Vec<Radius> {
    let Op::Extrude { sketch, operation: Operation::New | Operation::Join, .. } = &f.op else { return Vec::new() };
    let curves: Vec<&Curve> = sketch.loops.iter().flatten().collect();
    let sized = sketch.dimensions.iter().filter(|d| d.kind == DimensionKind::Diameter && !program::words(&d.name).is_empty());
    sized
        .filter_map(|d| {
            let Curve::Circle { center, radius } = curves.get(d.curve)? else { return None };
            let [o, x, y] = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]].map(|q| world_of(&sketch.plane, q));
            let (o, x, y) = (o?, x?, y?);
            let (at, r) = (world_of(&sketch.plane, *center)?, 0.5 * value(&d.name)?);
            ((r - radius).abs() <= SAME).then(|| (at, geom::cross(geom::sub(x, o), geom::sub(y, o)), r, format!("{} / 2", d.name)))
        })
        .collect()
}

/// Every turned wall of `f`: a full revolve's ([`turned_walls`]; a lug's own faces are no wall) and a sweep's round its legs, those no
/// size names by their number, and the inside a shell gives each wall `before` it.
fn walls_of(f: &Feature, before: &[Vec<Wall>], value: &dyn Fn(&str) -> Option<f64>) -> Vec<Wall> {
    let mut own = Vec::new();
    match &f.op {
        Op::Revolve { sketch, axis, angle: None, .. } => {
            let named = turned_walls(f, value);
            for c in sketch.loops.iter().flatten() {
                let Curve::Line([a, b]) = c else { continue };
                let (Some(p), Some(q)) = (world_of(&sketch.plane, *a), world_of(&sketch.plane, *b)) else { continue };
                let (r, e) = (off_axis(p, (axis.origin, axis.dir)), off_axis(q, (axis.origin, axis.dir)));
                if r > SAME && (r - e).abs() <= SAME {
                    let (r, by) = named.iter().find(|w| (w.2 - r).abs() <= SAME).map_or_else(|| (tidy(r), text(r)), |w| (w.2, w.3.clone()));
                    own.push(Wall { origin: axis.origin, dir: axis.dir, r, by, ends: Some([p, q]) });
                }
            }
        }
        Op::Sweep(sw) if sw.operation != Operation::Cut => {
            let circles: Vec<&Curve> = sw.sketch.loops.iter().flatten().collect();
            for (i, c) in circles.iter().enumerate() {
                let Curve::Circle { radius, .. } = c else { continue };
                let by = sw.sketch.dimensions.iter().find(|d| d.curve == i && d.kind == DimensionKind::Diameter && !program::words(&d.name).is_empty()).map_or_else(
                    || text(*radius),
                    // A bore drawn by its wall is `d - 2 * wall` across.
                    |d| d.name.split_once(" - 2 * ").map_or_else(|| format!("{} / 2", d.name), |(d, wall)| format!("{d} / 2 - {wall}")),
                );
                own.extend(leg_axes(sw).into_iter().map(|(origin, dir)| Wall { origin, dir, r: *radius, by: by.clone(), ends: None }));
            }
        }
        Op::Shell(sh) => {
            let (t, by) = match &sh.thickness {
                Size::Number(v) => (Some(*v), text(*v)),
                Size::Expr(e) => (value(e), e.clone()),
            };
            let Some(t) = t else { return own };
            own.extend(before.iter().flatten().filter(|w| w.r > t + SAME).map(|w| Wall { r: w.r - t, by: format!("{} - {by}", w.by), ..w.clone() }));
        }
        _ => {}
    }
    own
}

/// The sizes measured from a wall in one feature's sketch: each depth named once, by its value.
struct Depths<'a> {
    /// The name's start: `lug_1_depth`.
    key: String,
    params: &'a mut Vec<Parameter>,
    made: Vec<(f64, String)>,
}

impl Depths<'_> {
    /// The size `r` from the axis, from the wall `w`.
    fn from(&mut self, w: &Wall, r: f64) -> String {
        let depth = tidy((r - w.r).abs());
        if depth <= SAME {
            return w.by.clone();
        }
        let name = match self.made.iter().find(|m| (m.0 - depth).abs() <= 1e-6) {
            Some(m) => m.1.clone(),
            None => {
                let n = super::add_param(self.params, self.key.clone(), depth, "profile.size", Unit::Mm);
                self.made.push((depth, n.clone()));
                n
            }
        };
        format!("{} {} {name}", w.by, if r > w.r { "+" } else { "-" })
    }
}

/// Lugs, slots and ribs are measured from the wall they stand on or are cut into (decision
/// 131-p2.1), in place of diameters of their own:
/// - a later revolve's diameters, where one is the wall's or the wall lies between them: a lug's
///   inside is `base_diameter / 2 - base_wall - lug_1_depth`. A groove all the way round only where
///   it is shallow (a fifth of the wall's radius): a deep one keeps the diameter of its floor;
/// - the far side of a rib whose arc lies on the wall ([`super::ends_follow`]).
pub(super) fn from_walls(program: &mut Program) {
    let (mut walls, mut gone) = (Vec::<Vec<Wall>>::new(), Vec::<(usize, String, String)>::new());
    for k in 0..program.features.len() {
        let values: HashMap<String, f64> = program.parameters.iter().map(|p| (p.name.clone(), p.value)).collect();
        let value = |e: &str| crate::evaluate::expression(e, &values.iter().map(|(n, v)| (n.as_str(), *v)).collect()).ok();
        let key = key_of(&program.features[k], "depth");
        let mut depths = Depths { key, params: &mut program.parameters, made: Vec::new() };
        match &mut program.features[k].op {
            Op::Revolve { sketch, axis, angle, operation, .. } if k > 0 => {
                let plane = &sketch.plane;
                let points: Vec<f64> = sketch.loops.iter().flatten().filter_map(|c| Some(off_axis(world_of(plane, c.end())?, (axis.origin, axis.dir)))).collect();
                // Its diameters: the dimension, the radius and the parameter. The tip of a lug that
                // ends in a point is held by its run out from the axis (decision 235-p24.1).
                let out = axial(sketch, axis).map(|a| if a == program::SketchAxis::XAxis { program::SketchAxis::YAxis } else { program::SketchAxis::XAxis });
                let own: Vec<(usize, f64, String)> = sketch
                    .dimensions
                    .iter()
                    .enumerate()
                    .filter(|(_, d)| d.kind == DimensionKind::Distance && d.to.is_none() && (d.along.is_none() || angle.is_some() && d.along == out))
                    .filter_map(|(i, d)| Some((i, value(&d.name)?, d.name.strip_suffix(" / 2")?.to_string())))
                    .collect();
                let (lo, hi) = own.iter().fold((f64::INFINITY, 0.0_f64), |(l, h), o| (l.min(o.1), h.max(o.1)));
                let shallow = |w: &Wall| (w.r - lo).max(hi - w.r) <= 0.2 * w.r;
                // As far as its outline goes: a lug's only diameter may be its outside, clear of the wall.
                let (near, far) = points.iter().fold((lo, hi), |(l, h), r| (l.min(*r), h.max(*r)));
                // A cut drawn on out of the body is measured from the wall it breaks through.
                let mouths = if operation == &Operation::Cut && angle.is_some() { mouths(sketch, axis, lo, hi, &walls) } else { None };
                let stands_on = match operation {
                    _ if mouths.is_some() => None,
                    Operation::Join | Operation::Cut if angle.is_some() => wall_of(&walls, axis, lo, hi).or_else(|| wall_of(&walls, axis, near, far).filter(|_| !own.is_empty())),
                    Operation::Cut => wall_of(&walls, axis, lo, hi).filter(shallow),
                    // A spigot that a slope joins to the wall: a corner of it on the wall, which
                    // none of its diameters is.
                    Operation::Join => points.iter().find_map(|&r| wall_of(&walls, axis, r, r)).filter(|w| shallow(w) && own.iter().all(|o| (o.1 - w.r).abs() > SAME)),
                    _ => None,
                };
                if let Some(m) = mouths {
                    for (i, r, parameter) in own {
                        sketch.dimensions[i].name = m.size(r, &mut depths);
                        gone.push((k, parameter, sketch.dimensions[i].name.clone()));
                    }
                } else if let Some(w) = stands_on {
                    if operation == &Operation::Join && angle.is_none() {
                        slope_keeps_its_run(sketch, axis, w.r);
                    }
                    for (i, r, parameter) in own {
                        // On a wall of its own, else from the wall it stands on.
                        let on = wall_of(&walls, axis, r, r);
                        sketch.dimensions[i].name = depths.from(on.as_ref().unwrap_or(&w), r);
                        gone.push((k, parameter, sketch.dimensions[i].name.clone()));
                    }
                }
                if angle.is_some() {
                    gone.extend(sides_on_walls(sketch, axis, &walls).into_iter().map(|(n, by)| (k, n, by)));
                    if sketch.dimensions.is_empty() {
                        sketch.dimensions = held_from_wall(sketch, axis, &walls);
                    }
                }
            }
            Op::Extrude { sketch, operation: Operation::Join, .. } => {
                let curves: Vec<&Curve> = sketch.loops.iter().flatten().collect();
                // The wall an arc of it lies on, about the sketch's own origin.
                let wall = sketch.dimensions.iter().filter(|d| d.kind == DimensionKind::Radius && !program::words(&d.name).is_empty()).find_map(|d| {
                    let Curve::Arc { center, radius, .. } = curves.get(d.curve)? else { return None };
                    (center[0].hypot(center[1]) <= 1e-6).then(|| Wall { origin: [0.0; 3], dir: [0.0; 3], r: *radius, by: d.name.clone(), ends: None })
                });
                let Some(w) = wall else { walls.push(Vec::new()); continue };
                let mut sides: Vec<Dimension> = Vec::new();
                // A rib between two walls: its ends keep their distance from the axis too.
                let between = sketch.dimensions.iter().filter(|d| {
                    d.kind == DimensionKind::Radius && !program::words(&d.name).is_empty() && matches!(curves.get(d.curve), Some(Curve::Arc { center, .. }) if center[0].hypot(center[1]) <= 1e-6)
                });
                if between.count() > 1 {
                    sides = curves.iter().enumerate().filter_map(|(i, c)| held(i, c)).filter(|s| !sketch.dimensions.iter().any(|d| d.curve == s.curve)).collect();
                }
                // The other side of a thin rib, held at its number by `ends_follow`, goes with the
                // wall; its ends then keep their distance from the axis, as a cut's do.
                for d in sketch.dimensions.iter_mut().filter(|d| d.kind == DimensionKind::Radius && program::words(&d.name).is_empty()) {
                    let Some(Curve::Arc { center, radius, .. }) = curves.get(d.curve) else { continue };
                    if center[0].hypot(center[1]) <= 1e-6 && (radius - w.r).abs() <= 0.2 * w.r {
                        d.name = depths.from(&w, *radius);
                        sides = curves.iter().enumerate().filter_map(|(i, c)| held(i, c)).collect();
                    }
                }
                for (i, c) in curves.iter().enumerate() {
                    if let Some(r) = facing(c)
                        && (r - w.r).abs() > SAME
                        && !sketch.dimensions.iter().chain(&sides).any(|d| d.curve == i || d.to == Some(i))
                    {
                        sides.push(Dimension { name: depths.from(&w, r), kind: DimensionKind::Distance, curve: i, to: None, along: None });
                    }
                }
                // A rib at a slant, one straight side facing the axis: its other sides keep their
                // distance from the axis. Auto-constrain gave them their lengths, and a rib drawn
                // from a wider wall then conflicted.
                let slants = |c: &Curve| matches!(c, Curve::Line([a, b]) if (a[0] - b[0]).abs() > SAME && (a[1] - b[1]).abs() > SAME);
                if curves.iter().any(|c| facing(c).is_some_and(|r| (r - w.r).abs() > SAME)) {
                    let held_too: Vec<Dimension> = curves.iter().enumerate().filter(|(_, c)| slants(c) && facing(c).is_none()).filter_map(|(i, c)| held(i, c)).filter(|s| !sketch.dimensions.iter().chain(&sides).any(|d| d.curve == s.curve)).collect();
                    sides.extend(held_too);
                    // And every side its direction, or auto-constrain gives the rib lengths that
                    // conflict once it stands out further (decision 235-p23.1).
                    let turned: Vec<Dimension> = curves.iter().enumerate().filter(|(_, c)| slants(c)).filter_map(|(i, c)| direction(i, c)).filter(|t| !sketch.dimensions.iter().chain(&sides).any(|d| d.curve == t.curve && d.kind == DimensionKind::Angle)).collect();
                    sides.extend(turned);
                }
                sketch.dimensions.extend(sides);
            }
            _ => {}
        }
        let values: HashMap<&str, f64> = program.parameters.iter().map(|p| (p.name.as_str(), p.value)).collect();
        let own = walls_of(&program.features[k], &walls, &|e| crate::evaluate::expression(e, &values).ok());
        walls.push(own);
    }
    // A cut drawn by one of those diameters is drawn by what took its place.
    for (k, parameter, by) in &gone {
        let half = format!("{parameter} / 2");
        for f in &mut program.features[k + 1..] {
            let (Op::Extrude { sketch, .. } | Op::Revolve { sketch, .. }) = &mut f.op else { continue };
            for d in sketch.dimensions.iter_mut().filter(|d| program::words(&d.name).first() == Some(&parameter.as_str())) {
                if let Some(rest) = d.name.strip_prefix(&half) {
                    d.name = format!("{by}{rest}");
                }
            }
        }
    }
    // The diameters nothing is drawn by any more.
    gone.retain(|(_, n, _)| !uses(program, n));
    program.parameters.retain(|p| !gone.iter().any(|g| g.1 == p.name));
}

/// The sketch axis that a revolve's `axis` runs along.
fn axial(sketch: &program::Sketch, axis: &Axis) -> Option<program::SketchAxis> {
    let o = world_of(&sketch.plane, [0.0; 2])?;
    [([1.0, 0.0], program::SketchAxis::XAxis), ([0.0, 1.0], program::SketchAxis::YAxis)]
        .into_iter()
        .find(|(q, _)| world_of(&sketch.plane, *q).is_some_and(|p| geom::dot(geom::sub(p, o), axis.dir).abs() > 1.0 - 1e-6))
        .map(|a| a.1)
}

/// The slope that joins a spigot to a wall of radius `r` keeps how far it runs along the axis, a
/// number (decision 131-p4c.1). Auto-constrain gave it how far it runs across, and at another angle
/// its wide end then left the end of the tube it stands on.
fn slope_keeps_its_run(sketch: &mut program::Sketch, axis: &Axis, r: f64) {
    let Some(along) = axial(sketch, axis) else { return };
    let k = usize::from(along == program::SketchAxis::YAxis);
    let out = |q: [f64; 2]| world_of(&sketch.plane, q).map_or(f64::INFINITY, |p| off_axis(p, (axis.origin, axis.dir)));
    let curves: Vec<&Curve> = sketch.loops.iter().flatten().collect();
    let n = curves.len();
    let run = sketch.dimensions.iter().filter(|d| d.kind == DimensionKind::Angle).find_map(|d| {
        let Curve::Line([a, b]) = curves.get(d.curve)? else { return None };
        ((out(*a) - r).abs() <= SAME || (out(*b) - r).abs() <= SAME).then(|| (d.curve, (a[k] - b[k]).abs()))
    });
    let Some((i, run)) = run.filter(|r| r.1 > SAME) else { return };
    let before = (i + n - 1) % n;
    if sketch.loops.len() == 1 && !sketch.dimensions.iter().any(|d| d.along == Some(along) && d.curve == i && d.kind == DimensionKind::Distance) {
        sketch.dimensions.push(Dimension { name: text(run), kind: DimensionKind::Distance, curve: i, to: Some(before), along: Some(along) });
    }
}

/// In a turned profile, the end of a slope that is level with the shoulder on the wall's other side
/// is held level with it (decision 131-p4c.1): a wider head's inside slope, 3 mm further out, ran
/// 3 mm further down, and out through that shoulder.
pub(super) fn slopes_hold(program: &mut Program) {
    for f in &mut program.features {
        let Op::Revolve { sketch, axis, angle: None, .. } = &mut f.op else { continue };
        let Some(along) = axial(sketch, axis) else { continue };
        let k = usize::from(along == program::SketchAxis::YAxis);
        let mut held: Vec<Constraint> = Vec::new();
        for lp in &sketch.loops[..sketch.loops.len().min(1)] {
            let n = lp.len();
            // Lines across the axis, and those along it.
            let runs = |i: usize, k: usize| matches!(&lp[i], Curve::Line([a, b]) if (a[k] - b[k]).abs() <= SAME);
            for i in sketch.dimensions.iter().filter(|d| d.kind == DimensionKind::Angle).map(|d| d.curve).filter(|i| *i < n) {
                let has = |c: usize| sketch.constraints.iter().any(|x| matches!(x, Constraint::Level { ends, .. } if ends.contains(&c)));
                let (before, next) = ((i + n - 1) % n, (i + 1) % n);
                // The slope's ends, each the end of a curve, between two walls along the axis.
                if has(i) || has(before) || !runs(before, 1 - k) || !runs(next, 1 - k) {
                    continue;
                }
                let level = |c: usize| lp[c].end()[k];
                let shoulder = |c: usize| (0..n).filter(|&j| j != i && runs(j, k) && (level(j) - level(c)).abs() <= SAME).map(|j| (j + n - 1) % n).find(|&j| j != c);
                if let Some((c, j)) = [before, i].into_iter().find_map(|c| shoulder(c).map(|j| (c, j))) {
                    held.push(Constraint::Level { ends: [c, j], along });
                }
            }
        }
        sketch.constraints.extend(held);
    }
}

/// A turned profile with no line level with the sketch's origin is held along its turning axis where later
/// features stand on it (decision 235-p22.1). Auto-constrain held it at its first point: a funnel at
/// the tip of its spout, so that every size moved its rim away from the tab there and the tab's hole.
pub(super) fn levels_hold(program: &mut Program) {
    for k in 0..program.features.len() {
        let (before, later) = program.features.split_at_mut(k + 1);
        let Op::Revolve { sketch, axis, angle: None, .. } = &mut before[k].op else { continue };
        let Some(along) = axial(sketch, axis) else { continue };
        let i = usize::from(along == program::SketchAxis::YAxis);
        let curves: Vec<&Curve> = sketch.loops.iter().flatten().collect();
        let level = |c: &Curve| matches!(c, Curve::Line([a, b]) if (a[i] - b[i]).abs() <= SAME).then(|| c.end()[i]);
        // One already held: a line across is level with the origin, or a size gives its height. A
        // corner that happens to be level with the origin holds nothing.
        if curves.iter().any(|c| level(c).is_some_and(|h| h.abs() <= SAME)) || sketch.dimensions.iter().any(|d| d.kind == DimensionKind::Distance && d.to.is_none() && d.along == Some(along)) {
            continue;
        }
        let height = |p: V3| geom::dot(p, axis.dir);
        // The heights where later features start: a sketch's plane across the axis, a hole's mouth.
        let starts: Vec<f64> = later
            .iter()
            .filter_map(|f| match &f.op {
                Op::Extrude { sketch, .. } => {
                    let [o, x, y] = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]].map(|q| world_of(&sketch.plane, q));
                    let (o, x, y) = (o?, x?, y?);
                    ((height(x) - height(o)).abs() <= 1e-6 && (height(y) - height(o)).abs() <= 1e-6).then(|| height(o))
                }
                Op::Hole(h) => {
                    let at = height(*h.at.first()?);
                    h.at.iter().all(|p| (height(*p) - at).abs() <= SAME).then_some(at)
                }
                _ => None,
            })
            .collect();
        let stand = |c: &Curve| level(c).and_then(|_| world_of(&sketch.plane, c.end())).map_or(0, |p| starts.iter().filter(|s| (**s - height(p)).abs() <= 1e-3).count());
        // The first of those with the most.
        let best = (0..curves.len()).rev().max_by_key(|&c| stand(curves[c])).filter(|&c| stand(curves[c]) > 0);
        if let Some(c) = best {
            let name = text(curves[c].end()[i].abs());
            sketch.dimensions.push(Dimension { name, kind: DimensionKind::Distance, curve: c, to: None, along: Some(along) });
        }
    }
}

/// A corner of a turned base: the curve that ends there, how far along the axis it is, and how far
/// from the axis.
struct Corner {
    curve: usize,
    level: f64,
    r: f64,
}

/// What stands level with a corner of a turned base stays level with it (decision 131-p4l.1): a lug
/// on a tube's inner ledge, a bore that ends at one. The base's own sizes move its corners along the
/// axis (a wider tube makes a 45 degree shoulder higher), and no one size says where they are. So
/// the base's sketch measures the corner, and the lug's or the bore's place is that measure.
pub(super) fn levels_follow(program: &mut Program) {
    let Some((base, rest)) = program.features.split_first_mut() else { return };
    let key = key_of(base, "level");
    let Op::Revolve { sketch, axis, angle: None, .. } = &mut base.op else { return };
    let Some(along) = axial(sketch, axis) else { return };
    let k = usize::from(along == program::SketchAxis::YAxis);
    let place = |plane: &program::Plane, q: [f64; 2]| world_of(plane, q).map(|p| geom::dot(geom::sub(p, axis.origin), axis.dir));
    // Along the axis a place is the sketch's own number: its origin is level with the axis's.
    let own = |plane: &program::Plane, k: usize| place(plane, [0.0; 2]).is_some_and(|o| o.abs() <= 1e-9) && place(plane, if k == 0 { [1.0, 0.0] } else { [0.0, 1.0] }).is_some_and(|v| v > 0.0);
    if !own(&sketch.plane, k) {
        return;
    }
    let curves: Vec<&Curve> = sketch.loops.iter().flatten().collect();
    let corners: Vec<Corner> = curves.iter().enumerate().map(|(curve, c)| Corner { curve, level: c.end()[k], r: c.end()[1 - k].abs() }).filter(|c| c.level > SAME).collect();
    // The corner at a level, the nearest to `r` from the axis.
    let at = |v: f64, r: f64| corners.iter().filter(|c| (c.level - v).abs() <= SAME).min_by(|a, b| (a.r - r).abs().total_cmp(&(b.r - r).abs()));
    // A line from the base's foot that a length names is that long: the length says where its end is.
    let lengths: Vec<(f64, String)> = sketch.dimensions.iter().filter(|d| d.kind == DimensionKind::Length).filter_map(|d| match curves.get(d.curve)? {
        Curve::Line([a, b]) if a[k].abs().min(b[k].abs()) <= SAME && (a[1 - k] - b[1 - k]).abs() <= SAME => Some((a[k].max(b[k]), d.name.clone())),
        _ => None,
    }).collect();
    let mut made: Vec<(usize, f64, String)> = Vec::new();
    let mut by = |c: &Corner| {
        if let Some((_, n)) = lengths.iter().find(|l| (l.0 - c.level).abs() <= SAME) {
            return n.clone();
        }
        if let Some((_, _, n)) = made.iter().find(|m| (m.1 - c.level).abs() <= SAME && m.0 == c.curve) {
            return n.clone();
        }
        let name = if made.is_empty() { key.clone() } else { format!("{key}_{}", made.len() + 1) };
        made.push((c.curve, c.level, name.clone()));
        name
    };
    for f in rest {
        match &mut f.op {
            Op::Revolve { sketch: lug, axis: a, .. } if same_axis(axis.origin, axis.dir, a.origin, a.dir) => {
                let Some(along) = axial(lug, a) else { continue };
                let k = usize::from(along == program::SketchAxis::YAxis);
                if !own(&lug.plane, k) {
                    continue;
                }
                let ends: Vec<[f64; 2]> = lug.loops.iter().flatten().map(Curve::end).collect();
                // Its corner that is level with one of the base's: the nearest to it.
                let level = ends.iter().enumerate().filter_map(|(i, q)| at(q[k], q[1 - k].abs()).map(|c| (i, c, (c.r - q[1 - k].abs()).abs()))).min_by(|a, b| (a.2 / SAME).round().total_cmp(&(b.2 / SAME).round()));
                let Some((i, c, _)) = level else { continue };
                let places = |d: &Dimension| d.kind == DimensionKind::Distance && d.along == Some(along) && d.to.is_none();
                if lug.dimensions.iter().any(|d| places(d) && !program::words(&d.name).is_empty()) {
                    continue;
                }
                let n = by(c);
                // Its other heights keep how far they are from that corner.
                let mut held = false;
                for d in lug.dimensions.iter_mut().filter(|d| places(d)) {
                    let Some(q) = ends.get(d.curve) else { continue };
                    let off = q[k] - c.level;
                    d.name = if off.abs() <= SAME { n.clone() } else { format!("{n} {} {}", if off > 0.0 { "+" } else { "-" }, text(off.abs())) };
                    held = true;
                }
                if !held {
                    lug.dimensions.push(Dimension { name: n, kind: DimensionKind::Distance, curve: i, to: None, along: Some(along) });
                }
            }
            Op::Extrude { sketch: cut, extent, .. } if cut.face.is_none() => {
                let program::Plane::World { world, offset: Size::Number(v) } = &cut.plane else { continue };
                let (n, v) = (world.axes().0, *v);
                // From the base's own plane of zero, square to its axis and the same way.
                if axis.origin != [0.0; 3] || geom::dot(n, axis.dir) < 1.0 - 1e-9 {
                    continue;
                }
                let Some(r) = span(&cut.loops).map(|(lo, hi)| 0.5 * (hi[0] - lo[0])) else { continue };
                let Some(from) = at(v, r) else { continue };
                let far = match (&extent.distance, extent.direction) {
                    (Some(Size::Number(d)), program::ExtentDirection::Positive) => at(v + d, r),
                    (Some(Size::Number(d)), program::ExtentDirection::Negative) => at(v - d, r),
                    _ => None,
                };
                let from = by(from);
                if let Some(far) = far {
                    let far = by(far);
                    extent.distance = Some(Size::Expr(if extent.direction == program::ExtentDirection::Negative { format!("{from} - {far}") } else { format!("{far} - {from}") }));
                }
                cut.plane = program::Plane::World { world: *world, offset: Size::Expr(from) };
            }
            _ => {}
        }
    }
    for (end, value, name) in made {
        sketch.constraints.push(Constraint::Measured { end, along, name: name.clone() });
        program.parameters.push(Parameter { name, value: tidy(value), role: program::MEASURED.into(), comment: String::new(), unit: Unit::Mm });
    }
}

/// Two sides of a slot or a lug that are held as far to either side of the sketch's origin, by a
/// number each, are half its width each (decision 442-p6.1): the slot of a bayonet is 16 wide, and
/// not 8 and 8.
pub(super) fn widths_named(program: &mut Program) {
    let Program { features, parameters, .. } = program;
    for f in features {
        let key = key_of(f, "across");
        let Op::Extrude { sketch, .. } = &mut f.op else { continue };
        let curves: Vec<&Curve> = sketch.loops.iter().flatten().collect();
        // Each side held by a number: which way it faces from the origin, and how far off it is.
        let sides: Vec<(usize, [f64; 2], f64)> = sketch
            .dimensions
            .iter()
            .enumerate()
            .filter(|(_, d)| d.kind == DimensionKind::Distance && d.to.is_none() && d.along.is_none())
            .filter_map(|(k, d)| {
                let (Curve::Line([a, b]), Ok(v)) = (curves.get(d.curve)?, d.name.trim().parse::<f64>()) else { return None };
                let long = (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-9);
                let n = [(b[1] - a[1]) / long, (a[0] - b[0]) / long];
                let off = n[0] * a[0] + n[1] * a[1];
                (v > SAME).then_some((k, n.map(|c| c * off.signum()), v))
            })
            .collect();
        let mut widths: Vec<(f64, String)> = Vec::new();
        for (at, (i, m, v)) in sides.iter().enumerate() {
            let Some((j, ..)) = sides[..at].iter().find(|(_, n, w)| (v - w).abs() <= 1e-6 && (m[0] + n[0]).hypot(m[1] + n[1]) <= 1e-6) else { continue };
            if !super::outline::is_round(2.0 * v) {
                continue;
            }
            let name = widths.iter().find(|w| (w.0 - v).abs() <= 1e-6).map(|w| w.1.clone()).unwrap_or_else(|| super::add_param(parameters, key.clone(), tidy(2.0 * v), "profile.size", Unit::Mm));
            for k in [*i, *j] {
                sketch.dimensions[k].name = format!("{name} / 2");
            }
            widths.push((*v, name));
        }
    }
}

/// A turned part's ball end has half the diameter that it rounds as its radius (decision 521-p1.1):
/// with a size of its own, a wider pin had slanted sides, or none at all.
pub(super) fn ball_ends_follow(program: &mut Program) {
    let values: HashMap<String, f64> = program.parameters.iter().map(|p| (p.name.clone(), p.value)).collect();
    let mut left: Vec<String> = Vec::new();
    for f in &mut program.features {
        let Op::Revolve { sketch, axis, angle: None, .. } = &mut f.op else { continue };
        let [lp] = &sketch.loops[..] else { continue };
        let n = lp.len();
        let out = |q: [f64; 2]| world_of(&sketch.plane, q).map_or(f64::INFINITY, |p| off_axis(p, (axis.origin, axis.dir)));
        // The dimension that gives how far off the axis a line along it is.
        let side = |i: usize| {
            let Curve::Line([a, b]) = &lp[i] else { return None };
            let d = sketch.dimensions.iter().find(|d| d.curve == i && d.to.is_none() && d.kind == DimensionKind::Distance && d.name.ends_with(" / 2"))?;
            ((out(*a) - out(*b)).abs() <= SAME).then(|| (out(*a), d.name.clone()))
        };
        let mut to: Vec<(usize, String)> = Vec::new();
        for (k, d) in sketch.dimensions.iter().enumerate().filter(|(_, d)| d.kind == DimensionKind::Radius && d.curve < n) {
            let Curve::Arc { center, radius, .. } = &lp[d.curve] else { continue };
            if out(*center) > SAME || !values.contains_key(&d.name) {
                continue;
            }
            let ends = [(d.curve + n - 1) % n, (d.curve + 1) % n];
            if let Some((_, name)) = ends.into_iter().filter_map(side).find(|(r, _)| (r - radius).abs() <= SAME) {
                to.push((k, name));
            }
        }
        for (k, name) in to {
            left.push(std::mem::replace(&mut sketch.dimensions[k].name, name));
        }
    }
    left.retain(|n| !still_used(program, n));
    program.parameters.retain(|p| !left.contains(&p.name));
}

/// Whether anything in `program` names the size `name`.
fn still_used(program: &mut Program, name: &str) -> bool {
    program.features.iter_mut().any(|f| {
        let mut sketches: Vec<&program::Sketch> = Vec::new();
        match &f.op {
            Op::Extrude { sketch, .. } | Op::Revolve { sketch, .. } => sketches.push(sketch),
            Op::Loft(_) | Op::Sweep(_) => return true,
            _ => {}
        }
        sketches.iter().any(|s| s.dimensions.iter().any(|d| program::words(&d.name).contains(&name))) || f.sizes_mut().iter().any(|s| matches!(s, Size::Expr(e) if program::words(e).contains(&name)))
    })
}

/// A side between two arcs about the sketch's origin points at the origin, whatever their radii
/// (decision 521-p1.1). Lines along the sketch's axes are held already.
pub(super) fn sides_radial(program: &mut Program) {
    for f in &mut program.features {
        let (Op::Extrude { sketch, .. } | Op::Revolve { sketch, .. }) = &mut f.op else { continue };
        let mut held = Vec::new();
        let mut first = 0;
        for lp in &sketch.loops {
            let n = lp.len();
            let about = |c: &Curve| matches!(c, Curve::Arc { center, .. } if center[0].hypot(center[1]) <= SAME);
            for (i, c) in lp.iter().enumerate() {
                let Curve::Line([a, b]) = c else { continue };
                let d = [b[0] - a[0], b[1] - a[1]];
                let long = d[0].hypot(d[1]);
                let slanted = d[0].abs() > SAME && d[1].abs() > SAME;
                if slanted && about(&lp[(i + n - 1) % n]) && about(&lp[(i + 1) % n]) && ((a[0] * d[1] - a[1] * d[0]) / long).abs() <= SAME {
                    held.push(Constraint::Radial(first + i));
                }
            }
            first += n;
        }
        sketch.constraints.extend(held);
    }
}

/// A side that touches an arc about the sketch's origin, with the arc's own size as its distance, is
/// held by the touch alone (decision 521-p1.1). The one size given twice left their corner free to
/// slide a little along the side: 0.0002 mm off, the cut beside it was refused.
pub(super) fn sides_touch(program: &mut Program) {
    for f in &mut program.features {
        let (Op::Extrude { sketch, .. } | Op::Revolve { sketch, .. }) = &mut f.op else { continue };
        let mut first = 0;
        for lp in &sketch.loops {
            let n = lp.len();
            for (i, c) in lp.iter().enumerate() {
                let Curve::Line([a, b]) = c else { continue };
                let line = first + i;
                let Some(k) = sketch.dimensions.iter().position(|d| d.curve == line && d.to.is_none() && d.kind == DimensionKind::Distance) else { continue };
                // The arc beside it, and the corner where they meet.
                let touched = [((i + n - 1) % n, a, b), ((i + 1) % n, b, a)].into_iter().find(|&(j, at, far)| {
                    matches!(&lp[j], Curve::Arc { center, .. } if center[0].hypot(center[1]) <= SAME)
                        && ((far[0] - at[0]) * at[0] + (far[1] - at[1]) * at[1]).abs() <= SAME * at[0].hypot(at[1])
                        && sketch.dimensions.iter().any(|d| d.curve == first + j && d.kind == DimensionKind::Radius && d.name == sketch.dimensions[k].name)
                });
                if let Some((j, ..)) = touched {
                    sketch.dimensions.remove(k);
                    sketch.constraints.push(Constraint::Tangent([first + j, line]));
                }
            }
            first += n;
        }
    }
}

/// How many there are in a ring, a row or a grid of three or more is a size, such as `hole_1_count`
/// (decisions 442-p7.1 and 442-p9.1). In a row or a grid only where one more has its place on the part
/// ([`next_fits`]); in a ring that is asked of holes only: they have a count where one more has something to drill into too, as `solid` says of a point: four
/// holes in the arms of a cross are four.
pub(super) fn counts_named(program: &mut Program, solid: &dyn Fn(V3) -> bool) {
    let Program { features, parameters, .. } = program;
    let values: HashMap<String, f64> = parameters.iter().map(|p| (p.name.clone(), p.value)).collect();
    let value = |s: &Size| match s {
        Size::Number(v) => Some(*v),
        Size::Expr(e) => crate::evaluate::expression(e, &values.iter().map(|(n, v)| (n.as_str(), *v)).collect()).ok(),
    };
    // Which ways of each feature's row or grid have room for one more.
    let room: Vec<[bool; 2]> = features
        .iter()
        .map(|f| {
            let (of, pattern): (Vec<&Op>, _) = match &f.op {
                Op::Pattern(c) => (features.iter().filter(|g| c.features.contains(&g.id)).map(|g| &g.op).collect(), &c.pattern),
                Op::Hole(h) => (vec![&f.op], h.pattern.as_ref()?),
                _ => return None,
            };
            Some([0, 1].map(|way| next_fits(&of, pattern, way, parameters, &value, solid)))
        })
        .map(|r| r.unwrap_or_default())
        .collect();
    let mates = ring_mates(features, parameters);
    for k in 0..features.len() {
        // The ring it stands on comes first, and has its count by now.
        if let Some(count) = mates[k].and_then(|m| match ring_of(&features[m].op) {
            Some(program::Pattern::Circular { counted, .. }) => counted.clone(),
            _ => None,
        }) {
            if let Op::Pattern(program::Copies { pattern, .. }) | Op::Hole(program::Hole { pattern: Some(pattern), .. }) = &mut features[k].op
                && let program::Pattern::Circular { counted: counted @ None, .. } = pattern
            {
                *counted = Some(count);
            }
            continue;
        }
        let (f, room) = (&mut features[k], room[k]);
        if let Op::Hole(h) = &f.op
            && !one_more_fits(h, &value, solid)
        {
            continue;
        }
        // `Holes 1` has its other sizes as `hole_1_…`.
        let key = f.id.trim_end_matches(" pattern").to_lowercase().replace(' ', "_").replace("holes_", "hole_");
        let (Op::Pattern(program::Copies { pattern, .. }) | Op::Hole(program::Hole { pattern: Some(pattern), .. })) = &mut f.op else { continue };
        let mut named = |count: u32| Some(Size::Expr(super::add_param(parameters, format!("{key}_count"), f64::from(count), "pattern.count", Unit::Count)));
        match pattern {
            program::Pattern::Circular { count, counted: counted @ None, .. } if *count > 2 => *counted = named(*count),
            program::Pattern::Grid { count1, count2, counted, .. } => {
                for ((count, counted), room) in [Some(*count1), *count2].into_iter().zip(counted).zip(room) {
                    if let Some(n) = count.filter(|n| *n > 2 && room) {
                        *counted = named(n);
                    }
                }
            }
            program::Pattern::Circular { .. } => {}
        }
    }
}

/// The ring a feature makes, if it is one.
fn ring_of(op: &Op) -> Option<&program::Pattern> {
    match op {
        Op::Pattern(c) => Some(&c.pattern),
        Op::Hole(h) => h.pattern.as_ref(),
        _ => None,
    }
}

/// For each ring, the first ring before it whose copies it stands on: as many, round the same axis, and
/// something round in each runs along the same line, as a groove round a branch or a hole through a
/// lug does (decision 442-p7.2).
fn ring_mates(features: &[Feature], parameters: &[Parameter]) -> Vec<Option<usize>> {
    let on_line = |p: V3, (o, n): (V3, V3)| geom::norm(geom::cross(geom::sub(p, o), n)) < 1e-3;
    let same = |a: (V3, V3), b: (V3, V3)| geom::norm(geom::cross(a.1, b.1)) < 1e-3 && on_line(a.0, b);
    type Ring = ((V3, V3), u32, Vec<(V3, V3)>);
    let rings: Vec<Option<Ring>> = features
        .iter()
        .map(|f| {
            let program::Pattern::Circular { axis, count, angle: None, .. } = ring_of(&f.op)? else { return None };
            let axis = (axis.origin, geom::unit(axis.dir)?);
            let mut rounds = Vec::new();
            match &f.op {
                Op::Pattern(c) => features.iter().filter(|g| c.features.contains(&g.id)).for_each(|g| rounds_of(&g.op, parameters, &mut rounds)),
                op => rounds_of(op, parameters, &mut rounds),
            }
            // What turns about the ring's own axis says nothing of where a copy is.
            rounds.retain(|r| !same(*r, axis));
            Some((axis, *count, rounds))
        })
        .collect();
    let mate = |k: usize| {
        let (axis, count, rounds) = rings[k].as_ref()?;
        (0..k).find(|&j| rings[j].as_ref().is_some_and(|(a, c, under)| c == count && same(*a, *axis) && rounds.iter().any(|r| under.iter().any(|u| same(*r, *u)))))
    };
    (0..features.len()).map(mate).collect()
}

/// How far apart the two holes of a pair are is a size, where they are in line with one of the
/// world's axes and that is a round number (decision 442-p8.1). A hole in the middle of something
/// round (a boss, a link's end) stays there: apart from it, it would leave its place.
pub(super) fn pairs_named(program: &mut Program) {
    let Program { features, parameters, .. } = program;
    let mut rounds: Vec<(V3, V3)> = Vec::new();
    for f in features {
        let before = rounds.len();
        rounds_of(&f.op, parameters, &mut rounds);
        let key = f.id.to_lowercase().replace(' ', "_").replace("holes_", "hole_");
        let Op::Hole(h) = &mut f.op else { continue };
        let (None, None, [a, b]) = (&h.pattern, &h.spacing, &h.at[..]) else { continue };
        let run = geom::sub(*b, *a);
        let apart = geom::norm(run);
        let held = |p: V3| {
            rounds[..before].iter().any(|(o, n)| {
                let off = geom::sub(p, *o);
                h.direction.is_some_and(|d| geom::norm(geom::cross(d, *n)) < 1e-3) && geom::norm(geom::sub(off, geom::scale(*n, geom::dot(off, *n)))) < 1e-3
            })
        };
        if run.iter().filter(|r| r.abs() > 1e-6).count() == 1 && super::outline::is_round(apart) && !held(*a) && !held(*b) {
            h.spacing = Some(Size::Expr(super::add_param(parameters, format!("{key}_spacing"), tidy(apart), "pattern.spacing", Unit::Mm)));
        }
    }
}

/// The middles of what is round in a feature, each a point and the way its axis runs.
fn rounds_of(op: &Op, parameters: &[Parameter], rounds: &mut Vec<(V3, V3)>) {
    if let Op::Extrude { sketch, .. } = op {
        let (x, y) = match &sketch.plane {
            program::Plane::World { world, .. } => (world.axes().1, world.axes().2),
            program::Plane::Frame { x_dir, y_dir, .. } | program::Plane::Moved { x_dir, y_dir, .. } => (*x_dir, *y_dir),
        };
        let Some(n) = geom::unit(geom::cross(x, y)) else { return };
        let plane = super::numbered(parameters, &sketch.plane);
        for c in sketch.loops.iter().flatten() {
            if let Curve::Arc { center, .. } | Curve::Circle { center, .. } = c {
                rounds.extend(world_of(&plane, *center).map(|p| (p, n)));
            }
        }
    }
    let (at, dir) = match op {
        Op::Revolve { axis, .. } => (vec![axis.origin], Some(axis.dir)),
        Op::Hole(h) => (h.at.clone(), h.direction),
        _ => return,
    };
    if let Some(d) = dir.and_then(geom::unit) {
        rounds.extend(at.into_iter().map(|p| (p, d)));
    }
}

/// Whether a row or a grid of the features `of` has room for one more along its first or second
/// direction (`way`): where that one would go, the part is the same all round as at the last copy,
/// and what the copy adds or cuts is not there yet.
fn next_fits(of: &[&Op], pattern: &program::Pattern, way: usize, parameters: &[Parameter], value: &dyn Fn(&Size) -> Option<f64>, solid: &dyn Fn(V3) -> bool) -> bool {
    let program::Pattern::Grid { dir1, count1, spacing1, dir2, count2, spacing2, centred: false, skip, .. } = pattern else { return false };
    let step = |dir: &V3, spacing: &Size| Some(geom::scale(geom::unit(*dir)?, value(spacing)?));
    let second = dir2.as_ref().zip(spacing2.as_ref()).and_then(|(d, s)| step(d, s));
    let (Some(first), true) = (step(dir1, spacing1), skip.is_empty()) else { return false };
    let (along, n, beside, m) = match (way, second, *count2) {
        (0, _, _) => (first, *count1, second.unwrap_or_default(), count2.unwrap_or(1)),
        (_, Some(second), Some(n)) => (second, n, first, *count1),
        _ => return false,
    };
    // A hole in a copied boss is in the next one too, so only the boss is asked.
    let joins = |op: &Op| matches!(op, Op::Extrude { operation: Operation::Join, .. });
    let asked: Vec<&Op> = if of.iter().any(|op| joins(op)) { of.iter().copied().filter(|op| joins(op)).collect() } else { of.to_vec() };
    let Some(samples) = asked.iter().map(|op| round_and_in(op, parameters, value)).collect::<Option<Vec<_>>>() else { return false };
    !samples.is_empty()
        && (0..m).all(|j| {
            let last = geom::add(geom::scale(along, f64::from(n - 1)), geom::scale(beside, f64::from(j)));
            let next = geom::add(last, along);
            samples.iter().zip(&asked).all(|((round, within), op)| {
                let at = |p: &V3, by: V3| solid(geom::add(*p, by));
                // What the feature leaves behind: material where it joins, none where it cuts.
                let made: Vec<&V3> = within.iter().filter(|p| at(p, last) == joins(op)).collect();
                !made.is_empty() && made.iter().all(|p| at(p, next) != joins(op)) && round.iter().all(|p| at(p, last) == at(p, next))
            })
        })
}

/// Points round a feature's first copy, a little outside its outline, near both its ends and past them,
/// and points in it.
fn round_and_in(op: &Op, parameters: &[Parameter], value: &dyn Fn(&Size) -> Option<f64>) -> Option<(Vec<V3>, Vec<V3>)> {
    const PAST: f64 = 0.3;
    // The outline about its middle, the way it runs, and from where to where.
    let (outline, middle, up, [from, to]) = match op {
        Op::Hole(h) => {
            let (into, wide) = (geom::unit(h.direction?)?, value(&h.diameter)?);
            let side = geom::scale(crate::recognise::Frame::along(into).x, 0.5 * wide);
            let ring = |p: &V3| (0..8).map(|i| geom::add(*p, crate::evaluate::rotate(side, [0.0; 3], into, f64::from(i) * std::f64::consts::FRAC_PI_4))).collect::<Vec<V3>>();
            let [at] = h.at[..] else { return None };
            (ring(&at), at, into, [0.0, 2.0 * PAST])
        }
        Op::Extrude { sketch, extent, .. } => {
            let plane = super::numbered(parameters, &sketch.plane);
            let [o, x, y] = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]].map(|q| world_of(&plane, q));
            let up = geom::unit(geom::cross(geom::sub(x?, o?), geom::sub(y?, o?)))?;
            // Cut through all: only near the sketch is known to be the feature's.
            let deep = extent.distance.as_ref().map_or(Some(2.0 * PAST), value)?;
            let ends = match extent.direction {
                program::ExtentDirection::Positive => [0.0, deep],
                program::ExtentDirection::Negative => [-deep, 0.0],
                program::ExtentDirection::Symmetric => [-0.5 * deep, 0.5 * deep],
            };
            let (lo, hi) = span(&sketch.loops)?;
            let points = sketch.loops.first()?.iter().flat_map(|c| match c {
                Curve::Line([a, b]) => (0..4).map(|i| f64::from(i) / 4.0).map(|t| [0, 1].map(|k| a[k] + t * (b[k] - a[k]))).collect(),
                c => along_curve(c),
            });
            (points.filter_map(|q| world_of(&plane, q)).collect(), world_of(&plane, [0.5 * (lo[0] + hi[0]), 0.5 * (lo[1] + hi[1])])?, up, ends)
        }
        _ => return None,
    };
    let moved = |by: f64, high: f64| -> Vec<V3> {
        outline
            .iter()
            .filter_map(|p| {
                let out = geom::sub(*p, middle);
                Some(geom::add(geom::add(*p, geom::scale(geom::unit(out)?, by.max(-0.5 * geom::norm(out)))), geom::scale(up, high)))
            })
            .collect()
    };
    let half = 0.5 * (from + to);
    Some(([from - PAST, from + PAST, half, to - PAST, to + PAST].into_iter().flat_map(|h| moved(PAST, h)).collect(), moved(-PAST, half)))
}

/// Whether each hole of `h`'s ring starts in the part with one hole more in it. The part is taken as
/// it was before the ring was drilled.
fn one_more_fits(h: &program::Hole, value: &dyn Fn(&Size) -> Option<f64>, solid: &dyn Fn(V3) -> bool) -> bool {
    let (Some(program::Pattern::Circular { axis, count, angle, .. }), Some(into)) = (&h.pattern, h.direction) else { return true };
    let (Some(turn), Some(into), Some(wide)) = (geom::unit(axis.dir), geom::unit(into), value(&h.diameter)) else { return false };
    let Some(spread) = angle.as_ref().map_or(Some(None), |a| value(a).map(Some)) else { return false };
    let below: Vec<V3> = h.at.iter().map(|p| geom::add(*p, geom::scale(into, 0.1))).collect();
    // The places of a ring of `n`: over a full turn, or from the first to the last.
    let ring = |n: u32| {
        let each = spread.map_or(360.0 / f64::from(n), |a| a / f64::from(n - 1));
        let below = &below;
        (0..n).flat_map(move |k| below.iter().map(move |p| crate::evaluate::rotate(*p, axis.origin, turn, (each * f64::from(k)).to_radians()))).collect::<Vec<V3>>()
    };
    let drilled = ring(*count);
    let there = |q: V3| solid(q) || drilled.iter().any(|d| geom::norm(geom::sub(q, *d)) <= 0.5 * wide + 0.1);
    let side = geom::scale(crate::recognise::Frame::along(into).x, 0.6 * wide);
    let round = |q: V3| (0..8).filter(|i| there(geom::add(q, crate::evaluate::rotate(side, [0.0; 3], into, f64::from(*i) * std::f64::consts::FRAC_PI_4)))).count();
    // Where another hole is already, the part is round it.
    *count > 1 && ring(count + 1).into_iter().all(|q| there(q) || round(q) > 5)
}

/// The corners that a plate's full round leaves to be cut away go with the plate's thickness
/// (decision 131-p4l.2): the cut's arcs are half as thick as the plate, and touch its end where they
/// did. Drawn by numbers, a thicker plate kept a ledge above its round end.
pub(super) fn round_ends_follow(program: &mut Program) {
    let values: HashMap<String, f64> = program.parameters.iter().map(|p| (p.name.clone(), p.value)).collect();
    let value = |e: &str| crate::evaluate::expression(e, &values.iter().map(|(n, v)| (n.as_str(), *v)).collect()).ok();
    let Some((base, rest)) = program.features.split_first_mut() else { return };
    let Op::Extrude { sketch, extent, .. } = &base.op else { return };
    let (program::Plane::World { world, offset: Size::Number(o) }, Some(Size::Expr(by)), program::ExtentDirection::Positive) = (&sketch.plane, &extent.distance, extent.direction) else { return };
    let Some(h) = value(by).filter(|h| o.abs() <= 1e-9 && *h > SAME) else { return };
    let by = if program::words(by).len() == 1 { by.clone() } else { format!("({by})") };
    let up = world.axes().0;
    for f in rest {
        let Op::Extrude { sketch: cut, operation: Operation::Cut, .. } = &mut f.op else { continue };
        let program::Plane::World { world, .. } = &cut.plane else { continue };
        let (_, x, y) = world.axes();
        let Some(k) = [x, y].iter().position(|a| geom::dot(*a, up) > 1.0 - 1e-9) else { continue };
        if !cut.dimensions.is_empty() {
            continue;
        }
        if let Some(dims) = round_end(&cut.loops, k, h, &by) {
            cut.dimensions = dims;
        }
    }
}

/// The dimensions of a cut that rounds an end of a plate `h` thick ([`round_ends_follow`]), its
/// thickness along the sketch's coordinate `k`. `None`: an arc of it is no half of such a round.
fn round_end(loops: &[Vec<Curve>], k: usize, h: f64, by: &str) -> Option<Vec<Dimension>> {
    let curves: Vec<&Curve> = loops.iter().flatten().collect();
    let axes = [program::SketchAxis::XAxis, program::SketchAxis::YAxis];
    let near = |a: f64, b: f64| (a - b).abs() <= SAME;
    let mut out: Vec<Dimension> = Vec::new();
    let mut hold = |q: [f64; 2], j: usize, name: String| {
        // One dimension for a point that two of the curves end in.
        if let Some(curve) = curves.iter().position(|c| near(c.end()[0], q[0]) && near(c.end()[1], q[1]))
            && !out.iter().any(|d| d.curve == curve && d.along == Some(axes[j]))
        {
            out.push(Dimension { name, kind: DimensionKind::Distance, curve, to: None, along: Some(axes[j]) });
        }
    };
    let mut radii: Vec<Dimension> = Vec::new();
    for (i, c) in curves.iter().enumerate() {
        let Curve::Arc { center, start, end, radius, .. } = c else { continue };
        if !near(*radius, 0.5 * h) || !near(center[k], 0.5 * h) {
            return None;
        }
        // A quarter: from the plate's end, half way up, to one of its flat sides.
        let (tip, side) = if near(start[k], 0.5 * h) { (*start, *end) } else { (*end, *start) };
        let (t, s) = (tip[1 - k], side[1 - k]);
        if !near(tip[k], 0.5 * h) || !(near(side[k], h) || near(side[k], 0.0)) || t * s <= 0.0 || t.abs() <= SAME {
            return None;
        }
        radii.push(Dimension { name: format!("{by} / 2"), kind: DimensionKind::Radius, curve: i, to: None, along: None });
        hold(tip, k, format!("{by} / 2"));
        hold(tip, 1 - k, text(t.abs()));
        hold(side, 1 - k, format!("{} {} {by} / 2", text(t.abs()), if s.abs() > t.abs() { "+" } else { "-" }));
        if near(side[k], h) {
            hold(side, k, by.to_string());
        }
    }
    radii.extend(out);
    (!radii.is_empty()).then_some(radii)
}

/// A feature's size measured from a wall: `lug_1_depth`.
pub(super) fn key_of(f: &Feature, size: &str) -> String {
    format!("{}_{size}", f.id.to_lowercase().replace(' ', "_"))
}

/// A cut round a turned wall is drawn from it, as a lug is (decision 131-p2.2): its arcs about the
/// wall's axis, and the straight floors that face the axis. How deep it goes is a size
/// (`base_diameter_2 / 2 - step_2_width`); how far it is drawn past the wall, into the air, a number.
/// The cut then goes with the wall, whose size stays a parameter ([`super::cut_from`]).
pub(super) fn cuts_follow(program: &mut Program) {
    let mut walls: Vec<Vec<Wall>> = Vec::new();
    for k in 0..program.features.len() {
        let values: HashMap<String, f64> = program.parameters.iter().map(|p| (p.name.clone(), p.value)).collect();
        let value = |e: &str| crate::evaluate::expression(e, &values.iter().map(|(n, v)| (n.as_str(), *v)).collect()).ok();
        let key = key_of(&program.features[k], "width");
        if let Op::Extrude { sketch, extent, operation: Operation::Cut } = &program.features[k].op
            && sketch.dimensions.is_empty()
            && let Some((dims, sides)) = cut_round(sketch, extent, &program.parameters, &walls, &value)
        {
            let mut depths = Depths { key, params: &mut program.parameters, made: Vec::new() };
            let dims: Vec<Dimension> = dims
                .into_iter()
                .map(|(curve, kind, r, w, air)| {
                    let name = if air { format!("{} {} {}", w.by, if r > w.r { "+" } else { "-" }, text((r - w.r).abs())) } else { depths.from(&w, r) };
                    Dimension { name, kind, curve, to: None, along: None }
                })
                .chain(sides)
                .collect();
            if let Op::Extrude { sketch, .. } = &mut program.features[k].op {
                sketch.dimensions = dims;
            }
        }
        let own = walls_of(&program.features[k], &walls, &value);
        walls.push(own);
    }
}

/// The sizes of the round outside a knurl is cut into ([`knurled`]).
#[derive(Debug, Default)]
pub(super) struct Knurled {
    /// Its diameter by its name, and that size.
    pub diameter: Option<(String, f64)>,
    /// How far it runs, where one extrude gives the knurl's whole length.
    pub length: Option<Size>,
    /// That extrude runs against the knurl's direction.
    pub turned: bool,
}

/// What names the wall `r` from the axis, a point and a direction, that a track is cut into:
/// `base_diameter / 2`.
pub(super) fn wall_name(program: &Program, about: (V3, V3), r: f64) -> Option<String> {
    let values: HashMap<&str, f64> = program.parameters.iter().map(|p| (p.name.as_str(), p.value)).collect();
    let value = |e: &str| crate::evaluate::expression(e, &values).ok();
    let on = |at: V3, dir: V3, own: f64| (own - r).abs() <= crate::profile::TYPED && off_axis(at, about) <= 0.01 && geom::unit(dir).is_some_and(|d| geom::dot(d, about.1).abs() > 1.0 - 1e-6);
    program.features.iter().find_map(|f| match &f.op {
        Op::Hole(h) => {
            let Size::Expr(e) = &h.diameter else { return None };
            h.at.iter().any(|p| value(e).is_some_and(|d| h.direction.is_some_and(|way| on(*p, way, 0.5 * d)))).then(|| format!("{e} / 2"))
        }
        Op::Revolve { angle: None, .. } => turned_walls(f, &value).into_iter().find(|w| on(w.0, w.1, w.2)).map(|w| w.3),
        Op::Extrude { .. } => {
            let mut placed = f.clone();
            if let Op::Extrude { sketch, .. } = &mut placed.op {
                sketch.plane = super::numbered(&program.parameters, &sketch.plane);
            }
            round_walls(&placed, &value).into_iter().find(|w| on(w.0, w.1, w.2)).map(|w| w.3)
        }
        _ => None,
    })
}

/// What names the round outside that the grooves `g` of `k` are cut into (decision 9-p20.13): the
/// extruded circle that is as long as the knurl, else any extruded or turned wall of its size.
pub(super) fn knurled(program: &Program, k: &crate::knurl::Knurl, g: &crate::knurl::Grooves) -> Knurled {
    let values: HashMap<&str, f64> = program.parameters.iter().map(|p| (p.name.as_str(), p.value)).collect();
    let value = |e: &str| crate::evaluate::expression(e, &values).ok();
    let near = |a: f64, b: f64| (a - b).abs() <= 1.5 * crate::profile::TYPED;
    let mut found = Knurled::default();
    for f in &program.features {
        let walls = match &f.op {
            Op::Revolve { angle: None, .. } => turned_walls(f, &value),
            _ => round_walls(f, &value),
        };
        let about = |w: &Radius| off_axis(w.0, (k.origin, k.dir)) <= 0.01 && geom::unit(w.1).is_some_and(|d| geom::dot(d, k.dir).abs() > 1.0 - 1e-6) && near(2.0 * w.2, k.crest);
        let Some(wall) = walls.into_iter().find(about) else { continue };
        let name = wall.3.strip_suffix(" / 2").map_or_else(|| format!("2 * ({})", wall.3), str::to_string);
        // From one end of the knurl to the other.
        if let Op::Extrude { extent, .. } = &f.op
            && let Extent { distance: Some(long), taper: None, to: None, distance2: None, through_all2: false, .. } = extent
            && let Some(up) = match extent.direction { ExtentDirection::Positive => Some(1.0), ExtentDirection::Negative => Some(-1.0), _ => None }
            && let Some(v) = match long { Size::Number(v) => Some(*v), Size::Expr(e) => value(e) }
            && near(v, g.length)
        {
            let turned = up * geom::dot(wall.1, k.dir) < 0.0;
            let start = &g.ends[usize::from(turned)].from;
            if near(geom::dot(geom::sub(wall.0, *start), k.dir), 0.0) {
                return Knurled { diameter: Some((name, 2.0 * wall.2)), length: Some(long.clone()), turned };
            }
        }
        found.diameter.get_or_insert((name, 2.0 * wall.2));
    }
    found
}

/// The turned wall a thread is cut in keeps its number (decision 131-p2b.1): the thread is of that
/// size and follows nothing, and a wall no size gives moves when another one does.
pub(super) fn threads_hold(program: &mut Program) {
    // A thread's axis is read from its flanks: to a hundredth of a mm.
    const NEAR: f64 = 0.01;
    let threads: Vec<(V3, V3, f64)> = program.features.iter().filter_map(|f| if let Op::Thread(t) = &f.op { Some((t.from, t.dir, if t.groove.is_some() { off_axis(t.face, (t.from, t.dir)) } else { 0.5 * t.diameter })) } else { None }).collect();
    for f in &mut program.features {
        let Op::Revolve { sketch, axis, angle: None, .. } = &mut f.op else { continue };
        let about = (axis.origin, axis.dir);
        for (.., r) in threads.iter().filter(|t| off_axis(t.0, about) <= NEAR && geom::dot(t.1, axis.dir).abs() > 1.0 - 1e-6) {
            let on = |q: [f64; 2]| world_of(&sketch.plane, q).is_some_and(|p| (off_axis(p, about) - r).abs() <= SAME);
            let wall = sketch.loops.iter().flatten().position(|c| matches!(c, Curve::Line([a, b]) if on(*a) && on(*b)));
            let sized = |i: usize| sketch.dimensions.iter().any(|d| d.kind == DimensionKind::Distance && (d.curve == i || d.to == Some(i)));
            if let Some(i) = wall.filter(|i| !sized(*i)) {
                sketch.dimensions.push(Dimension { name: text(*r), kind: DimensionKind::Distance, curve: i, to: None, along: None });
            }
        }
    }
}

/// A size of a cut round a wall: its curve, its kind, how far from the axis it is, the wall, and
/// whether it lies in the air beside the wall.
type Round = (usize, DimensionKind, f64, Wall, bool);

/// The sizes across the axis of a cut round one of `walls` ([`cuts_follow`]), and what holds its
/// sides. `None`: it is drawn round no wall a size names, or not from the wall's axis.
fn cut_round(sketch: &program::Sketch, extent: &program::Extent, parameters: &[Parameter], walls: &[Vec<Wall>], value: &dyn Fn(&str) -> Option<f64>) -> Option<(Vec<Round>, Vec<Dimension>)> {
    let plane = super::numbered(parameters, &sketch.plane);
    let [o, x, y] = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]].map(|q| world_of(&plane, q));
    let (o, x, y) = (o?, x?, y?);
    let n = geom::cross(geom::sub(x, o), geom::sub(y, o));
    let mut own: Vec<(usize, DimensionKind, f64)> = Vec::new();
    let mut sides: Vec<Dimension> = Vec::new();
    for (i, c) in sketch.loops.iter().flatten().enumerate() {
        match c {
            Curve::Arc { center, radius, .. } if center[0].hypot(center[1]) <= 1e-6 => own.push((i, DimensionKind::Radius, *radius)),
            Curve::Line([a, b]) => match facing(c) {
                Some(r) => own.push((i, DimensionKind::Distance, r)),
                None => {
                    // A floor that only touches the round one at its end goes as deep as that one.
                    let u = [b[0] - a[0], b[1] - a[1]];
                    let t = -(a[0] * u[0] + a[1] * u[1]) / (u[0] * u[0] + u[1] * u[1]).max(1e-18);
                    match off_line(c).filter(|r| (-0.01..=1.01).contains(&t) && *r > SAME) {
                        Some(r) => own.push((i, DimensionKind::Distance, r)),
                        None => sides.extend(held(i, c)),
                    }
                }
            },
            _ => {}
        }
    }
    // Along the axis: from the sketch as far as the cut goes.
    let from = geom::dot(o, n);
    let by = match &extent.distance {
        Some(Size::Number(v)) => *v,
        Some(Size::Expr(e)) => value(e)?,
        None => f64::INFINITY,
    };
    let (lo, hi) = match extent.direction {
        program::ExtentDirection::Positive => (from, from + by),
        program::ExtentDirection::Negative => (from - by, from),
        program::ExtentDirection::Symmetric => (from - by, from + by),
    };
    // The walls it passes.
    let beside: Vec<&Wall> = walls
        .iter()
        .flatten()
        .filter(|w| same_axis(w.origin, w.dir, o, n))
        .filter(|w| w.ends.is_some_and(|e| {
            let t = e.map(|p| geom::dot(p, n));
            t[0].max(t[1]).min(hi) - t[0].min(t[1]).max(lo) > 1e-3
        }))
        .collect();
    let arc = |w: &&&Wall| own.iter().any(|s| s.1 == DimensionKind::Radius && (s.2 - w.r).abs() <= SAME);
    let (near, far) = own.iter().fold((f64::INFINITY, 0.0_f64), |(l, h), s| (l.min(s.2), h.max(s.2)));
    let round = own.iter().any(|s| s.1 == DimensionKind::Radius);
    let w = beside.iter().filter(|w| named(w)).find(arc).or_else(|| beside.iter().filter(|w| named(w) && round).find(|w| w.r > near && w.r < far))?;
    // The air is outside the outermost wall it passes, or inside the innermost.
    let out = !beside.iter().any(|v| v.r > w.r + SAME);
    let within = !out && !beside.iter().any(|v| v.r < w.r - SAME);
    let w = (**w).clone();
    let across = own.into_iter().map(|(i, kind, r)| (i, kind, r, w.clone(), (out && r > w.r + SAME) || (within && r < w.r - SAME)));
    Some((across.collect(), sides))
}

/// The middle of a line of the first body's sketch with a named length, that something stands on: where
/// it is along the sketch's x or y (`k`), its ends there, and its length's name.
struct Foot {
    k: usize,
    ends: [f64; 2],
    level: f64,
    by: String,
}

impl Foot {
    fn middle(&self) -> f64 {
        0.5 * (self.ends[0] + self.ends[1])
    }
}

/// The lines of `sketch` along its x or y that a length names.
fn feet(sketch: &program::Sketch) -> Vec<Foot> {
    let curves: Vec<&Curve> = sketch.loops.iter().flatten().collect();
    let lengths = sketch.dimensions.iter().filter(|d| d.kind == DimensionKind::Length && !program::words(&d.name).is_empty());
    lengths
        .filter_map(|d| {
            let Curve::Line([a, b]) = curves.get(d.curve)? else { return None };
            let k = (0..2).find(|&k| (a[1 - k] - b[1 - k]).abs() <= 1e-6)?;
            Some(Foot { k, ends: [a[k].min(b[k]), a[k].max(b[k])], level: a[1 - k], by: d.name.clone() })
        })
        .collect()
}

/// How far apart the middles of the feet that `p` and `q` stand on are, by the lengths of `sketch`:
/// `base_length - base_length_2`, for two walls of one thickness (decision 131-p4d.1). `None` where
/// either stands on no foot's middle, or no length runs between the two.
fn between_feet(sketch: &program::Sketch, plane: &program::Plane, p: V3, q: V3) -> Option<String> {
    let [o, x, y] = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]].map(|c| world_of(plane, c));
    let (o, x, y) = (o?, x?, y?);
    let at = |p: V3| [x, y].map(|e| geom::dot(geom::sub(p, o), geom::sub(e, o)));
    let (p, q) = (at(p), at(q));
    let feet = feet(sketch);
    let foot = |c: [f64; 2]| feet.iter().find(|f| (c[f.k] - f.middle()).abs() <= SAME && (c[1 - f.k] - f.level).abs() <= SAME);
    let (mut a, mut b) = (foot(p)?, foot(q)?);
    // Two in a row along the body stand on one foot: nothing in the sketch says how far apart.
    if a.k != b.k || (p[1 - a.k] - q[1 - a.k]).abs() > SAME || (a.middle() - b.middle()).abs() <= SAME {
        return None;
    }
    if a.middle() > b.middle() {
        (a, b) = (b, a);
    }
    // The length from an end of the one to an end of the other: both feet inside it, or outside.
    let same = |u: f64, v: f64| (u - v).abs() <= SAME;
    feet.iter().filter(|l| l.k == a.k).find_map(|l| {
        if same(l.ends[0], a.ends[0]) && same(l.ends[1], b.ends[1]) {
            Some((l, "-"))
        } else if same(l.ends[0], a.ends[1]) && same(l.ends[1], b.ends[0]) {
            Some((l, "+"))
        } else {
            None
        }
    }).map(|(l, sign)| if a.by == b.by { format!("{} {sign} {}", l.by, a.by) } else { format!("{} {sign} {} / 2 {sign} {} / 2", l.by, a.by, b.by) })
}

/// Two of a kind on the middles of two feet of the first body, posts on a channel's two walls or the
/// screw holes in a handle's feet, are as far apart as the feet are (decision 131-p4d.1): a longer
/// body takes the second along, and no spacing of its own moves it off its foot.
pub(super) fn feet_follow(program: &mut Program) {
    let Some((first, rest)) = program.features.split_first_mut() else { return };
    let Op::Extrude { sketch, operation: Operation::New, .. } = &first.op else { return };
    let base = super::numbered(&program.parameters, &sketch.plane);
    let values: HashMap<&str, f64> = program.parameters.iter().map(|p| (p.name.as_str(), p.value)).collect();
    let value = |s: &Size| match s {
        Size::Number(v) => Some(*v),
        Size::Expr(e) => crate::evaluate::expression(e, &values).ok(),
    };
    let mut gone: Vec<String> = Vec::new();
    for k in 0..rest.len() {
        let (before, now) = rest.split_at_mut(k);
        match &mut now[0].op {
            Op::Pattern(program::Copies { features, pattern: program::Pattern::Grid { dir1, count1, spacing1, dir2, count2, spacing2, counted: [None, None], centred: false, skip } }) if skip.is_empty() => {
                let seed = before.iter().find(|f| features.first() == Some(&f.id)).and_then(|f| {
                    let Op::Extrude { sketch, .. } = &f.op else { return None };
                    let (lo, hi) = span(&sketch.loops)?;
                    world_of(&super::numbered(&program.parameters, &sketch.plane), [0.5 * (lo[0] + hi[0]), 0.5 * (lo[1] + hi[1])])
                });
                let Some(seed) = seed else { continue };
                let second = dir2.zip(*count2).zip(spacing2.as_mut()).map(|((d, n), s)| (d, n, s));
                for (dir, _, spacing) in std::iter::once((*dir1, *count1, spacing1)).chain(second).filter(|s| s.1 == 2) {
                    let Some(by) = value(spacing).and_then(|v| between_feet(sketch, &base, seed, geom::add(seed, geom::scale(dir, v)))) else { continue };
                    if let Size::Expr(old) = std::mem::replace(spacing, Size::Expr(by)) {
                        gone.push(old);
                    }
                }
            }
            Op::Hole(h) if h.pattern.is_none() && h.at.len() == 2 => {
                // From the hole nearer the sketch's origin, whose foot stays.
                let mut at = [h.at[0], h.at[1]];
                let Some(o) = world_of(&base, [0.0; 2]) else { continue };
                at.sort_by(|p, q| geom::norm(geom::sub(*p, o)).total_cmp(&geom::norm(geom::sub(*q, o))));
                let Some(by) = between_feet(sketch, &base, at[0], at[1]) else { continue };
                let u = geom::sub(at[1], at[0]);
                h.at.truncate(1);
                h.at[0] = at[0];
                h.pattern = Some(program::Pattern::Grid { dir1: geom::scale(u, 1.0 / geom::norm(u)), count1: 2, spacing1: Size::Expr(by), dir2: None, count2: None, spacing2: None, counted: [None, None], centred: false, skip: Vec::new() });
            }
            _ => {}
        }
    }
    gone.retain(|n| !uses(program, n));
    program.parameters.retain(|p| !gone.contains(&p.name));
}

/// A sketch plane beside a wall follows the wall (decision 131-p3.1), and what starts on such a plane
/// goes with it:
/// - a plane along a turned wall's axis is as far from it as the wall's own size says, the rest a
///   number: a keyway starts at `base_diameter / 2`. One that is no world plane is moved along its
///   normal ([`program::Plane::Moved`]);
/// - a world plane at the far side of the first body's sketch is at that side's length, whose other
///   end is on the origin;
/// - a plane at the end of a feature moved so is at that end, and a hole in the end of any feature
///   is placed on it ([`program::Hole::plane`]);
/// - a cut on no face that goes into the solid from the end of a feature starts at that end (decision
///   9-p19.14): one drawn past the edge of a boss's top is at `boss_1_height`;
/// - a sketch on a face whose outline 10% more on a diameter would take across what is drawn goes on
///   the plane at that end, or on its own plane where a size places that (decision 131-p4b.1).
///   A sketch that stays on its face has that plane too, for when the builder has to leave the face
///   (decision 235-p7.1);
/// - what is turned into or onto such an end is level with it ([`level_with`]).
pub(super) fn planes_follow(program: &mut Program) {
    let values: HashMap<String, f64> = program.parameters.iter().map(|p| (p.name.clone(), p.value)).collect();
    let value = |e: &str| crate::evaluate::expression(e, &values.iter().map(|(n, v)| (n.as_str(), *v)).collect()).ok();
    let mut walls: Vec<Vec<Wall>> = Vec::new();
    let mut ends: Vec<End> = Vec::new();
    let mut rims: Vec<Rim> = Vec::new();
    for k in 0..program.features.len() {
        let mut own = walls_of(&program.features[k], &walls, &value);
        own.extend(round_sides(&program.features[k], &program.parameters, &value));
        let drawn = rims_of(&program.features[k], &own, &program.parameters, &value);
        let (before, rest) = program.features.split_at_mut(k);
        match &mut rest[0].op {
            Op::Extrude { sketch, extent, operation } => {
                let mut moved = false;
                if let (Some((n, v)), Some((lo, hi))) = (placed(&sketch.plane), span(&sketch.loops))
                    && v.abs() > SAME
                {
                    let mut by = beside(sketch, extent, *operation, &walls, &value);
                    if matches!(sketch.plane, program::Plane::World { .. }) {
                        by = by.or_else(|| before.first().and_then(|f| far_side(f, n, v, &value)))
                            .or_else(|| ends.iter().rev().find(|e| (e.moved || cuts_into(sketch, extent, *operation, e)) && e.at(n, v) && e.holds(&sketch.plane, [0.5 * (lo[0] + hi[0]), 0.5 * (lo[1] + hi[1])])).map(|e| e.by.clone()));
                    }
                    if let Some(by) = by {
                        let offset = Size::Expr(by);
                        sketch.plane = match sketch.plane {
                            program::Plane::World { world, .. } => program::Plane::World { world, offset },
                            program::Plane::Frame { origin, x_dir, y_dir } | program::Plane::Moved { origin, x_dir, y_dir, .. } => {
                                program::Plane::Moved { origin: geom::sub(origin, geom::scale(n, v)).map(|c| tidy(c) + 0.0), x_dir, y_dir, offset }
                            }
                        };
                        moved = true;
                    }
                }
                // The builder leaves the face too where its outline cuts what is drawn: the plane it
                // then draws on is the one at that end (decision 235-p7.1).
                if sketch.face.is_some() {
                    let outgrown = outgrows(sketch, &program.parameters, &rims);
                    if let (program::Plane::World { world, offset: Size::Number(v) }, Some((lo, hi))) = (&sketch.plane, span(&sketch.loops)) {
                        let mid = [0.5 * (lo[0] + hi[0]), 0.5 * (lo[1] + hi[1])];
                        if let Some(e) = ends.iter().rev().find(|e| e.at(world.axes().0, *v) && e.holds(&sketch.plane, mid)) {
                            sketch.plane = program::Plane::World { world: *world, offset: Size::Expr(e.by.clone()) };
                        }
                    }
                    if outgrown && matches!(sketch.plane, program::Plane::World { offset: Size::Expr(_), .. }) {
                        sketch.face = None;
                    }
                }
                ends.extend(ends_of(sketch, extent, *operation, moved, &program.parameters, &value));
            }
            // A groove's path goes with the face it is cut into (decision 439-p1.1).
            Op::Sweep(sw) if sw.operation == Operation::Cut => {
                if let program::Plane::World { world, offset: Size::Number(v) } = sw.path.plane
                    && let Some(e) = ends.iter().rev().find(|e| v.abs() > SAME && e.at(world.axes().0, v) && sw.path.curves.iter().all(|c| e.holds(&sw.path.plane, c.start())))
                {
                    sw.path.plane = program::Plane::World { world, offset: Size::Expr(e.by.clone()) };
                }
            }
            Op::Revolve { sketch, axis, .. } => level_with(sketch, axis, &ends),
            Op::Hole(h) if h.plane.is_none() && (h.at.len() == 1 || h.pattern.is_some()) => {
                let Some(d) = h.direction else { walls.push(own); continue };
                // Every seed of a pattern is on the one face.
                let on = |e: &End| h.at.iter().all(|p| e.at(e.normal, geom::dot(*p, e.normal)) && e.over(*p));
                if let Some(e) = ends.iter().rev().find(|e| geom::dot(e.normal, d).abs() > 1.0 - 1e-9 && on(e)) {
                    h.plane = Some(program::Plane::World { world: e.world, offset: Size::Expr(e.by.clone()) });
                }
            }
            _ => {}
        }
        rims.extend(drawn);
        walls.push(own);
    }
}

/// What is turned into or onto a flat end stays level with it (decision 131-p4o.1): the line across
/// its axis that lies on the end is as far from the sketch's origin as the end's size says. A dish in
/// a block's top, held by a number, became a hollow shut inside a higher block.
fn level_with(sketch: &mut program::Sketch, axis: &Axis, ends: &[End]) {
    let Some(along) = axial(sketch, axis) else { return };
    let k = usize::from(along == program::SketchAxis::YAxis);
    let places = |d: &Dimension| d.kind == DimensionKind::Distance && d.to.is_none() && d.along == Some(along);
    if sketch.dimensions.iter().any(|d| places(d) && !program::words(&d.name).is_empty()) {
        return;
    }
    let curves: Vec<&Curve> = sketch.loops.iter().flatten().collect();
    let found = curves.iter().enumerate().find_map(|(i, c)| {
        let Curve::Line([a, b]) = c else { return None };
        let p = world_of(&sketch.plane, *b).filter(|_| (a[k] - b[k]).abs() <= SAME)?;
        // The sketch's own number there is the end's: a plane through the world's origin.
        let on = |e: &&End| geom::dot(e.normal, axis.dir).abs() > 1.0 - 1e-9 && e.v > SAME && (b[k].abs() - e.v).abs() <= SAME && e.at(e.normal, geom::dot(p, e.normal)) && e.holds(&sketch.plane, *a) && e.over(p);
        ends.iter().rev().find(on).map(|e| (i, b[k], e.by.clone()))
    });
    let Some((curve, level, by)) = found else { return };
    // Its other heights keep how far they are from the end.
    let heights: Vec<f64> = curves.iter().map(|c| c.end()[k]).collect();
    let mut held = false;
    for d in sketch.dimensions.iter_mut().filter(|d| places(d)) {
        let Some(h) = heights.get(d.curve).filter(|h| **h * level > 0.0) else { continue };
        let off = h.abs() - level.abs();
        d.name = if off.abs() <= SAME { by.clone() } else { format!("{by} {} {}", if off > 0.0 { "+" } else { "-" }, text(off.abs())) };
        held = true;
    }
    if !held {
        sketch.dimensions.push(Dimension { name: by, kind: DimensionKind::Distance, curve, to: None, along: Some(along) });
    }
}

/// An edge of a face that a feature leaves, or a curve of a sketch: points along it in the world, and
/// for a circle its centre, its radius and the size that gives it, if one does.
struct Rim {
    points: Vec<V3>,
    round: Option<(V3, f64, String)>,
}

impl Rim {
    /// Whether 10% more on this circle's diameter takes it onto `other`, which is outside it as built.
    fn grows_onto(&self, other: &Rim) -> bool {
        let Some((c, r, by)) = self.round.as_ref().filter(|r| !program::words(&r.2).is_empty()) else { return false };
        // One size gives both, so they grow together.
        if other.round.as_ref().is_some_and(|o| o.2 == *by) {
            return false;
        }
        let away = other.points.windows(2).map(|w| {
            let (u, q) = (geom::sub(w[1], w[0]), geom::sub(*c, w[0]));
            let t = (geom::dot(q, u) / geom::dot(u, u).max(1e-18)).clamp(0.0, 1.0);
            geom::norm(geom::sub(q, geom::scale(u, t)))
        });
        let away = away.fold(f64::INFINITY, f64::min);
        // A curve is met at its chords: up to a thousandth of its radius inside it.
        away >= r * (1.0 - 2e-3) && away < 1.1 * r
    }
}

/// Points along `c`, a step of 5 degrees or less apart.
fn along_curve(c: &Curve) -> Vec<[f64; 2]> {
    let (center, radius, from, by) = match c {
        Curve::Line([a, b]) => return vec![*a, *b],
        Curve::Circle { center, radius } => (center, radius, 0.0, std::f64::consts::TAU),
        Curve::Arc { center, radius, start, end, ccw } => {
            let turn = |q: &[f64; 2]| (q[1] - center[1]).atan2(q[0] - center[0]);
            let by = (turn(end) - turn(start)).rem_euclid(std::f64::consts::TAU);
            (center, radius, turn(start), if *ccw { by } else { by - std::f64::consts::TAU })
        }
    };
    let n = (by.abs().to_degrees() / 5.0).ceil().max(1.0) as usize;
    (0..=n).map(|i| from + by * i as f64 / n as f64).map(|t| [center[0] + radius * t.cos(), center[1] + radius * t.sin()]).collect()
}

/// The curves of a sketch in the world, `out` along its normal.
fn sketched(sketch: &program::Sketch, parameters: &[Parameter], out: f64) -> Vec<Rim> {
    let plane = super::numbered(parameters, &sketch.plane);
    let [Some(o), Some(x), Some(y)] = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]].map(|q| world_of(&plane, q)) else { return Vec::new() };
    let up = geom::scale(geom::cross(geom::sub(x, o), geom::sub(y, o)), out);
    let at = |q: [f64; 2]| world_of(&plane, q).map(|p| geom::add(p, up));
    let by = |i: usize| sketch.dimensions.iter().find(|d| d.curve == i && d.kind == DimensionKind::Diameter).map_or(String::new(), |d| d.name.clone());
    let curves = sketch.loops.iter().flatten().enumerate();
    curves
        .map(|(i, c)| Rim {
            points: along_curve(c).into_iter().filter_map(at).collect(),
            round: if let Curve::Circle { center, radius } = c { at(*center).map(|p| (p, *radius, by(i))) } else { None },
        })
        .collect()
}

/// The edges of the flat faces `f` leaves: an extrude's at both ends and round its flat sides, and
/// the ends of its turned `walls`.
fn rims_of(f: &Feature, walls: &[Wall], parameters: &[Parameter], value: &dyn Fn(&str) -> Option<f64>) -> Vec<Rim> {
    if let Op::Extrude { sketch, extent, .. } = &f.op {
        let Some((lo, hi)) = reach(extent, value) else { return Vec::new() };
        if !lo.is_finite() || !hi.is_finite() {
            return sketched(sketch, parameters, 0.0);
        }
        let (mut rims, far) = (sketched(sketch, parameters, lo), sketched(sketch, parameters, hi));
        let sides: Vec<Rim> = rims
            .iter()
            .zip(&far)
            .filter(|(a, b)| a.points.len() == 2 && b.points.len() == 2)
            .map(|(a, b)| Rim { points: vec![a.points[0], a.points[1], b.points[1], b.points[0], a.points[0]], round: None })
            .collect();
        rims.extend(far.into_iter().chain(sides));
        return rims;
    }
    let ends = walls.iter().filter_map(|w| Some((w, w.ends?)));
    ends.flat_map(|(w, e)| {
        e.map(|p| {
            let c = geom::add(w.origin, geom::scale(w.dir, geom::dot(geom::sub(p, w.origin), w.dir)));
            let u = geom::sub(p, c);
            let v = geom::cross(w.dir, u);
            let points = (0..=72).map(|i| (f64::from(i) * 5.0).to_radians()).map(|t| geom::add(c, geom::add(geom::scale(u, t.cos()), geom::scale(v, t.sin())))).collect();
            Rim { points, round: Some((c, w.r, w.by.replace(" / 2", ""))) }
        })
    })
    .collect()
}

/// Whether 10% more on a diameter, of a circle `sketch` draws or of one of the `rims` on its plane,
/// takes the one across the other. SolidCraft puts the outline of the face in a sketch on it, and the
/// outline then cuts what is drawn in pieces.
fn outgrows(sketch: &program::Sketch, parameters: &[Parameter], rims: &[Rim]) -> bool {
    let own = sketched(sketch, parameters, 0.0);
    let plane = super::numbered(parameters, &sketch.plane);
    let Some((n, v)) = placed(&plane) else { return false };
    let on = rims.iter().filter(|r| r.points.iter().all(|p| (geom::dot(*p, n) - v).abs() <= 1e-4));
    on.into_iter().any(|r| own.iter().any(|c| c.grows_onto(r) || r.grows_onto(c)))
}

/// Where an extrude starts or stops, by a size: a world plane and how far along it, and the box round
/// what it draws there.
struct End {
    world: program::WorldPlane,
    normal: V3,
    v: f64,
    by: String,
    /// Its plane follows a wall.
    moved: bool,
    /// Which way along the normal the solid lies from it: back into a body from its end, on past a
    /// cut's floor.
    into: f64,
    x: V3,
    y: V3,
    lo: [f64; 2],
    hi: [f64; 2],
}

impl End {
    fn at(&self, n: V3, v: f64) -> bool {
        geom::dot(n, self.normal) > 1.0 - 1e-9 && (self.v - v).abs() <= 1e-5
    }

    fn over(&self, p: V3) -> bool {
        [self.x, self.y].iter().enumerate().all(|(i, d)| (self.lo[i] - 1e-6..=self.hi[i] + 1e-6).contains(&geom::dot(p, *d)))
    }

    fn holds(&self, plane: &program::Plane, q: [f64; 2]) -> bool {
        world_of(plane, q).is_some_and(|p| self.over(p))
    }
}

/// Whether a sketch on no face is a cut into the solid at `e` (decision 9-p19.14). One on a face
/// follows the face.
fn cuts_into(sketch: &program::Sketch, extent: &program::Extent, operation: Operation, e: &End) -> bool {
    let way = match extent.direction {
        program::ExtentDirection::Positive => 1.0,
        program::ExtentDirection::Negative => -1.0,
        program::ExtentDirection::Symmetric => return false,
    };
    operation == Operation::Cut && sketch.face.is_none() && extent.distance2.is_none() && way == e.into
}

/// A plane's normal, and how far along it the plane is.
fn placed(plane: &program::Plane) -> Option<(V3, f64)> {
    match plane {
        program::Plane::World { world, offset: Size::Number(v) } => Some((world.axes().0, *v)),
        program::Plane::Frame { origin, x_dir, y_dir } => {
            let n = geom::cross(*x_dir, *y_dir);
            Some((n, geom::dot(*origin, n)))
        }
        _ => None,
    }
}

/// The box round what a sketch draws: an arc by its whole circle's sides that lie between its ends.
fn span(loops: &[Vec<Curve>]) -> Option<([f64; 2], [f64; 2])> {
    let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    let mut add = |q: [f64; 2]| {
        for i in 0..2 {
            lo[i] = lo[i].min(q[i]);
            hi[i] = hi[i].max(q[i]);
        }
    };
    for c in loops.iter().flatten() {
        let (center, radius) = match c {
            Curve::Circle { center, radius } | Curve::Arc { center, radius, .. } => (*center, *radius),
            Curve::Line([a, b]) => {
                add(*a);
                add(*b);
                continue;
            }
        };
        let turn = |q: [f64; 2]| (q[1] - center[1]).atan2(q[0] - center[0]);
        for (x, y) in [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)] {
            let q = [center[0] + radius * x, center[1] + radius * y];
            let on = match c {
                Curve::Arc { start, end, ccw, .. } => {
                    let (from, to) = if *ccw { (turn(*start), turn(*end)) } else { (turn(*end), turn(*start)) };
                    (turn(q) - from).rem_euclid(std::f64::consts::TAU) <= (to - from).rem_euclid(std::f64::consts::TAU)
                }
                _ => true,
            };
            if on {
                add(q);
            }
        }
        if !matches!(c, Curve::Circle { .. }) {
            add(c.start());
            add(c.end());
        }
    }
    (lo[0] <= hi[0]).then_some((lo, hi))
}

/// How far an extrude goes from its plane, each way along the plane's normal.
fn reach(extent: &program::Extent, value: &dyn Fn(&str) -> Option<f64>) -> Option<(f64, f64)> {
    let by = match &extent.distance {
        Some(Size::Number(v)) => *v,
        Some(Size::Expr(e)) => value(e)?,
        None => f64::INFINITY,
    };
    Some(match extent.direction {
        program::ExtentDirection::Positive => (0.0, by),
        program::ExtentDirection::Negative => (-by, 0.0),
        program::ExtentDirection::Symmetric => (-by, by),
    })
}

/// The ends of an extrude that a size places ([`End`]).
fn ends_of(sketch: &program::Sketch, extent: &program::Extent, operation: Operation, moved: bool, parameters: &[Parameter], value: &dyn Fn(&str) -> Option<f64>) -> Vec<End> {
    let (program::Plane::World { world, offset }, Some((lo, hi))) = (&sketch.plane, span(&sketch.loops)) else { return Vec::new() };
    let program::Plane::World { offset: Size::Number(v), .. } = super::numbered(parameters, &sketch.plane) else { return Vec::new() };
    let (normal, x, y) = world.axes();
    let start = match offset {
        Size::Number(v) => text(*v),
        Size::Expr(e) => e.clone(),
    };
    // The solid lies the way a body goes from its start and a cut from its mouth.
    let way = if extent.direction == program::ExtentDirection::Negative { -1.0 } else { 1.0 };
    let mut out = vec![(v, start.clone(), way)];
    if let (Some(d), None) = (&extent.distance, &extent.distance2)
        && extent.direction != program::ExtentDirection::Symmetric
        && let Some((a, b)) = reach(extent, value)
    {
        let (far, sign) = if extent.direction == program::ExtentDirection::Positive { (b, "+") } else { (a, "-") };
        let d = match d {
            Size::Number(v) => text(*v),
            Size::Expr(e) if program::words(e).len() == 1 && value(e).is_some() => e.clone(),
            Size::Expr(e) => format!("({e})"),
        };
        out.push((v + far, if v == 0.0 && sign == "+" { d } else { format!("{start} {sign} {d}") }, if operation == Operation::Cut { way } else { -way }));
    }
    out.into_iter().filter(|e| !program::words(&e.1).is_empty()).map(|(v, by, into)| End { world: *world, normal, v, by, moved, into, x, y, lo, hi }).collect()
}

/// The round sides of an extruded circle a size names, as walls about its axis.
fn round_sides(f: &Feature, parameters: &[Parameter], value: &dyn Fn(&str) -> Option<f64>) -> Vec<Wall> {
    let Op::Extrude { sketch, extent, operation: Operation::New | Operation::Join } = &f.op else { return Vec::new() };
    let plane = super::numbered(parameters, &sketch.plane);
    let ([Some(o), Some(x), Some(y)], Some((lo, hi))) = ([[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]].map(|q| world_of(&plane, q)), reach(extent, value)) else { return Vec::new() };
    let dir = geom::cross(geom::sub(x, o), geom::sub(y, o));
    let curves: Vec<&Curve> = sketch.loops.iter().flatten().collect();
    sketch
        .dimensions
        .iter()
        .filter(|d| d.kind == DimensionKind::Diameter && !program::words(&d.name).is_empty())
        .filter_map(|d| {
            let Curve::Circle { center, radius } = curves.get(d.curve)? else { return None };
            let origin = world_of(&plane, *center)?;
            let by = if program::words(&d.name).len() == 1 && value(&d.name).is_some() { format!("{} / 2", d.name) } else { format!("({}) / 2", d.name) };
            Some(Wall { origin, dir, r: *radius, by, ends: Some([lo, hi].map(|t| geom::add(origin, geom::scale(dir, t)))) })
        })
        .collect()
}

/// How far out a sketch's plane is, by the size of the turned wall it stands beside: the nearest one of
/// a size that it is on, that its extrude goes through, or (a join) that it starts a little inside.
fn beside(sketch: &program::Sketch, extent: &program::Extent, operation: Operation, walls: &[Vec<Wall>], value: &dyn Fn(&str) -> Option<f64>) -> Option<String> {
    let (n, v) = placed(&sketch.plane)?;
    // A length that already runs to a wall is measured from the plane as it stands.
    if matches!(&extent.distance, Some(Size::Expr(e)) if program::words(e).len() > 1) || extent.distance2.is_some() {
        return None;
    }
    let (lo, hi) = span(&sketch.loops)?;
    let (a, b) = reach(extent, value)?;
    let corners: Vec<V3> = [[lo[0], lo[1]], [hi[0], lo[1]], [lo[0], hi[1]], [hi[0], hi[1]]].iter().filter_map(|q| world_of(&sketch.plane, *q)).collect();
    let along = |d: V3, from: V3| corners.iter().map(|p| geom::dot(geom::sub(*p, from), d)).fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), t| (l.min(t), h.max(t)));
    let near = |w: &&Wall| {
        let Some(ends) = w.ends.filter(|_| named(w) && geom::dot(w.dir, n).abs() <= 1e-6) else { return false };
        let r = v - geom::dot(w.origin, n);
        let (from, to) = if r > 0.0 { (r + a, r + b) } else { (-r - b, -r - a) };
        let off = (r.abs() - w.r).abs();
        // It passes the wall along the axis, and across it.
        let (l, h) = along(w.dir, w.origin);
        let t = ends.map(|e| geom::dot(geom::sub(e, w.origin), w.dir));
        let (s, e) = along(geom::cross(n, w.dir), w.origin);
        h.min(t[0].max(t[1])) - l.max(t[0].min(t[1])) > 1e-3
            && s < 0.9 * w.r
            && e > -0.9 * w.r
            && (off <= SAME || (off <= 0.2 * w.r && from < w.r && to > w.r) || (operation == Operation::Join && off <= 0.1 * w.r))
    };
    let out = |w: &Wall| v - geom::dot(w.origin, n);
    let w = walls.iter().flatten().filter(near).min_by(|p, q| (out(p).abs() - p.r).abs().total_cmp(&(out(q).abs() - q.r).abs()))?;
    let (r, axis) = (out(w), geom::dot(w.origin, n));
    let more = r.abs() - w.r;
    let by = if more.abs() <= SAME { w.by.clone() } else { format!("{} {} {}", w.by, if more > 0.0 { "+" } else { "-" }, text(more.abs())) };
    Some(match (axis.abs() <= 1e-6, r > 0.0) {
        (true, true) => by,
        (true, false) => format!("-({by})"),
        (false, true) => format!("{} + {by}", text(axis)),
        (false, false) => format!("{} - ({by})", text(axis)),
    })
}

/// The size that puts a side of `f`'s sketch `v` along `n`, from its other side on the origin.
fn far_side(f: &Feature, n: V3, v: f64, value: &dyn Fn(&str) -> Option<f64>) -> Option<String> {
    let Op::Extrude { sketch, operation: Operation::New, .. } = &f.op else { return None };
    let curves: Vec<&Curve> = sketch.loops.iter().flatten().collect();
    sketch.dimensions.iter().filter(|d| d.kind == DimensionKind::Length && !program::words(&d.name).is_empty()).find_map(|d| {
        let Curve::Line([a, b]) = curves.get(d.curve)? else { return None };
        let t = [a, b].map(|q| world_of(&sketch.plane, *q).map(|p| geom::dot(p, n)));
        let (s, e) = (t[0]?, t[1]?);
        let runs = (s.abs() <= SAME && (e - v).abs() <= SAME) || (e.abs() <= SAME && (s - v).abs() <= SAME);
        (runs && (value(&d.name)? - v.abs()).abs() <= SAME).then(|| if v > 0.0 { d.name.clone() } else { format!("-({})", d.name) })
    })
}

/// The wall about `axis` that a feature from radius `lo` to `hi` stands on: one at either end, else
/// one between, a named one first.
fn wall_of(walls: &[Vec<Wall>], axis: &Axis, lo: f64, hi: f64) -> Option<Wall> {
    let about: Vec<&Wall> = walls.iter().flatten().filter(|w| same_axis(w.origin, w.dir, axis.origin, axis.dir)).collect();
    let first = |f: &dyn Fn(&Wall) -> bool| about.iter().filter(|w| f(w)).min_by_key(|w| !named(w)).map(|w| (*w).clone());
    let at = |w: &Wall, r: f64| (w.r - r).abs() <= SAME;
    first(&|w| at(w, lo) || at(w, hi)).or_else(|| first(&|w| w.r > lo && w.r < hi))
}

/// The walls that a cut over part of a turn, drawn on out of the body, breaks through.
struct Mouths {
    /// The walls the cut's own sides lie on.
    on: Vec<Wall>,
    /// The wall on the side of the axis, and the one on the outside, where the cut ends in the air.
    inner: Option<Wall>,
    outer: Option<Wall>,
}

impl Mouths {
    /// The size `r` from the axis: on a wall that wall's, in the air a number from the wall broken
    /// through there, and in the body a depth from it.
    fn size(&self, r: f64, depths: &mut Depths) -> String {
        if let Some(w) = self.on.iter().filter(|w| (w.r - r).abs() <= SAME).min_by_key(|w| !named(w)) {
            return w.by.clone();
        }
        let air = |w: &Wall, sign: &str| if named(w) { format!("{} {sign} {}", w.by, text((r - w.r).abs())) } else { text(r) };
        match (&self.inner, &self.outer) {
            (_, Some(w)) if r > w.r => air(w, "+"),
            (Some(w), _) if r < w.r => air(w, "-"),
            (Some(w), _) | (None, Some(w)) => depths.from(w, r),
            (None, None) => text(r),
        }
    }
}

/// The walls a cut from radius `lo` to `hi` breaks through, or `None` where neither end is in the air
/// (decision 9-p17.25). Only walls at the height of that side of the cut count: a wider part of the
/// body further up that has the radius the cut was drawn on to is not where it ends. What is beyond
/// an even number of walls is in the air.
fn mouths(sketch: &program::Sketch, axis: &Axis, lo: f64, hi: f64, walls: &[Vec<Wall>]) -> Option<Mouths> {
    let along = |p: V3| geom::dot(geom::sub(p, axis.origin), axis.dir);
    let span = |a: V3, b: V3| (along(a).min(along(b)), along(a).max(along(b)));
    let about: Vec<&Wall> = walls.iter().flatten().filter(|w| same_axis(w.origin, w.dir, axis.origin, axis.dir)).collect();
    // The cut's sides along the axis: how far out, from where to where.
    let sides: Vec<(f64, (f64, f64))> = sketch
        .loops
        .iter()
        .flatten()
        .filter_map(|c| {
            let Curve::Line([a, b]) = c else { return None };
            let (p, q) = (world_of(&sketch.plane, *a)?, world_of(&sketch.plane, *b)?);
            let (r, e) = (off_axis(p, (axis.origin, axis.dir)), off_axis(q, (axis.origin, axis.dir)));
            ((r - e).abs() <= SAME).then(|| (r, span(p, q)))
        })
        .collect();
    let broken = |end: f64, out: bool| {
        let middle = sides.iter().find(|s| (s.0 - end).abs() <= SAME).map(|s| 0.5 * (s.1.0 + s.1.1))?;
        let mut beside: Vec<&Wall> = about.iter().copied().filter(|w| w.ends.is_none_or(|[a, b]| span(a, b).0 < middle && middle < span(a, b).1)).collect();
        // One that a size gives before one of the same radius that only has its number.
        beside.sort_by(|a, b| a.r.total_cmp(&b.r).then(named(b).cmp(&named(a))));
        beside.dedup_by(|b, a| (a.r - b.r).abs() <= SAME);
        if beside.iter().any(|w| (w.r - end).abs() <= SAME) || beside.iter().filter(|w| w.r > end).count() % 2 == 1 {
            return None;
        }
        let mut crossed = beside.into_iter().filter(|w| w.r > lo + SAME && w.r < hi - SAME);
        if out { crossed.next_back() } else { crossed.next() }.cloned()
    };
    let (inner, outer) = (broken(lo, false), broken(hi, true));
    let touches = |w: &Wall| sides.iter().any(|(r, (l, h))| (w.r - r).abs() <= SAME && w.ends.is_none_or(|[a, b]| span(a, b).1.min(*h) - span(a, b).0.max(*l) > 1e-3));
    let on = about.iter().filter(|w| touches(w)).map(|w| (*w).clone()).collect();
    (outer.is_some() || inner.is_some()).then_some(Mouths { on, inner, outer })
}

/// The named wall that the line from `a` to `b` of a sketch on `plane`, along `axis`, lies on, beside
/// it along the axis.
fn wall_under(plane: &program::Plane, axis: &Axis, [a, b]: [[f64; 2]; 2], walls: &[Vec<Wall>]) -> Option<Wall> {
    let (p, q) = (world_of(plane, a)?, world_of(plane, b)?);
    let (r, s) = (off_axis(p, (axis.origin, axis.dir)), off_axis(q, (axis.origin, axis.dir)));
    let along = |e: [V3; 2]| {
        let t = e.map(|v| geom::dot(v, axis.dir));
        (t[0].min(t[1]), t[0].max(t[1]))
    };
    let (lo, hi) = along([p, q]);
    let beside = |w: &Wall| w.ends.is_none_or(|e| along(e).1.min(hi) - along(e).0.max(lo) > 1e-3);
    ((r - s).abs() <= 1e-6 && hi - lo > 1e-3).then_some(())?;
    walls.iter().flatten().find(|w| named(w) && same_axis(w.origin, w.dir, axis.origin, axis.dir) && (w.r - r).abs() <= SAME && beside(w)).cloned()
}

/// A lug's or slot's side that lies on a wall is on that wall, not a thickness from its other side
/// (decision 131-p4e.1): both sides of a lug in a groove go with the groove. The sizes given up,
/// each with what took its place.
fn sides_on_walls(sketch: &mut program::Sketch, axis: &Axis, walls: &[Vec<Wall>]) -> Vec<(String, String)> {
    let curves: Vec<Curve> = sketch.loops.iter().flatten().cloned().collect();
    let mut gone = Vec::new();
    for d in sketch.dimensions.iter_mut().filter(|d| d.kind == DimensionKind::Distance && d.to.is_some() && !program::words(&d.name).is_empty()) {
        let Some(Curve::Line(ends)) = curves.get(d.curve) else { continue };
        let Some(w) = wall_under(&sketch.plane, axis, *ends, walls) else { continue };
        gone.push((std::mem::replace(&mut d.name, w.by.clone()), w.by));
        (d.to, d.along) = (None, None);
    }
    gone
}

/// The dimensions of a lug or slot whose outline no size names (one with arcs, a snap's hook): its
/// side on a named wall by that wall, and its other corners by how far they are from that side, so
/// that the whole outline goes with the wall. A corner between two arcs is held by its place along
/// the axis instead: both arcs run nearly along it there, so a rounded distance from the wall would
/// move it far. Each line across the axis is held at its height too. None where no side of it lies on one.
fn held_from_wall(sketch: &program::Sketch, axis: &Axis, walls: &[Vec<Wall>]) -> Vec<Dimension> {
    let curves: Vec<&Curve> = sketch.loops.iter().flatten().collect();
    let Some((side, w)) = curves.iter().enumerate().find_map(|(i, c)| if let Curve::Line(ends) = c { Some((i, wall_under(&sketch.plane, axis, *ends, walls)?)) } else { None }) else {
        return Vec::new();
    };
    let across = |q: [f64; 2]| world_of(&sketch.plane, [0.0; 2]).zip(world_of(&sketch.plane, q)).is_some_and(|(o, q)| geom::dot(geom::sub(q, o), axis.dir).abs() < 1e-6);
    let (along, up) = if across([1.0, 0.0]) { (program::SketchAxis::XAxis, 1) } else { (program::SketchAxis::YAxis, 0) };
    let other = if up == 1 { program::SketchAxis::YAxis } else { program::SketchAxis::XAxis };
    let next = |i: usize| curves.iter().position(|n| n.start() == curves[i].end());
    let off = |q: [f64; 2]| world_of(&sketch.plane, q).map_or(0.0, |p| off_axis(p, (axis.origin, axis.dir)));
    let mut out = vec![Dimension { name: w.by.clone(), kind: DimensionKind::Distance, curve: side, to: None, along: None }];
    for (i, c) in curves.iter().enumerate() {
        if let Curve::Arc { radius, .. } = c {
            out.push(Dimension { name: text(*radius), kind: DimensionKind::Radius, curve: i, to: None, along: None });
        }
        // A line across the axis is held at its height: nothing else is left for auto-constrain to
        // place, which held an arc's centre by its distance from the axis (decision 131-p4g.1).
        let level = matches!(c, Curve::Line(_)) && (c.start()[up] - c.end()[up]).abs() <= 1e-6 && c.end()[up].abs() > SAME;
        let between_arcs = matches!(c, Curve::Arc { .. }) && next(i).is_some_and(|n| matches!(curves[n], Curve::Arc { .. }));
        if level || between_arcs {
            out.push(Dimension { name: text(c.end()[up].abs()), kind: DimensionKind::Distance, curve: i, to: None, along: Some(other) });
        }
        if between_arcs {
            continue;
        }
        // A corner on the wall is there already, and a line along the axis carries its start's distance on.
        let (from, r) = (off(c.start()), off(c.end()));
        if (r - w.r).abs() > SAME && !(matches!(c, Curve::Line(_)) && (from - r).abs() <= 1e-6) {
            out.push(Dimension { name: text((r - w.r).abs()), kind: DimensionKind::Distance, curve: i, to: Some(side), along: Some(along) });
        }
    }
    out
}

/// How far the whole line that `c` is a piece of is from the sketch's origin.
fn off_line(c: &Curve) -> Option<f64> {
    let Curve::Line([a, b]) = c else { return None };
    Some((a[0] * b[1] - a[1] * b[0]).abs() / (b[0] - a[0]).hypot(b[1] - a[1]).max(1e-9))
}

/// What holds a side of a cut or a rib, the line `c` (the sketch's curve `i`), while the wall moves:
/// its distance from the axis, or the direction of one that points at the axis. Auto-constrain gave
/// such a line its length, and a changed wall or depth then conflicted.
fn held(i: usize, c: &Curve) -> Option<Dimension> {
    let r = off_line(c)?;
    if r > SAME {
        return Some(Dimension { name: text(r), kind: DimensionKind::Distance, curve: i, to: None, along: None });
    }
    direction(i, c)
}

/// The direction of the line `c`, the sketch's curve `i`: its angle from x or y, whichever is nearer,
/// as a turned profile's slopes are. None for one along either.
pub(super) fn direction(i: usize, c: &Curve) -> Option<Dimension> {
    let Curve::Line([a, b]) = c else { return None };
    let turn = (b[1] - a[1]).abs().atan2((b[0] - a[0]).abs()).to_degrees();
    let (along, angle) = if turn <= 45.0 + SAME { (program::SketchAxis::XAxis, turn) } else { (program::SketchAxis::YAxis, 90.0 - turn) };
    (angle > 0.01).then(|| Dimension { name: text(angle), kind: DimensionKind::Angle, curve: i, to: None, along: Some(along) })
}

/// How far a line that faces the sketch's origin is from it: the nearest point lies within the
/// line, clear of its ends.
fn facing(c: &Curve) -> Option<f64> {
    let Curve::Line([a, b]) = c else { return None };
    let u = [b[0] - a[0], b[1] - a[1]];
    let len = u[0].hypot(u[1]);
    let t = -(a[0] * u[0] + a[1] * u[1]) / (len * len);
    let r = (a[0] * u[1] - a[1] * u[0]).abs() / len;
    (len > 1e-6 && t > 0.01 && t < 0.99 && r > SAME).then_some(r)
}

/// Whether any size or dimension of `program` names the parameter.
pub(super) fn uses(program: &Program, name: &str) -> bool {
    let says = |e: &str| program::words(e).contains(&name);
    program.features.iter().any(|f| {
        let sketches: Vec<&program::Sketch> = match &f.op {
            Op::Extrude { sketch, .. } | Op::Revolve { sketch, .. } => vec![sketch],
            Op::Sweep(sw) => vec![&sw.sketch],
            Op::Coil(c) => vec![&c.sketch],
            Op::Loft(l) => l.sections.iter().collect(),
            _ => Vec::new(),
        };
        let paths = if let Op::Sweep(sw) = &f.op { sw.paths().flat_map(|p| &p.dimensions).any(|d| says(&d.name)) } else { false };
        paths || sketches.iter().any(|s| s.dimensions.iter().any(|d| says(&d.name))) || f.clone().sizes_mut().iter().any(|s| matches!(s, Size::Expr(e) if says(e)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A program of the features `rest` on a tube 60 across with a 2.5 wall, 50 long about Y.
    fn on_tube(params: &str, rest: &str) -> Program {
        let json = format!(
            r#"{{"schema": "stl-rebuild.program/1", "body_name": "tube", "parameters": [{{"name": "d", "value": 60}}, {{"name": "wall", "value": 2.5}}{params}], "features": [
            {{"id": "Base", "kind": "revolve", "operation": "new", "axis": {{"origin": [0, 0, 0], "dir": [0, 1, 0]}},
              "sketch": {{"plane": {{"world": "XY", "offset": 0}},
                "loops": [[{{"line": [[30, 0], [30, 50]]}}, {{"line": [[30, 50], [27.5, 50]]}}, {{"line": [[27.5, 50], [27.5, 0]]}}, {{"line": [[27.5, 0], [30, 0]]}}]],
                "dimensions": [{{"name": "d / 2", "type": "distance", "curve": 0}}, {{"name": "wall", "type": "distance", "curve": 2, "to": 0}}]}}}}{rest}]}}"#
        );
        Program::from_json(&json).unwrap()
    }

    /// A feature revolved from radius `lo` to `hi`, its diameters named `a` and `b`.
    fn ring(id: &str, operation: &str, turn: &str, (lo, hi): (f64, f64), (a, b): (&str, &str)) -> String {
        format!(
            r#", {{"id": "{id}", "kind": "revolve", "operation": "{operation}", "axis": {{"origin": [0, 0, 0], "dir": [0, 1, 0]}}{turn},
              "sketch": {{"plane": {{"world": "XY", "offset": 0}},
                "loops": [[{{"line": [[{lo}, 40], [{hi}, 40]]}}, {{"line": [[{hi}, 40], [{hi}, 44]]}}, {{"line": [[{hi}, 44], [{lo}, 44]]}}, {{"line": [[{lo}, 44], [{lo}, 40]]}}]],
                "dimensions": [{{"name": "{b} / 2", "type": "distance", "curve": 1}}, {{"name": "{a} / 2", "type": "distance", "curve": 3}}]}}}}"#
        )
    }

    /// The dimensions of feature `k` after [`from_walls`], and the parameters with their values.
    fn followed(mut p: Program, k: usize) -> (Vec<String>, Vec<(String, f64)>) {
        from_walls(&mut p);
        assert_eq!(p.check(), Ok(()));
        let (Op::Revolve { sketch, .. } | Op::Extrude { sketch, .. }) = &p.features[k].op else { panic!() };
        (sketch.dimensions.iter().map(|d| d.name.clone()).collect(), p.parameters.iter().map(|q| (q.name.clone(), q.value)).collect())
    }

    const PART: &str = r#", "angle": 30"#;

    #[test]
    fn what_is_level_with_a_bases_corner_follows_the_corner() {
        // The owner's bayonet parts: a 45 degree shoulder up to a wider tube, with an inner ledge at
        // 20, a lug on the ledge and a bore down to it. A wider tube makes the shoulder higher.
        let json = r#"{"schema": "stl-rebuild.program/1", "body_name": "tube", "parameters": [{"name": "d", "value": 60}, {"name": "wall", "value": 3}, {"name": "l", "value": 5}], "features": [
            {"id": "Base", "kind": "revolve", "operation": "new", "axis": {"origin": [0, 0, 0], "dir": [0, 1, 0]},
              "sketch": {"plane": {"world": "XY", "offset": 0},
                "loops": [[{"line": [[20, 0], [20, 5]]}, {"line": [[20, 5], [30, 15]]}, {"line": [[30, 15], [30, 40]]}, {"line": [[30, 40], [27, 40]]}, {"line": [[27, 40], [27, 20]]}, {"line": [[27, 20], [15, 20]]}, {"line": [[15, 20], [15, 0]]}, {"line": [[15, 0], [20, 0]]}]],
                "dimensions": [{"name": "d / 2", "type": "distance", "curve": 2}, {"name": "wall", "type": "distance", "curve": 4, "to": 2}, {"name": "l", "type": "length", "curve": 0}]}},
            {"id": "Lug 1", "kind": "revolve", "operation": "join", "axis": {"origin": [0, 0, 0], "dir": [0, 1, 0]}, "angle": 20,
              "sketch": {"plane": {"world": "XY", "offset": 0},
                "loops": [[{"line": [[27, 20], [27, 22]]}, {"line": [[27, 22], [25, 22]]}, {"line": [[25, 22], [25, 20]]}, {"line": [[25, 20], [27, 20]]}]]}},
            {"id": "Hook", "kind": "revolve", "operation": "join", "axis": {"origin": [0, 0, 0], "dir": [0, 1, 0]}, "angle": 20,
              "sketch": {"plane": {"world": "XY", "offset": 0},
                "loops": [[{"line": [[27, 40], [27, 32]]}, {"line": [[27, 32], [25, 34]]}, {"line": [[25, 34], [25, 40]]}, {"line": [[25, 40], [27, 40]]}]],
                "dimensions": [{"name": "40", "type": "distance", "curve": 3, "along": "y_axis"}, {"name": "34", "type": "distance", "curve": 1, "along": "y_axis"}]}},
            {"id": "Foot", "kind": "revolve", "operation": "join", "axis": {"origin": [0, 0, 0], "dir": [0, 1, 0]}, "angle": 20,
              "sketch": {"plane": {"world": "XY", "offset": 0},
                "loops": [[{"line": [[20, 5], [22, 5]]}, {"line": [[22, 5], [22, 7]]}, {"line": [[22, 7], [20, 5]]}]]}},
            {"id": "Bore", "kind": "extrude", "operation": "cut", "extent": {"direction": "negative", "distance": 20},
              "sketch": {"plane": {"world": "XZ", "offset": 40}, "loops": [[{"circle": {"center": [0, 0], "radius": 27}}]]}}]}"#;
        let mut p = Program::from_json(json).unwrap();
        levels_follow(&mut p);
        assert_eq!(p.check(), Ok(()));
        let sketch = |k: usize| match &p.features[k].op {
            Op::Revolve { sketch, .. } | Op::Extrude { sketch, .. } => sketch,
            _ => panic!(),
        };
        let names = |k: usize| sketch(k).dimensions.iter().map(|d| d.name.as_str()).collect::<Vec<_>>();
        assert_eq!(names(1), ["base_level"]);
        assert_eq!(names(2), ["base_level_2", "base_level_2 - 6"]);
        // A length of the base's own says where that corner is.
        assert_eq!(names(3), ["l"]);
        let Op::Extrude { extent, .. } = &p.features[4].op else { panic!() };
        assert_eq!((&sketch(4).plane, &extent.distance), (&program::Plane::World { world: program::WorldPlane::XZ, offset: Size::Expr("base_level_2".into()) }, &Some(Size::Expr("base_level_2 - base_level".into()))));
        // The base measures the two, and nobody can change them.
        let measured: Vec<_> = sketch(0).constraints.iter().filter_map(|c| if let Constraint::Measured { end, name, .. } = c { Some((*end, name.as_str())) } else { None }).collect();
        assert_eq!(measured, [(4, "base_level"), (3, "base_level_2")]);
        let sizes: Vec<_> = p.parameters.iter().filter(|q| q.role == program::MEASURED).map(|q| q.value).collect();
        assert_eq!(sizes, [20.0, 40.0]);
        // A run's own names reach the measures too.
        p.of_run(2);
        assert_eq!(p.check(), Ok(()));
    }

    #[test]
    fn what_is_turned_into_a_blocks_top_stays_level_with_it() {
        // A block 20 high with a pit turned into its top, and a round boss turned on beside it.
        let json = |top: f64| format!(r#"{{"schema": "stl-rebuild.program/1", "body_name": "pit", "parameters": [{{"name": "h", "value": 20}}, {{"name": "deep", "value": 12}}], "features": [
            {{"id": "Base", "kind": "extrude", "operation": "new", "extent": {{"direction": "positive", "distance": "h"}},
              "sketch": {{"plane": {{"world": "XY", "offset": 0}}, "loops": [[{{"line": [[-25, -25], [60, -25]]}}, {{"line": [[60, -25], [60, 25]]}}, {{"line": [[60, 25], [-25, 25]]}}, {{"line": [[-25, 25], [-25, -25]]}}]]}}}},
            {{"id": "Pit", "kind": "revolve", "operation": "cut", "axis": {{"origin": [0, 0, 20], "dir": [0, 0, 1]}},
              "sketch": {{"plane": {{"world": "XZ", "offset": 0}}, "dimensions": [{{"name": "deep", "type": "length", "curve": 1}}],
                "loops": [[{{"line": [[15, -{top}], [0, -8]]}}, {{"line": [[0, -8], [0, -{top}]]}}, {{"line": [[0, -{top}], [15, -{top}]]}}]]}}}},
            {{"id": "Boss", "kind": "revolve", "operation": "join", "axis": {{"origin": [40, 0, 20], "dir": [0, 0, 1]}},
              "sketch": {{"plane": {{"world": "XZ", "offset": 0}}, "dimensions": [{{"name": "{top}", "type": "distance", "curve": 0, "along": "y_axis"}}, {{"name": "26", "type": "distance", "curve": 1, "along": "y_axis"}}],
                "loops": [[{{"line": [[40, -{top}], [50, -{top}]]}}, {{"line": [[50, -{top}], [40, -26]]}}, {{"line": [[40, -26], [40, -{top}]]}}]]}}}}]}}"#);
        let dims = |top: f64| {
            let mut p = Program::from_json(&json(top)).unwrap();
            planes_follow(&mut p);
            assert_eq!(p.check(), Ok(()));
            [1, 2].map(|k| {
                let Op::Revolve { sketch, .. } = &p.features[k].op else { panic!() };
                sketch.dimensions.iter().map(|d| (d.curve, d.name.clone())).collect::<Vec<_>>()
            })
        };
        let own = |want: &[(usize, &str)]| want.iter().map(|(i, n)| (*i, n.to_string())).collect::<Vec<_>>();
        assert_eq!(dims(20.0), [own(&[(1, "deep"), (2, "h")]), own(&[(0, "h"), (1, "h + 6")])]);
        // Level with nothing that a size places.
        assert_eq!(dims(19.0), [own(&[(1, "deep")]), own(&[(0, "19"), (1, "26")])]);
    }

    #[test]
    fn a_plates_round_end_is_half_as_thick_as_the_plate() {
        // The owner's perno stond: 8 thick, its end at 54.35 rounded over the whole thickness.
        let json = |h: f64| format!(r#"{{"schema": "stl-rebuild.program/1", "body_name": "plate", "parameters": [{{"name": "h", "value": {h}}}], "features": [
            {{"id": "Base", "kind": "extrude", "operation": "new", "extent": {{"direction": "positive", "distance": "h"}},
              "sketch": {{"plane": {{"world": "XY", "offset": 0}}, "loops": [[{{"line": [[60, 54.35], [80, 54.35]]}}, {{"line": [[80, 54.35], [80, 90]]}}, {{"line": [[80, 90], [60, 90]]}}, {{"line": [[60, 90], [60, 54.35]]}}]]}}}},
            {{"id": "Step 1", "kind": "extrude", "operation": "cut", "extent": {{"direction": "positive"}},
              "sketch": {{"plane": {{"world": "YZ", "offset": 60}}, "loops": [
                [{{"line": [[58.35, 8], [58.35, 10]]}}, {{"line": [[58.35, 10], [50.35, 10]]}}, {{"line": [[50.35, 10], [50.35, 4]]}}, {{"line": [[50.35, 4], [54.35, 4]]}}, {{"arc": {{"ccw": false, "center": [58.35, 4], "start": [54.35, 4], "end": [58.35, 8], "radius": 4}}}}],
                [{{"line": [[58.35, 0], [58.35, -2]]}}, {{"line": [[58.35, -2], [50.35, -2]]}}, {{"line": [[50.35, -2], [50.35, 4]]}}, {{"line": [[50.35, 4], [54.35, 4]]}}, {{"arc": {{"ccw": true, "center": [58.35, 4], "start": [54.35, 4], "end": [58.35, 0], "radius": 4}}}}]]}}}}]}}"#);
        let dims = |h: f64| {
            let mut p = Program::from_json(&json(h)).unwrap();
            round_ends_follow(&mut p);
            assert_eq!(p.check(), Ok(()));
            let Op::Extrude { sketch, .. } = &p.features[1].op else { panic!() };
            sketch.dimensions.iter().map(|d| (d.curve, d.name.clone())).collect::<Vec<_>>()
        };
        let want = [(4, "h / 2"), (9, "h / 2"), (3, "h / 2"), (3, "54.35"), (4, "54.35 + h / 2"), (4, "h"), (9, "54.35 + h / 2")];
        assert_eq!(dims(8.0), want.map(|(i, n)| (i, n.to_string())));
        // A thicker plate's step of that size is no round of its whole end.
        assert_eq!(dims(12.0), []);
    }

    #[test]
    fn a_lug_is_measured_from_its_tubes_wall() {
        let lug = ring("Lug 1", "join", PART, (26.0, 27.5), ("a", "b"));
        let named = r#", {"name": "a", "value": 52}, {"name": "b", "value": 55}"#;
        let (dims, params) = followed(on_tube(named, &lug), 1);
        assert_eq!(dims, ["d / 2 - wall", "d / 2 - wall - lug_1_depth"]);
        assert_eq!(params, [("d".to_string(), 60.0), ("wall".to_string(), 2.5), ("lug_1_depth".to_string(), 1.5)]);
        // A slot through the wall, by the lug's own diameter before: from one face to the other.
        let slot = ring("Slot 1", "cut", PART, (27.5, 30.0), ("b", "d"));
        let (dims, params) = followed(on_tube(named, &format!("{lug}{slot}")), 2);
        assert_eq!(dims, ["d / 2", "d / 2 - wall"]);
        assert_eq!(params.len(), 3);
        // On the tube's outside.
        let outside = ring("Lug 1", "join", PART, (30.0, 32.0), ("d", "b"));
        assert_eq!(followed(on_tube(r#", {"name": "b", "value": 64}"#, &outside), 1).0, ["d / 2 + lug_1_depth", "d / 2"]);
        // A lug about another axis, or clear of every wall, keeps its diameters.
        let aside = lug.replace(r#""origin": [0, 0, 0]"#, r#""origin": [0, 0, 1]"#);
        assert_eq!(followed(on_tube(named, &aside), 1).0, ["b / 2", "a / 2"]);
        let clear = ring("Lug 1", "join", PART, (20.0, 22.0), ("a", "b"));
        assert_eq!(followed(on_tube(r#", {"name": "a", "value": 40}, {"name": "b", "value": 44}"#, &clear), 1).0, ["b / 2", "a / 2"]);
    }

    #[test]
    fn a_cut_drawn_on_out_of_the_body_is_measured_from_the_wall_it_breaks() {
        // A groove 1.5 deep in the tube's outside, drawn on to 34.
        let named = r#", {"name": "a", "value": 57}, {"name": "b", "value": 68}"#;
        let slot = ring("Slot 1", "cut", PART, (28.5, 34.0), ("a", "b"));
        let (dims, params) = followed(on_tube(named, &slot), 1);
        assert_eq!(dims, ["d / 2 + 4", "d / 2 - slot_1_depth"]);
        assert_eq!(params, [("d".to_string(), 60.0), ("wall".to_string(), 2.5), ("slot_1_depth".to_string(), 1.5)]);
        // A groove in the bore, drawn on towards the axis, and a window through the whole wall.
        let slot = ring("Slot 1", "cut", PART, (24.0, 28.5), ("a", "b"));
        assert_eq!(followed(on_tube(r#", {"name": "a", "value": 48}, {"name": "b", "value": 57}"#, &slot), 1).0, ["d / 2 - wall + slot_1_depth", "d / 2 - wall - 3.5"]);
        let slot = ring("Slot 1", "cut", PART, (27.5, 34.0), ("a", "b"));
        assert_eq!(followed(on_tube(r#", {"name": "a", "value": 55}, {"name": "b", "value": 68}"#, &slot), 1).0, ["d / 2 + 4", "d / 2 - wall"]);
        // A groove with two floors in a spigot that is 30 wide up to 42 and 28.5 above it: the open
        // side is measured from the wall beside it, the deeper floor is on the wall above.
        let mut p = on_tube(named, &ring("Slot 1", "cut", PART, (28.5, 34.0), ("a", "b")));
        let Op::Revolve { sketch, .. } = &mut p.features[0].op else { panic!() };
        sketch.loops = vec![[[30.0, 0.0], [30.0, 42.0], [28.5, 42.0], [28.5, 50.0], [27.5, 50.0], [27.5, 0.0]].windows(2).map(|w| Curve::Line([w[0], w[1]])).chain([Curve::Line([[27.5, 0.0], [30.0, 0.0]])]).collect()];
        sketch.dimensions[1].curve = 4;
        let Op::Revolve { sketch, .. } = &mut p.features[1].op else { panic!() };
        sketch.loops = vec![[[28.5, 40.0], [34.0, 40.0], [34.0, 41.5], [28.5, 41.5], [28.5, 45.0], [28.5, 40.0]].windows(2).map(|w| Curve::Line([w[0], w[1]])).collect()];
        sketch.dimensions[1].curve = 4;
        assert_eq!(followed(p, 1).0, ["d / 2 + 4", "28.5"]);
        // A spigot (30) under a head of radius 34, as wide as the groove is drawn: the head's
        // diameter is no size of the groove's, whose floor stayed 5.5 from it.
        let mut p = on_tube(&format!(r#", {{"name": "head", "value": 68}}{named}"#), &ring("Slot 1", "cut", PART, (28.5, 34.0), ("a", "b")));
        let Op::Revolve { sketch, .. } = &mut p.features[0].op else { panic!() };
        sketch.loops = vec![[[30.0, 0.0], [30.0, 50.0], [34.0, 50.0], [34.0, 80.0], [27.5, 80.0], [27.5, 0.0]].windows(2).map(|w| Curve::Line([w[0], w[1]])).chain([Curve::Line([[27.5, 0.0], [30.0, 0.0]])]).collect()];
        sketch.dimensions[1].curve = 4;
        sketch.dimensions.push(Dimension { name: "head / 2".into(), kind: DimensionKind::Distance, curve: 2, to: None, along: None });
        assert_eq!(followed(p, 1).0, ["d / 2 + 4", "d / 2 - slot_1_depth"]);
    }

    #[test]
    fn a_snap_ridges_tip_goes_with_the_wall() {
        // A ridge on the tube's outside, 1.2 high, that comes to a point.
        let ridge = r#", {"id": "Lug 1", "kind": "revolve", "operation": "join", "axis": {"origin": [0, 0, 0], "dir": [0, 1, 0]}, "angle": 40,
          "sketch": {"plane": {"world": "XY", "offset": 0},
            "loops": [[{"line": [[31.2, 12], [30, 11]]}, {"line": [[30, 11], [30, 15]]}, {"line": [[30, 15], [31.2, 12]]}]],
            "dimensions": [{"name": "d / 2", "type": "distance", "curve": 1}, {"name": "tip / 2", "type": "distance", "curve": 2, "along": "x_axis"}]}}"#;
        let (dims, params) = followed(on_tube(r#", {"name": "tip", "value": 62.4}"#, ridge), 1);
        assert_eq!(dims, ["d / 2", "d / 2 + lug_1_depth"]);
        assert_eq!(params.iter().map(|p| p.0.as_str()).collect::<Vec<_>>(), ["d", "wall", "lug_1_depth"]);
    }

    /// [`ring`] from 27.5 to 30, its outside by `d / 2` and its inside by `t` from it.
    fn thick(id: &str, operation: &str, (lo, hi): (f64, f64), by: &str) -> String {
        ring(id, operation, PART, (lo, hi), ("a", "b"))
            .replace(r#"{"name": "b / 2", "type": "distance", "curve": 1}"#, &format!(r#"{{"name": "{by}", "type": "distance", "curve": 1}}"#))
            .replace(r#"{"name": "a / 2", "type": "distance", "curve": 3}"#, r#"{"name": "t", "type": "distance", "curve": 3, "to": 1, "along": "x_axis"}"#)
    }

    #[test]
    fn a_lugs_side_on_a_wall_is_on_it_and_not_a_thickness_from_the_other() {
        // Both sides on walls: the thickness goes.
        let (dims, params) = followed(on_tube(r#", {"name": "t", "value": 2.5}"#, &thick("Lug 1", "join", (27.5, 30.0), "d / 2")), 1);
        assert_eq!(dims, ["d / 2", "d / 2 - wall"]);
        assert_eq!(params.len(), 2);
        // A lug on the outside, whose only diameter is its own outside.
        let (dims, params) = followed(on_tube(r#", {"name": "t", "value": 2}, {"name": "b", "value": 64}"#, &thick("Lug 1", "join", (30.0, 32.0), "b / 2")), 1);
        assert_eq!(dims, ["d / 2 + lug_1_depth", "d / 2"]);
        assert_eq!(params.iter().map(|p| p.0.as_str()).collect::<Vec<_>>(), ["d", "wall", "lug_1_depth"]);
        // Past the wall's end along the axis it is on no wall.
        let past = thick("Lug 1", "join", (27.5, 30.0), "d / 2").replace(", 40]", ", 60]").replace(", 44]", ", 64]");
        assert_eq!(followed(on_tube(r#", {"name": "t", "value": 2.5}"#, &past), 1).0, ["d / 2", "t"]);
    }

    #[test]
    fn a_hook_with_arcs_goes_with_the_wall_it_stands_on() {
        // A hook on the tube's inside at 27.5, its nose round, with no size of its own.
        let hook = |wall: f64| {
            format!(
                r#", {{"id": "Lug 1", "kind": "revolve", "operation": "join", "axis": {{"origin": [0, 0, 0], "dir": [0, 1, 0]}}, "angle": 20,
                  "sketch": {{"plane": {{"world": "XY", "offset": 0}},
                    "loops": [[{{"line": [[25.5, 10], [{wall}, 10]]}}, {{"line": [[{wall}, 10], [{wall}, 13]]}}, {{"line": [[{wall}, 13], [26, 13]]}},
                      {{"arc": {{"center": [26, 12.5], "radius": 0.5, "start": [26, 13], "end": [25.5, 12.5], "ccw": true}}}}, {{"line": [[25.5, 12.5], [25.5, 10]]}}]]}}}}"#
            )
        };
        assert_eq!(followed(on_tube("", &hook(27.5)), 1).0, ["d / 2 - wall", "10", "13", "1.5", "0.5", "2"]);
        assert!(followed(on_tube("", &hook(27.0)), 1).0.is_empty(), "off the wall");
        // Two arcs that meet do so at a place along the axis: here 12.5 up.
        let two = hook(27.5)
            .replace(r#"{"line": [[25.5, 12.5], [25.5, 10]]}"#, r#"{"arc": {"center": [35.468627, 11.25], "radius": 10.046708, "start": [25.5, 12.5], "end": [25.5, 10], "ccw": true}}"#);
        assert_eq!(followed(on_tube("", &two), 1).0, ["d / 2 - wall", "10", "13", "1.5", "0.5", "12.5", "10.046708", "2"]);
    }

    #[test]
    fn a_floors_length_gives_the_bore_inside_its_wall() {
        // The tube's wall as the length of its end, in place of a distance between its sides.
        let mut p = on_tube("", &ring("Lug 1", "join", PART, (26.0, 27.5), ("a", "b")));
        p.parameters.extend([("a", 52.0), ("b", 55.0)].map(|(n, value)| Parameter { name: n.to_string(), value, role: String::new(), comment: String::new(), unit: Unit::Mm }));
        let Op::Revolve { sketch, .. } = &mut p.features[0].op else { panic!() };
        sketch.dimensions[1] = Dimension { name: "wall".to_string(), kind: DimensionKind::Length, curve: 1, to: None, along: None };
        assert_eq!(followed(p, 1).0, ["d / 2 - wall", "d / 2 - wall - lug_1_depth"]);
    }

    #[test]
    fn a_shallow_groove_is_measured_from_the_wall_it_crosses() {
        // Drawn as far out of the wall as it goes in: one depth.
        let groove = ring("Revolve 1", "cut", "", (28.8, 31.2), ("a", "b"));
        let (dims, params) = followed(on_tube(r#", {"name": "a", "value": 57.6}, {"name": "b", "value": 62.4}"#, &groove), 1);
        assert_eq!(dims, ["d / 2 + revolve_1_depth", "d / 2 - revolve_1_depth"]);
        assert_eq!(params.last(), Some(&("revolve_1_depth".to_string(), 1.2)));
        // A collar all the way round keeps the diameter a designer gives it.
        let collar = ring("Revolve 1", "join", "", (30.0, 36.0), ("d", "b"));
        assert_eq!(followed(on_tube(r#", {"name": "b", "value": 72}"#, &collar), 1).0, ["b / 2", "d / 2"]);
    }

    #[test]
    fn a_lug_in_a_shelled_tube_is_measured_from_the_shells_inside() {
        let shell = r#", {"id": "Shell", "kind": "shell", "faces": [[0, 50, 0]], "thickness": "t"}"#;
        let lug = ring("Lug 1", "join", PART, (25.5, 27.0), ("a", "b"));
        let mut p = on_tube(r#", {"name": "t", "value": 3}, {"name": "a", "value": 51}, {"name": "b", "value": 54}"#, &format!("{shell}{lug}"));
        assert_eq!(followed(p.clone(), 2).0, ["d / 2 - t", "d / 2 - t - lug_1_depth"]);
        // Nothing names the tube's outside: its number.
        let Op::Revolve { sketch, .. } = &mut p.features[0].op else { panic!() };
        sketch.dimensions.clear();
        assert_eq!(followed(p, 2).0, ["30 - t", "30 - t - lug_1_depth"]);
    }

    #[test]
    fn a_lug_in_a_swept_tubes_end_is_measured_from_its_bore() {
        let json = format!(
            r#"{{"schema": "stl-rebuild.program/1", "body_name": "bend", "parameters": [{{"name": "d", "value": 60}}, {{"name": "wall", "value": 2.5}}, {{"name": "a", "value": 52}}, {{"name": "b", "value": 55}}], "features": [
            {{"id": "Base", "kind": "sweep", "operation": "new", "path": {{"plane": {{"world": "XY", "offset": 0}}, "curves": [{{"line": [[0, 50], [0, 0]]}}]}},
              "sketch": {{"plane": {{"world": "XZ", "offset": 50}}, "loops": [[{{"circle": {{"center": [0, 0], "radius": 30}}}}], [{{"circle": {{"center": [0, 0], "radius": 27.5}}}}]],
                "dimensions": [{{"name": "d", "type": "diameter", "curve": 0}}, {{"name": "d - 2 * wall", "type": "diameter", "curve": 1}}]}}}}{}]}}"#,
            ring("Lug 1", "join", PART, (26.0, 27.5), ("a", "b"))
        );
        assert_eq!(followed(Program::from_json(&json).unwrap(), 1).0, ["d / 2 - wall", "d / 2 - wall - lug_1_depth"]);
    }

    #[test]
    fn a_ribs_far_side_is_measured_from_the_wall_it_stands_on() {
        let x = 899f64.sqrt();
        let rib = format!(
            r#", {{"id": "Boss 1", "kind": "extrude", "operation": "join", "extent": {{"distance": 6, "direction": "positive"}},
              "sketch": {{"plane": {{"world": "XZ", "offset": 0}}, "dimensions": [{{"name": "d / 2", "type": "radius", "curve": 3}}],
                "loops": [[{{"line": [[{x}, -1], [31.5, -1]]}}, {{"line": [[31.5, -1], [31.5, 1]]}}, {{"line": [[31.5, 1], [{x}, 1]]}},
                {{"arc": {{"center": [0, 0], "radius": 30, "start": [{x}, 1], "end": [{x}, -1], "ccw": false}}}}]]}}}}"#
        );
        let (dims, params) = followed(on_tube("", &rib), 1);
        assert_eq!(dims, ["d / 2", "d / 2 + boss_1_depth"]);
        assert_eq!(params.last(), Some(&("boss_1_depth".to_string(), 1.5)));
    }

    #[test]
    fn a_grip_rib_goes_with_the_round_cap_it_stands_on() {
        // A cap 60 across, extruded, and a rib 2 wide on its side, turned from x towards y.
        let side = 899f64.sqrt();
        let rib = |turn: f64, center: f64| {
            let (s, c) = turn.to_radians().sin_cos();
            let at = |x: f64, y: f64| format!("[{}, {}]", x * c - y * s + center, x * s + y * c);
            let (a, b, d, e) = (at(side, -1.0), at(31.5, -1.0), at(31.5, 1.0), at(side, 1.0));
            let json = format!(
                r#"{{"schema": "stl-rebuild.program/1", "body_name": "cap", "parameters": [{{"name": "d", "value": 60}}], "features": [
                {{"id": "Base", "kind": "extrude", "operation": "new", "extent": {{"distance": 18, "direction": "positive"}},
                  "sketch": {{"plane": {{"world": "XY", "offset": 0}}, "dimensions": [{{"name": "d", "type": "diameter", "curve": 0}}],
                    "loops": [[{{"circle": {{"center": [{center}, 0], "radius": 30}}}}]]}}}},
                {{"id": "Boss 1", "kind": "extrude", "operation": "join", "extent": {{"distance": 14, "direction": "positive"}},
                  "sketch": {{"plane": {{"world": "XY", "offset": 0}},
                    "loops": [[{{"line": [{a}, {b}]}}, {{"line": [{b}, {d}]}}, {{"line": [{d}, {e}]}}, {{"arc": {{"center": [{center}, 0], "radius": 30, "start": {e}, "end": {a}, "ccw": false}}}}]]}}}}]}}"#
            );
            let mut p = Program::from_json(&json).unwrap();
            super::super::ends_follow(&mut p);
            followed(p, 1)
        };
        let (dims, params) = rib(0.0, 0.0);
        assert_eq!(dims, ["d / 2", "d / 2 + boss_1_depth"]);
        assert_eq!(params.last(), Some(&("boss_1_depth".to_string(), 1.5)));
        // At a slant its two sides are held as well, and all three keep their direction.
        assert_eq!(rib(75.0, 0.0).0, ["d / 2", "d / 2 + boss_1_depth", "1", "1", "15", "15", "15"]);
        // About a point that isn't the sketch's origin nothing would hold the rest of it.
        assert!(rib(0.0, 5.0).0.is_empty());
    }

    #[test]
    fn a_ribs_other_arc_goes_with_the_wall() {
        let [(a, b), (c, d)] = [30f64, 32.0].map(|r| (r * 0.8, r * 0.6));
        let rib = |inner: &str| {
            format!(
                r#", {{"id": "Boss 1", "kind": "extrude", "operation": "join", "extent": {{"distance": 6, "direction": "positive"}},
              "sketch": {{"plane": {{"world": "XZ", "offset": 0}}, "dimensions": [{{"name": "d / 2", "type": "radius", "curve": 3}}, {{"name": "{inner}", "type": "radius", "curve": 1}}],
                "loops": [[{{"line": [[{b}, {a}], [{d}, {c}]]}}, {{"arc": {{"center": [0, 0], "radius": 32, "start": [{d}, {c}], "end": [{c}, 12], "ccw": false}}}},
                {{"line": [[{c}, 12], [{a}, 10]]}}, {{"arc": {{"center": [0, 0], "radius": 30, "start": [{a}, 10], "end": [{b}, {a}], "ccw": true}}}}]]}}}}"#
            )
        };
        let (dims, params) = followed(on_tube("", &rib("32")), 1);
        // The end drawn towards the axis is held by its direction, from y.
        let side = |p: [f64; 2], q: [f64; 2]| held(0, &Curve::Line([p, q])).unwrap();
        let (to_axis, other) = (side([b, a], [d, c]), side([c, 12.0], [a, 10.0]));
        assert_eq!((to_axis.kind, to_axis.name.as_str(), to_axis.along), (DimensionKind::Angle, "36.869898", Some(program::SketchAxis::YAxis)));
        assert_eq!(other.kind, DimensionKind::Distance);
        assert_eq!(dims, ["d / 2".to_string(), "d / 2 + boss_1_depth".to_string(), to_axis.name.clone(), other.name.clone()]);
        assert_eq!(params.last(), Some(&("boss_1_depth".to_string(), 2.0)));
        // One a size gives already stays with it, and the rib's ends are held between the two walls.
        assert_eq!(followed(on_tube("", &rib("d / 2 + wall")), 1).0, ["d / 2".to_string(), "d / 2 + wall".to_string(), to_axis.name, other.name]);
    }

    /// A slot 8 to each side, cut 9 up from the end about Y: its floor `floor` from the axis, its
    /// far side drawn at `far`.
    fn slot(floor: f64, far: f64) -> String {
        let x = (far * far - 64.0).sqrt();
        format!(
            r#", {{"id": "Step 1", "kind": "extrude", "operation": "cut", "extent": {{"distance": 9, "direction": "negative"}},
              "sketch": {{"plane": {{"world": "XZ", "offset": 9}}, "loops": [[{{"line": [[{floor}, -8], [{x}, -8]]}},
                {{"arc": {{"center": [0, 0], "radius": {far}, "start": [{x}, -8], "end": [{x}, 8], "ccw": true}}}}, {{"line": [[{x}, 8], [{floor}, 8]]}}, {{"line": [[{floor}, 8], [{floor}, -8]]}}]]}}}}"#
        )
    }

    fn cut(mut p: Program) -> (Vec<String>, Vec<String>) {
        cuts_follow(&mut p);
        super::super::cut_from(&mut p);
        assert_eq!(p.check(), Ok(()));
        let Op::Extrude { sketch, .. } = &p.features[1].op else { panic!() };
        (sketch.dimensions.iter().map(|d| d.name.clone()).collect(), p.parameters.iter().map(|q| q.name.clone()).collect())
    }

    #[test]
    fn a_cut_round_a_wall_is_drawn_from_it_and_the_wall_keeps_its_size() {
        // Into the outside: how deep is a size, how far past the wall a number; its sides are held.
        assert_eq!(cut(on_tube("", &slot(28.5, 31.0))), (["d / 2 + 1", "d / 2 - step_1_width", "8", "8"].map(String::from).to_vec(), ["d", "wall", "step_1_width"].map(String::from).to_vec()));
        // Its arc on the wall.
        assert_eq!(cut(on_tube("", &slot(28.5, 30.0))).0, ["d / 2", "d / 2 - step_1_width", "8", "8"]);
        // Clear of every wall: as it was.
        assert_eq!(cut(on_tube("", &slot(10.0, 20.0))), (vec![], ["d", "wall"].map(String::from).to_vec()));
        // Beyond the tube's end, it passes no wall.
        let past = slot(28.5, 31.0).replace(r#""offset": 9"#, r#""offset": -1"#);
        assert!(cut(on_tube("", &past)).0.is_empty());
    }

    #[test]
    fn a_floor_that_meets_a_round_one_goes_as_deep() {
        // A groove round to an entry slot: the slot's floor touches the groove's at its end.
        let (x, far, c) = ((900f64 - 64.0).sqrt(), 30.0 * 0.5f64.sqrt(), 28.5 * 0.5f64.sqrt());
        let groove = format!(
            r#", {{"id": "Step 1", "kind": "extrude", "operation": "cut", "extent": {{"distance": 9, "direction": "negative"}},
              "sketch": {{"plane": {{"world": "XZ", "offset": 9}}, "loops": [[{{"line": [[28.5, 8], [{x}, 8]]}},
                {{"arc": {{"center": [0, 0], "radius": 30, "start": [{x}, 8], "end": [{far}, {far}], "ccw": true}}}}, {{"line": [[{far}, {far}], [{c}, {c}]]}},
                {{"arc": {{"center": [0, 0], "radius": 28.5, "start": [{c}, {c}], "end": [28.5, 0], "ccw": false}}}}, {{"line": [[28.5, 0], [28.5, 8]]}}]]}}}}"#
        );
        // By name, whatever their order; the side through the axis has its direction.
        let mut dims = cut(on_tube("", &groove)).0;
        dims.sort();
        assert_eq!(dims, ["45", "8", "d / 2", "d / 2 - step_1_width", "d / 2 - step_1_width"]);
    }

    #[test]
    fn an_stls_rounding_is_in_no_size() {
        // The tube's outside drawn a hair in: the groove's depth is still 1.5, from the size's 30.
        let mut p = on_tube("", &slot(28.5, 31.0));
        if let Op::Revolve { sketch, .. } = &mut p.features[0].op {
            sketch.loops[0][0] = Curve::Line([[29.999_999_3, 0.0], [29.999_999_3, 50.0]]);
        }
        cuts_follow(&mut p);
        assert_eq!(p.parameters.last().map(|q| (q.name.as_str(), q.value)), Some(("step_1_width", 1.5)));
        assert_eq!((tidy(7.999_921), tidy(1.234_567_8)), (8.0, 1.234_568));
        assert_eq!(stepped("d / 2 - wall - run", true, "wall"), "d / 2 - run");
        assert_eq!(stepped("d / 2 - wall_2", true, "wall"), "d / 2 - wall_2 + wall");
    }

    #[test]
    fn a_slanting_branchs_groove_is_measured_from_its_wall() {
        // The branch's axis is written to six places, so its wall is not quite 25 from it.
        let plane = r#""plane": {"origin": [-6.25, 12.5, 10.825], "x_dir": [0, 0.6546532892597642, 0.7559292763621287], "y_dir": [0.353553, 0.707107, -0.612372]}"#;
        let turned = |id: &str, op: &str, (r, s): (f64, f64), (from, to): (f64, f64), dims: &str| {
            format!(
                r#"{{"id": "{id}", "kind": "revolve", "operation": "{op}", "axis": {{"origin": [-6.25, 12.5, 10.825], "dir": [0.353553, 0.707107, -0.612372]}},
                "sketch": {{{plane}, "loops": [[{{"line": [[{s}, {from}], [{s}, {to}]]}}, {{"line": [[{s}, {to}], [{r}, {to}]]}}, {{"line": [[{r}, {to}], [{r}, {from}]]}}, {{"line": [[{r}, {from}], [{s}, {from}]]}}]], "dimensions": [{dims}]}}}}"#
            )
        };
        let size = |n: &str, c: usize| format!(r#"{{"name": "{n} / 2", "type": "distance", "curve": {c}}}"#);
        let json = format!(
            r#"{{"schema": "stl-rebuild.program/1", "body_name": "hub", "parameters": [{{"name": "d", "value": 50}}, {{"name": "a", "value": 47.6}}, {{"name": "b", "value": 52.4}}], "features": [{}, {}]}}"#,
            turned("Branch 1", "new", (0.0, 25.0), (17.68, 107.68), &size("d", 0)),
            turned("Revolve 2", "cut", (23.8, 26.2), (96.68, 99.68), &format!("{}, {}", size("b", 0), size("a", 2)))
        );
        let (dims, _) = followed(Program::from_json(&json).unwrap(), 1);
        assert_eq!(dims, ["d / 2 + revolve_2_depth", "d / 2 - revolve_2_depth"]);
    }

    #[test]
    fn a_slope_keeps_its_place_along_the_axis() {
        // A spigot in a tube's end: its slope runs 2.7 along the axis at any angle.
        let spigot = r#", {"id": "Revolve 1", "kind": "revolve", "operation": "join", "axis": {"origin": [0, 0, 0], "dir": [0, 1, 0]},
            "sketch": {"plane": {"world": "XY", "offset": 0}, "loops": [[{"line": [[24.8, 0], [30, 0]]}, {"line": [[30, 0], [27.3, -2.7]]}, {"line": [[27.3, -2.7], [27.3, -16.7]]}, {"line": [[27.3, -16.7], [24.8, -16.7]]}, {"line": [[24.8, -16.7], [24.8, 0]]}]],
            "dimensions": [{"name": "s / 2", "type": "distance", "curve": 2}, {"name": "a", "type": "angle", "curve": 1, "along": "y_axis"}]}}"#;
        let (dims, _) = followed(on_tube(r#", {"name": "s", "value": 54.6}, {"name": "a", "value": 45}"#, spigot), 1);
        assert_eq!(dims, ["d / 2 - revolve_1_depth", "a", "2.7"]);
        // A head's inside slope ends level with the shoulder outside it, and one that doesn't.
        let level = |y: f64| {
            let json = format!(
                r#"{{"schema": "stl-rebuild.program/1", "body_name": "lid", "parameters": [{{"name": "a", "value": 45}}], "features": [{{"id": "Base", "kind": "revolve", "operation": "new", "axis": {{"origin": [0, 0, 0], "dir": [0, 1, 0]}},
                "sketch": {{"plane": {{"world": "XY", "offset": 0}}, "loops": [[{{"line": [[29, 37], [29, 18.2]]}}, {{"line": [[29, 18.2], [24.8, 14]]}}, {{"line": [[24.8, 14], [24.8, 0]]}}, {{"line": [[24.8, 0], [27.3, 0]]}}, {{"line": [[27.3, 0], [27.3, {y}]]}}, {{"line": [[27.3, {y}], [32, {y}]]}}, {{"line": [[32, {y}], [32, 37]]}}, {{"line": [[32, 37], [29, 37]]}}]],
                "dimensions": [{{"name": "a", "type": "angle", "curve": 1, "along": "y_axis"}}]}}}}]}}"#
            );
            let mut p = Program::from_json(&json).unwrap();
            slopes_hold(&mut p);
            assert_eq!(p.check(), Ok(()));
            let Op::Revolve { sketch, .. } = &p.features[0].op else { panic!() };
            sketch.constraints.clone()
        };
        assert_eq!(level(14.0), [Constraint::Level { ends: [1, 4], along: program::SketchAxis::YAxis }]);
        assert_eq!(level(15.0), []);
    }

    #[test]
    fn a_turned_body_is_held_where_a_tab_stands_on_it() {
        // A cup from 5 to 40 along y, a tab from its far end inwards, and a hole in the tab.
        let cup = |lo: f64, tab: f64| {
            format!(
                r#"{{"schema": "stl-rebuild.program/1", "body_name": "cup", "parameters": [{{"name": "h", "value": 6}}], "features": [
                {{"id": "Base", "kind": "revolve", "operation": "new", "axis": {{"origin": [0, 0, 0], "dir": [0, 1, 0]}},
                  "sketch": {{"plane": {{"world": "XY", "offset": 0}},
                    "loops": [[{{"line": [[30, {lo}], [30, 40]]}}, {{"line": [[30, 40], [27, 40]]}}, {{"line": [[27, 40], [27, {lo}]]}}, {{"line": [[27, {lo}], [30, {lo}]]}}]]}}}},
                {{"id": "Boss 1", "kind": "extrude", "operation": "join", "extent": {{"direction": "negative", "distance": "h"}},
                  "sketch": {{"plane": {{"origin": [0, {tab}, 0], "x_dir": [1, 0, 0], "y_dir": [0, 0, -1]}},
                    "loops": [[{{"line": [[28, -8], [45, -8]]}}, {{"line": [[45, -8], [45, 8]]}}, {{"line": [[45, 8], [28, 8]]}}, {{"line": [[28, 8], [28, -8]]}}]]}}}},
                {{"id": "Hole 1", "kind": "hole", "at": [[38, {tab}, 0]], "direction": [0, -1, 0], "diameter": 5}}]}}"#
            )
        };
        let held_in = |json: &str| {
            let mut p = Program::from_json(json).unwrap();
            levels_hold(&mut p);
            assert_eq!(p.check(), Ok(()));
            let Op::Revolve { sketch, .. } = &p.features[0].op else { panic!() };
            sketch.dimensions.iter().map(|d| (d.curve, d.name.clone(), d.along)).collect::<Vec<_>>()
        };
        let held = |lo: f64, tab: f64| held_in(&cup(lo, tab));
        assert_eq!(held(5.0, 40.0), [(1, "40".to_string(), Some(program::SketchAxis::YAxis))]);
        // Not where the tab stands on no end, nor where a line of the profile is level with the origin.
        assert_eq!(held(5.0, 30.0), []);
        assert_eq!(held(0.0, 40.0), []);
        // A corner alone at the origin's level holds nothing: the cup's end at a slant.
        let slant = |json: String| json.replace("[27, 0]", "[27, -2]");
        assert_eq!(held_in(&slant(cup(0.0, 40.0))), [(1, "40".to_string(), Some(program::SketchAxis::YAxis))]);
    }

    #[test]
    fn a_threaded_bore_keeps_its_size() {
        let thread = r#", {"id": "Thread 1", "kind": "thread", "face": [27.501, 25, 0], "from": [0.001, 0, 0], "dir": [0, 1, 0], "length": 50, "size": "M55x2", "diameter": 55, "pitch": 2}"#;
        let bore = |named: bool| {
            let mut p = on_tube("", thread);
            if let Op::Revolve { sketch, .. } = &mut p.features[0].op
                && !named
            {
                sketch.dimensions.pop();
            }
            threads_hold(&mut p);
            assert_eq!(p.check(), Ok(()));
            let Op::Revolve { sketch, .. } = &p.features[0].op else { panic!() };
            sketch.dimensions.iter().map(|d| (d.curve, d.name.clone())).collect::<Vec<_>>()
        };
        assert_eq!(bore(false), [(0, "d / 2".to_string()), (2, "27.5".to_string())]);
        // One a size gives stays with it.
        assert_eq!(bore(true)[1..], [(2, "wall".to_string())]);
    }

    #[test]
    fn a_spigot_a_slope_joins_to_its_tube_is_measured_from_it() {
        // Turned on the tube's end, its shoulder's top corner on the tube's outside.
        let spigot = r#", {"id": "Revolve 1", "kind": "revolve", "operation": "join", "axis": {"origin": [0, 0, 0], "dir": [0, 1, 0]},
            "sketch": {"plane": {"world": "XY", "offset": 0},
              "loops": [[{"line": [[25, 0], [30, 0]]}, {"line": [[30, 0], [27, -3]]}, {"line": [[27, -3], [27, -15]]}, {"line": [[27, -15], [25, -15]]}, {"line": [[25, -15], [25, 0]]}]],
              "dimensions": [{"name": "s / 2", "type": "distance", "curve": 2}]}}"#;
        let step = slot(26.0, 27.0).replace(r#""offset": 9"#, r#""offset": -5"#);
        let mut p = on_tube(r#", {"name": "s", "value": 54}"#, &format!("{spigot}{step}"));
        cuts_follow(&mut p);
        from_walls(&mut p);
        assert_eq!(p.check(), Ok(()));
        let names = |k: usize| {
            let (Op::Revolve { sketch, .. } | Op::Extrude { sketch, .. }) = &p.features[k].op else { panic!() };
            sketch.dimensions.iter().map(|d| d.name.clone()).collect::<Vec<_>>()
        };
        // The cut on the spigot follows the tube with it.
        assert_eq!(names(1), ["d / 2 - revolve_1_depth"]);
        assert_eq!(names(2), ["d / 2 - revolve_1_depth", "d / 2 - revolve_1_depth - step_1_width", "8", "8"]);
        assert!(!p.parameters.iter().any(|q| q.name == "s"));
    }

    #[test]
    fn a_shoulder_at_45_degrees_gives_the_spigot_past_it() {
        let json = r#"{"id": "Base", "kind": "revolve", "operation": "new", "axis": {"origin": [0, 0, 0], "dir": [0, 1, 0]},
            "sketch": {"plane": {"world": "XY", "offset": 0},
              "loops": [[{"line": [[30, 50], [30, 3]]}, {"line": [[30, 3], [27, 0]]}, {"line": [[27, 0], [27, -15]]}, {"line": [[27, -15], [20, -15]]}, {"line": [[20, -15], [20, 50]]}, {"line": [[20, 50], [30, 50]]}]],
              "dimensions": [{"name": "d / 2", "type": "distance", "curve": 0}, {"name": "run", "type": "distance", "curve": 1, "to": 0, "along": "y_axis"}, {"name": "lean", "type": "angle", "curve": 1, "along": "y_axis"}]}}"#;
        let f: Feature = serde_json::from_str(json).unwrap();
        let radii = |lean: f64| {
            let values = HashMap::from([("d", 60.0), ("run", 3.0), ("lean", lean)]);
            turned_walls(&f, &|e| crate::evaluate::expression(e, &values).ok()).into_iter().map(|w| (w.2, w.3)).collect::<Vec<_>>()
        };
        assert_eq!(radii(45.0), [(30.0, "d / 2".to_string()), (27.0, "d / 2 - run".to_string())]);
        assert_eq!(radii(40.0).len(), 1);
    }

    /// A box `lo` to `hi` drawn on `plane` at `offset`, extruded `by` (Program JSON).
    fn block(id: &str, operation: &str, (plane, offset): (&str, f64), (lo, hi): ([f64; 2], [f64; 2]), extent: &str) -> String {
        let ([a, b], [c, d]) = (lo, hi);
        format!(
            r#", {{"id": "{id}", "kind": "extrude", "operation": "{operation}", "extent": {extent},
              "sketch": {{"plane": {{"world": "{plane}", "offset": {offset}}}, "loops": [[{{"line": [[{a}, {b}], [{c}, {b}]]}}, {{"line": [[{c}, {b}], [{c}, {d}]]}}, {{"line": [[{c}, {d}], [{a}, {d}]]}}, {{"line": [[{a}, {d}], [{a}, {b}]]}}]]}}}}"#
        )
    }

    /// Where the planes of the features after the first are, once they follow ([`planes_follow`]).
    fn planes(mut p: Program) -> Vec<String> {
        planes_follow(&mut p);
        assert_eq!(p.check(), Ok(()));
        let offset = |plane: &program::Plane| match plane {
            program::Plane::World { offset: Size::Expr(e), .. } => e.clone(),
            program::Plane::World { offset: Size::Number(v), .. } => text(*v),
            program::Plane::Moved { origin, offset: Size::Expr(e), .. } => format!("{e} from {origin:?}"),
            program::Plane::Moved { .. } | program::Plane::Frame { .. } => "free".to_string(),
        };
        let of = |f: &Feature| match &f.op {
            Op::Extrude { sketch, .. } => offset(&sketch.plane),
            Op::Hole(h) => h.plane.as_ref().map_or_else(|| "none".to_string(), offset),
            _ => panic!(),
        };
        p.features[1..].iter().map(of).collect()
    }

    #[test]
    fn a_plane_beside_a_turned_wall_follows_it() {
        let deep = r#"{"distance": 4, "direction": "negative"}"#;
        let window = |offset: f64, y: f64, extent: &str| planes(on_tube("", &block("Cut 1", "cut", ("YZ", offset), ([y, -4.0], [y + 10.0, 4.0]), extent)));
        // On the wall, a little outside it, and on the axis's other side.
        assert_eq!(window(30.0, 20.0, deep), ["d / 2"]);
        assert_eq!(window(30.5, 20.0, deep), ["d / 2 + 0.5"]);
        assert_eq!(window(-30.5, 20.0, r#"{"distance": 4, "direction": "positive"}"#), ["-(d / 2 + 0.5)"]);
        // Just inside the bore, a pad goes out from there; a cut that leaves the wall alone doesn't.
        let pad = |operation: &str| planes(on_tube("", &block("Boss 1", operation, ("YZ", 26.5), ([20.0, -4.0], [30.0, 4.0]), r#"{"distance": 0.5, "direction": "positive"}"#)));
        assert_eq!(pad("join"), ["d / 2 - wall - 1"]);
        assert_eq!(pad("cut"), ["26.5"]);
        // A slanting one, its normal (0.6, 0, -0.8), and one that leans along the tube.
        let slanting = |plane: &str| {
            let cut = block("Cut 1", "cut", ("YZ", 30.5), ([-4.0, 20.0], [4.0, 30.0]), deep);
            let cut = cut.replace(r#"{"world": "YZ", "offset": 30.5}"#, plane);
            assert!(cut.contains(plane));
            planes(on_tube("", &cut))
        };
        assert_eq!(slanting(r#"{"origin": [18.3, 0, -24.4], "x_dir": [-0.8, 0, -0.6], "y_dir": [0, 1, 0]}"#), ["d / 2 + 0.5 from [0.0, 0.0, 0.0]"]);
        assert_eq!(slanting(r#"{"origin": [18.3, 24.4, 0], "x_dir": [0, 0, 1], "y_dir": [0.8, -0.6, 0]}"#), ["free"]);
        // Past the tube's end, or nearer the axis than the wall.
        assert_eq!(window(30.0, 60.0, deep), ["30"]);
        assert_eq!(window(12.0, 20.0, deep), ["12"]);
    }

    #[test]
    fn a_slot_held_by_halves_has_its_width() {
        // A bayonet's slot: its sides 8 to either side of the axis, or 8 and 7.
        let slot = |low: f64| {
            let json = format!(
                r#"{{"schema": "stl-rebuild.program/1", "body_name": "cap", "parameters": [],
                "features": [{{"id": "Step 1", "kind": "extrude", "operation": "new", "extent": {{"distance": 10, "direction": "positive"}}, "sketch": {{"plane": {{"world": "XY", "offset": 0}},
                "loops": [[{{"line": [[20, {low}], [28, {low}]]}}, {{"line": [[28, {low}], [28, 8]]}}, {{"line": [[28, 8], [20, 8]]}}, {{"line": [[20, 8], [20, {low}]]}}]],
                "dimensions": [{{"name": "{}", "type": "distance", "curve": 0}}, {{"name": "8", "type": "distance", "curve": 2}}, {{"name": "28", "type": "distance", "curve": 1}}]}}}}]}}"#,
                -low
            );
            let mut p = Program::from_json(&json).unwrap();
            widths_named(&mut p);
            assert_eq!(p.check(), Ok(()));
            let Op::Extrude { sketch, .. } = &p.features[0].op else { panic!() };
            (sketch.dimensions.iter().map(|d| d.name.clone()).collect::<Vec<_>>(), p.parameters.iter().map(|q| (q.name.clone(), q.value)).collect::<Vec<_>>())
        };
        assert_eq!(slot(-8.0), (["step_1_across / 2", "step_1_across / 2", "28"].map(String::from).to_vec(), vec![("step_1_across".to_string(), 16.0)]));
        assert_eq!(slot(-7.0), (["7", "8", "28"].map(String::from).to_vec(), vec![]));
    }

    #[test]
    fn a_ball_end_has_half_the_pins_diameter() {
        // A pin about the sketch's y, with a ball of `r` at its foot: 5 is half its diameter.
        let pin = |r: f64, x: f64| {
            let json = format!(
                r#"{{"schema": "stl-rebuild.program/1", "body_name": "pin", "parameters": [{{"name": "d", "value": 10}}, {{"name": "ball", "value": {r}}}, {{"name": "l", "value": 40}}],
                "features": [{{"id": "Base", "kind": "revolve", "operation": "new", "axis": {{"origin": [0, 0, 0], "dir": [0, 1, 0]}}, "sketch": {{"plane": {{"world": "XY", "offset": 0}},
                "loops": [[{{"arc": {{"center": [{x}, 5], "radius": {r}, "start": [0, 0], "end": [5, 5], "ccw": true}}}}, {{"line": [[5, 5], [5, 40]]}}, {{"line": [[5, 40], [0, 40]]}}, {{"line": [[0, 40], [0, 0]]}}]],
                "dimensions": [{{"name": "d / 2", "type": "distance", "curve": 1}}, {{"name": "ball", "type": "radius", "curve": 0}}, {{"name": "l", "type": "length", "curve": 3}}]}}}}]}}"#
            );
            let mut p = Program::from_json(&json).unwrap();
            ball_ends_follow(&mut p);
            assert_eq!(p.check(), Ok(()));
            let Op::Revolve { sketch, .. } = &p.features[0].op else { panic!() };
            (sketch.dimensions[1].name.clone(), p.parameters.len())
        };
        assert_eq!(pin(5.0, 0.0), ("d / 2".to_string(), 2));
        // A dome flatter than a ball, and a round whose middle is off the axis, keep their size.
        assert_eq!(pin(8.0, 0.0), ("ball".to_string(), 3));
        assert_eq!(pin(5.0, 1.0), ("ball".to_string(), 3));
    }

    #[test]
    fn a_side_between_two_arcs_points_at_their_middle() {
        // The sector of a ring from 10 to 12, from 0 to 45 degrees; `off` moves the slanted side's inner end.
        let sector = |off: f64| {
            let (i, o) = (10.0 * std::f64::consts::FRAC_1_SQRT_2, 12.0 * std::f64::consts::FRAC_1_SQRT_2);
            let json = format!(
                r#"{{"schema": "stl-rebuild.program/1", "body_name": "ring", "parameters": [],
                "features": [{{"id": "Base", "kind": "extrude", "operation": "new", "extent": {{"distance": 10, "direction": "positive"}}, "sketch": {{"plane": {{"world": "XY", "offset": 0}},
                "loops": [[{{"line": [[10, 0], [12, 0]]}}, {{"arc": {{"center": [0, 0], "radius": 12, "start": [12, 0], "end": [{o}, {o}], "ccw": true}}}}, {{"line": [[{o}, {o}], [{i}, {y}]]}},
                {{"arc": {{"center": [0, 0], "radius": 10, "start": [{i}, {y}], "end": [10, 0], "ccw": false}}}}]]}}}}]}}"#,
                y = i + off
            );
            let mut p = Program::from_json(&json).unwrap();
            sides_radial(&mut p);
            let Op::Extrude { sketch, .. } = &p.features[0].op else { panic!() };
            sketch.constraints.clone()
        };
        assert_eq!(sector(0.0), vec![Constraint::Radial(2)]);
        assert_eq!(sector(0.1), vec![]);
    }

    #[test]
    fn a_side_that_touches_an_arc_of_its_own_size_is_held_by_the_touch() {
        // A quarter of a disc of 10, its side at x = 10 running up from `y`, `named` as its distance.
        let quarter = |named: &str, y: f64| {
            let x = (100.0 - y * y).sqrt();
            let json = format!(
                r#"{{"schema": "stl-rebuild.program/1", "body_name": "q", "parameters": [{{"name": "r", "value": 10}}, {{"name": "s", "value": 10}}],
                "features": [{{"id": "Base", "kind": "extrude", "operation": "new", "extent": {{"distance": 5, "direction": "positive"}}, "sketch": {{"plane": {{"world": "XY", "offset": 0}},
                "loops": [[{{"arc": {{"center": [0, 0], "radius": 10, "start": [0, -10], "end": [{x}, {y}], "ccw": true}}}}, {{"line": [[{x}, {y}], [{x}, 20]]}}, {{"line": [[{x}, 20], [0, 20]]}}, {{"line": [[0, 20], [0, -10]]}}]],
                "dimensions": [{{"name": "r", "type": "radius", "curve": 0}}, {{"name": "{named}", "type": "distance", "curve": 1}}]}}}}]}}"#
            );
            let mut p = Program::from_json(&json).unwrap();
            sides_touch(&mut p);
            assert_eq!(p.check(), Ok(()));
            let Op::Extrude { sketch, .. } = &p.features[0].op else { panic!() };
            (sketch.dimensions.len(), sketch.constraints.clone())
        };
        assert_eq!(quarter("r", 0.0), (1, vec![Constraint::Tangent([0, 1])]));
        // A size of its own, and a corner where the side doesn't touch, stay.
        assert_eq!(quarter("s", 0.0), (2, vec![]));
        assert_eq!(quarter("r", 6.0), (2, vec![]));
    }

    #[test]
    fn a_ring_of_three_or_more_has_its_count() {
        let ring = |n: u32| {
            let json = format!(
                r#"{{"schema": "stl-rebuild.program/1", "body_name": "cap", "parameters": [],
                "features": [{{"id": "Lug 1", "kind": "extrude", "operation": "new", "extent": {{"distance": 10, "direction": "positive"}}, "sketch": {{"plane": {{"world": "XY", "offset": 0}},
                "loops": [[{{"line": [[20, -8], [28, -8]]}}, {{"line": [[28, -8], [28, 8]]}}, {{"line": [[28, 8], [20, 8]]}}, {{"line": [[20, 8], [20, -8]]}}]]}}}},
                {{"id": "Lug 1 pattern", "kind": "pattern", "features": ["Lug 1"], "pattern": {{"type": "circular", "axis": {{"origin": [0, 0, 0], "dir": [0, 0, 1]}}, "count": {n}}}}}]}}"#
            );
            let mut p = Program::from_json(&json).unwrap();
            counts_named(&mut p, &|_| true);
            assert_eq!(p.check(), Ok(()));
            let Op::Pattern(program::Copies { pattern: program::Pattern::Circular { counted, .. }, .. }) = &p.features[1].op else { panic!() };
            (counted.clone(), p.parameters.iter().map(|q| (q.name.clone(), q.value, q.unit)).collect::<Vec<_>>())
        };
        assert_eq!(ring(3), (Some("lug_1_count".into()), vec![("lug_1_count".to_string(), 3.0, Unit::Count)]));
        assert_eq!(ring(2), (None, vec![]));
    }

    #[test]
    fn a_ring_on_another_ones_copies_shares_its_count() {
        // Three round lugs, and a hole in each: through its middle, or beside it.
        let counts = |x: f64| {
            let json = format!(
                r#"{{"schema": "stl-rebuild.program/1", "body_name": "cap", "parameters": [],
                "features": [{{"id": "Lug 1", "kind": "extrude", "operation": "new", "extent": {{"distance": 10, "direction": "positive"}}, "sketch": {{"plane": {{"world": "XY", "offset": 0}},
                "loops": [[{{"circle": {{"center": [30, 0], "radius": 8}}}}]]}}}},
                {{"id": "Lug 1 pattern", "kind": "pattern", "features": ["Lug 1"], "pattern": {{"type": "circular", "axis": {{"origin": [0, 0, 0], "dir": [0, 0, 1]}}, "count": 3}}}},
                {{"id": "Holes 1", "kind": "hole", "at": [[{x}, 0, 10]], "direction": [0, 0, -1], "diameter": 5,
                "pattern": {{"type": "circular", "axis": {{"origin": [0, 0, 5], "dir": [0, 0, -1]}}, "count": 3}}}}]}}"#
            );
            let mut p = Program::from_json(&json).unwrap();
            counts_named(&mut p, &|_| true);
            assert_eq!(p.check(), Ok(()));
            let Some(program::Pattern::Circular { counted, .. }) = ring_of(&p.features[2].op) else { panic!() };
            (counted.clone(), p.parameters.len())
        };
        assert_eq!(counts(30.0), (Some("lug_1_count".into()), 1));
        assert_eq!(counts(12.0), (Some("hole_1_count".into()), 2));
    }

    /// `count` round-ended slots 8 apart, cut into the part `solid`: the names their counts get.
    fn slots(solid: &dyn Fn(V3) -> bool, count: u32) -> Vec<(String, f64)> {
        let json = format!(
            r#"{{"schema": "stl-rebuild.program/1", "body_name": "vent", "parameters": [],
            "features": [{{"id": "Cut 1", "kind": "extrude", "operation": "cut", "extent": {{"distance": 3, "direction": "negative"}}, "sketch": {{"plane": {{"world": "XY", "offset": 3}},
            "loops": [[{{"line": [[1.5, -8], [1.5, 8]]}}, {{"arc": {{"center": [0, 8], "radius": 1.5, "start": [1.5, 8], "end": [-1.5, 8], "ccw": true}}}},
            {{"line": [[-1.5, 8], [-1.5, -8]]}}, {{"arc": {{"center": [0, -8], "radius": 1.5, "start": [-1.5, -8], "end": [1.5, -8], "ccw": true}}}}]]}}}},
            {{"id": "Cut 1 pattern", "kind": "pattern", "features": ["Cut 1"], "pattern": {{"type": "grid", "dir1": [1, 0, 0], "count1": {count}, "spacing1": 8}}}}]}}"#
        );
        let mut p = Program::from_json(&json).unwrap();
        counts_named(&mut p, solid);
        p.parameters.iter().map(|q| (q.name.clone(), q.value)).collect()
    }

    #[test]
    fn a_row_has_its_count_where_one_more_fits() {
        let plate = |to: f64, n: i32| {
            move |q: V3| {
                let cut = (0..n).any(|k| (q[0] - 8.0 * f64::from(k)).hypot((q[1].abs() - 8.0).max(0.0)) < 1.5);
                (-20.0..to).contains(&q[0]) && q[1].abs() < 20.0 && (0.0..3.0).contains(&q[2]) && !cut
            }
        };
        assert_eq!(slots(&plate(40.0, 4), 4), [("cut_1_count".to_string(), 4.0)]);
        // The plate ends in the next one, or just past the last.
        assert_eq!(slots(&plate(33.0, 4), 4), []);
        assert_eq!(slots(&plate(28.0, 4), 4), []);
        // Something else is cut there already, and a pair.
        assert_eq!(slots(&plate(60.0, 5), 4), []);
        assert_eq!(slots(&plate(40.0, 2), 2), []);
        // A wall stands beside the next one.
        let wall = |q: V3| plate(60.0, 4)(q) || (q[0] > 30.0 && q[1].abs() < 20.0 && q[2] >= 3.0 && q[2] < 9.0);
        assert_eq!(slots(&wall, 4), []);
    }

    #[test]
    fn a_rung_past_the_rails_ends_is_none() {
        // Three rungs 30 apart between two rails that end at `to`: a fourth would hang in the air.
        let rungs = |to: f64| {
            let json = r#"{"schema": "stl-rebuild.program/1", "body_name": "rack", "parameters": [],
                "features": [{"id": "Boss 1", "kind": "extrude", "operation": "join", "extent": {"distance": 60, "direction": "positive"},
                "sketch": {"plane": {"world": "YZ", "offset": 0}, "loops": [[{"circle": {"center": [20, 12], "radius": 3}}]]}},
                {"id": "Boss 1 pattern", "kind": "pattern", "features": ["Boss 1"], "pattern": {"type": "grid", "dir1": [0, 1, 0], "count1": 3, "spacing1": 30}}]}"#;
            let mut p = Program::from_json(json).unwrap();
            counts_named(&mut p, &|q| {
                let rail = (0.0..4.0).contains(&q[0]) || (56.0..60.0).contains(&q[0]);
                let rung = (0..3).any(|k| (q[1] - 20.0 - 30.0 * f64::from(k)).hypot(q[2] - 12.0) < 3.0);
                (0.0..60.0).contains(&q[0]) && (rung || (rail && (0.0..to).contains(&q[1]) && (0.0..25.0).contains(&q[2])))
            });
            p.parameters.len()
        };
        assert_eq!([rungs(100.0), rungs(130.0)], [0, 1]);
    }

    #[test]
    fn a_pair_of_holes_in_line_with_an_axis_has_its_spacing() {
        let pair = |to: [f64; 3]| {
            let json = format!(
                r#"{{"schema": "stl-rebuild.program/1", "body_name": "block", "parameters": [],
                "features": [{{"id": "Base", "kind": "extrude", "operation": "new", "extent": {{"distance": 10, "direction": "positive"}}, "sketch": {{"plane": {{"world": "XY", "offset": 0}},
                "loops": [[{{"circle": {{"center": [0, 0], "radius": 60}}}}]]}}}}, {{"id": "Holes 2", "kind": "hole", "at": [[-26, 15, 10], [{}, {}, {}]], "direction": [0, 0, -1], "diameter": 8.5}}]}}"#,
                to[0], to[1], to[2]
            );
            let mut p = Program::from_json(&json).unwrap();
            pairs_named(&mut p);
            assert_eq!(p.check(), Ok(()));
            let Op::Hole(h) = &p.features[1].op else { panic!() };
            (h.placed([-26.0, 15.0, 10.0]).map(|(_, m, out)| (m, out)), p.parameters.iter().map(|q| (q.name.clone(), q.value)).collect::<Vec<_>>())
        };
        assert_eq!(pair([36.0, 15.0, 10.0]), (Some(([5.0, 15.0, 10.0], [-1.0, 0.0, 0.0])), vec![("hole_2_spacing".to_string(), 62.0)]));
        // On a slant, and at no round number.
        assert_eq!(pair([36.0, 18.0, 10.0]), (None, vec![]));
        assert_eq!(pair([36.123_4, 15.0, 10.0]), (None, vec![]));
        // One of them in the middle of the round disc.
        let on_the_disc = Program::from_json(
            r#"{"schema": "stl-rebuild.program/1", "body_name": "block", "parameters": [],
            "features": [{"id": "Base", "kind": "extrude", "operation": "new", "extent": {"distance": 10, "direction": "positive"}, "sketch": {"plane": {"world": "XY", "offset": 0},
            "loops": [[{"circle": {"center": [0, 0], "radius": 60}}]]}}, {"id": "Holes 2", "kind": "hole", "at": [[0, 0, 10], [40, 0, 10]], "direction": [0, 0, -1], "diameter": 8.5}]}"#,
        );
        let mut p = on_the_disc.unwrap();
        pairs_named(&mut p);
        assert!(p.parameters.is_empty());
    }

    #[test]
    fn four_holes_in_the_arms_of_a_cross_have_no_count() {
        let named = |solid: &dyn Fn(V3) -> bool| {
            let json = r#"{"schema": "stl-rebuild.program/1", "body_name": "cross", "parameters": [],
                "features": [{"id": "Holes 1", "kind": "hole", "at": [[30, 0, 6]], "direction": [0, 0, -1], "diameter": 5,
                "pattern": {"type": "circular", "axis": {"origin": [0, 0, 0], "dir": [0, 0, 1]}, "count": 4}}]}"#;
            let mut p = Program::from_json(json).unwrap();
            counts_named(&mut p, solid);
            p.parameters.iter().map(|q| q.name.clone()).collect::<Vec<_>>()
        };
        assert_eq!(named(&|q| q[0].abs() < 14.0 || q[1].abs() < 14.0), Vec::<String>::new());
        assert_eq!(named(&|q| q[0].hypot(q[1]) < 40.0), ["hole_1_count"]);
    }

    #[test]
    fn two_on_a_bodys_feet_are_as_far_apart_as_the_feet() {
        // A channel 80 across with walls `a` and `b` thick, and posts or holes on the two walls.
        let channel = |a: f64, b: f64, rest: &str| {
            let (p, q) = (a - 40.0, 40.0 - b);
            let json = format!(
                r#"{{"schema": "stl-rebuild.program/1", "body_name": "rack", "parameters": [{{"name": "l", "value": 80}}, {{"name": "a", "value": {a}}}, {{"name": "b", "value": {b}}}, {{"name": "s", "value": 74}}],
                "features": [{{"id": "Base", "kind": "extrude", "operation": "new", "extent": {{"distance": 100, "direction": "positive"}}, "sketch": {{"plane": {{"world": "XY", "offset": 0}},
                "loops": [[{{"line": [[{p}, 20], [-40, 20]]}}, {{"line": [[-40, 20], [-40, 0]]}}, {{"line": [[-40, 0], [40, 0]]}}, {{"line": [[40, 0], [40, 20]]}}, {{"line": [[40, 20], [{q}, 20]]}}, {{"line": [[{q}, 20], [{q}, 4]]}}, {{"line": [[{q}, 4], [{p}, 4]]}}, {{"line": [[{p}, 4], [{p}, 20]]}}]],
                "dimensions": [{{"name": "l", "type": "length", "curve": 2}}, {{"name": "a", "type": "length", "curve": 0}}, {{"name": "b", "type": "length", "curve": 4}}]}}}}{rest}]}}"#
            );
            let mut p = Program::from_json(&json).unwrap();
            feet_follow(&mut p);
            assert_eq!(p.check(), Ok(()));
            let spacing = match &p.features.last().unwrap().op {
                Op::Pattern(program::Copies { pattern: program::Pattern::Grid { spacing1, .. }, .. }) | Op::Hole(program::Hole { pattern: Some(program::Pattern::Grid { spacing1, .. }), .. }) => format!("{spacing1:?}"),
                _ => "none".to_string(),
            };
            (spacing, p.parameters.iter().any(|q| q.name == "s"))
        };
        let posts = |x: f64| {
            block("Boss 1", "join", ("XZ", 20.0), ([x - 1.0, 9.0], [x + 1.0, 11.0]), r#"{"distance": 40, "direction": "positive"}"#)
                + r#", {"id": "Boss 1 pattern", "kind": "pattern", "features": ["Boss 1"], "pattern": {"type": "grid", "dir1": [1, 0, 0], "count1": 2, "spacing1": "s"}}"#
        };
        assert_eq!(channel(6.0, 6.0, &posts(-37.0)), (r#"Expr("l - a / 2 - b / 2")"#.to_string(), false));
        // Off the walls' middles.
        assert_eq!(channel(8.0, 6.0, &posts(-37.0)), (r#"Expr("s")"#.to_string(), true));
        let holes = |y: f64| format!(r#", {{"id": "Holes 1", "kind": "hole", "at": [[37, {y}, 10], [-37, {y}, 10]], "direction": [0, -1, 0], "diameter": 3}}"#);
        assert_eq!(channel(6.0, 6.0, &holes(20.0)).0, r#"Expr("l - a / 2 - b / 2")"#);
        assert_eq!(channel(6.0, 6.0, &holes(4.0)).0, "none");
        // Two in a row along the body, on one wall: no length of the sketch runs between them.
        let row = r#", {"id": "Holes 1", "kind": "hole", "at": [[37, 20, 10], [37, 20, 60]], "direction": [0, -1, 0], "diameter": 3}"#;
        assert_eq!(channel(6.0, 6.0, row).0, "none");
    }

    #[test]
    fn a_keyway_and_a_hole_follow_an_extruded_shaft() {
        let shaft = r#"{"id": "Base", "kind": "extrude", "operation": "new", "extent": {"distance": "h", "direction": "positive"},
            "sketch": {"plane": {"world": "YZ", "offset": 0}, "loops": [[{"circle": {"center": [0, 0], "radius": 8}}]], "dimensions": [{"name": "d", "type": "diameter", "curve": 0}]}}"#;
        let key = block("Pocket 1", "cut", ("XY", 8.0), ([15.0, -2.5], [45.0, 2.5]), r#"{"distance": 3, "direction": "negative"}"#);
        let hole = |x: f64, y: f64| format!(r#", {{"id": "Hole 1", "kind": "hole", "at": [[{x}, {y}, 0]], "direction": [-1, 0, 0], "diameter": 3, "depth": 5}}"#);
        let json = |rest: &str| format!(r#"{{"schema": "stl-rebuild.program/1", "body_name": "shaft", "parameters": [{{"name": "d", "value": 16}}, {{"name": "h", "value": 60}}], "features": [{shaft}{rest}]}}"#);
        let of = |rest: String| planes(Program::from_json(&json(&rest)).unwrap());
        assert_eq!(of(format!("{key}{}", hole(60.0, 0.0))), ["d / 2", "h"]);
        // A hole on no end, or beside it.
        assert_eq!(of(hole(50.0, 0.0)), ["none"]);
        assert_eq!(of(hole(60.0, 12.0)), ["none"]);
    }

    #[test]
    fn a_cut_from_a_boss_top_starts_at_the_boss_height() {
        let cut = |id: &str, at: f64, (lo, hi): ([f64; 2], [f64; 2]), extent: &str| block(id, "cut", ("XY", at), (lo, hi), extent);
        let base = block("Base", "new", ("XY", 0.0), ([0.0, 10.0], [20.0, 20.0]), r#"{"distance": 80, "direction": "positive"}"#);
        let boss = block("Boss 1", "join", ("XY", 0.0), ([0.0, 0.0], [20.0, 10.0]), r#"{"distance": "h", "direction": "positive"}"#);
        let down = r#"{"distance": "deep", "direction": "negative"}"#;
        let json = |rest: &str| format!(r#"{{"schema": "stl-rebuild.program/1", "body_name": "b", "parameters": [{{"name": "h", "value": 27}}, {{"name": "deep", "value": 9}}], "features": [{}{boss}{rest}]}}"#, base.trim_start_matches(", "));
        let of = |rest: String| planes(Program::from_json(&json(&rest)).unwrap());
        // One past the boss's edge, and one on from its floor.
        let corner = ([-1.0, -1.0], [6.0, 5.0]);
        assert_eq!(of(cut("Step 1", 27.0, corner, down) + &cut("Step 2", 18.0, corner, down)), ["0", "h", "h - deep"]);
        // Not one up from the top, at another height, or beside the boss.
        assert_eq!(of(cut("Step 1", 27.0, corner, r#"{"distance": "deep", "direction": "positive"}"#)), ["0", "27"]);
        assert_eq!(of(cut("Step 1", 26.0, corner, down)), ["0", "26"]);
        assert_eq!(of(cut("Step 1", 27.0, ([0.0, 12.0], [5.0, 18.0]), down)), ["0", "27"]);
    }

    #[test]
    fn a_boss_on_a_plates_far_side_takes_its_hole_along() {
        let plate = |x: f64| {
            let l = x + 50.0;
            format!(
                r#"{{"id": "Base", "kind": "extrude", "operation": "new", "extent": {{"distance": 26, "direction": "positive"}},
                "sketch": {{"plane": {{"world": "XZ", "offset": 4}}, "loops": [[{{"line": [[{l}, -3], [{l}, 0]]}}, {{"line": [[{l}, 0], [{x}, 0]]}}, {{"line": [[{x}, 0], [{x}, -3]]}}, {{"line": [[{x}, -3], [{l}, -3]]}}]],
                "dimensions": [{{"name": "l", "type": "length", "curve": 1}}]}}}}"#
            )
        };
        let rest = |x: f64| {
            let l = x + 50.0;
            block("Boss 1", "join", ("YZ", l), ([0.0, 0.0], [5.0, 8.0]), r#"{"distance": 20, "direction": "negative"}"#)
                + &format!(r#", {{"id": "Hole 1", "kind": "hole", "at": [[{l}, 0, 4]], "direction": [-1, 0, 0], "diameter": 3}}"#)
        };
        let of = |x: f64| planes(Program::from_json(&format!(r#"{{"schema": "stl-rebuild.program/1", "body_name": "leaf", "parameters": [{{"name": "l", "value": 50}}], "features": [{}{}]}}"#, plate(x), rest(x))).unwrap());
        assert_eq!(of(0.0), ["l", "l"]);
        // Its other end is not on the origin: nothing says which way the plate grows.
        assert_eq!(of(5.0), ["55", "none"]);
    }

    #[test]
    fn a_boxs_sides_reach_as_far_as_its_arcs() {
        // A quarter from east to north bulges past neither; one through north does.
        let arc = |start: [f64; 2], end: [f64; 2], ccw: bool| span(&[vec![Curve::Arc { center: [0.0, 0.0], radius: 5.0, start, end, ccw }]]).unwrap();
        assert_eq!(arc([4.0, 3.0], [-4.0, 3.0], true), ([-4.0, 3.0], [4.0, 5.0]));
        assert_eq!(arc([4.0, 3.0], [-4.0, 3.0], false).0[1], -5.0);
    }

    #[test]
    fn a_sketch_leaves_a_face_its_circle_would_outgrow() {
        // A boss of radius `r` on a hexagon-like plate 36 across, and a block beside a hub on it.
        let of = |rest: &str| {
            let base = r#"{"id": "Base", "kind": "extrude", "operation": "new", "extent": {"distance": "h", "direction": "positive"},
                "sketch": {"plane": {"world": "XZ", "offset": 0}, "loops": [[{"line": [[-18, -18], [18, -18]]}, {"line": [[18, -18], [18, 18]]}, {"line": [[18, 18], [-18, 18]]}, {"line": [[-18, 18], [-18, -18]]}]]}}"#;
            let mut p = Program::from_json(&format!(r#"{{"schema": "stl-rebuild.program/1", "body_name": "nut", "parameters": [{{"name": "h", "value": 12}}, {{"name": "d", "value": 33}}], "features": [{base}{rest}]}}"#)).unwrap();
            planes_follow(&mut p);
            assert_eq!(p.check(), Ok(()));
            let Op::Extrude { sketch, .. } = &p.features.last().unwrap().op else { panic!() };
            (sketch.face.is_some(), matches!(&sketch.plane, program::Plane::World { offset: Size::Expr(e), .. } if e == "h"))
        };
        let boss = |r: f64| {
            format!(
                r#", {{"id": "Boss 1", "kind": "extrude", "operation": "join", "extent": {{"distance": 3, "direction": "positive"}},
                "sketch": {{"plane": {{"world": "XZ", "offset": 12}}, "face": [17, 12, 17], "loops": [[{{"circle": {{"center": [0, 0], "radius": {r}}}}}]], "dimensions": [{{"name": "d", "type": "diameter", "curve": 0}}]}}}}"#
            )
        };
        assert_eq!(of(&boss(16.5)), (false, true));
        // 10% more stays on the plate: on the face still, and its plane is the plate's end too.
        assert_eq!(of(&boss(16.0)), (true, true));
        // A vane that starts just outside the hub, which grows onto it, and one further out.
        let vane = |x: f64| {
            let b = block("Boss 2", "join", ("XZ", 12.0), ([x, -1.0], [15.0, 1.0]), r#"{"distance": 3, "direction": "positive"}"#);
            boss(8.0) + &b.replace(r#""loops""#, r#""face": [17, 12, 17], "loops""#)
        };
        assert_eq!(of(&vane(8.1)), (false, true));
        assert_eq!(of(&vane(9.5)), (true, true));
    }

    #[test]
    fn a_pocket_in_the_end_of_a_raised_body_is_drawn_at_that_end() {
        // A knob from z 8 to 24, a pocket 6 deep in its top, and a hole in the pocket's floor.
        let base = block("Base", "new", ("XY", 8.0), ([-20.0, -20.0], [20.0, 20.0]), r#"{"distance": "h", "direction": "positive"}"#);
        let pocket = block("Pocket 1", "cut", ("XY", 24.0), ([-5.0, -5.0], [5.0, 5.0]), r#"{"distance": "deep", "direction": "negative"}"#).replace(r#""loops""#, r#""face": [15, 15, 24], "loops""#);
        let hole = r#"{"id": "Hole 1", "kind": "hole", "at": [[0, 0, 18]], "direction": [0, 0, -1], "face": [4, 4, 18], "diameter": 6}"#;
        let json = format!(r#"{{"schema": "stl-rebuild.program/1", "body_name": "knob", "parameters": [{{"name": "h", "value": 16}}, {{"name": "deep", "value": 6}}], "features": [{}{pocket}, {hole}]}}"#, base.trim_start_matches(','));
        let mut p = Program::from_json(&json).unwrap();
        planes_follow(&mut p);
        assert_eq!(p.check(), Ok(()));
        let by = |plane: &program::Plane| if let program::Plane::World { offset: Size::Expr(e), .. } = plane { e.clone() } else { String::new() };
        let Op::Extrude { sketch, .. } = &p.features[1].op else { panic!() };
        assert!(sketch.face.is_some() && by(&sketch.plane) == "8 + h", "{:?}", sketch.plane);
        let Op::Hole(h) = &p.features[2].op else { panic!() };
        assert_eq!(h.plane.as_ref().map(by).as_deref(), Some("8 + h - deep"));
    }
}
