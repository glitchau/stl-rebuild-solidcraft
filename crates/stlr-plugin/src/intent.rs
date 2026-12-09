//! The recipe: the choices a rebuild makes that a person or an agent may change, and nothing
//! else. The geometry always comes from the STL and every check always runs, so a recipe can make
//! the tree read better (which way it is built, what things are called) but can't loosen anything.
//!
//! ```json
//! {
//!   "schema": "stl-rebuild.recipe/1",
//!   "route": "auto | extrusions | turned | sides",
//!   "direction": [0, 0, 1],
//!   "round_edges": true,
//!   "body_name": "Bracket",
//!   "features": {"Extrude 1": "Base plate"},
//!   "parameters": {"extrude_1_height": {"name": "base_thickness", "comment": "plate"}}
//! }
//! ```
//!
//! `direction` is the extrusion direction (`extrusions`), the main side (`sides`) or the axis
//! (`turned`). It must be one `analyse` offered: the plugin snaps it to that candidate's exact
//! value and refuses any other. `features` and `parameters` rename what the build made, keyed by
//! the names the plugin gives them; references follow the renames.

use std::collections::BTreeMap;

use serde_json::{Map, Value, json};
use stlr_core::geom::{self, V3};

use crate::craft::plugin::types::PluginError;
use crate::host;

pub const SCHEMA: &str = "stl-rebuild.recipe/1";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Auto,
    Extrusions,
    Turned,
    Sides,
    /// Stacked section extrudes along a direction: the partial build any closed part gets when
    /// no other route reads it (decision 161).
    Sections,
}

