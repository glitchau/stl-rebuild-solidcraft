//! What is still missing, marked in the design: SolidCraft notes at the gaps, held together on one
//! annotation plane, so that they are hidden or deleted together (issue #160, decision 160-p3.1).
//! They are no timeline features and never change the solid.

use crate::craft::plugin::types::PluginError;
use crate::features::step;
use serde_json::{json, Value};
use stlr_core::geom::{self, V3};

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

/// A mark with the gaps it stands for.
struct Marked {
    mark: Mark,
    /// Which of the reply's trees they are in, and their `region` there.
    tree: usize,
    regions: Vec<u64>,
    /// The box round them all; none for the mark that counts the rest.
    around: Option<(V3, V3)>,
}

/// The gaps that one mark is for.
struct Group<'a> {
    /// The largest of them.
    first: &'a Value,
    body: Option<&'a str>,
    area: f64,
    tree: usize,
    all: Vec<&'a Value>,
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
fn marked(reply: &Value) -> Vec<Marked> {
    let several = reply["trees"].as_array();
    let trees = several.map_or_else(|| vec![reply], |t| t.iter().collect());
    let area = |g: &Value| g["area_mm2"].as_f64().unwrap_or(0.0);
    let mut gaps: Vec<Group> = Vec::new();
    for (tree, t) in trees.into_iter().enumerate().filter(|(_, t)| t["verdict"].as_str() != Some("within tolerance")) {
        let body = t["body"].as_str().filter(|_| several.is_some());
        // A cut that removed nothing: there is no material to take away.
        let mut own: Vec<&Value> = t["gaps"].as_array().into_iter().flatten().filter(|g| g["at"].is_array() && !g["why"].as_str().is_some_and(|w| w.ends_with(crate::designer::IDLE))).collect();
        own.sort_by(|a, b| area(b).total_cmp(&area(a)));
        let from = gaps.len();
        for g in own {
            match gaps[from..].iter_mut().find(|x| !g["part_of"].is_null() && x.first["part_of"] == g["part_of"]) {
                Some(same) => {
                    same.area += area(g);
                    same.all.push(g);
                }
                None => gaps.push(Group { first: g, body, area: area(g), tree, all: vec![g] }),
            }
        }
    }
    gaps.sort_by(|a, b| b.area.total_cmp(&a.area));
    // Too many: one note for those that are alike, whose text says where the others are.
    if gaps.len() > MOST + 1 {
        let mut seen: Vec<(Option<&str>, &Value)> = Vec::new();
        gaps.retain(|g| {
            let set = (g.body, &g.first["alike"]);
            let first = set.1.is_null() || !seen.contains(&set);
            seen.push(set);
            first
        });
    }
    // One left over gets a note of its own, not a note that counts it.
    let shown = if gaps.len() > MOST + 1 { MOST } else { gaps.len() };
    let corner = |v: &Value| serde_json::from_value::<V3>(v.clone()).ok();
    let mut marks: Vec<Marked> = gaps[..shown].iter().map(|g| Marked {
        mark: Mark { at: g.first["at"].clone(), text: text(g.first, g.body, g.area) },
        tree: g.tree,
        regions: g.all.iter().filter_map(|g| g["region"].as_u64()).collect(),
        around: geom::bounds(g.all.iter().flat_map(|g| [corner(&g["bbox"]["min"]), corner(&g["bbox"]["max"])]).flatten()),
    }).collect();
    if let Some(next) = gaps.get(shown) {
        let rest: f64 = gaps[shown..].iter().map(|g| g.area).sum();
        let mark = Mark { at: next.first["at"].clone(), text: format!("{} smaller places more, {rest:.0} mm\u{b2} of the surface in all. The rebuild's reply lists each one in `gaps`.", gaps.len() - shown) };
        marks.push(Marked { mark, tree: 0, regions: Vec::new(), around: None });
    }
    marks
}

/// Puts a finished reply's marks in the design, in place of the last run's, and says so in it.
/// A mark that can't be made is told in the notes: the rebuild stands.
pub fn set(reply: &mut Value) -> Result<(), PluginError> {
    let said = match put(&marked(reply), false) {
        Ok(done) if done.notes.is_empty() => return Ok(()),
        Ok(done) => {
            reply["marks"] = json!({"plane": PLANE, "notes": done.notes.len()});
            format!("what is missing is marked in the design by {} note(s) on the annotation plane \"{PLANE}\": delete that plane to remove them all", done.notes.len())
        }
        Err(e) => format!("what is missing could not be marked in the design: {e}"),
    };
    say(reply, said);
    Ok(())
}

