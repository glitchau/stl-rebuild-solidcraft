//! The plugin's entries. Each is also an agent tool named `stl-rebuild.<entry>`.

use serde_json::{Value, json};
use stlr_core::mesh::Mesh;
use stlr_core::stl;

use crate::craft::plugin::types::PluginError;
use crate::host;

const HELP: &str = "STL Rebuild turns an STL exported from CAD into an editable feature tree: \
sketches, extrudes, revolves, holes, fillets and chamfers, with named parameters.\n\
\n\
Entries:\n\
- rebuild: inserts the STL as a hidden reference mesh, builds the feature tree and checks it against the STL (volume, and how far each surface is from the other).\n\
- analyse: reads the STL and says what it is (size, volume, closed or not) and what rebuild would build. Changes nothing.\n\
- help: this text.\n\
\n\
The STL is read from the folder approved for the plugin at install (Preferences > Plugins). \
Give its path inside that folder, for example `bracket.stl` or `parts/bracket.stl`. \
For a file over 1 MB, also pick that folder in the STL folder field, so the plugin can read it in parts. \
STL files have no unit: say which one the file is in (default mm).";

pub fn help() -> Value {
    json!({ "help": HELP })
}

/// Millimetres per file unit.
fn unit_scale(params: &Value) -> Result<f64, PluginError> {
    match params.get("units").and_then(Value::as_str).unwrap_or("mm") {
        "mm" => Ok(1.0),
        "cm" => Ok(10.0),
        "m" => Ok(1000.0),
        "in" => Ok(25.4),
        "ft" => Ok(304.8),
        other => Err(host::invalid("units", format!("`{other}` is not one of mm, cm, m, in, ft"))),
    }
}

/// The `folder` field, when it is set.
pub fn folder(params: &Value) -> Option<&str> {
    params.get(host::FOLDER_FIELD).and_then(Value::as_str).map(str::trim).filter(|f| !f.is_empty())
}

/// Read, scale and weld the STL the parameters name.
pub fn load(params: &Value) -> Result<(Mesh, bool), PluginError> {
    let path = params.get("file").and_then(Value::as_str).unwrap_or("");
    let bytes = host::read_stl(path, folder(params))?;
    let mut soup = stl::parse(&bytes).map_err(|e| host::invalid("file", e))?;
    let s = unit_scale(params)?;
    if s != 1.0 {
        for p in soup.triangles.iter_mut().flatten() {
            *p = p.map(|v| v * s);
        }
    }
    Ok((Mesh::weld(&soup, 1e-9), soup.ascii))
}

pub fn analyse(params: &Value) -> Result<Value, PluginError> {
    let (mesh, ascii) = load(params)?;
    let s = mesh.stats();
    let size = [0, 1, 2].map(|k| s.bbox_max[k] - s.bbox_min[k]);
    let mut notes = Vec::new();
    if !s.closed() {
        notes.push(format!(
            "the surface is not closed ({} open, {} non-manifold, {} flipped edges): the volume is not reliable",
            s.open_edges, s.nonmanifold_edges, s.misoriented_edges
        ));
    }
    if s.volume < 0.0 {
        notes.push("the triangles face inwards".to_string());
    }
    if mesh.dropped_degenerate > 0 {
        notes.push(format!("{} triangles with no area were left out", mesh.dropped_degenerate));
    }
    let tolerance = params.get("tolerance").and_then(Value::as_f64).unwrap_or(0.05);
    let plan = match crate::rebuild::plan(&mesh, tolerance) {
        Ok((p, rounds)) => json!({
            "rounded_edges": rounds,
            "kind": "extrusions",
            "direction": p.direction.d,
            "levels_mm": p.levels,
            "summary": format!("{n} sketch(es) and {n} extrude(s) along {:?}", p.direction.d, n = p.slabs.len()),
        }),
        Err(why) => json!({"kind": "not supported yet", "why": why}),
    };
    Ok(json!({
        "file": params.get("file"),
        "plan": plan,
        "format": if ascii { "ascii" } else { "binary" },
        "triangles": s.triangles,
        "vertices": s.vertices,
        "bbox_mm": { "min": s.bbox_min, "max": s.bbox_max, "size": size },
        "area_mm2": s.area,
        "volume_mm3": s.volume.abs(),
        "closed": s.closed(),
        "notes": notes,
    }))
}
