//! The plugin's entries. Each is also an agent tool named `stl-rebuild.<entry>`.

use serde_json::{Value, json};
use stlr_core::mesh::Mesh;
use stlr_core::stl;

use crate::craft::plugin::types::PluginError;
use crate::host;

const HELP: &str = "STL Rebuild turns an STL of one part, exported from CAD, into the feature tree a person would have drawn: \
a base extrude, bosses, pockets, steps, slots, through cuts, holes (counterbored, countersunk, drilled), patterns, fillets and chamfers, \
with the key sizes as named parameters and every sketch fully defined. It recognises features from the STL's faces; it never slices \
the part into stacked extrudes. What it can't recognise is left out of the solid and listed as a gap (where, how big, which faces), \
for a person or an agent to finish. When nothing is recognised there is no body, only the gaps.\n\
\n\
Entries:\n\
- rebuild: inserts the STL as a hidden reference mesh, builds the plugin's tree and checks it against the STL (volume, and how far each surface is from the other). The reply has `features`, `parameters`, `gaps`, the `check`, a `flex_test` and the `program`: the tree as data. When two designs fit the STL equally well, `choices` lists both and says which was built; when it says `person_needed`, ask the person, and if they want the other one run choose with its id. An STL of several separate bodies gets a tree for each: `trees` holds a reply like this for each body.\n\
- rebuild-mesh: the same for an STL already open in SolidCraft (File > Open, or File > Insert > Mesh): the mesh body picked in `mesh` (a list with one `{\"type\": \"body\", \"name\": ...}`), or the design's only mesh body. SolidCraft hands a plugin at most 16,384 triangles of a mesh in the design; for a finer mesh use rebuild.\n\
- read: only reads the STL, as rebuild does but with the whole 600 s of a job for it, and changes nothing. For an STL whose rebuild says that the reading was cut short. The reply's `designs` says what was found, and `reading` keeps it for build. In the app its form opens by itself after a rebuild that ran out of time and left the design unfinished.\n\
- analyse: reads the STL and returns the face model, the recognised `candidates` (kind, faces explained, sizes, confidence), the proposed `program` and the `gaps`. Changes nothing.\n\
- choose: after a rebuild whose reply had `choices`, takes that design out and builds the other one (`choices`: its id). In the app its form opens by itself when there is such a question.\n\
- units: after a rebuild whose reply had `units_hint`, takes that design out and builds it again with the STL read in another unit (`units`: in, cm, m or ft). In the app its form opens by itself when the sizes look like another unit's.\n\
- build: builds the `program` given (JSON text, schema stl-rebuild.program/1: from analyse or a rebuild reply, perhaps edited) and checks it as rebuild does. Give `file` (or `mesh`) and `tolerance` as for rebuild. Or give the `reading` of a read reply in place of the Program, with the same `file` and `units`: its design is built as rebuild would, without searching again, and the design of the rebuild that was cut short is taken out first.\n\
- check: after somebody changed the rebuilt design by hand (or with SolidCraft's own commands): compares it with its STL again, without changing any feature or size. The notes on the annotation plane \"Missing features\" follow: that of a closed gap goes, and a new gap gets one. The reply has the `verdict`, `design`, `off_percent`, the `check` and the `gaps` that are left, as rebuild's has. It finds the part and its STL by itself; when the part was renamed or split, pick it in `body` (a list with one `{\"type\": \"body\", \"name\": ...}`), and the STL's mesh in `mesh`. `sizes`: true also tries the named sizes, as a rebuild's flex_test does.\n\
- help: this text.\n\
\n\
The STL is read from the folder approved for the plugin at install (to approve another one, install the plugin again). Give its path inside that folder, for example `bracket.stl`. \
For a file over 1 MB, also pick that folder, or one inside it, in the folder field: SolidCraft ends the run for any other, unless the same STL is open in the design already. The folder is needed because of a current limitation in SolidCraft: a plugin can't let you pick a single file, only read a folder you have allowed. This is being worked on. STL files have no unit: say which one the file is in (default mm).\n\
\n\
The Program: `parameters` (name, value, role), `features` in order (each with `id`, `name`, `kind` extrude (its `extent` can `twist`), revolve, sweep, coil, loft, hole, fillet, chamfer, pattern, mirror, shell or draft, \
its sketch, extent (a distance, through all, up to a face, two sides, a taper) and operation or its sizes, and `explains`: the face model's faces it stands for), and `leftovers`: the gaps. \
Sizes are numbers or expressions over the parameters. Edges and faces are named by points on them, never by SolidCraft's ids.\n\
\n\
For agents (the plugin proposes, you refine):\n\
1. Ask the user for the file, its units and the tolerance; don't choose the tolerance yourself.\n\
2. analyse, or rebuild straight away. Read the tree and the gaps.\n\
3. Improve the tree at the feature level by editing the Program, then build it: rename features and parameters to what the part is (plate_thickness, mount_hole_diameter); \
merge or split features; reorder them; change a feature's kind where its faces allow (a pocket into a through cut); move a sketch to another plane or face; \
turn equal features into a pattern; drop a low-confidence feature (its faces become a gap); add a feature for a gap only when you can say which faces it explains. \
Never add geometry just to close a gap, and never raise the tolerance.\n\
4. Each run is one undo step. Undo the last one before building again, unless you want both designs to compare: the new one then gets a body, features and parameters of its own names, in the same place.\n\
5. Report the verdict, the gaps, the volume difference, the largest deviation, the flex test and the notes as they are.\n\
rebuild and rebuild-mesh build the designer tree. The reply's `design` says what came of it: `complete` (within tolerance), `unfinished` (most of the part is there: finish it from its `gaps`, one at a time: one with `off` was found by the check, `missing` or `extra` material at `at`, and `why` names the feature that may be wrong. Look first whether the Program already has that shape: a later cut may take it away, or a later boss may fill a bore), `routes` (no usable tree was found, so an older pipeline of turned profiles, extrusions, sides and sections built the solid: its `gaps` say where that is off, but its features are not a design to finish) or `not usable`. legacy_routes: true runs the routes alone.\n\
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

