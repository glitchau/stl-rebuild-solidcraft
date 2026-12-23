//! Lugs, slots and grooves drawn from the wall they stand on (issue #131 part 2, decision
//! 131-p2.1).

use super::{geom, numbered, round6, same_axis, sweep_axes, turned_walls, world_of};
use crate::evaluate::expression;
use crate::geom::V3;
use crate::program::{self, Curve, Dimension, DimensionKind, Feature, Op, Operation, Program, Size, Sketch};
use std::collections::HashMap;

/// A round wall: its axis (a point, a direction), its radius, and the sizes that give it.
type Wall = (V3, V3, f64, String);

/// The turned features' sizes across the axis, by the wall each stands on. A diameter of its own
/// that lies on a wall the features before it made is that wall (`base_diameter / 2 - base_wall`,
/// no parameter), and each other one is a depth from it (`lug_1_depth`). So a lug follows its wall:
/// golden funnel-spoked's, held at its own diameters, hung loose in the bore 10% wider.
pub(super) fn from_walls(program: &mut Program) {
    let mut walls: Vec<Wall> = Vec::new();
    for k in 0..program.features.len() {
        if k > 0 {
            on_walls(program, k, &walls);
        }
        let values: HashMap<&str, f64> = program.parameters.iter().map(|p| (p.name.as_str(), p.value)).collect();
        let value = |e: &str| expression(e, &values).ok();
        match &program.features[k].op {
            Op::Revolve { sketch, axis, angle: None, .. } => {
                let named = turned_walls(&program.features[k].op, &value);
                // A radius nothing names is a wall too: a shell's inside is measured from it.
                let plane = numbered(&program.parameters, &sketch.plane);
                for c in sketch.loops.iter().flatten() {
                    if let Some(r) = beside(&plane, c, (axis.origin, axis.dir))
                        && !named.iter().any(|w| (w.2 - r).abs() <= 1e-4)
                    {
                        walls.push((axis.origin, axis.dir, r, format!("{}", round6(r))));
                    }
                }
                walls.extend(named);
            }
            Op::Sweep(sw) => {
                let circles: Vec<&Curve> = sw.sketch.loops.iter().flatten().collect();
                for d in &sw.sketch.dimensions {
                    let Some(Curve::Circle { radius, .. }) = circles.get(d.curve) else { continue };
                    let size = match d.name.split_once(" - 2 * ") {
                        Some((outside, wall)) => format!("{outside} / 2 - {wall}"),
                        None => format!("{} / 2", d.name),
                    };
                    if d.kind == DimensionKind::Diameter && value(&size).is_some_and(|v| (v - radius).abs() <= 1e-4) {
                        walls.extend(sweep_axes(sw).into_iter().map(|(o, dir)| (o, dir, *radius, size.clone())));
                    }
                }
            }
            Op::Shell(shell) => {
                if let Size::Expr(t) = &shell.thickness
                    && let Some(v) = value(t)
                {
                    let inside: Vec<Wall> = walls.iter().filter(|w| w.2 > v).map(|w| (w.0, w.1, w.2 - v, format!("{} - {t}", w.3))).collect();
                    walls.extend(inside);
                }
            }
            _ => {}
        }
    }
}

/// How far a line along `axis` runs from it.
fn beside(plane: &program::Plane, c: &Curve, axis: (V3, V3)) -> Option<f64> {
    let Curve::Line([a, b]) = c else { return None };
    let off = |q| {
        let w = geom::sub(world_of(plane, q)?, axis.0);
        Some(geom::norm(geom::sub(w, geom::scale(axis.1, geom::dot(w, axis.1)))))
    };
    let (r, s) = (off(*a)?, off(*b)?);
    ((r - s).abs() <= 1e-6 && r > 1e-6).then_some(r)
}

