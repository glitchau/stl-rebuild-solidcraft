//! What is still missing, marked in the design: SolidCraft notes at the gaps, held together on one
//! annotation plane, so that they are hidden or deleted together (issue #160, decision 160-p3.1).
//! They are no timeline features and never change the solid.

use crate::craft::plugin::types::PluginError;
use crate::features::step;
use serde_json::{json, Value};

/// The annotation plane's name.
pub const PLANE: &str = "Missing features";
/// The most gaps marked one by one, the largest first: a last note counts the others.
const MOST: usize = 12;

/// A note to be: where it points, and what it says.
#[derive(Debug, PartialEq)]
pub struct Mark {
    at: Value,
    text: String,
}

/// What a gap's note says to someone who never saw the reply: the gap's `text` (decision 160-p2.1),
/// else its faces and size. `body`: whose gap it is, in a design of several. `area`: that of all
/// the gaps the note stands for, in mm².
fn text(gap: &Value, body: Option<&str>, area: f64) -> String {
    let of = body.map(|b| format!(" in {b}")).unwrap_or_default();
    // A shape read from the STL is what the model lacks, also a hole, where it has too much material.
    let named = gap["kind"].as_str().is_some_and(|k| k != "unknown");
    // Which way it is off, where the check found it (decision 160-p1.2).
    let word = match gap["off"].as_str().or_else(|| gap["beyond"]["off"].as_str().filter(|_| !named)) {
        Some("extra") if !named => "Too much material",
        Some("mixed") => "Off",
        Some("sheet") => "Wrong",
        _ => "Missing",
    };
    let sides: Vec<String> = (0..3).filter_map(|i| Some(gap["bbox"]["max"][i].as_f64()? - gap["bbox"]["min"][i].as_f64()?)).map(|d| format!("{d:.1}")).collect();
    let within = if sides.len() == 3 { format!(" within {} mm", sides.join(" x ")) } else { String::new() };
    let kinds: Vec<&str> = gap["surfaces"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
    let what = match (gap["text"].as_str().filter(|t| gap["why"].as_str() != Some(t)), gap["feature"].as_str(), gap["faces"].as_array().map_or(0, Vec::len)) {
        (Some(said), ..) => said.to_string(),
        (None, Some(name), _) => name.to_string(),
        (None, None, 0) => format!("a place{within}"),
        (None, None, faces) => format!("{faces} face(s) of the STL ({}){within}", kinds.join(", ")),
    };
    let size = format!("{area:.0} mm\u{b2} of its surface");
    // Which way it is off adds nothing to a shape that is missing.
    if named && gap["feature"].is_null() && matches!(gap["off"].as_str(), Some("extra" | "missing")) {
        return format!("{word}{of}: {what}, {size}.");
    }
    let mut why = gap["why"].as_str().unwrap_or("the plugin could not tell what it is").trim_end_matches('.').to_string();
    if let Some(first) = why.get(..1).map(str::to_uppercase) {
        why.replace_range(..1, &first);
    }
    format!("{word}{of}: {what}, {size}. {why}.")
}

/// The marks of a reply's gaps, or of its trees': one for the gaps of one missing feature, at the
/// largest of them. Where they are too many, one for those that are alike. A tree within the tolerance has nothing missing.
pub fn of_reply(reply: &Value) -> Vec<Mark> {
    let several = reply["trees"].as_array();
    let trees = several.map_or_else(|| vec![reply], |t| t.iter().collect());
    let area = |g: &Value| g["area_mm2"].as_f64().unwrap_or(0.0);
    let mut gaps: Vec<(&Value, Option<&str>, f64)> = Vec::new();
    for tree in trees.into_iter().filter(|t| t["verdict"].as_str() != Some("within tolerance")) {
        let body = tree["body"].as_str().filter(|_| several.is_some());
        // A cut that removed nothing: there is no material to take away.
        let mut own: Vec<&Value> = tree["gaps"].as_array().into_iter().flatten().filter(|g| g["at"].is_array() && !g["why"].as_str().is_some_and(|w| w.ends_with(crate::designer::IDLE))).collect();
        own.sort_by(|a, b| area(b).total_cmp(&area(a)));
        let from = gaps.len();
        for g in own {
            match gaps[from..].iter_mut().find(|x| !g["part_of"].is_null() && x.0["part_of"] == g["part_of"]) {
                Some(same) => same.2 += area(g),
                None => gaps.push((g, body, area(g))),
            }
        }
    }
    gaps.sort_by(|a, b| b.2.total_cmp(&a.2));
    // Too many: one note for those that are alike, whose text says where the others are.
    if gaps.len() > MOST + 1 {
        let mut seen: Vec<(Option<&str>, &Value)> = Vec::new();
        gaps.retain(|(g, body, _)| {
            let set = (*body, &g["alike"]);
            let first = g["alike"].is_null() || !seen.contains(&set);
            seen.push(set);
            first
        });
    }
    // One left over gets a note of its own, not a note that counts it.
    let shown = if gaps.len() > MOST + 1 { MOST } else { gaps.len() };
    let mut marks: Vec<Mark> = gaps[..shown].iter().map(|(g, b, all)| Mark { at: g["at"].clone(), text: text(g, *b, *all) }).collect();
    if let Some((next, ..)) = gaps.get(shown) {
        let rest: f64 = gaps[shown..].iter().map(|g| g.2).sum();
        marks.push(Mark { at: next["at"].clone(), text: format!("{} smaller places more, {rest:.0} mm\u{b2} of the surface in all. The rebuild's reply lists each one in `gaps`.", gaps.len() - shown) });
    }
    marks
}

/// Puts a finished reply's marks in the design, in place of the last run's, and says so in it.
/// A mark that can't be made is told in the notes: the rebuild stands.
pub fn set(reply: &mut Value) -> Result<(), PluginError> {
    let said = match put(&of_reply(reply)) {
        Ok(0) => return Ok(()),
        Ok(n) => {
            reply["marks"] = json!({"plane": PLANE, "notes": n});
            format!("what is missing is marked in the design by {n} note(s) on the annotation plane \"{PLANE}\": delete that plane to remove them all")
        }
        Err(e) => format!("what is missing could not be marked in the design: {e}"),
    };
    if let Some(notes) = reply["notes"].as_array_mut() {
        notes.push(json!(said));
    }
    Ok(())
}

/// Keeps `value` in the design under `key`, beside what else the plugin keeps there:
/// `storage.set` would replace all of it, and a patch alone merges with the old value.
pub fn keep(key: &str, value: Value) -> Result<(), String> {
    step("storage.patch", json!({"patch": {key: null}}))?;
    step("storage.patch", json!({"patch": {key: value}})).map(|_| ())
}

fn put(marks: &[Mark]) -> Result<usize, String> {
    // A document over 1 MiB can't be read: the last run's notes then stay.
    let last = step("storage.get", json!({})).map_or(Value::Null, |s| s["document"]["marks"].clone());
    if marks.is_empty() && !last["plane"].is_number() {
        return Ok(0);
    }
    // The last run's plane, if it is still there, and its notes: only those this plugin made.
    let planes = step("annotation.plane.list", json!({}))?;
    let mine = planes["planes"].as_array().into_iter().flatten().any(|p| p["plane"] == last["plane"] && p["name"] == PLANE).then(|| last["plane"].clone());
    let mut others = 0;
    if let Some(plane) = &mine {
        for note in step("note.list", json!({}))?["notes"].as_array().into_iter().flatten().filter(|n| n["plane"] == *plane) {
            if last["notes"].as_array().is_some_and(|ids| ids.contains(&note["id"])) {
                step("note.delete", json!({"note": note["id"]}))?;
            } else {
                others += 1;
            }
        }
    }
    let plane = match mine {
        Some(plane) if marks.is_empty() => {
            if others == 0 {
                step("annotation.plane.delete", json!({"plane": plane}))?;
            }
            Value::Null
        }
        None if marks.is_empty() => Value::Null,
        Some(plane) => plane,
        None => step("annotation.plane.add", json!({"name": PLANE, "on": {"plane": "XY"}}))?["plane"].clone(),
    };
    let mut notes = Vec::new();
    for m in marks {
        notes.push(step("note.add", json!({"anchor": m.at, "text": m.text, "plane": plane}))?["note"].clone());
    }
    keep("marks", json!({"plane": plane, "notes": notes}))?;
    Ok(marks.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gap(area: f64) -> Value {
        json!({"area_mm2": area, "faces": [1, 2], "surfaces": ["cylinder", "plane"], "at": [area, 0.0, 0.0],
               "bbox": {"min": [0.0, 0.0, 7.0], "max": [12.0, 12.0, 10.0]}, "why": "no designer feature explains these faces"})
    }

    #[test]
    fn alike_places_share_a_note_only_where_there_are_too_many() {
        // Five copies of one place, the others each their own.
        let reply = |own: usize| {
            let gap = |i: usize| json!({"region": i, "part_of": i, "area_mm2": 100.0 - i as f64, "faces": [i], "kind": "unknown", "text": format!("place {i}"), "why": "", "at": [i, 0.0, 0.0], "alike": if i < 5 { json!(0) } else { Value::Null }});
            json!({"verdict": "outside tolerance", "body": "part", "gaps": (0..5 + own).map(gap).collect::<Vec<_>>()})
        };
        assert_eq!(of_reply(&reply(8)).len(), 13);
        let marks = of_reply(&reply(9));
        assert_eq!(marks.iter().map(|m| m.at[0].as_u64().unwrap_or(99)).collect::<Vec<_>>(), [0, 5, 6, 7, 8, 9, 10, 11, 12, 13]);
    }

    #[test]
    fn a_note_says_what_is_missing_on_its_own() {
        assert_eq!(text(&gap(151.2), None, 151.2), "Missing: 2 face(s) of the STL (cylinder, plane) within 12.0 x 12.0 x 3.0 mm, 151 mm\u{b2} of its surface. No designer feature explains these faces.");
        let extra = json!({"area_mm2": 40.0, "faces": [], "off": "extra", "bbox": {"min": [0.0, 0.0, 0.0], "max": [5.0, 8.0, 0.0]}, "why": "the model has material here that the STL lacks: Boss 1 may be wrong, or a cut is missing"});
        assert_eq!(text(&extra, None, 40.0), "Too much material: a place within 5.0 x 8.0 x 0.0 mm, 40 mm\u{b2} of its surface. The model has material here that the STL lacks: Boss 1 may be wrong, or a cut is missing.");
        let refused = json!({"area_mm2": 80.0, "faces": [3], "feature": "Boss 2", "why": "Boss 2 could not be built: it ends apart from the part"});
        assert_eq!(text(&refused, Some("part 2"), 80.0), "Missing in part 2: Boss 2, 80 mm\u{b2} of its surface. Boss 2 could not be built: it ends apart from the part.");
    }

    #[test]
    fn a_knurl_has_a_note_where_its_gap_has_a_place() {
        let why = "a knurl of 46 teeth round the outside";
        let knurl = |at: Value| json!({"area_mm2": 888.0, "faces": [], "kind": "knurl", "text": why, "why": why, "part_of": 0, "at": at, "bbox": {"min": [-10.0, -5.0, -10.0], "max": [10.0, 5.0, 10.0]}});
        let marks = of_reply(&json!({"verdict": "outside tolerance", "body": "nut", "gaps": [knurl(json!([9.3, 0.0, 0.0]))]}));
        assert_eq!(marks, [Mark { at: json!([9.3, 0.0, 0.0]), text: "Missing: a place within 20.0 x 10.0 x 20.0 mm, 888 mm\u{b2} of its surface. A knurl of 46 teeth round the outside.".to_string() }]);
        assert!(of_reply(&json!({"verdict": "outside tolerance", "body": "nut", "gaps": [knurl(Value::Null)]})).is_empty());
    }

    #[test]
    fn a_note_names_the_missing_feature_once_however_many_gaps_it_has() {
        let told = |region: u64, part_of: u64, area: f64, kind: &str, text: &str| {
            let mut g = gap(area);
            (g["region"], g["part_of"], g["off"]) = (json!(region), json!(part_of), json!("extra"));
            (g["kind"], g["text"], g["why"]) = (json!(kind), json!(text), json!("the model has material here that the STL lacks"));
            g
        };
        let hole = "a round hole, 22 mm across and 30 mm long, in Base, around (0, 15, 30)";
        let gaps = [told(0, 0, 90.0, "round hole", hole), told(1, 1, 50.0, "unknown", "something the plugin can't name"), told(2, 0, 30.0, "round hole", hole)];
        let marks = of_reply(&json!({"verdict": "outside tolerance", "gaps": gaps}));
        assert_eq!(marks.len(), 2);
        assert_eq!(marks[0], Mark { at: json!([90.0, 0.0, 0.0]), text: format!("Missing: {hole}, 120 mm\u{b2} of its surface.") });
        assert!(marks[1].text.starts_with("Too much material: something the plugin can't name, 50 mm"));
        // The same `part_of` in another body is another feature.
        let tree = json!({"verdict": "outside tolerance", "gaps": [told(0, 0, 90.0, "round hole", hole)]});
        assert_eq!(of_reply(&json!({"trees": [tree, tree]})).len(), 2);
    }

    #[test]
    fn the_largest_gaps_are_marked_and_the_rest_counted() {
        let gaps: Vec<Value> = (1..=MOST + 3).map(|k| gap(k as f64)).collect();
        let marks = of_reply(&json!({"verdict": "outside tolerance", "body": "part", "gaps": gaps}));
        assert_eq!(marks.len(), MOST + 1);
        assert_eq!(marks[0].at[0], json!((MOST + 3) as f64));
        assert!(marks[MOST].text.starts_with("3 smaller places more, 6 mm"));
        let one_over: Vec<Value> = gaps.iter().take(MOST + 1).cloned().collect();
        assert!(of_reply(&json!({"verdict": "outside tolerance", "gaps": one_over})).iter().all(|m| !m.text.contains("smaller")));
    }

    #[test]
    fn a_tree_that_fits_has_no_marks_and_a_body_of_several_is_named() {
        assert!(of_reply(&json!({"verdict": "within tolerance", "gaps": [gap(5.0)]})).is_empty());
        let trees = json!({"trees": [{"verdict": "within tolerance", "body": "part 1", "gaps": [gap(9.0)]}, {"verdict": "outside tolerance", "body": "part 2", "gaps": [gap(5.0)]}]});
        let marks = of_reply(&trees);
        assert_eq!(marks.len(), 1);
        assert!(marks[0].text.starts_with("Missing in part 2: "));
    }
}