/// Brings the design's marks up to date with a check's reply (issue #444): the note of a gap that is
/// closed goes, that of one still open stays as it is, and a new gap gets one. Each gap of the reply
/// says its `note`. Of a part that was moved every place is off, so its notes are left alone.
pub fn follow(reply: &mut Value) {
    if std::iter::once(&*reply).chain(reply["trees"].as_array().into_iter().flatten()).any(|t| t["moved_mm"].is_array()) {
        return;
    }
    let marks = marked(reply);
    let said = match put(&marks, true) {
        Ok(done) if done.notes.is_empty() && done.gone == 0 => return,
        Ok(done) => {
            for (m, note) in marks.iter().zip(&done.notes) {
                let tree = if reply["trees"].is_array() { &mut reply["trees"][m.tree] } else { &mut *reply };
                for gap in tree["gaps"].as_array_mut().into_iter().flatten().filter(|g| g["region"].as_u64().is_some_and(|r| m.regions.contains(&r))) {
                    gap["note"] = note.clone();
                }
            }
            let added = done.notes.len() - done.kept;
            reply["marks"] = json!({"plane": PLANE, "notes": done.notes.len(), "kept": done.kept, "added": added, "removed": done.gone});
            format!("the notes on the annotation plane \"{PLANE}\" follow the check: {} stay, {added} new, {} removed", done.kept, done.gone)
        }
        Err(e) => format!("the notes of what is missing could not be brought up to date: {e}"),
    };
    say(reply, said);
}

fn say(reply: &mut Value, said: String) {
    if let Some(notes) = reply["notes"].as_array_mut() {
        notes.push(json!(said));
    }
}

/// Which of the notes in `old`, each kept with the box round its gaps (`min`, `max`), goes on for
/// which mark: those whose boxes overlap, the best fit first. With it, whether the gap is as it was.
fn matched(old: &[Value], marks: &[Marked]) -> Vec<Option<(usize, bool)>> {
    let mut pairs: Vec<(f64, bool, usize, usize)> = Vec::new();
    for (i, o) in old.iter().enumerate() {
        let Ok([lo, hi]) = serde_json::from_value::<[V3; 2]>(o["around"].clone()) else { continue };
        for (k, m) in marks.iter().enumerate() {
            let Some((a, b)) = m.around else { continue };
            if (0..3).all(|c| b[c].min(hi[c]) - a[c].max(lo[c]) + NEAR >= SHARED * (b[c] - a[c]).min(hi[c] - lo[c])) {
                let far = geom::norm(geom::sub(a, lo)) + geom::norm(geom::sub(b, hi));
                pairs.push((far, far <= NEAR + SAME * geom::norm(geom::sub(hi, lo)), i, k));
            }
        }
    }
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut of = vec![None; marks.len()];
    let mut used = vec![false; old.len()];
    for (_, same, i, k) in pairs {
        if !used[i] && of[k].is_none() {
            used[i] = true;
            of[k] = Some((i, same));
        }
    }
    of
}

/// How far apart two boxes may be and count as one, in mm.
const NEAR: f64 = 0.1;
/// Boxes overlap by this share of the smaller one at least, each way: neighbours only touch.
const SHARED: f64 = 0.25;
/// How far a gap's box may be off the one before, by its diagonal, for its note to stay as it is.
const SAME: f64 = 0.1;

/// Keeps `value` in the design under `key`, beside what else the plugin keeps there:
/// `storage.set` would replace all of it, and a patch alone merges with the old value.
pub fn keep(key: &str, value: Value) -> Result<(), String> {
    step("storage.patch", json!({"patch": {key: null}}))?;
    step("storage.patch", json!({"patch": {key: value}})).map(|_| ())
}

/// What [`put`] did.
struct Done {
    /// The note of each mark.
    notes: Vec<Value>,
    /// How many of them the design had already.
    kept: usize,
    /// How many of the last run's went.
    gone: usize,
}

