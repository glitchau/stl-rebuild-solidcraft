//! A drawn sketch's constraints and dimensions, as a person would give them (issue #15, decision
//! 229). Auto-constrain picks what to dimension, and some of what it picks is long though the
//! points are typed ([`profile::typed`]): a slanted line's length, or a line up to an arc. Two
//! things help:
//! - a long dimension takes its typed value, as a person types over it ([`type_long`]);
//! - where some stay long, what is round already is dimensioned first ([`round_first`]).
use serde_json::{Value, json};
use stlr_core::profile::{self, P2};

use crate::features::step;

/// The most parameters `inspect.parameter_variants` takes in one variant.
const GROUP: usize = 16;

/// The most groups tried in one sketch: each is a solve in a copy of the design.
const TRIES: usize = 30;

/// A dimension to type: its parameter and its new value.
type Long = (String, f64);

/// A constrained sketch: its degrees of freedom, its closed profiles and how many of its
/// dimensions are long.
struct Constrained {
    dof: i64,
    profiles: u64,
    long: usize,
}

/// Constrains the open `sketch` from the origin and closes it: the degrees of freedom left, and
/// how many closed profiles it has. `tol` is the STL's tolerance. `still`: no point may move, so a
/// dimension that stays long keeps its value.
///
/// Auto-constrain's own choice stands when it leaves nothing long, or when dimensioning what is
/// round first leaves no less.
pub fn finish(sketch: &Value, tol: f64, still: bool) -> Result<(i64, u64), String> {
    let checkpoint = || -> Result<Value, String> { Ok(step("edit.checkpoint", json!({}))?["checkpoint"].clone()) };
    let restore = |c: &Value, forget: bool| step("edit.restore_checkpoint", if forget { json!({"checkpoint": c, "forget": true}) } else { json!({"checkpoint": c}) });
    let start = checkpoint()?;
    let mut kept = constrained(sketch, tol, false)?;
    if kept.long == 0 {
        restore(&start, true)?;
        return Ok((kept.dof, kept.profiles));
    }
    restore(&start, false)?;
    let start = checkpoint()?;
    let round = constrained(sketch, tol, true)?;
    if round.long < kept.long && round.dof == kept.dof && round.profiles == kept.profiles {
        restore(&start, true)?;
        kept = round;
    } else {
        // Auto-constrain's choice, made again (it is the same each time).
        restore(&start, false)?;
        kept = constrained(sketch, tol, false)?;
    }
    // A point may move 0.2 of the tolerance: less than typing the outline may, as the faces it
    // meets are drawn already.
    if !still {
        type_long(sketch, 0.2 * tol, 0.2 * tol)?;
    }
    Ok((kept.dof, kept.profiles))
}

fn constrained(sketch: &Value, tol: f64, round: bool) -> Result<Constrained, String> {
    if round {
        round_first()?;
    }
    let dof = step("sketch.auto_constrain_from_datum", json!({}))?["dof"].as_i64().unwrap_or(-1);
    let profiles = step("sketch.finish", json!({}))?["profiles"].as_u64().unwrap_or(0);
    let long = long(&step("sketch.inspect", json!({"sketch": sketch}))?, 0.2 * tol).len();
    Ok(Constrained { dof, profiles, long })
}

/// Dimensions what is round in the open sketch, after its relations (parallel, tangent): the radii,
/// the centres' places, the run and rise of slanted lines, then the corners' places. One that
/// others already fix is taken out again.
fn round_first() -> Result<(), String> {
    let mut dof = step("sketch.auto_constrain_from_datum", json!({"dimensions": false}))?["dof"].as_i64().unwrap_or(0);
    for (entities, kind) in round_sizes(&step("sketch.inspect", json!({}))?) {
        if dof <= 0 {
            break;
        }
        let made = step("sketch.dimension", json!({"entities": entities, "type": kind, "if_redundant": "driven", "scale_sketch": false}))?;
        if made["driven"].as_bool() == Some(true) {
            step("sketch.delete", json!({"entities": made["created"]["dimensions"]}))?;
        } else {
            dof = made["sketch"]["dof"].as_i64().unwrap_or(dof);
        }
    }
    Ok(())
}

