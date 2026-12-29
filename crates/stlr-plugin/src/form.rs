//! What a form fills in by itself: the STL that is open in the design, and the folder it was last
//! read from. A plugin's form has no Browse for a file (SolidCraft #24816), so File > Open is where
//! a person picks the STL (decision 518-p7.1).

use crate::craft::plugin::types::PluginError;
use crate::craft::plugin::user_storage;
use crate::host;
use serde_json::{Map, Value, json};

/// The user's setting that holds the folder of the last STL read from a form.
const FOLDER_KEY: &str = "stl_folder";
/// SolidCraft reads a file of at most this many bytes without a folder of its own.
const SMALL_FILE: u64 = 1024 * 1024;
/// A binary STL's header, and what each triangle takes.
const HEADER: u64 = 84;
const PER_TRIANGLE: u64 = 50;

/// SolidCraft asks for this when a form opens and when a field changes, and before a script's or an
/// agent's run too. It gives a script the default of every field left out, so `ask` has none in the
/// manifest: a form still sends it, off, and a script doesn't. So only a form has it ticked here
/// (decision 532-p1.1).
pub fn fields(values: &Value) -> Result<Value, PluginError> {
    if values.get("ask").is_none() {
        return Ok(json!({}));
    }
    let open = open_stl()?;
    let folder = user_storage::get(FOLDER_KEY)?.and_then(|v| serde_json::from_str::<String>(&v).ok());
    Ok(patches(open.as_deref(), folder.as_deref()))
}

/// The fields to fill in. They are defaults: what a person has typed or picked stays.
fn patches(open: Option<&str>, folder: Option<&str>) -> Value {
    let mut out = Map::from_iter([("ask".to_string(), json!({"default": true}))]);
    if let Some(folder) = folder {
        out.insert("folder".into(), json!({"default": folder, "hint": "The folder of the last STL. If Rebuild stays grey, pick it again. To approve it for every run, install the plugin again and pick it there"}));
    }
    if let Some(file) = open {
        out.insert("file".into(), json!({"default": file, "hint": "The STL open in this design"}));
    }
    Value::Object(out)
}

/// The file name of the STL that was opened or inserted last. SolidCraft keeps its name, not its folder.
fn open_stl() -> Result<Option<String>, PluginError> {
    let design = host::run("document.inspect", &json!({}))?;
    let Some(id) = last_mesh(&design) else { return Ok(None) };
    let feature = host::run("timeline.inspect", &json!({"feature": id}))?;
    Ok(feature["definition"]["file"].as_str().filter(|f| f.to_ascii_lowercase().ends_with(".stl")).map(str::to_string))
}

/// The last mesh import of the history that is neither suppressed nor rolled back.
fn last_mesh(design: &Value) -> Option<u64> {
    let live = |f: &&Value| f["type"] == "MeshFeature" && f["suppressed"] != true && f["rolled_back"] != true;
    design["timeline"].as_array()?.iter().rev().find(live)?["id"].as_u64()
}

/// Remembers the folder a form's run has read its STL from. Only a changed one is written, since
/// two runs that write at once refuse each other.
pub fn remember(params: &Value) -> Result<(), PluginError> {
    let folder = params[host::FOLDER_FIELD].as_str().unwrap_or("").trim();
    if params["ask"] != true || folder.is_empty() {
        return Ok(());
    }
    let text = json!(folder).to_string();
    if user_storage::get(FOLDER_KEY)?.as_deref() != Some(text.as_str()) {
        user_storage::set(FOLDER_KEY, &text)?;
    }
    Ok(())
}

/// Says that the folder is missing, where SolidCraft would end the run with "file read size": the
/// form's STL is open in the design, and too large to read without it.
pub fn needs_folder(params: &Value) -> Result<(), PluginError> {
    let text = |key: &str| params[key].as_str().unwrap_or("").trim().to_string();
    if params["ask"] != true || !text(host::FOLDER_FIELD).is_empty() || text("file").is_empty() {
        return Ok(());
    }
    if open_stl()?.as_deref() != Some(text("file").as_str()) {
        return Ok(());
    }
    let measured = host::run("inspect.measure", &json!({}))?;
    let most = measured["bodies"].as_array().into_iter().flatten().filter_map(|b| b["faces"].as_u64()).max().unwrap_or(0);
    if too_large(most) {
        return Err(host::invalid("folder", "this STL is over 1 MB: press Browse in the form and pick the folder it is in. The form remembers it"));
    }
    Ok(())
}

pub fn too_large(triangles: u64) -> bool {
    HEADER + PER_TRIANGLE * triangles > SMALL_FILE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_open_stl_and_its_folder_are_filled_in() {
        let both = patches(Some("part.stl"), Some("D:/STLs"));
        assert_eq!((&both["file"]["default"], &both["folder"]["default"]), (&json!("part.stl"), &json!("D:/STLs")));
        let first = patches(Some("part.stl"), None);
        assert!(first.get("folder").is_none() && first["file"]["default"] == "part.stl");
        assert_eq!(patches(None, None), json!({"ask": {"default": true}}));
    }

    #[test]
    fn a_script_is_not_taken_for_a_form() {
        assert_eq!(fields(&json!({"file": "part.stl"})).unwrap(), json!({}));
        // SolidCraft would give a script the default of an entry with a form hook.
        let manifest: Value = serde_json::from_str(include_str!("../../../stl-rebuild/plugin.json")).unwrap();
        for entry in manifest["runtime"]["entries"].as_array().unwrap().iter().filter(|e| e["dialog_hook"] == true) {
            assert!(entry["input_schema"]["properties"]["ask"].get("default").is_none(), "{}", entry["name"]);
        }
    }

    #[test]
    fn the_last_live_mesh_import_counts() {
        let mesh = |id: u64, suppressed: bool| json!({"id": id, "type": "MeshFeature", "suppressed": suppressed, "rolled_back": false});
        let design = json!({"timeline": [mesh(3, false), mesh(5, false), mesh(7, true), {"id": 9, "type": "Extrude"}]});
        assert_eq!(last_mesh(&design), Some(5));
        assert_eq!(last_mesh(&json!({"timeline": []})), None);
    }

    #[test]
    fn one_mebibyte_is_the_most_without_a_folder() {
        assert!(!too_large(20_969));
        assert!(too_large(20_970));
    }
}