/// Feature `k`'s own diameters by the `walls` of the features before it.
fn on_walls(program: &mut Program, k: usize, walls: &[Wall]) {
    let Op::Revolve { sketch, axis, operation, .. } = &program.features[k].op else { return };
    let (axis, cut) = ((axis.origin, axis.dir), *operation == Operation::Cut);
    let plane = numbered(&program.parameters, &sketch.plane);
    let curves: Vec<&Curve> = sketch.loops.iter().flatten().collect();
    // Each line along the axis with a diameter: its dimension, radius, and the parameter when it
    // is this feature's own.
    let before: Vec<String> = program.features[..k].iter().flat_map(names).collect();
    let across: Vec<(usize, f64, Option<String>)> = sketch
        .dimensions
        .iter()
        .enumerate()
        .filter(|(_, d)| d.kind == DimensionKind::Distance && d.to.is_none() && d.along.is_none())
        .filter_map(|(i, d)| {
            let own = d.name.strip_suffix(" / 2").filter(|p| program.parameters.iter().any(|q| q.name == *p) && !before.iter().any(|b| b == p));
            Some((i, beside(&plane, curves.get(d.curve)?, axis)?, own.map(str::to_string)))
        })
        .collect();
    let here = || walls.iter().filter(|w| same_axis(w.0, w.1, axis.0, axis.1) && !program::words(&w.3).is_empty());
    let on = |r: f64| here().find(|w| (w.2 - r).abs() <= 1e-4).map(|w| w.3.clone());
    // The ones on a wall, and the wall each other one is measured from.
    let roots: Vec<(usize, f64, Option<String>, String)> = across.iter().filter_map(|(i, r, own)| Some((*i, *r, own.clone(), on(*r)?))).collect();
    let mut depths: Vec<(String, f64, Vec<(usize, Option<usize>, String)>)> = Vec::new();
    for (i, r, own) in across.iter().filter(|a| on(a.1).is_none()) {
        let Some(own) = own.clone().filter(|p| program.features[k + 1..].iter().flat_map(names).all(|n| n != *p)) else { continue };
        if let Some(root) = roots.iter().min_by(|a, b| (a.1 - r).abs().total_cmp(&(b.1 - r).abs())) {
            depths.push((own, (root.1 - r).abs(), vec![(*i, Some(sketch.dimensions[root.0].curve), String::new())]));
        }
    }
    // A groove cut as far past its wall as into it: both by the wall and one depth.
    if roots.is_empty()
        && cut
        && let [(i, r, Some(p)), (j, s, Some(q))] = across.as_slice()
        && let Some(w) = here().find(|w| (0.5 * (r + s) - w.2).abs() <= 1e-4)
        && [p, q].iter().all(|p| program.features[k + 1..].iter().flat_map(names).all(|n| n != **p))
    {
        let sides = [(i, r), (j, s)].map(|(i, at)| (*i, None, format!("{} {}", w.3, if *at > w.2 { "+" } else { "-" })));
        depths.push((p.clone(), 0.5 * (r - s).abs(), sides.to_vec()));
        program.parameters.retain(|x| x.name != *q);
    }
    for (own, by, dims) in depths {
        let key = own.split("_diameter").next().unwrap_or(&own);
        let taken = |n: &String| program.parameters.iter().any(|p| p.name == *n);
        let name = (1..).map(|n| if n == 1 { format!("{key}_depth") } else { format!("{key}_depth_{n}") }).find(|n| !taken(n)).unwrap_or_default();
        if let Some(p) = program.parameters.iter_mut().find(|p| p.name == own) {
            (p.name, p.value) = (name.clone(), round6(by));
        }
        let Op::Revolve { sketch, .. } = &mut program.features[k].op else { return };
        for (i, to, from) in dims {
            let d = &mut sketch.dimensions[i];
            d.to = to;
            d.name = format!("{from} {name}").trim_start().to_string();
        }
    }
    for (_, _, own, wall) in roots {
        let Some(own) = own else { continue };
        program.parameters.retain(|p| p.name != own);
        let (half, whole) = (format!("{own} / 2"), format!("(2 * ({wall}))"));
        for f in &mut program.features[k..] {
            for size in f.sizes_mut() {
                if let Size::Expr(e) = size {
                    *e = program::rename(e, &own, &whole);
                }
            }
            for d in sketches(f).into_iter().flat_map(|s| s.dimensions.iter_mut()) {
                d.name = if d.name == half { wall.clone() } else { program::rename(&d.name, &own, &whole) };
            }
        }
    }
}

/// The parameters a feature's sizes and dimensions name.
fn names(f: &Feature) -> Vec<String> {
    let mut f = f.clone();
    let mut out: Vec<String> = Vec::new();
    for size in f.sizes_mut() {
        if let Size::Expr(e) = size {
            out.extend(program::words(e).into_iter().map(str::to_string));
        }
    }
    let dims: Vec<&Dimension> = sketches(&mut f).into_iter().flat_map(|s| s.dimensions.iter()).collect();
    out.extend(dims.iter().flat_map(|d| program::words(&d.name)).map(str::to_string));
    out
}

