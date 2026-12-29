//! The `read` entry: only the reading of an STL, with the whole of a job's time for it, for when a
//! rebuild's was cut short (issue #383). What it found is kept as data in the reply, and `build`
//! builds it as `rebuild` would have, without searching again.

use serde_json::{Value, json};
use stlr_core::assemble::{Reading, Tree};
use stlr_core::kept::{self, Kept, KeptTree};
use stlr_core::mesh::Mesh;

use crate::craft::plugin::{forms, types::PluginError};
use crate::designer::{self, FACE_WORK, MAX_TREES, SEARCH_WORK};
use crate::rebuild::Settings;
use crate::{choices, entries, host};

/// Reads the STL as `rebuild` does, body by body, and changes nothing in the design.
pub fn read(params: &Value) -> Result<Value, PluginError> {
    let file = params.get("file").and_then(Value::as_str).unwrap_or("").trim();
    host::progress(0.0, "Reading the STL");
    let (mut mesh, name) = if file.is_empty() {
        let body = entries::mesh_body(params)?;
        (entries::load_mesh(&body, params)?, crate::rebuild::part_name(&body).to_string())
    } else {
        (entries::load(params)?.0, file.to_string())
    };
    let settings = Settings::from(params, &name)?;
    designer::outward(&mut mesh);
    designer::sound(&mesh)?;
    let found = mesh.bodies();
    let count = found.len().min(MAX_TREES);
    let mut left = SEARCH_WORK * count as u64;
    let (mut trees, mut designs): (Vec<KeptTree>, Vec<Value>) = (Vec::new(), Vec::new());
    for (k, body) in found.iter().take(count).enumerate() {
        host::of_bodies(k, count);
        host::progress(0.02, "Finding the faces");
        // As a rebuild shares out the work and the time.
        let work = left / (count - k) as u64;
        let mut part = mesh.clone();
        if found.len() > 1 {
            host::next_body(count - k);
            part = mesh.body(body);
            designer::outward(&mut part);
        }
        let reading = Reading::new(&part, settings.tolerance, FACE_WORK);
        let (tree, searched) = reading.tree(Some(work), &settings.body_name, &[]);
        let unused = work.saturating_sub(searched.map_or(0, |s| s.1));
        left -= work - unused;
        designs.push(json!({
            "features": tree.program.features.iter().map(|f| f.name.as_deref().unwrap_or(&f.id)).collect::<Vec<_>>(),
            "explained_share": (1e4 * tree.explained).round() / 1e4,
            "gaps": tree.gaps.iter().enumerate().map(|(k, g)| designer::gap_json(k, g, None)).collect::<Vec<_>>(),
        }));
        trees.push(KeptTree::new(&part, &reading, &tree, unused));
    }
    let mut notes = vec!["nothing is built yet: `reading` is what was found, for `build`".to_string()];
    if found.len() > count {
        notes.push(format!("the {} smallest bodies were not read: a run builds at most {MAX_TREES}", found.len() - count));
    }
    notes.extend(host::cut_short());
    let kept = Kept { schema: kept::SCHEMA.to_string(), stl: kept::mark(&mesh), tolerance: settings.tolerance, name: settings.body_name, trees };
    let text = kept.to_json();
    notes.extend(open_build(params, &text)?);
    host::of_bodies(0, 1);
    host::progress(1.0, "Done");
    Ok(json!({"mode": "reading", "bodies": entries::bodies_json(&found), "designs": designs, "notes": notes, "reading": text}))
}

/// The fields of `params` that a form for the same STL starts with, and the run's choice to ask.
fn same_call(params: &Value, fields: &[&str]) -> Value {
    let kept = fields.iter().filter_map(|&k| Some((k.to_string(), params.get(k)?.clone())));
    Value::Object(kept.collect())
}

/// Opens `read`'s form after a rebuild whose reading was cut short and left the design unfinished,
/// where the run came from the app's own form (see [`choices::ask`]).
pub fn offer(reply: &Value, params: &Value) -> Result<(), PluginError> {
    let done = reply["design"] == "complete" || reply["verdict"] == "within tolerance";
    let asks_already = reply["choices"]["person_needed"] == true; // See `choices::ask`.
    let asks_already = asks_already || !reply["units_hint"].is_null(); // See `other_unit::offer`.
    if params["ask"] != true || done || asks_already || !host::wants_a_reading() {
        return Ok(());
    }
    let mut form = same_call(params, &["file", "units", "tolerance", "name", host::FOLDER_FIELD, "ask"]);
    if params.get("file").is_none() {
        // The run renamed the mesh.
        form["mesh"] = json!([{"type": "body", "name": reply["reference"]}]);
    }
    forms::open("read", &form.to_string())
}

