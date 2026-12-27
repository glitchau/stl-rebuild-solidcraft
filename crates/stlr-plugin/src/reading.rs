//! The `read` entry: only the reading of an STL, with the whole of a job's time for it, for when a
//! rebuild's was cut short (issue #383). What it found is kept as data in the reply.

use serde_json::{Value, json};
use stlr_core::assemble::Reading;
use stlr_core::kept::{self, Kept, KeptTree};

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