/// A feature's sketches with dimensions.
pub(super) fn sketches(f: &mut Feature) -> Vec<&mut Sketch> {
    match &mut f.op {
        Op::Extrude { sketch, .. } | Op::Revolve { sketch, .. } => vec![sketch],
        Op::Sweep(sw) => vec![&mut sw.sketch],
        Op::Loft(l) => l.sections.iter_mut().collect(),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tube 60 across with a 2.5 wall and, turned about its axis, a rectangle between two radii.
    fn tube(a: f64, b: f64, operation: &str) -> Program {
        let (da, db) = (2.0 * a, 2.0 * b);
        let json = format!(
            r#"{{"schema": "stl-rebuild.program/1", "body_name": "tube", "parameters": [{{"name": "base_diameter", "value": 60}}, {{"name": "base_wall", "value": 2.5}},
              {{"name": "lug_1_diameter", "value": {da}}}, {{"name": "lug_1_diameter_2", "value": {db}}}], "features": [
            {{"id": "Base", "kind": "revolve", "operation": "new", "axis": {{"origin": [0, 0, 0], "dir": [0, 1, 0]}},
              "sketch": {{"plane": {{"world": "XY", "offset": 0}},
                "loops": [[{{"line": [[30, 0], [30, 20]]}}, {{"line": [[30, 20], [27.5, 20]]}}, {{"line": [[27.5, 20], [27.5, 0]]}}, {{"line": [[27.5, 0], [30, 0]]}}]],
                "dimensions": [{{"name": "base_diameter / 2", "type": "distance", "curve": 0}}, {{"name": "base_wall", "type": "distance", "curve": 2, "to": 0}}]}}}},
            {{"id": "Lug 1", "kind": "revolve", "operation": "{operation}", "axis": {{"origin": [0, 0, 0], "dir": [0, 1, 0]}}, "angle": 30,
              "sketch": {{"plane": {{"world": "XY", "offset": 0}},
                "loops": [[{{"line": [[{a}, 5], [{a}, 9]]}}, {{"line": [[{a}, 9], [{b}, 9]]}}, {{"line": [[{b}, 9], [{b}, 5]]}}, {{"line": [[{b}, 5], [{a}, 5]]}}]],
                "dimensions": [{{"name": "lug_1_diameter / 2", "type": "distance", "curve": 0}}, {{"name": "lug_1_diameter_2 / 2", "type": "distance", "curve": 2}}]}}}}]}}"#
        );
        Program::from_json(&json).unwrap()
    }

    fn after(mut p: Program) -> (Vec<(String, Option<usize>)>, Vec<(String, f64)>) {
        from_walls(&mut p);
        assert_eq!(p.check(), Ok(()));
        let dims = sketches(p.features.last_mut().unwrap()).remove(0).dimensions.iter().map(|d| (d.name.clone(), d.to)).collect();
        (dims, p.parameters.iter().skip(2).map(|q| (q.name.clone(), q.value)).collect())
    }

    #[test]
    fn a_lug_is_a_depth_from_the_wall_it_stands_on() {
        let inside = "base_diameter / 2 - base_wall".to_string();
        let depth = |v| vec![("lug_1_depth".to_string(), v)];
        assert_eq!(after(tube(27.5, 26.0, "join")), (vec![(inside.clone(), None), ("lug_1_depth".to_string(), Some(0))], depth(1.5)));
        // On the outside, drawn the other way round.
        assert_eq!(after(tube(32.0, 30.0, "join")), (vec![("lug_1_depth".to_string(), Some(2)), ("base_diameter / 2".to_string(), None)], depth(2.0)));
        // A window from wall to wall has no size of its own there.
        assert_eq!(after(tube(27.5, 30.0, "cut")), (vec![(inside, None), ("base_diameter / 2".to_string(), None)], vec![]));
    }

    #[test]
    fn a_groove_past_its_wall_is_one_depth_and_one_off_the_walls_stays() {
        let both = vec![("base_diameter / 2 - lug_1_depth".to_string(), None), ("base_diameter / 2 + lug_1_depth".to_string(), None)];
        assert_eq!(after(tube(28.8, 31.2, "cut")), (both, vec![("lug_1_depth".to_string(), 1.2)]));
        let p = tube(28.8, 31.5, "cut");
        let own = |p: &Program| p.parameters.len();
        let mut q = p.clone();
        from_walls(&mut q);
        assert_eq!((own(&q), q == p), (4, true));
    }

    #[test]
    fn a_lug_in_a_shell_follows_its_thickness() {
        let mut p = tube(27.5, 26.0, "join");
        let Op::Revolve { sketch, .. } = &mut p.features[0].op else { panic!() };
        sketch.dimensions.clear();
        sketch.loops[0].truncate(0);
        sketch.loops[0].extend([[[30.0, 0.0], [30.0, 20.0]], [[30.0, 20.0], [0.0, 20.0]], [[0.0, 20.0], [0.0, 0.0]], [[0.0, 0.0], [30.0, 0.0]]].map(Curve::Line));
        let shell = Feature { id: "Shell".to_string(), op: Op::Shell(program::Shelled { faces: vec![[0.0, 20.0, 0.0]], thickness: Size::Expr("base_wall".to_string()) }), ..p.features[0].clone() };
        p.features.insert(1, shell);
        assert_eq!(after(p).0, [("30 - base_wall".to_string(), None), ("lug_1_depth".to_string(), Some(0))]);
    }
}
