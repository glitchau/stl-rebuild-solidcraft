//! Asking the person which of two designs to build (DESIGN.md §4.9): what a run with a question
//! keeps in the design, the form it opens, and the `choose` entry that form applies.

use serde_json::{Value, json};

use crate::craft::plugin::{forms, types::PluginError};
use crate::host;
use crate::rebuild::Source;

const START_OVER: &str = "undo the rebuild, then run it again (with `choices` set to the design you want, where it had two)";

/// What the design holds now: its timeline's features (id and type) and its user parameters.
pub struct Held {
    features: Vec<(u64, String)>,
    parameters: Vec<String>,
}

pub fn held() -> Result<Held, PluginError> {
    let doc = host::run("document.inspect", &json!({"measure": false, "timeline": "summary", "bodies": false}))?;
    let list = host::run("parameters.list", &json!({}))?;
    let features = doc["timeline"].as_array().into_iter().flatten().filter_map(|f| Some((f["id"].as_u64()?, f["type"].as_str()?.to_string()))).collect();
    let parameters = list["parameters"].as_array().into_iter().flatten().filter(|p| p["source"] == "user").filter_map(|p| Some(p["name"].as_str()?.to_string())).collect();
    Ok(Held { features, parameters })
}

/// What `choose` needs to build the other design in place of the one just built: how the run was
/// called, and what it added to a design that held `before`. Never the STL's folder: the design
/// may be shared.
pub fn record(before: &Held, after: &Held, params: &Value, source: &Source, reference: &str, body_name: &str) -> Value {
    let mut call = params.clone();
    if let Some(o) = call.as_object_mut() {
        for key in [host::FOLDER_FIELD, "choices", "ask"] {
            o.remove(key);
        }
        if let Source::Body(_) = source {
            // The run renamed the mesh.
            o.insert("mesh".into(), json!([{"type": "body", "name": reference}]));
            o.insert("name".into(), json!(body_name));
        }
    }
    let mut kept = added(before, after);
    kept["call"] = call;
    kept
}

/// What a run added to a design that held `before`, for [`take_out`].
pub fn added(before: &Held, after: &Held) -> Value {
    json!({
        "features": after.features.iter().filter(|f| !before.features.contains(f)).collect::<Vec<_>>(),
        "parameters": after.parameters.iter().filter(|p| !before.parameters.contains(p)).collect::<Vec<_>>(),
    })
}

/// Takes out of the design what a run [`added`]. `false`, and nothing is changed, where some of it
/// has gone or been changed since.
pub fn take_out(made: &Value) -> Result<bool, PluginError> {
    let now = held()?;
    let features: Vec<(u64, String)> = serde_json::from_value(made["features"].clone()).unwrap_or_default();
    if features.is_empty() || !features.iter().all(|f| now.features.contains(f)) {
        return Ok(false);
    }
    host::progress(0.0, "Taking out the design built before");
    let gone = host::run("timeline.delete", &json!({"features": features.iter().map(|f| f.0).collect::<Vec<_>>()}))?;
    if gone["failing"].as_array().is_some_and(|f| !f.is_empty()) || gone["deleted"].as_array().map_or(0, Vec::len) != features.len() {
        return Err(PluginError::Unsupported(format!("features added since depend on the rebuilt part: {START_OVER}")));
    }
    for name in made["parameters"].as_array().into_iter().flatten() {
        host::run("parameters.delete", &json!({"name": name}))?;
    }
    Ok(true)
}

/// Opens the `choose` form over the design just built, when the reply asks and the run came from
/// the app's own form. SolidCraft ends a script's run that asks for a form, and a plugin can't tell
/// the two apart, so the form says so itself: its `ask` field is on unless the person turns it
/// off, and a script that leaves it out never asks (decision 8-p3.1).
pub fn ask(reply: &Value, params: &Value) -> Result<(), PluginError> {
    // The unit comes first: in another one the STL is another part (`other_unit`).
    if params["ask"] != true || reply["choices"]["person_needed"] != true || !reply["units_hint"].is_null() {
        return Ok(());
    }
    let options = &reply["choices"]["options"];
    let mut form = json!({
        "built": apart(&options[0], &options[1]),
        "other": apart(&options[1], &options[0]),
        "choices": "2",
    });
    if let Some(folder) = params.get(host::FOLDER_FIELD) {
        form[host::FOLDER_FIELD] = folder.clone();
    }
    forms::open("choose", &form.to_string())
}

