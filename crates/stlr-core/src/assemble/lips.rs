//! A lip that keeps its distance from the plate's edge (issue #541).

use super::follow::{key_of, uses};
use crate::geom;
use crate::program::{Curve, Dimension, DimensionKind, Op, Operation, Parameter, Plane, Program, Sketch, WorldPlane};

/// How near two places are to be one.
const SAME: f64 = 2e-3;

/// A lip all round a plate keeps its distance from the plate's edge (decision 541-p3.3), and what
/// stands on the lip's sides goes with them: a plate a tenth longer has a lip a tenth longer, with
/// the hooks still on it.
pub(super) fn lips_follow(program: &mut Program) {
    for k in 1..program.features.len() {
        let Op::Extrude { sketch, operation: Operation::Join, .. } = &program.features[k].op else { continue };
        let name = key_of(&program.features[k], "wall");
        if !sketch.dimensions.iter().any(|d| d.name == name) {
            continue;
        }
        let Some((lip, own)) = sized(sketch) else { continue };
        let found = program.features[..k].iter().find_map(|f| {
            let Op::Extrude { sketch: s, operation: Operation::New | Operation::Join, .. } = &f.op else { return None };
            let same = matches!((&s.plane, &sketch.plane), (Plane::World { world: a, .. }, Plane::World { world: b, .. }) if a == b);
            let (plate, of) = sized(s).filter(|_| same)?;
            let gap = lip[0][0] - plate[0][0];
            let even = (0..2).all(|i| (lip[0][i] - plate[0][i] - gap).abs() <= SAME && (plate[1][i] - lip[1][i] - gap).abs() <= SAME);
            // The plate grows from a corner on the origin, or both ways from its middle.
            let middle = (0..2).all(|i| (plate[0][i] + plate[1][i]).abs() <= SAME);
            let corner = plate[0].iter().all(|v| v.abs() <= SAME);
            let plain = of.iter().all(|n| program.parameters.iter().any(|p| p.name == *n));
            (plain && gap > SAME && even && (corner || middle)).then_some((of, gap, middle))
        });
        let Some((of, gap, middle)) = found else { continue };
        let Some(first) = program.parameters.iter().position(|p| own.contains(&p.name)) else { continue };
        let inset = key_of(&program.features[k], "inset");
        let of_size = |d: &mut Dimension| {
            if let Some(i) = own.iter().position(|n| *n == d.name) {
                d.name = format!("{} - 2 * {inset}", of[i]);
            }
        };
        // Where a side of the lip is, from the origin.
        let side = |i: usize, high: bool| match (middle, high) {
            (true, _) => format!("{} / 2 - {inset}", of[i]),
            (false, true) => format!("{} - {inset}", of[i]),
            (false, false) => inset.clone(),
        };
        let place = |i: usize, high: bool, curve: usize| Dimension { name: side(i, high), kind: DimensionKind::Distance, curve, to: None, along: None };
        program.parameters.insert(first, Parameter { name: inset.clone(), value: crate::profile::typed(gap, SAME), role: "profile.inset".to_string(), ..program.parameters[first].clone() });
        let (before, later) = program.features.split_at_mut(k + 1);
        let Op::Extrude { sketch, .. } = &mut before[k].op else { continue };
        sketch.dimensions.iter_mut().for_each(of_size);
        if !middle {
            for (i, low) in lip[0].into_iter().enumerate() {
                let curve = sketch.loops[0].iter().position(|c| level(c, i).is_some_and(|v| (v - low).abs() <= SAME));
                sketch.dimensions.extend(curve.map(|c| place(i, false, c)));
            }
        }
        let Plane::World { world: flat, .. } = sketch.plane else { continue };
        for f in later {
            let Op::Extrude { sketch, operation: Operation::Join, .. } = &mut f.op else { continue };
            let Plane::World { world, .. } = sketch.plane else { continue };
            let Some((i, j)) = shared(flat, world) else { continue };
            // One side of each profile, against the one of the lip it lies on.
            let mut n = 0;
            for l in &sketch.loops {
                let on = l.iter().enumerate().find_map(|(c, x)| {
                    let v = level(x, j)?;
                    [false, true].into_iter().find(|h| (v - lip[usize::from(*h)][i]).abs() <= SAME).map(|h| place(i, h, n + c))
                });
                let held = |d: &Dimension| d.to.is_none() && d.kind == DimensionKind::Distance && (n..n + l.len()).contains(&d.curve);
                if !sketch.dimensions.iter().any(held) {
                    sketch.dimensions.extend(on);
                }
                n += l.len();
            }
        }
        for n in &own {
            if !uses(program, n) {
                program.parameters.retain(|p| p.name != *n);
            }
        }
    }
}

