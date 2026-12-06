//! Probe: replays `steps` (a JSON list of `{command, params}`) inside a plugin run and returns,
//! for each, the reply or the error the plugin was handed. A step whose command fails is
//! reported and the next one still runs, unless the host ends the run itself: that is what it
//! shows.

wit_bindgen::generate!({ path: "wit", world: "probe" });

use craft::plugin::commands;
use craft::plugin::types::{FieldFailure, PluginError};
use exports::craft::plugin::entry::Guest;
use serde_json::{Value, json};

struct Probe;

impl Guest for Probe {
    fn execute(_entry: String, params: String) -> Result<String, PluginError> {
        let bad = |reason: String| PluginError::InvalidInput(FieldFailure { field: "steps".into(), reason });
        let params: Value = serde_json::from_str(&params).map_err(|e| bad(e.to_string()))?;
        let steps: Value = match &params["steps"] {
            Value::String(s) => serde_json::from_str(s).map_err(|e| bad(e.to_string()))?,
            v => v.clone(),
        };
        let mut out = Vec::new();
        for step in steps.as_array().map(Vec::as_slice).unwrap_or(&[]) {
            if let Some(message) = step["log"].as_str() {
                craft::plugin::log::log(craft::plugin::log::Level::Error, message);
                continue;
            }
            if let Some(message) = step["panic"].as_str() {
                // Shows what the user sees when a plugin panics.
                panic!("{message}");
            }
            let command = step["command"].as_str().unwrap_or_default();
            let args = step.get("params").cloned().unwrap_or(json!({}));
            match commands::run(command, &args.to_string()) {
                Ok(reply) => out.push(json!({"command": command, "ok": true, "reply": serde_json::from_str::<Value>(&reply).unwrap_or(Value::String(reply))})),
                Err(e) => out.push(json!({"command": command, "ok": false, "error": format!("{e:?}")})),
            }
        }
        Ok(json!({"steps": out}).to_string())
    }
}

export!(Probe);