/// What `option` has that `than` hasn't, in a few words, as the form's one-line fields show it:
/// "1 revolve" against "2 extrudes". Designs of the same features differ in their first one.
fn apart(option: &Value, than: &Value) -> String {
    let kinds = |o: &Value| o["kinds"].as_array().into_iter().flatten().filter_map(|k| k.as_str().map(str::to_string)).collect::<Vec<_>>();
    let (mine, mut theirs) = (kinds(option), kinds(than));
    let mut only: Vec<(String, usize)> = Vec::new();
    for kind in &mine {
        if let Some(at) = theirs.iter().position(|k| k == kind) {
            theirs.remove(at);
        } else if let Some(known) = only.iter_mut().find(|(k, _)| k == kind) {
            known.1 += 1;
        } else {
            only.push((kind.clone(), 1));
        }
    }
    if only.is_empty() {
        return if theirs.is_empty() { format!("{} first", mine.first().map_or("", String::as_str)) } else { "fewer features".to_string() };
    }
    let many = |(k, n): &(String, usize)| format!("{n} {k}{}", if *n > 1 { if k.ends_with('h') { "es" } else { "s" } } else { "" });
    only.iter().map(many).collect::<Vec<_>>().join(", ")
}

/// The `choose` entry: takes out what the last run built, and runs it again with the design asked
/// for. All in one undo step.
pub fn choose(params: &Value) -> Result<Value, PluginError> {
    let stored = host::run("storage.get", &json!({}))?;
    let last = &stored["document"]["last_run"];
    let asked = &last["asked"];
    if !asked.is_object() {
        return Err(PluginError::Unsupported("no rebuild in this design has two designs to choose from, so there is nothing to choose".into()));
    }
    let pick = params["choices"].as_str().unwrap_or("").trim();
    if last["choices"]["built"].as_str() == Some(pick) {
        return Err(host::invalid("choices", "that design is the one already built: Cancel keeps it"));
    }
    if !take_out(asked)? {
        return Err(PluginError::Unsupported(format!("the rebuilt part has been changed since: {START_OVER}")));
    }
    let mut call = asked["call"].clone();
    call["choices"] = json!(pick);
    if let Some(folder) = params.get(host::FOLDER_FIELD) {
        call[host::FOLDER_FIELD] = folder.clone();
    }
    if call.get("mesh").is_some() { crate::rebuild::rebuild_mesh(&call) } else { crate::rebuild::rebuild(&call) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(ids: &[u64], parameters: &[&str]) -> Held {
        Held { features: ids.iter().map(|&i| (i, "ExtrudeFeature".to_string())).collect(), parameters: parameters.iter().map(ToString::to_string).collect() }
    }

    #[test]
    fn a_question_keeps_only_what_the_run_added_and_never_the_folder() {
        let params = json!({"file": "box.stl", "folder": "D:/private", "ask": true, "tolerance": 0.05});
        let kept = record(&held(&[1, 2], &["width"]), &held(&[1, 2, 5, 6], &["width", "base_length"]), &params, &Source::File, "box (STL)", "box");
        assert_eq!(kept["features"], json!([[5, "ExtrudeFeature"], [6, "ExtrudeFeature"]]));
        assert_eq!(kept["parameters"], json!(["base_length"]));
        assert_eq!(kept["call"], json!({"file": "box.stl", "tolerance": 0.05}));
        // A mesh in the design: found again by the name the run gave it.
        let mesh = record(&held(&[1], &[]), &held(&[1, 2], &[]), &json!({"mesh": []}), &Source::Body("box".into()), "box (STL)", "box");
        assert_eq!(mesh["call"], json!({"mesh": [{"type": "body", "name": "box (STL)"}], "name": "box"}));
    }

    #[test]
    fn the_form_says_what_sets_each_design_apart() {
        let design = |kinds: &[&str]| json!({"kinds": kinds});
        let (turned, stacked) = (design(&["revolve", "cut"]), design(&["extrude", "extrude", "cut"]));
        assert_eq!((apart(&turned, &stacked), apart(&stacked, &turned)), ("1 revolve".into(), "2 extrudes".into()));
        let more = design(&["extrude", "cut"]);
        assert_eq!((apart(&more, &stacked), apart(&stacked, &more)), ("fewer features".into(), "1 extrude".into()));
        let (a, b) = (design(&["revolve", "extrude"]), design(&["extrude", "revolve"]));
        assert_eq!((apart(&a, &b), apart(&b, &a)), ("revolve first".into(), "extrude first".into()));
    }
}