/// What a reply says when a file read in millimetres looks to be in another unit: `units_hint`, and
/// the note (decision 427-p1.1). The design is built as asked: nothing in an STL settles its unit.
fn units_hint(params: &Value, model: &stlr_core::faces::FaceModel, stats: &stlr_core::mesh::Stats) -> Option<(Value, String)> {
    let file = params.get("file").and_then(Value::as_str).is_some_and(|f| !f.trim().is_empty());
    if !file || params.get("units").and_then(Value::as_str).unwrap_or("mm") != "mm" {
        return None;
    }
    let likely = stlr_core::units::likely(&stlr_core::units::sizes(model))?;
    let across = (0..3).map(|k| stats.bbox_max[k] - stats.bbox_min[k]).fold(0.0, f64::max);
    let r = |v: f64| (v * 100.0).round() / 100.0;
    let (now, then) = (r(across), r(across * likely.mm));
    let note = format!("{UNITS_NOTE}{}: the part would be {then} mm across, not {now}. If they are, run it again with units: {}", likely.called, likely.unit);
    Some((json!({"units": likely.unit, "size_mm": then, "size_as_read_mm": now}), note))
}

/// Puts [`units_hint`] in `reply`, its note first.
pub fn say_units(reply: &mut Value, params: &Value, model: &stlr_core::faces::FaceModel, stats: &stlr_core::mesh::Stats) {
    if let Some((hint, note)) = units_hint(params, model, stats) {
        same_units(reply, &json!({"units_hint": hint, "notes": [note]}));
    }
}

/// Gives `reply` the hint of `other`, a reply on the same STL.
pub fn same_units(reply: &mut Value, other: &Value) {
    if other["units_hint"].is_null() {
        return;
    }
    reply["units_hint"] = other["units_hint"].clone();
    let note = other["notes"].as_array().into_iter().flatten().find(|n| n.as_str().is_some_and(|n| n.starts_with(UNITS_NOTE)));
    if let (Some(note), Some(notes)) = (note, reply["notes"].as_array_mut()) {
        notes.insert(0, note.clone());
    }
}

/// How the note on the unit begins.
const UNITS_NOTE: &str = "the sizes look like ";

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
            "the file has {} triangles; this plugin rebuilds at most {MAX_TRIANGLES} in the memory it asks SolidCraft for (512 MiB). Export the part from CAD with a coarser tolerance",
            soup.triangles.len()
        )));
    }
    let s = unit_scale(params)?;
    if s != 1.0 {
        for p in soup.triangles.iter_mut().flatten() {
            *p = p.map(|v| v * s);
        }
    }
    let mut mesh = Mesh::weld(&soup, 1e-9);
    if mesh.triangles.is_empty() {
        return Err(host::invalid("file", format!("all {} triangles in the file have no area", soup.triangles.len())));
    }
    crate::mended::mend(&mut mesh, params);
    Ok((mesh, soup.ascii))
}

