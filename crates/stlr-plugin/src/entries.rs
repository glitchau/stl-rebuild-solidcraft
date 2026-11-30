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
- rebuild: inserts the STL as a hidden reference mesh, builds the feature tree the plugin chooses and checks it against the STL (volume, and how far each surface is from the other). The reply has the `recipe` that repeats it.\n\
- analyse: reads the STL and lists the ways it can be built (`candidates`, the plugin's own choice first), each with its `recipe`. Changes nothing.\n\
- build: builds exactly the `recipe` given and checks it as rebuild does.\n\
- help: this text.\n\
\n\
The STL is read from the folder approved for the plugin at install (Preferences > Plugins). \
Give its path inside that folder, for example `bracket.stl` or `parts/bracket.stl`. \
For a file over 1 MB, also pick that folder in the STL folder field, so the plugin can read it in parts. \
STL files have no unit: say which one the file is in (default mm).\n\
\n\
A recipe (schema stl-rebuild.recipe/1) holds only choices: `route` (auto, extrusions, turned, sides), `direction` \
(one a candidate offers), `round_edges`, `loose_sketches`, `body_name`, `features` ({plugin name: new name}) and \
`parameters` ({plugin name: {name, comment}}). The geometry always comes from the STL and the check always runs \
at the tolerance given, so a recipe can't make a rebuild pass that doesn't.\n\
\n\
For agents:\n\
1. Ask the user for the file, its units and the tolerance; don't choose the tolerance yourself.\n\
2. analyse. If there is more than one candidate, prefer the plugin's choice unless another one reads more like the way the part was designed (a plate extruded through its thickness; a turned part revolved).\n\
3. rebuild (or build with the chosen candidate's recipe). Each run is one undo step: undo it before building again, or the design gets a second body.\n\
4. If it fails with SolidCraft's kernel refusal (\"imprinting on a face failed\" or \"certified_vertex_gaps\"), run the same recipe once more with `loose_sketches: true`, and tell the user the sketches are unconstrained. Never use it otherwise.\n\
5. Name things: from the reply's features and parameters, write a recipe whose `features` and `parameters` give design names (base_thickness, mount_hole_diameter), undo, and build it. Names never change the check.\n\
6. Report the verdict, the volume difference, the largest deviation, the flex test and the notes as they are. A part outside tolerance is reported as outside tolerance; don't raise the tolerance to make it pass.\n\
In the SolidCraft Assistant, each plugin run asks the user first.";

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
    // The file's bytes go before welding: with the triangles and the weld's grid, all three
    // would not fit in the plugin's memory for a big file.
    drop(bytes);
    if soup.triangles.len() > MAX_TRIANGLES {
        return Err(PluginError::Unsupported(format!(
            "the file has {} triangles; this plugin rebuilds at most {MAX_TRIANGLES} in the memory SolidCraft gives it (128 MiB). Export the part from CAD with a coarser tolerance",
            soup.triangles.len()
        )));
    }
    let s = unit_scale(params)?;
    if s != 1.0 {
        for p in soup.triangles.iter_mut().flatten() {
            *p = p.map(|v| v * s);
        }
    }
    let mesh = Mesh::weld(&soup, 1e-9);
    if mesh.triangles.is_empty() {
        return Err(host::invalid("file", format!("all {} triangles in the file have no area", soup.triangles.len())));
    }
    Ok((mesh, soup.ascii))
}

/// The most triangles a rebuild takes in SolidCraft's 128 MiB: a 500,000-triangle cylinder
/// rebuilds and a 600,000-triangle one runs out of memory (plugin 0.6.0; decision 66).
pub const MAX_TRIANGLES: usize = 500_000;

/// The largest and smallest part this plugin rebuilds, across its largest size, in mm. SolidCraft
/// models in mm with fixed tolerances; a part far outside this is nearly always in other units.
pub const MAX_SIZE_MM: f64 = 1.0e5;
pub const MIN_SIZE_MM: f64 = 0.01;

/// Why a part this size can't be rebuilt, or `None`.
pub fn size_problem(stats: &stlr_core::mesh::Stats) -> Option<String> {
    let size = (0..3).map(|k| stats.bbox_max[k] - stats.bbox_min[k]).fold(0.0, f64::max);
    if size > MAX_SIZE_MM {
        Some(format!("the part is {size:.3e} mm across, too big to rebuild (at most {MAX_SIZE_MM:.0} mm): check the file's units"))
    } else if size < MIN_SIZE_MM {
        Some(format!("the part is {size:.3e} mm across, too small to rebuild (at least {MIN_SIZE_MM} mm): check the file's units"))
    } else {
        None
    }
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
    if let Some(why) = size_problem(&s) {
        notes.push(why);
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
    let candidates = if s.closed() { crate::rebuild::candidates(&mesh, tolerance) } else { Vec::new() };
    Ok(json!({
        "file": params.get("file"),
        "plan": plan,
        "candidates": candidates,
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
