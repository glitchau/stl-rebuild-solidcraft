//! The `read` entry: only the reading of an STL, with the whole of a job's time for it, for when a
//! rebuild's was cut short (issue #383). What it found is kept as data in the reply, and `build`
//! builds it as `rebuild` would have, without searching again.

use serde_json::{Value, json};
use stlr_core::assemble::{Reading, Tree};
use stlr_core::kept::{self, Kept, KeptTree};
use stlr_core::mesh::Mesh;

use crate::craft::plugin::types::PluginError;
use crate::designer::{self, FACE_WORK, MAX_TREES, SEARCH_WORK};
use crate::rebuild::Settings;
use crate::{entries, host};

/// Reads the STL as `rebuild` does, body by body, and changes nothing in the design.
pub fn read(params: &Value) -> Result<Value, PluginError> {
    let file = params.get("file").and_then(Value::as_str).unwrap_or("").trim();
    host::progress(0.0, "Reading the STL");
    let (mut mesh, name) = if file.is_empty() {
        let body = entries::mesh_body(params)?;
        (entries::load_body(&body)?, crate::rebuild::part_name(&body).to_string())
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
        host::progress(0.05 + 0.9 * k as f32 / count as f32, "Finding the faces and the features");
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
    let kept = Kept { schema: kept::SCHEMA.to_string(), stl: kept::mark(&mesh), tolerance: settings.tolerance, trees };
    host::progress(1.0, "Done");
    Ok(json!({"mode": "reading", "bodies": entries::bodies_json(&found), "designs": designs, "notes": notes, "reading": kept.to_json()}))
}

thread_local! {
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
    }
    KEPT.with(|k| *k.borrow_mut() = Some((kept, false)));
    let of_file = params["file"].as_str().is_some_and(|f| !f.trim().is_empty());
    if of_file { crate::rebuild::rebuild(&call) } else { crate::rebuild::rebuild_mesh(&call) }
}

/// Refuses an STL that the run's reading, if it has one, is not of.
pub fn same_stl(mesh: &Mesh) -> Result<(), PluginError> {
    let other = KEPT.with(|k| k.borrow().as_ref().is_some_and(|(kept, _)| kept.stl != kept::mark(mesh)));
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