/// The largest form SolidCraft opens, in bytes.
const MAX_FORM: usize = 1024 * 1024;

/// Opens `build`'s form with the reading in it, where the run came from the app's own form. What
/// is too large for a form is only said, so that the reading isn't lost.
fn open_build(params: &Value, reading: &str) -> Result<Option<String>, PluginError> {
    if params["ask"] != true {
        return Ok(None);
    }
    let mut form = same_call(params, &["file", "mesh", "units", "tolerance", host::FOLDER_FIELD]);
    form["reading"] = json!(reading);
    if form.get("file").is_none() {
        form["file"] = json!("");
    }
    let text = form.to_string();
    if text.len() > MAX_FORM {
        return Ok(Some("what was read is too large for SolidCraft's form, so Build was not opened: give it this reply's `reading`".to_string()));
    }
    forms::open("build", &text)?;
    Ok(None)
}

thread_local! {
    /// The STL this run is about ([`kept::mark`]).
    static STL: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
    /// The reading this run builds from, and whether a body of it had to be read again.
    static KEPT: std::cell::RefCell<Option<(Kept, bool)>> = const { std::cell::RefCell::new(None) };
}

/// The `build` entry with a `reading`: a rebuild whose search is answered by it.
pub fn build(params: &Value) -> Result<Value, PluginError> {
    let kept = Kept::from_json(params["reading"].as_str().unwrap_or("")).map_err(|e| host::invalid("reading", format!("not a reading that `read` gave: {e}")))?;
    let mut call = params.clone();
    if let Some(o) = call.as_object_mut() {
        o.remove("reading");
        // The trees fit at the tolerance they were read at.
        o.insert("tolerance".into(), json!(kept.tolerance));
        if o.get("name").and_then(Value::as_str).is_none_or(|n| n.trim().is_empty()) {
            o.insert("name".into(), json!(kept.name));
        }
    }
    // The design of the rebuild that was cut short makes way for this one (decision 383-p5.1).
    let stored = host::run("storage.get", &json!({}))?;
    let made = &stored["document"][CUT_SHORT];
    if made["stl"] == json!(kept.stl) {
        choices::take_out(made)?;
    }
    KEPT.with(|k| *k.borrow_mut() = Some((kept, false)));
    let of_file = params["file"].as_str().is_some_and(|f| !f.trim().is_empty());
    if of_file { crate::rebuild::rebuild(&call) } else { crate::rebuild::rebuild_mesh(&call) }
}

/// Where the design keeps what a rebuild that was cut short added to it.
const CUT_SHORT: &str = "cut_short";

/// Keeps what a rebuild whose reading was cut short added to a design that held `before`, with its
/// STL's mark, so that `build` can take it out when it has a longer reading of that STL. After any
/// other run nothing is kept.
pub fn record(before: &choices::Held) -> Result<(), PluginError> {
    let made = if host::wants_a_reading() {
        let mut made = choices::added(before, &choices::held()?);
        made["stl"] = json!(STL.with(|s| s.borrow().clone()));
        made
    } else {
        Value::Null
    };
    crate::marks::keep(CUT_SHORT, made).map_err(PluginError::Unsupported)
}

/// Notes the run's STL. Refuses one that its reading, if it has one, is not of.
pub fn same_stl(mesh: &Mesh) -> Result<(), PluginError> {
    let mark = kept::mark(mesh);
    let other = KEPT.with(|k| k.borrow().as_ref().is_some_and(|(kept, _)| kept.stl != mark));
    STL.with(|s| *s.borrow_mut() = mark);
    if other { Err(host::invalid("reading", "this reading is of another STL, or the file or its units have changed since: run read again")) } else { Ok(()) }
}

/// The tree kept for `mesh`, and the search's work it left. `None`: the run has no reading, or this
/// computer read the STL's faces differently, and the search goes on as in a rebuild.
pub fn tree(mesh: &Mesh, reading: &Reading) -> Option<(Tree, u64)> {
    KEPT.with(|k| {
        let mut k = k.borrow_mut();
        let (kept, again) = k.as_mut()?;
        let mark = kept::mark(mesh);
        let found = kept.trees.iter().filter(|t| t.mesh == mark).find_map(|t| Some((t.tree(mesh, reading)?, t.work)));
        *again |= found.is_none();
        found
    })
}

/// Why the design isn't the one that was read, where it had to be read again.
pub fn read_again() -> Option<String> {
    KEPT.with(|k| k.borrow().as_ref().is_some_and(|k| k.1)).then(|| "the STL's faces came out differently from those of the reading given, so the design was looked for again".to_string())
}