/// The most triangles SolidCraft 0.52.0 hands a plugin from one body (`model.mesh`).
pub const MAX_BODY_TRIANGLES: u64 = 16_384;

/// The mesh body to rebuild: the one picked in the `mesh` field, else the design's only mesh
/// body. Checked here, before `model.mesh` is called: a command SolidCraft refuses ends the run.
pub fn mesh_body(params: &Value) -> Result<String, PluginError> {
    let doc = host::run("document.inspect", &json!({"measure": true, "timeline": "summary", "bodies": true}))?;
    let bodies = doc["bodies"].as_array().cloned().unwrap_or_default();
    // A mesh body's faces are all triangles of its mesh.
    let triangles = |b: &Value| -> Option<u64> {
        let types = b["face_types"].as_object()?;
        if types.len() == 1 { types.get("mesh")?.as_u64() } else { None }
    };
    let picked = params
        .get("mesh")
        .and_then(Value::as_array)
        .and_then(|a| a.first())
        .and_then(|p| p.get("name").or_else(|| p.get("body")))
        .and_then(Value::as_str)
        .map(str::to_string);
    let (name, count) = match picked {
        Some(name) => {
            let body = bodies.iter().find(|b| b["name"].as_str() == Some(name.as_str()));
            match body.and_then(triangles) {
                Some(n) => (name, n),
                None => {
                    return Err(host::invalid(
                        "mesh",
                        format!("`{name}` is not a mesh body: pick the STL's mesh, or leave the field empty when the design has only one"),
                    ));
                }
            }
        }
        None => {
            let meshes: Vec<(String, u64)> = bodies
                .iter()
                .filter(|b| b["visible"].as_bool() != Some(false))
                .filter_map(|b| Some((b["name"].as_str()?.to_string(), triangles(b)?)))
                .collect();
            match meshes.as_slice() {
                [one] => one.clone(),
                [] => {
                    return Err(host::invalid(
                        "mesh",
                        "this design has no STL mesh to rebuild: open the STL with File > Open, or add it with File > Insert > Mesh..., then run Rebuild mesh again",
                    ));
                }
                many => {
                    let names: Vec<&str> = many.iter().map(|(n, _)| n.as_str()).collect();
                    return Err(host::invalid(
                        "mesh",
                        format!("the design has {} mesh bodies ({}): pick the one to rebuild", many.len(), names.join(", ")),
                    ));
                }
            }
        }
    };
    if count > MAX_BODY_TRIANGLES {
        return Err(PluginError::Unsupported(format!(
            "`{name}` has {count} triangles, and SolidCraft hands a plugin at most {MAX_BODY_TRIANGLES} of a mesh in the design. \
             Use Rebuild STL file instead (Plugins > STL Rebuild), which reads the file itself: give the file's name, and pick \
             its folder. Leave this mesh in the design: the rebuild uses it, so the file may be in any folder"
        )));
    }
    Ok(name)
}

/// The mesh of a body in the design, welded as an STL's would be.
pub fn load_body(name: &str) -> Result<Mesh, PluginError> {
    load_body_at(name, None)
}

/// The mesh body a run rebuilds, mended as an STL's file is.
pub fn load_mesh(name: &str, params: &Value) -> Result<Mesh, PluginError> {
    let mut mesh = load_body(name)?;
    crate::mended::mend(&mut mesh, params);
    Ok(mesh)
}

/// As [`load_body`], at a chord in mm (SolidCraft's default, 0.05 mm, when `None`).
pub fn load_body_at(name: &str, chord: Option<f64>) -> Result<Mesh, PluginError> {
    let args = match chord {
        Some(c) => json!({"body": name, "tolerance": c}),
        None => json!({"body": name}),
    };
    let reply = host::run("model.mesh", &args)?;
    let positions: Vec<[f64; 3]> = reply["positions"]
        .as_array()
        .map(|a| a.iter().filter_map(|p| Some([p[0].as_f64()?, p[1].as_f64()?, p[2].as_f64()?])).collect())
        .unwrap_or_default();
    let triangles: Vec<[[f64; 3]; 3]> = reply["triangles"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|t| {
                    let i = |k: usize| t[k].as_u64().and_then(|i| positions.get(usize::try_from(i).ok()?).copied());
                    Some([i(0)?, i(1)?, i(2)?])
                })
                .collect()
        })
        .unwrap_or_default();
    let count = triangles.len();
    let soup = stl::Soup { triangles, ascii: false };
    let mesh = Mesh::weld(&soup, 1e-9);
    if mesh.triangles.is_empty() {
        return Err(host::invalid("mesh", format!("all {count} triangles of `{name}` have no area")));
    }
    Ok(mesh)
}