/// The sizes of the inspected sketch that are round, in the order [`round_first`] gives them: what
/// each dimension is between, and its type.
fn round_sizes(inspected: &Value) -> Vec<(Vec<String>, &'static str)> {
    let p2 = |v: &Value| -> Option<P2> { Some([v[0].as_f64()?, v[1].as_f64()?]) };
    let round = |v: f64| v.abs() > 1e-6 && is_typed(v);
    let axes = ["distance_x", "distance_y"];
    let (mut radii, mut centres, mut slants, mut corners) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for c in inspected["curves"].as_array().into_iter().flatten() {
        let Some(id) = c["id"].as_str() else { continue };
        if let (Some(r), Some(q), Some(centre)) = (c["radius"].as_f64(), p2(&c["center_at"]), c["center"].as_str()) {
            let (size, kind) = if c["type"].as_str() == Some("circle") { (2.0 * r, "diameter") } else { (r, "radius") };
            if round(size) {
                radii.push((vec![id.to_string()], kind));
            }
            centres.extend((0..2).filter(|&k| round(q[k])).map(|k| (vec!["origin".to_string(), centre.to_string()], axes[k])));
        }
        if let (Some(a), Some(b), Some(start), Some(end)) = (p2(&c["start_at"]), p2(&c["end_at"]), c["start"].as_str(), c["end"].as_str()) {
            let slanted = c["type"].as_str() == Some("line") && (0..2).all(|k| (a[k] - b[k]).abs() > 1e-6);
            if slanted {
                slants.extend((0..2).filter(|&k| round(a[k] - b[k])).map(|k| (vec![start.to_string(), end.to_string()], axes[k])));
            }
            corners.extend((0..2).filter(|&k| round(a[k])).map(|k| (vec!["origin".to_string(), start.to_string()], axes[k])));
        }
    }
    radii.into_iter().chain(centres).chain(slants).chain(corners).collect()
}

/// Types the long dimensions of the finished `sketch`, as many as it takes. A group that conflicts
/// with the sketch's constraints, or moves the drawing too far ([`holds`]), is halved; a dimension
/// refused on its own keeps its value.
///
/// Each group is first tried in a copy of the design: SolidCraft refuses a change that conflicts,
/// and a refused command would end the run.
fn type_long(sketch: &Value, tol: f64, limit: f64) -> Result<(), String> {
    if tol < 0.5 * profile::TYPED {
        return Ok(());
    }
    let before = step("sketch.inspect", json!({"sketch": sketch}))?;
    let drawn = points(&before);
    let mut groups: Vec<Vec<Long>> = long(&before, tol).chunks(GROUP).map(<[Long]>::to_vec).collect();
    groups.reverse();
    let mut tries = 0;
    while let Some(group) = groups.pop() {
        tries += 1;
        if tries > TRIES {
            break;
        }
        if !taken(sketch, &group, &drawn, limit)? && group.len() > 1 {
            let (a, b) = group.split_at(group.len() / 2);
            groups.extend([b.to_vec(), a.to_vec()]);
        }
    }
    Ok(())
}

/// Changes the dimensions of `group` together; whether they stayed changed.
fn taken(sketch: &Value, group: &[Long], drawn: &[P2], limit: f64) -> Result<bool, String> {
    let set: serde_json::Map<String, Value> = group.iter().map(|(p, v)| (p.clone(), json!(v))).collect();
    let tried = step("inspect.parameter_variants", json!({"variants": [{"name": "typed", "set": set}]}))?;
    let result = &tried["results"][0];
    let clean = ["failed", "sketches_failed", "sketches_flipped"].iter().all(|k| result["diagnostics"][k].as_array().is_none_or(Vec::is_empty));
    if result["ok"].as_bool() != Some(true) || !clean {
        return Ok(false);
    }
    let checkpoint = step("edit.checkpoint", json!({}))?["checkpoint"].clone();
    step("parameters.change", json!({"changes": set}))?;
    let now = points(&step("sketch.inspect", json!({"sketch": sketch}))?);
    let near = holds(drawn, &now, limit);
    step("edit.restore_checkpoint", if near { json!({"checkpoint": checkpoint, "forget": true}) } else { json!({"checkpoint": checkpoint}) })?;
    Ok(near)
}

fn is_typed(v: f64) -> bool {
    (v / profile::TYPED - (v / profile::TYPED).round()).abs() * profile::TYPED <= 1e-6
}