impl Route {
    pub fn as_str(self) -> &'static str {
        match self {
            Route::Auto => "auto",
            Route::Extrusions => "extrusions",
            Route::Turned => "turned",
            Route::Sides => "sides",
            Route::Sections => "sections",
        }
    }

    fn parse(s: &str) -> Option<Route> {
        Some(match s {
            "auto" => Route::Auto,
            "extrusions" => Route::Extrusions,
            "turned" => Route::Turned,
            "sides" => Route::Sides,
            "sections" => Route::Sections,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ParamIntent {
    pub name: Option<String>,
    pub comment: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Intent {
    pub route: Route,
    pub direction: Option<V3>,
    pub round_edges: bool,
    pub body_name: Option<String>,
    pub features: BTreeMap<String, String>,
    pub parameters: BTreeMap<String, ParamIntent>,
}

impl Default for Intent {
    fn default() -> Intent {
        Intent {
            route: Route::Auto,
            direction: None,
            round_edges: true,
            body_name: None,
            features: BTreeMap::new(),
            parameters: BTreeMap::new(),
        }
    }
}

fn bad(reason: impl ToString) -> PluginError {
    host::invalid("recipe", reason)
}

/// A parameter name SolidCraft expressions can use: a letter or `_`, then letters, digits and
/// `_`, at most 64 characters.
pub fn is_parameter_name(s: &str) -> bool {
    let mut chars = s.chars();
    s.len() <= 64
        && chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn feature_name_ok(s: &str) -> bool {
    let t = s.trim();
    !t.is_empty() && t.chars().count() <= 120 && t == s && !s.chars().any(char::is_control)
}

impl Intent {
    /// Read a recipe, refusing anything it doesn't know: a misspelt key would otherwise be
    /// ignored without a word.
    pub fn parse(v: &Value) -> Result<Intent, PluginError> {
        let o = v.as_object().ok_or_else(|| bad("the recipe is a JSON object"))?;
        const KEYS: [&str; 8] = ["schema", "route", "direction", "round_edges", "loose_sketches", "body_name", "features", "parameters"];
        if let Some(k) = o.keys().find(|k| !KEYS.contains(&k.as_str())) {
            return Err(bad(format!("unknown key `{k}`; a recipe has {}", KEYS.join(", "))));
        }
        match o.get("schema").and_then(Value::as_str) {
            Some(SCHEMA) => {}
            other => return Err(bad(format!("`schema` must be \"{SCHEMA}\", not {other:?}"))),
        }
        let mut it = Intent::default();
        if let Some(r) = o.get("route") {
            it.route = r.as_str().and_then(Route::parse).ok_or_else(|| bad("`route` is auto, extrusions, turned, sides or sections"))?;
        }
        if let Some(d) = o.get("direction").filter(|d| !d.is_null()) {
            let a = d.as_array().filter(|a| a.len() == 3).ok_or_else(|| bad("`direction` is [x, y, z]"))?;
            let v: Vec<f64> = a.iter().filter_map(Value::as_f64).collect();
            let d = [v.first().copied(), v.get(1).copied(), v.get(2).copied()];
            let [Some(x), Some(y), Some(z)] = d else { return Err(bad("`direction` is three numbers")) };
            let len = (x * x + y * y + z * z).sqrt();
            if !(len.is_finite() && len > 1e-9) {
                return Err(bad("`direction` must not be zero"));
            }
            it.direction = Some([x / len, y / len, z / len]);
        }
        if it.route == Route::Auto && it.direction.is_some() {
            return Err(bad("`direction` needs a `route` other than auto"));
        }
        if let Some(b) = o.get("round_edges") {
            it.round_edges = b.as_bool().ok_or_else(|| bad("`round_edges` is true or false"))?;
        }
        // Unconstrained sketches were a workaround for a SolidCraft bug (#22139), removed by
        // decision 221: an old recipe's `false` still reads, `true` is refused.
        if o.get("loose_sketches").is_some_and(|b| b.as_bool() != Some(false)) {
            return Err(bad("`loose_sketches` is no longer offered: sketches are always constrained"));
        }
        if let Some(n) = o.get("body_name").filter(|n| !n.is_null()) {
            let n = n.as_str().ok_or_else(|| bad("`body_name` is text"))?;
            if !feature_name_ok(n) {
                return Err(bad("`body_name` is 1 to 120 characters, with no spaces at the ends"));
            }
            it.body_name = Some(n.to_string());
        }
        if let Some(f) = o.get("features") {
            let f = f.as_object().ok_or_else(|| bad("`features` maps the plugin's feature names to new ones"))?;
            for (old, new) in f {
                let new = new.as_str().ok_or_else(|| bad(format!("the new name for `{old}` is text")))?;
                if !feature_name_ok(new) {
                    return Err(bad(format!("`{new}` (for `{old}`) is 1 to 120 characters, with no spaces at the ends")));
                }
                it.features.insert(old.clone(), new.to_string());
            }
            let mut seen: Vec<&String> = it.features.values().collect();
            seen.sort();
            if let Some(w) = seen.windows(2).find(|w| w[0] == w[1]) {
                return Err(bad(format!("two features would both be called `{}`", w[0])));
            }
        }
        if let Some(p) = o.get("parameters") {
            let p = p.as_object().ok_or_else(|| bad("`parameters` maps the plugin's parameter names to {name, comment}"))?;
            for (old, spec) in p {
                let spec = spec.as_object().ok_or_else(|| bad(format!("`{old}` maps to {{\"name\": …, \"comment\": …}}")))?;
                if let Some(k) = spec.keys().find(|k| *k != "name" && *k != "comment") {
                    return Err(bad(format!("`{old}` has an unknown key `{k}` (name, comment)")));
                }
                let name = match spec.get("name").filter(|n| !n.is_null()) {
                    Some(n) => {
                        let n = n.as_str().ok_or_else(|| bad(format!("the new name for `{old}` is text")))?;
                        if !is_parameter_name(n) {
                            return Err(bad(format!(
                                "`{n}` (for `{old}`) can't be a parameter name: a letter or _, then letters, digits and _, at most 64"
                            )));
                        }
                        Some(n.to_string())
                    }
                    None => None,
                };
                let comment = match spec.get("comment").filter(|c| !c.is_null()) {
                    Some(c) => {
                        let c = c.as_str().ok_or_else(|| bad(format!("the comment for `{old}` is text")))?;
                        if c.chars().count() > 200 || c.chars().any(char::is_control) {
                            return Err(bad(format!("the comment for `{old}` is one line of at most 200 characters")));
                        }
                        Some(c.to_string())
                    }
                    None => None,
                };
                it.parameters.insert(old.clone(), ParamIntent { name, comment });
            }
            let mut seen: Vec<&String> = it.parameters.values().filter_map(|p| p.name.as_ref()).collect();
            seen.sort();
            if let Some(w) = seen.windows(2).find(|w| w[0] == w[1]) {
                return Err(bad(format!("two parameters would both be called `{}`", w[0])));
            }
        }
        Ok(it)
    }

    pub fn to_json(&self) -> Value {
        let mut o = Map::new();
        o.insert("schema".into(), json!(SCHEMA));
        o.insert("route".into(), json!(self.route.as_str()));
        if let Some(d) = self.direction {
            o.insert("direction".into(), json!(d.map(|x| (x * 1e9).round() / 1e9 + 0.0)));
        }
        o.insert("round_edges".into(), json!(self.round_edges));
        if let Some(n) = &self.body_name {
            o.insert("body_name".into(), json!(n));
        }
        o.insert("features".into(), json!(self.features));
        let params: Map<String, Value> = self
            .parameters
            .iter()
            .map(|(k, p)| {
                let mut spec = Map::new();
                if let Some(n) = &p.name {
                    spec.insert("name".into(), json!(n));
                }
                if let Some(c) = &p.comment {
                    spec.insert("comment".into(), json!(c));
                }
                (k.clone(), Value::Object(spec))
            })
            .collect();
        o.insert("parameters".into(), Value::Object(params));
        Value::Object(o)
    }
}

/// The candidate direction `want` names (either sense), when it is within 0.5° of one of them.
pub fn match_direction(want: V3, offered: &[V3]) -> Option<V3> {
    offered
        .iter()
        .copied()
        .filter(|d| geom::dot(*d, want).abs() > (0.5f64).to_radians().cos())
        .max_by(|a, b| geom::dot(*a, want).abs().total_cmp(&geom::dot(*b, want).abs()))
}

/// Rename what the build made as the recipe asks. Only names the build made are touched, and a
/// rename that would clash with a name the design already has is skipped with a note, since a
/// refused command ends the whole run. Returns the notes.
pub fn apply_names(it: &Intent, features: &mut [Value], parameters: &mut [(String, f64)]) -> Result<Vec<String>, PluginError> {
    let mut notes = Vec::new();
    if it.features.is_empty() && it.parameters.is_empty() {
        return Ok(notes);
    }
    let timeline = host::run("document.inspect", &json!({"measure": false, "timeline": "summary", "bodies": false}))?;
    let mut feature_names: Vec<String> = timeline["timeline"]
        .as_array()
        .map(|a| a.iter().filter_map(|f| f["name"].as_str().map(str::to_string)).collect())
        .unwrap_or_default();
    for (old, new) in &it.features {
        let Some(f) = features.iter_mut().find(|f| f["feature"].as_str() == Some(old)) else {
            notes.push(format!("no feature `{old}` was made, so it was not renamed"));
            continue;
        };
        if old == new {
            continue;
        }
        if feature_names.iter().any(|n| n == new) {
            notes.push(format!("`{old}` was not renamed: the design already has a feature called `{new}`"));
            continue;
        }
        host::run("timeline.rename", &json!({"feature": old, "name": new}))?;
        f["feature"] = json!(new);
        feature_names.retain(|n| n != old);
        feature_names.push(new.clone());
        // Its sketch, named after it, follows.
        let (old_sketch, new_sketch) = (format!("{old} sketch"), format!("{new} sketch"));
        if feature_names.contains(&old_sketch) && !feature_names.contains(&new_sketch) {
            host::run("timeline.rename", &json!({"feature": old_sketch, "name": new_sketch}))?;
            feature_names.retain(|n| *n != old_sketch);
            feature_names.push(new_sketch);
        }
    }
    if !it.parameters.is_empty() {
        let listed = host::run("parameters.list", &json!({"filter": "all"}))?;
        let mut taken: Vec<String> = listed["parameters"]
            .as_array()
            .map(|a| a.iter().filter_map(|p| p["name"].as_str().map(str::to_string)).collect())
            .unwrap_or_default();
        for (old, spec) in &it.parameters {
            let Some(p) = parameters.iter_mut().find(|(n, _)| n == old) else {
                notes.push(format!("no parameter `{old}` was made, so it was not renamed"));
                continue;
            };
            let mut args = json!({"name": old});
            if let Some(new) = spec.name.as_ref().filter(|n| *n != old) {
                if taken.iter().any(|t| t == new) {
                    notes.push(format!("`{old}` was not renamed: the design already has a parameter called `{new}`"));
                } else {
                    args["new_name"] = json!(new);
                }
            }
            if let Some(c) = &spec.comment {
                args["comment"] = json!(c);
            }
            if args.as_object().is_some_and(|o| o.len() > 1) {
                host::run("parameters.change", &args)?;
                if let Some(new) = args["new_name"].as_str() {
                    taken.retain(|t| t != old);
                    taken.push(new.to_string());
                    p.0 = new.to_string();
                }
            }
        }
    }
    Ok(notes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_recipe_reads_and_writes_back() {
        let v = json!({
            "schema": SCHEMA, "route": "extrusions", "direction": [0, 0, 2], "round_edges": false,
            "loose_sketches": false, "body_name": "Bracket",
            "features": {"Extrude 1": "Base plate"},
            "parameters": {"extrude_1_height": {"name": "base_thickness", "comment": "plate"}}
        });
        let it = Intent::parse(&v).unwrap();
        assert_eq!(it.direction, Some([0.0, 0.0, 1.0]));
        assert_eq!(Intent::parse(&it.to_json()).unwrap(), it);
    }

    #[test]
    fn mistakes_are_refused_not_ignored() {
        for v in [
            json!({"route": "auto"}),
            json!({"schema": SCHEMA, "rout": "auto"}),
            json!({"schema": SCHEMA, "route": "lathe"}),
            json!({"schema": SCHEMA, "direction": [0, 0, 1]}),
            json!({"schema": SCHEMA, "route": "turned", "direction": [0, 0, 0]}),
            json!({"schema": SCHEMA, "parameters": {"a": {"name": "2nd"}}}),
            json!({"schema": SCHEMA, "parameters": {"a": {"name": "x"}, "b": {"name": "x"}}}),
            json!({"schema": SCHEMA, "parameters": {"a": {"nmae": "x"}}}),
            json!({"schema": SCHEMA, "features": {"A": " padded "}}),
            json!({"schema": SCHEMA, "features": {"A": "X", "B": "X"}}),
            json!({"schema": SCHEMA, "tolerance": 1.0}),
        ] {
            assert!(Intent::parse(&v).is_err(), "{v}");
        }
    }

    #[test]
    fn a_direction_snaps_to_the_offered_one() {
        let offered = [[0.0, 0.0, 1.0], [1.0, 0.0, 0.0]];
        assert_eq!(match_direction([0.001, 0.0, -1.0], &offered), Some([0.0, 0.0, 1.0]));
        assert_eq!(match_direction([0.7, 0.7, 0.0], &offered), None);
    }
}
