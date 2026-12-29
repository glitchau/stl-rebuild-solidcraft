//! Asking the person whether the STL was written in another unit than millimetres (issue #427 part 3):
//! what a run with a `units_hint` keeps in the design, the form it opens, and the `units` entry that
//! form applies. It works as `choose` does for two designs.

use serde_json::{Value, json};

use crate::choices::{self, Held};
use crate::craft::plugin::{forms, types::PluginError};
use crate::host;
use crate::rebuild::Source;

/// Where the design keeps the run that may be in the wrong unit.
const KEY: &str = "other_unit";

const START_OVER: &str = "undo the rebuild, then run it again with `units` set";

/// Keeps what the run added to a design that held `before`, where its reply has a hint, and opens
/// the form when the run came from the app's own form. After any other run nothing is kept.
pub fn offer(before: &Held, reply: &Value, params: &Value) -> Result<(), PluginError> {
    let hint = &reply["units_hint"];
    if hint.is_null() {
        return crate::marks::keep(KEY, Value::Null).map_err(PluginError::Unsupported);
    }
    let kept = choices::record(before, &choices::held()?, params, &Source::File, "", "");
    crate::marks::keep(KEY, kept).map_err(PluginError::Unsupported)?;
    if params["ask"] != true {
        return Ok(());
    }
    let mut form = form(hint);
    if let Some(folder) = params.get(host::FOLDER_FIELD) {
        form[host::FOLDER_FIELD] = folder.clone();
    }
    forms::open("units", &form.to_string())
}

fn form(hint: &Value) -> Value {
    let across = |v: &Value| format!("{} mm across", v.as_f64().unwrap_or(0.0));
    json!({"built": across(&hint["size_as_read_mm"]), "likely": across(&hint["size_mm"]), "units": hint["units"]})
}

/// The `units` entry: takes out what the last run built, and runs it again with the STL read in
/// the unit asked for. All in one undo step.
pub fn read_again(params: &Value) -> Result<Value, PluginError> {
    let stored = host::run("storage.get", &json!({}))?;
    let last = &stored["document"][KEY];
    if !last.is_object() {
        return Err(PluginError::Unsupported("the last rebuild in this design had no doubt about its STL's unit, so there is nothing to change".into()));
    }
    let pick = params["units"].as_str().unwrap_or("").trim();
    if pick == "mm" {
        return Err(host::invalid("units", "the design is built in millimetres already: Cancel keeps it"));
    }
    let mut call = last["call"].clone();
    call["units"] = json!(pick);
    if let Some(folder) = params.get(host::FOLDER_FIELD) {
        call[host::FOLDER_FIELD] = folder.clone();
    }
    if !choices::take_out(last)? {
        return Err(PluginError::Unsupported(format!("the rebuilt part has been changed since: {START_OVER}")));
    }
    crate::rebuild::rebuild(&call)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_form_starts_with_the_likely_unit_and_both_sizes() {
        let hint = json!({"units": "in", "size_mm": 44.0, "size_as_read_mm": 1.73});
        assert_eq!(form(&hint), json!({"built": "1.73 mm across", "likely": "44 mm across", "units": "in"}));
    }

    #[test]
    fn the_form_offers_every_unit_a_hint_can_name() {
        let manifest: Value = serde_json::from_str(include_str!("../../../stl-rebuild/plugin.json")).unwrap();
        let entry = manifest["runtime"]["entries"].as_array().unwrap().iter().find(|e| e["name"] == "units").unwrap();
        let offered: Vec<&str> = entry["input_schema"]["properties"]["units"]["oneOf"].as_array().unwrap().iter().filter_map(|o| o["const"].as_str()).collect();
        assert_eq!(offered, ["in", "cm", "m", "ft"]);
    }
}