/// Whether the points `now` still are the drawing: none more than `limit` from where it was drawn,
/// and no coordinate that was typed moved off its number. A gusset's slanted edge at 42.43 for
/// 42.4264 put its corner at 40.005 for 40, and a dome's centre off the axis it turns about.
fn holds(drawn: &[P2], now: &[P2], limit: f64) -> bool {
    now.len() == drawn.len()
        && now.iter().zip(drawn).all(|(n, d)| (n[0] - d[0]).hypot(n[1] - d[1]) <= limit && (0..2).all(|k| !is_typed(d[k]) || is_typed(n[k])))
}

fn points(inspected: &Value) -> Vec<P2> {
    inspected["points"].as_array().into_iter().flatten().filter_map(|p| Some([p["at"][0].as_f64()?, p["at"][1].as_f64()?])).collect()
}

/// The inspected sketch's dimensions in mm that aren't typed, with their typed values. Left out:
/// angles, driven dimensions, one given by a named parameter, and one that would come to 0.
fn long(inspected: &Value, tol: f64) -> Vec<Long> {
    inspected["constraints"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|c| c["type"].as_str() != Some("angle") && c["driven"].as_bool() != Some(true))
        .filter_map(|c| {
            let (param, value, expression) = (c["param"].as_str()?, c["value"].as_f64()?, c["expression"].as_str()?);
            expression.trim_end_matches("mm").trim().parse::<f64>().ok()?;
            let to = profile::typed(value, tol);
            (to != 0.0 && (to - value).abs() > 1e-9).then(|| (param.to_string(), to))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_typed_coordinate_stays_typed() {
        let drawn = [[5.0, 35.0], [35.0, 5.0], [5.7735, 2.0]];
        // A point that was not round may move a little, and one that was may move to another round place.
        assert!(holds(&drawn, &[[5.0, 35.0], [35.01, 5.0], [5.77, 2.0]], 0.011));
        assert!(!holds(&drawn, &[[5.0, 35.005], [35.0, 5.0], [5.77, 2.0]], 0.01));
        assert!(!holds(&drawn, &[[5.0, 35.0], [35.0, 5.0], [5.75, 2.0]], 0.01), "too far");
        assert!(!holds(&drawn, &drawn[..2], 0.01), "a point gone");
    }

    #[test]
    fn what_is_round_is_dimensioned_before_what_follows_from_it() {
        // A slanted line between two corners on round numbers, then an arc it runs up to.
        let sketch = json!({"curves": [
            {"type": "line", "id": "l1", "start": "l1.start", "end": "l1.end", "start_at": [35.0, 5.0], "end_at": [5.0, 35.0]},
            {"type": "arc", "id": "a1", "center": "a1.center", "center_at": [0.0, 12.5], "radius": 8.0, "start": "l1.end", "end": "a1.end", "start_at": [5.0, 35.0], "end_at": [7.7312, 9.1]},
        ]});
        let sizes: Vec<(String, &str)> = round_sizes(&sketch).into_iter().map(|(e, k)| (e.join(" "), k)).collect();
        let want = [("a1", "radius"), ("origin a1.center", "distance_y"), ("l1.start l1.end", "distance_x"), ("l1.start l1.end", "distance_y"),
                    ("origin l1.start", "distance_x"), ("origin l1.start", "distance_y"), ("origin l1.end", "distance_x"), ("origin l1.end", "distance_y")];
        assert_eq!(sizes, want.map(|(e, k)| (e.to_string(), k)));
    }

    #[test]
    fn only_long_lengths_of_their_own_are_typed() {
        let sketch = json!({"constraints": [
            {"type": "horizontal", "id": "k1"},
            {"type": "length", "param": "d1", "value": 5.7735, "expression": "5.7735"},
            {"type": "distance_x", "param": "d2", "value": 26.41, "expression": "26.41"},
            {"type": "radius", "param": "d3", "value": 5.999999, "expression": "5.999999 mm"},
            {"type": "angle", "param": "d4", "value": 33.3333, "expression": "33.3333 deg"},
            {"type": "length", "param": "d5", "value": 12.3456, "expression": "base_length"},
            {"type": "length", "param": "d6", "value": 12.3456, "expression": "12.3456", "driven": true},
            {"type": "length", "param": "d7", "value": 0.004, "expression": "0.004"},
        ]});
        assert_eq!(long(&sketch, 0.005), vec![("d1".to_string(), 5.77), ("d3".to_string(), 6.0)]);
    }
}