/// The most triangles a rebuild takes. Measured on plugin 0.35.0 with
/// SolidCraft 0.77.0 (decision 423-p5.1): near it a rebuild takes up to 243 of its 512 MiB, and up
/// to 262 of its 600 s.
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

/// The most bodies a reply lists; it always gives their number.
const MAX_BODIES_LISTED: usize = 50;

/// The separate bodies of a closed mesh, for a reply (decision 128-p1.1).
pub fn bodies_json(found: &[stlr_core::mesh::Body]) -> Value {
    let r = |v: f64| (v * 1e4).round() / 1e4;
    let each: Vec<Value> = found
        .iter()
        .take(MAX_BODIES_LISTED)
        .map(|b| json!({"volume_mm3": r(b.volume), "size_mm": ([0, 1, 2].map(|k| r(b.bbox_max[k] - b.bbox_min[k]))), "min_mm": b.bbox_min.map(r), "triangles": b.triangles.len(), "hollows": b.hollows}))
        .collect();
    json!({"count": found.len(), "largest_first": each})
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
    let bodies = if s.closed() {
        let mut out = mesh.clone();
        crate::designer::outward(&mut out);
        let found = out.bodies();
        if found.len() > 1 {
            notes.push(format!("the STL holds {} separate bodies: rebuild makes a tree for each, while this proposal reads them as one part", found.len()));
        }
        bodies_json(&found)
    } else {
        Value::Null
    };
    let tolerance = params.get("tolerance").and_then(Value::as_f64).unwrap_or(0.05);
    if !crate::designer::legacy(params) {
        // The designer pipeline (M1a): candidates, the proposed Program and the gaps.
        let file = params.get("file").and_then(Value::as_str).unwrap_or("");
        let stem = file.rsplit(['/', '\\']).next().unwrap_or(file);
        let stem = stem.rsplit_once('.').map_or(stem, |(a, _)| a);
        host::progress(0.1, "Finding the faces and the features");
        let mut out = if s.closed() { crate::designer::analyse(&mesh, tolerance, stem, params) } else { json!({"candidates": [], "program": null, "gaps": []}) };
        if let Some(o) = out.as_object_mut() {
            o.insert("file".into(), json!(params.get("file")));
            o.insert("format".into(), json!(if ascii { "ascii" } else { "binary" }));
            o.insert("triangles".into(), json!(s.triangles));
            o.insert("vertices".into(), json!(s.vertices));
            o.insert("bbox_mm".into(), json!({ "min": s.bbox_min, "max": s.bbox_max, "size": size }));
            o.insert("area_mm2".into(), json!(s.area));
            o.insert("volume_mm3".into(), json!(s.volume.abs()));
            o.insert("closed".into(), json!(s.closed()));
            o.insert("bodies".into(), bodies);
            let own = o.get("notes").and_then(Value::as_array).cloned().unwrap_or_default();
            o.insert("notes".into(), own.into_iter().chain(notes.into_iter().map(Value::from)).collect());
        }
        return Ok(out);
    }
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
    host::progress(0.6, "Finding the faces");
    let (faces, blends) = if s.closed() {
        let model = stlr_core::faces::faces_within(&mesh, FACE_WORK);
        let found = stlr_core::blends::blends(&mesh, &model);
        (faces_json(&model), blends_json(&found))
    } else {
        (Value::Null, Value::Null)
    };
    Ok(json!({
        "file": params.get("file"),
        "plan": plan,
        "candidates": candidates,
        "faces": faces,
        "blends": blends,
        "format": if ascii { "ascii" } else { "binary" },
        "triangles": s.triangles,
        "vertices": s.vertices,
        "bbox_mm": { "min": s.bbox_min, "max": s.bbox_max, "size": size },
        "area_mm2": s.area,
        "volume_mm3": s.volume.abs(),
        "closed": s.closed(),
        "bodies": bodies,
        "notes": notes,
    }))
}