/// The corners and the names of the length and the width of the rectangle that a sketch's outline is.
fn sized(sketch: &Sketch) -> Option<([[f64; 2]; 2], [String; 2])> {
    let curves = sketch.loops.first().filter(|l| l.len() == 4)?;
    let ends = |i: usize| {
        let at: Vec<f64> = curves.iter().filter_map(|c| level(c, i)).collect();
        (at.len() == 2).then(|| (at[0].min(at[1]), at[0].max(at[1])))
    };
    let (x, y) = (ends(0)?, ends(1)?);
    let named = |i: usize| sketch.dimensions.iter().find(|d| d.kind == DimensionKind::Length && curves.get(d.curve).is_some_and(|c| level(c, 1 - i).is_some())).map(|d| d.name.clone());
    Some(([[x.0, y.0], [x.1, y.1]], [named(0)?, named(1)?]))
}

/// The one axis that two sketches share, by its place in each: x is 0 and y is 1.
fn shared(a: WorldPlane, b: WorldPlane) -> Option<(usize, usize)> {
    let ((_, x, y), (_, u, v)) = (a.axes(), b.axes());
    let both = [(0, 0), (0, 1), (1, 0), (1, 1)].into_iter().filter(|(i, j)| geom::dot([x, y][*i], [u, v][*j]) > 0.5);
    let both: Vec<(usize, usize)> = both.collect();
    (both.len() == 1).then(|| both[0])
}

/// Where a line square to one of the sketch's axes crosses it.
fn level(c: &Curve, i: usize) -> Option<f64> {
    let Curve::Line([a, b]) = c else { return None };
    ((a[i] - b[i]).abs() <= 1e-6 && (a[1 - i] - b[1 - i]).abs() > SAME).then_some(a[i])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lip_stays_in_from_the_plates_edge_and_takes_its_hooks_along() {
        let line = |a: [f64; 2], b: [f64; 2]| format!(r#"{{"line": [[{}, {}], [{}, {}]]}}"#, a[0], a[1], b[0], b[1]);
        let loops = |[x, y]: [f64; 2], [u, v]: [f64; 2]| format!("[{}, {}, {}, {}]", line([x, y], [x, v]), line([x, v], [u, v]), line([u, v], [u, y]), line([u, y], [x, y]));
        let sizes = |key: &str| format!(r#"{{"name": "{key}_length", "type": "length", "curve": 1}}, {{"name": "{key}_width", "type": "length", "curve": 0}}"#);
        let text = format!(
            r#"{{"schema": "{}", "units": "mm", "body_name": "Lid", "parameters": [
                {{"name": "base_length", "value": 90}}, {{"name": "base_width", "value": 60}}, {{"name": "base_height", "value": 2}},
                {{"name": "boss_1_length", "value": 82}}, {{"name": "boss_1_width", "value": 52}}, {{"name": "boss_1_wall", "value": 2}}, {{"name": "boss_1_height", "value": 3}}, {{"name": "boss_2_height", "value": 10}}],
              "features": [
                {{"id": "Base", "kind": "extrude", "operation": "new", "extent": {{"distance": "base_height", "direction": "positive"}}, "sketch": {{"plane": {{"world": "XY", "offset": 0}}, "loops": [{}], "dimensions": [{}]}}}},
                {{"id": "Boss 1", "kind": "extrude", "operation": "join", "extent": {{"distance": "boss_1_height", "direction": "positive"}}, "sketch": {{"plane": {{"world": "XY", "offset": "base_height"}}, "loops": [{}, {}], "dimensions": [{}, {{"name": "boss_1_wall", "type": "distance", "curve": 0, "to": 4}}]}}}},
                {{"id": "Boss 2", "kind": "extrude", "operation": "join", "extent": {{"distance": "boss_2_height", "direction": "positive"}}, "sketch": {{"plane": {{"world": "YZ", "offset": 25}}, "loops": [{}, {}]}}}}]}}"#,
            crate::program::SCHEMA,
            loops([0.0, 0.0], [90.0, 60.0]),
            sizes("base"),
            loops([4.0, 4.0], [86.0, 56.0]),
            loops([6.0, 6.0], [84.0, 54.0]),
            sizes("boss_1"),
            loops([4.0, 5.0], [6.0, 12.0]),
            loops([54.0, 5.0], [56.0, 12.0]),
        );
        let mut p: Program = serde_json::from_str(&text).expect("a program");
        lips_follow(&mut p);
        let names = |id: &str| sketch(&p, id).dimensions.iter().map(|d| (d.name.as_str(), d.curve)).collect::<Vec<_>>();
        let lip = [("base_length - 2 * boss_1_inset", 1), ("base_width - 2 * boss_1_inset", 0), ("boss_1_wall", 0), ("boss_1_inset", 0), ("boss_1_inset", 3)];
        assert_eq!(names("Boss 1"), lip);
        assert_eq!(names("Boss 2"), [("boss_1_inset", 0), ("base_width - boss_1_inset", 6)]);
        assert!(p.parameters.iter().any(|q| q.name == "boss_1_inset" && q.value == 4.0));
        assert!(!p.parameters.iter().any(|q| q.name == "boss_1_width"));
    }

    fn sketch<'a>(p: &'a Program, id: &str) -> &'a Sketch {
        p.features.iter().find_map(|f| if let (true, Op::Extrude { sketch, .. }) = (f.id == id, &f.op) { Some(sketch) } else { None }).expect("its sketch")
    }
}