/// Puts `marks` in the design in place of the last run's. With `follow`, a note whose gap is still
/// there is kept.
fn put(marks: &[Marked], follow: bool) -> Result<Done, String> {
    let mut done = Done { notes: Vec::new(), kept: 0, gone: 0 };
    // A document over 1 MiB can't be read: the last run's notes then stay.
    let last = step("storage.get", json!({})).map_or(Value::Null, |s| s["document"]["marks"].clone());
    if marks.is_empty() && !last["plane"].is_number() {
        return Ok(done);
    }
    // The last run's plane, if it is still there, and its notes: only those this plugin made.
    let planes = step("annotation.plane.list", json!({}))?;
    let mine = planes["planes"].as_array().into_iter().flatten().any(|p| p["plane"] == last["plane"] && p["name"] == PLANE).then(|| last["plane"].clone());
    let mut others = 0;
    let mut there: Vec<Value> = Vec::new();
    if let Some(plane) = &mine {
        for note in step("note.list", json!({}))?["notes"].as_array().into_iter().flatten().filter(|n| n["plane"] == *plane) {
            if last["notes"].as_array().is_some_and(|ids| ids.contains(&note["id"])) {
                there.push(note["id"].clone());
            } else {
                others += 1;
            }
        }
    }
    let old: Vec<Value> = last["gaps"].as_array().into_iter().flatten().filter(|g| follow && there.contains(&g["note"])).cloned().collect();
    let goes_on = matched(&old, marks);
    let stays = |id: &Value| goes_on.iter().flatten().any(|(i, _)| old[*i]["note"] == *id);
    for id in there.iter().filter(|id| !stays(id)) {
        step("note.delete", json!({"note": id}))?;
        done.gone += 1;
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
    for (m, of) in marks.iter().zip(&goes_on) {
        let Mark { at, text } = &m.mark;
        done.notes.push(match of {
            Some((i, same)) => {
                let id = old[*i]["note"].clone();
                if !same {
                    step("note.update", json!({"note": id, "anchor": at, "text": text}))?;
                }
                done.kept += 1;
                id
            }
            None => step("note.add", json!({"anchor": at, "text": text, "plane": plane}))?["note"].clone(),
        });
    }
    // Each note with its gaps' numbers and the box round them, by which a check finds it again.
    let gaps: Vec<Value> = marks.iter().zip(&done.notes).filter_map(|(m, id)| m.around.map(|(lo, hi)| json!({"note": id, "tree": m.tree, "gaps": m.regions, "around": [lo, hi]}))).collect();
    keep("marks", json!({"plane": plane, "notes": done.notes, "gaps": gaps}))?;
    Ok(done)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of_reply(reply: &Value) -> Vec<Mark> {
        marked(reply).into_iter().map(|m| m.mark).collect()
    }

    #[test]
    fn an_open_gaps_note_goes_on_and_a_closed_ones_does_not() {
        let kept = |note: u64, lo: V3, hi: V3| json!({"note": note, "around": [lo, hi]});
        let new = |lo: V3, hi: V3| Marked { mark: Mark { at: json!(lo), text: String::new() }, tree: 0, regions: vec![0], around: Some((lo, hi)) };
        let old = [kept(4, [0.0; 3], [40.0, 5.0, 5.0]), kept(5, [35.0, 0.0, 15.0], [40.0, 30.0, 20.0]), json!({"note": 6})];
        // The second is as it was, the first is closed, and what is off elsewhere is new.
        assert_eq!(matched(&old, &[new([90.0; 3], [91.0; 3]), new([35.0, 0.2, 15.0], [40.0, 30.0, 20.0])]), [None, Some((1, true))]);
        // Half of a gap is left: its note goes on and is written again.
        assert_eq!(matched(&old, &[new([0.0; 3], [20.0, 5.0, 5.0])]), [Some((0, false))]);
        // A gap beside a closed one, which only touches it, is another.
        assert_eq!(matched(&old[..1], &[new([40.0, 0.0, 0.0], [60.0, 5.0, 5.0])]), [None]);
        // Two gaps where one was: the better fit has the note.
        assert_eq!(matched(&old[..1], &[new([0.0; 3], [9.0, 5.0, 5.0]), new([2.0, 0.0, 0.0], [40.0, 5.0, 5.0])]), [None, Some((0, true))]);
    }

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