/// The face model's work budget in `analyse` (fit residuals, `stlr_core::fit3d::work`): a unit
/// costs 500 to 1,600 fuel in the plugin (measured on the user's STLs), so 55 million keeps the
/// face model under about 9 × 10^10 (it was set when a run had 10^11; now 3 × 10^11); HYDRO_5 needs 53 million, 20mm
/// 124 million (decision 133).
const FACE_WORK: u64 = 55_000_000;

/// The face model for `analyse` (WP1.2): counts by kind, edges by kind, corners, and the biggest
/// faces (200 at most) with their surfaces.
fn faces_json(model: &stlr_core::faces::FaceModel) -> Value {
    use stlr_core::faces::EdgeKind;
    use stlr_core::surface::Surface;
    let r = |v: f64| (v * 1e4).round() / 1e4;
    let v3 = |v: [f64; 3]| v.map(r);
    let surface = |s: &Option<Surface>| match s {
        None => json!({"type": "freeform"}),
        Some(Surface::Plane { point, normal }) => json!({"type": "plane", "point": v3(*point), "normal": v3(*normal)}),
        Some(Surface::Cylinder { origin, axis, radius }) => json!({"type": "cylinder", "origin": v3(*origin), "axis": v3(*axis), "radius_mm": r(*radius)}),
        Some(Surface::Cone { apex, axis, half_angle }) => json!({"type": "cone", "apex": v3(*apex), "axis": v3(*axis), "half_angle_deg": r(half_angle.to_degrees())}),
        Some(Surface::Sphere { centre, radius }) => json!({"type": "sphere", "centre": v3(*centre), "radius_mm": r(*radius)}),
        Some(Surface::Torus { centre, axis, major, minor }) => json!({"type": "torus", "centre": v3(*centre), "axis": v3(*axis), "major_mm": r(*major), "minor_mm": r(*minor)}),
    };
    let mut order: Vec<usize> = (0..model.faces.len()).collect();
    order.sort_by(|&a, &b| model.faces[b].area.total_cmp(&model.faces[a].area));
    let listed: Vec<Value> = order
        .iter()
        .take(200)
        .map(|&i| {
            let f = &model.faces[i];
            json!({"id": i, "surface": surface(&f.surface), "triangles": f.triangles.len(), "area_mm2": r(f.area)})
        })
        .collect();
    let kind = |k: EdgeKind| model.edges.iter().filter(|e| e.kind == k).count();
    json!({
        "count": model.faces.len(),
        "complete": model.complete,
        "note": if model.complete { Value::Null } else { json!("the face model stopped at its work budget: some curved regions are left whole, as freeform faces") },
        "by_type": model.counts().into_iter().map(|(k, n)| (k.to_string(), json!(n))).collect::<serde_json::Map<String, Value>>(),
        "edges": {"tangent": kind(EdgeKind::Tangent), "convex": kind(EdgeKind::Convex), "concave": kind(EdgeKind::Concave)},
        "corners": model.corners.len(),
        "largest": listed,
    })
}

/// The blends found in the face model (WP3.1): each with its kind and size(s), whether convex,
/// its supports (face ids) and its sharp edge's ends; chains and rolling-ball corners counted.
fn blends_json(found: &stlr_core::blends::Blends) -> Value {
    use stlr_core::blends::BlendKind;
    let r = |v: f64| (v * 1e4).round() / 1e4;
    let list: Vec<Value> = found
        .blends
        .iter()
        .take(200)
        .map(|b| {
            let mut v = match b.kind {
                BlendKind::Fillet { r: radius } => json!({"kind": "fillet", "radius_mm": r(radius)}),
                BlendKind::Chamfer { d1, d2 } => json!({"kind": "chamfer", "distance_mm": r(d1), "distance2_mm": r(d2)}),
                BlendKind::VariableFillet { r1, r2 } => json!({"kind": "variable fillet", "radius_mm": r(r1), "radius2_mm": r(r2)}),
            };
            v["face"] = json!(b.face);
            v["convex"] = json!(b.convex);
            v["supports"] = json!(b.supports);
            let ends: Vec<[f64; 3]> = [b.sharp_edge.first(), b.sharp_edge.last()].into_iter().flatten().map(|p| p.map(r)).collect();
            v["sharp_edge_ends"] = json!(ends);
            v
        })
        .collect();
    json!({"count": found.blends.len(), "chains": found.chains.len(), "rolling_corners": found.corners.len(), "list": list})
}

