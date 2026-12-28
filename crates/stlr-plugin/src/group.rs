//! A sketch whose outline keeps its shape (decision 9-p22.14): its curves are one SolidCraft group,
//! placed by two dimensions. Lettering read off an STL follows a font's curves, and none of its
//! hundreds of lines and arcs is a size that a person would change.

use serde_json::{Value, json};
use stlr_core::profile::{self, P2};

use crate::features::step;

/// The ids of the open sketch's curves.
pub fn curves() -> Result<Vec<String>, String> {
    Ok(ids(&step("sketch.inspect", json!({}))?))
}

/// Groups the curves drawn in the open sketch since `before`, places the group from the sketch's
/// origin and closes the sketch: the degrees of freedom left, and how many closed profiles it has.
pub fn finish(before: &[String], name: &str) -> Result<(i64, u64), String> {
    let inspected = step("sketch.inspect", json!({}))?;
    let own: Vec<String> = ids(&inspected).into_iter().filter(|c| !before.contains(c)).collect();
    let at = middle(&inspected, &own).ok_or_else(|| format!("{name}: no outline to group"))?;
    let point = step("sketch.point", json!({"point": at}))?["point"].clone();
    let made = step("sketch.group.make", json!({"curves": own, "name": name, "origin": point}))?;
    for (k, kind, level) in [(0, "horizontal", "vertical"), (1, "vertical", "horizontal")] {
        // SolidCraft measures a distance without its sign, and none of 0.
        if at[k] == 0.0 {
            step(&format!("sketch.constraint.{level}"), json!({"points": ["origin", point]}))?;
        } else {
            step("sketch.dimension", json!({"entities": ["origin", point], "type": kind, "value": at[k].abs(), "if_redundant": "driven", "scale_sketch": false}))?;
        }
    }
    let dof = step("sketch.constraint.horizontal", json!({"line": made["axis"]}))?["sketch"]["dof"].as_i64().unwrap_or(-1);
    let profiles = step("sketch.finish", json!({}))?["profiles"].as_u64().unwrap_or(0);
    Ok((dof, profiles))
}

fn ids(inspected: &Value) -> Vec<String> {
    inspected["curves"].as_array().into_iter().flatten().filter_map(|c| c["id"].as_str().map(str::to_string)).collect()
}

/// The middle of the curves `own`, by their ends, centres of circles and points of splines, at two decimal places: the
/// group's origin may lie anywhere, so its two dimensions are as a person types them.
fn middle(inspected: &Value, own: &[String]) -> Option<P2> {
    let p2 = |v: &Value| -> Option<P2> { Some([v[0].as_f64()?, v[1].as_f64()?]) };
    let mut span: Option<[P2; 2]> = None;
    for c in inspected["curves"].as_array()?.iter().filter(|c| c["id"].as_str().is_some_and(|id| own.iter().any(|o| o == id))) {
        let ends = [p2(&c["start_at"]), p2(&c["end_at"])];
        let centre = if ends.iter().all(Option::is_none) { p2(&c["center_at"]) } else { None };
        let along = crate::features::points_along(c).map_or(Vec::new(), |p| p.0);
        for q in ends.into_iter().chain([centre]).flatten().chain(along) {
            let [lo, hi] = span.get_or_insert([q, q]);
            for k in 0..2 {
                (lo[k], hi[k]) = (lo[k].min(q[k]), hi[k].max(q[k]));
            }
        }
    }
    let [lo, hi] = span?;
    let typed = |v: f64| (v / profile::TYPED).round() / (1.0 / profile::TYPED).round() + 0.0;
    Some([typed(0.5 * (lo[0] + hi[0])), typed(0.5 * (lo[1] + hi[1]))])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_group_is_placed_by_its_middle_at_two_decimal_places() {
        let inspected = json!({"curves": [
            {"id": "l1", "type": "line", "start_at": [-50.0, 0.0], "end_at": [50.0, 0.0]},
            {"id": "a1", "type": "arc", "center_at": [900.0, 0.0], "start_at": [10.0, -7.12345], "end_at": [13.1234, -2.0]},
            {"id": "l2", "type": "line", "start_at": [13.1234, -2.0], "end_at": [10.0, 7.12]},
        ]});
        assert_eq!(ids(&inspected), ["l1", "a1", "l2"]);
        // The face's own outline, there before the letters, doesn't count, and neither does an arc's
        // centre. A middle on the axis is 0, not nearly 0.
        let own = ["a1".to_string(), "l2".to_string()];
        assert_eq!(middle(&inspected, &own), Some([11.56, 0.0]));
        assert_eq!(middle(&inspected, &[]), None);
    }
}
