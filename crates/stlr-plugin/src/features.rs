//! Milestone M2: build the feature tree a designer would have drawn, from the recipe `stlr-core`
//! reads out of the STL's sections. Sketches carry snapped, fully constrained profiles; sizes a
//! user would change are named parameters.

use serde_json::{Value, json};
use stlr_core::geom::{self, V3};
use stlr_core::fit;
use stlr_core::prism;
use stlr_core::profile::{self, Loop, P2, Seg};
use stlr_core::recipe::{self, Options, Pattern, SlabSection, Side};

use crate::host;
use crate::rebuild::{Built, Context, round_len, round3};

/// A host step for the feature build: a failure is a reason to fall back, not the end of the run.
pub fn step(command: &str, args: Value) -> Result<Value, String> {
    host::run(command, &args).map_err(|e| format!("{command} failed: {}", describe(&e)))
}

fn describe(e: &crate::craft::plugin::types::PluginError) -> String {
    use crate::craft::plugin::types::PluginError as E;
    match e {
        E::CommandFailed(f) => f.reason.clone(),
        E::InvalidInput(f) => format!("{}: {}", f.field, f.reason),
        E::PermissionDenied(s) | E::LimitExceeded(s) | E::Trap(s) | E::Unsupported(s) => s.clone(),
        E::InvalidManifest(f) => f.reason.clone(),
        E::Cancelled => "cancelled".into(),
    }
}

/// The world point of `p` in the prism's sketch frame at height `h`.
fn world(ctx: &Context, p: P2, h: f64) -> V3 {
    let pr = ctx.prism;
    geom::add(geom::scale(pr.direction.d, h), geom::add(geom::scale(pr.x_dir, p[0]), geom::scale(pr.y_dir, p[1])))
}

fn vector(ctx: &Context, v: P2) -> V3 {
    geom::add(geom::scale(ctx.prism.x_dir, v[0]), geom::scale(ctx.prism.y_dir, v[1]))
}

/// Each slab's section, as SolidCraft fits it at the slab's middle, chained into loops.
pub fn read_sections(ctx: &Context) -> Result<Vec<SlabSection>, String> {
    let pr = ctx.prism;
    let mut out = Vec::with_capacity(pr.slabs.len());
    let projected = fit::Projected::new(ctx.mesh, pr.direction.d, pr.x_dir, pr.y_dir);
    for (i, slab) in pr.slabs.iter().enumerate() {
        host::progress(0.1 + 0.3 * i as f32 / pr.slabs.len().max(1) as f32, &format!("Reading section {} of {}", i + 1, pr.slabs.len()));
        step("sketch.create", json!({"plane": {"origin": round3(geom::scale(pr.direction.d, slab.mid())), "x_dir": pr.x_dir, "y_dir": pr.y_dir}, "name": "STL section"}))?;
        step("sketch.fit_curves_to_section", json!({"body": ctx.reference}))?;
        let inspected = step("sketch.inspect", json!({}))?;
        step("sketch.cancel", json!({}))?;
        let segs = segments(&inspected);
        let loops = profile::chain(segs, 1e-4).ok_or_else(|| format!("the section of slab {} does not close", i + 1))?;
        let band = (0.5 * ctx.settings.tolerance).max(0.01);
        // Refitted to the STL's vertices, first within a wide band (a cut through a coarse mesh
        // can be a few hundredths off), then a narrow one; a circle cut in pieces made whole.
        let wide = (8.0 * band).max(0.2);
        let refit = |lp: &Loop| fit::refine(&fit::refine(lp, &projected, slab.from, slab.to, wide), &projected, slab.from, slab.to, band);
        let loops = loops
            .iter()
            .map(|lp| profile::as_circle(refit(lp), band))
            .map(|lp| if lp.circle().is_some() { refit(&lp) } else { lp })
            .collect();
        out.push(SlabSection { from: slab.from, to: slab.to, loops });
    }
    Ok(out)
}

/// The drawn curves of a `sketch.inspect` reply, in its sketch's 2D coordinates.
pub fn segments(inspected: &Value) -> Vec<Seg> {
    let p2 = |v: &Value| -> Option<P2> { Some([v[0].as_f64()?, v[1].as_f64()?]) };
    inspected["curves"]
        .as_array()
        .map(|curves| {
            curves
                .iter()
                .filter(|c| !c["construction"].as_bool().unwrap_or(false))
                .filter_map(|c| match c["type"].as_str()? {
                    "line" => Some(Seg::Line { a: p2(&c["start_at"])?, b: p2(&c["end_at"])? }),
                    // SolidCraft's arcs run counter-clockwise from start to end.
                    "arc" => Some(Seg::Arc { c: p2(&c["center_at"])?, r: c["radius"].as_f64()?, a: p2(&c["start_at"])?, b: p2(&c["end_at"])?, ccw: true }),
                    "circle" => Some(Seg::Circle { c: p2(&c["center_at"])?, r: c["radius"].as_f64()? }),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

/// A sketch being drawn: its plane in the world, to map the prism frame's points into it.
pub struct Sketch {
    id: Value,
    origin: V3,
    x: V3,
    y: V3,
    /// The sketch's normal is against the prism's direction, so arcs turn the other way.
    flipped: bool,
}

impl Sketch {
    pub fn open(ctx: &Context, plane: Value, name: &str) -> Result<Sketch, String> {
        let created = step("sketch.create", json!({"plane": plane, "name": name}))?;
        let inspected = step("sketch.inspect", json!({}))?;
        let v3 = |v: &Value| -> Option<V3> { Some([v[0].as_f64()?, v[1].as_f64()?, v[2].as_f64()?]) };
        let pl = &inspected["plane"];
        let (origin, x, y) = (v3(&pl["origin"]), v3(&pl["x_dir"]), v3(&pl["y_dir"]));
        let (Some(origin), Some(x), Some(y)) = (origin, x, y) else {
            return Err(format!("sketch {name} has no plane to draw on"));
        };
        let flipped = geom::dot(geom::cross(x, y), ctx.prism.direction.d) < 0.0;
        Ok(Sketch { id: created["sketch"].clone(), origin, x, y, flipped })
    }

    fn at(&self, w: V3) -> P2 {
        let v = geom::sub(w, self.origin);
        [round9(geom::dot(v, self.x)), round9(geom::dot(v, self.y))]
    }

    fn draw(&self, ctx: &Context, lp: &Loop, h: f64) -> Result<(), String> {
        self.draw_mapped(lp, &|p| world(ctx, p, h))
    }

    /// Draw a loop whose points `to_world` places in the world.
    pub fn draw_mapped(&self, lp: &Loop, to_world: &dyn Fn(P2) -> V3) -> Result<(), String> {
        let at = |p: P2| self.at(to_world(p));
        if let Some((c, r)) = lp.circle() {
            step("sketch.circle.center", json!({"center": at(c), "radius": round9(r)}))?;
            return Ok(());
        }
        // Runs of lines as one polyline each; arcs one by one. Shared end points are the same
        // numbers, so SolidCraft joins them.
        let mut run: Vec<P2> = Vec::new();
        let flush = |run: &mut Vec<P2>| -> Result<(), String> {
            if run.len() >= 2 {
                step("sketch.line", json!({"points": run}))?;
            }
            run.clear();
            Ok(())
        };
        for s in &lp.segs {
            match s {
                Seg::Line { a, b } => {
                    if run.is_empty() {
                        run.push(at(*a));
                    }
                    run.push(at(*b));
                }
                Seg::Arc { c, a, b, ccw, .. } => {
                    flush(&mut run)?;
                    let clockwise = *ccw == self.flipped;
                    step("sketch.arc.center_point", json!({"center": at(*c), "start": at(*a), "end": at(*b), "clockwise": clockwise}))?;
                }
                Seg::Circle { .. } => {}
            }
        }
        flush(&mut run)
    }

    /// Constrain from the origin, close the sketch; the degrees of freedom left.
    pub fn finish(self) -> Result<(Value, i64), String> {
        let constrained = step("sketch.auto_constrain_from_datum", json!({}))?;
        let dof = constrained["dof"].as_i64().unwrap_or(-1);
        step("sketch.finish", json!({}))?;
        Ok((self.id, dof))
    }
}

fn round9(v: f64) -> f64 {
    (v * 1e9).round() / 1e9 + 0.0
}

/// The plane a sketch at `level` goes on: the face there facing `up` (along the direction) or
/// down, found from the STL's caps; else a plane at that level facing that way.
pub fn face_or_plane(ctx: &Context, level: f64, up: bool) -> (Value, bool) {
    let pr = ctx.prism;
    let tol = (0.1 * ctx.settings.tolerance).max(1e-4);
    match prism::cap_point(ctx.mesh, pr.direction.d, level, up, tol) {
        Some(p) => (json!({"face": round3(p)}), true),
        None => {
            let (x, y) = if up { (pr.x_dir, pr.y_dir) } else { (pr.y_dir, pr.x_dir) };
            (json!({"origin": round3(geom::scale(pr.direction.d, level)), "x_dir": x, "y_dir": y}), false)
        }
    }
}

/// The base sketch's plane: the world plane through the origin when the part sits on it.
fn base_plane(ctx: &Context, level: f64) -> Value {
    let pr = ctx.prism;
    let d = pr.direction.d;
    if level.abs() < 1e-9 {
        if d == [0.0, 0.0, 1.0] {
            return json!("XY");
        }
        if d == [0.0, 1.0, 0.0] {
            return json!("XZ");
        }
        if d == [1.0, 0.0, 0.0] {
            return json!("YZ");
        }
    }
    json!({"origin": round3(geom::scale(d, level)), "x_dir": pr.x_dir, "y_dir": pr.y_dir})
}

pub struct Params(pub Vec<(String, f64)>);

impl Params {
    pub fn add(&mut self, name: String, value: f64) -> Result<String, String> {
        let value = round_len(value);
        step("parameters.add", json!({"name": name, "expression": format!("{value} mm")}))?;
        self.0.push((name.clone(), value));
        Ok(name)
    }
}

pub fn build(ctx: &Context) -> Result<Built, String> {
    let sections = read_sections(ctx)?;
    let d = ctx.prism.direction.d;
    let world_axis = d.iter().filter(|v| **v == 0.0).count() == 2;
    let options = Options::for_tolerance(ctx.settings.tolerance, world_axis);
    let recipe = recipe::build(&sections, options);
    if !recipe.problems.is_empty() {
        return Err(recipe.problems.join("; "));
    }
    let mut params = Params(Vec::new());
    let mut features = Vec::new();
    let mut notes = Vec::new();
    let mut body = ctx.settings.body_name.clone();

    host::progress(0.45, "Building the feature tree");
    for (k, ex) in recipe.extrudes.iter().enumerate() {
        let (plane, on_face, name, param) = match ex.side {
            Side::Base => (base_plane(ctx, ex.from), false, "Base".to_string(), "base_height".to_string()),
            side => {
                let (plane, on_face) = face_or_plane(ctx, ex.sketch_level(), side == Side::Up);
                (plane, on_face, format!("Extrude {}", k + 1), format!("extrude_{}_height", k + 1))
            }
        };
        let sketch = Sketch::open(ctx, plane, &format!("{name} sketch"))?;
        for lp in &ex.loops {
            sketch.draw(ctx, lp, ex.sketch_level())?;
        }
        let (sketch_id, dof) = sketch.finish()?;
        let height = params.add(param, ex.height())?;
        let mut args = json!({"sketch": sketch_id, "distance": height, "name": name});
        if ex.side == Side::Base {
            args["operation"] = json!("new");
            args["body_name"] = json!(ctx.settings.body_name);
        } else {
            args["operation"] = json!("join");
            args["targets"] = json!([body]);
        }
        let made = step("solid.extrude", args)?;
        if ex.side == Side::Base
            && let Some(n) = made["created_bodies"][0].as_str()
        {
            body = n.to_string();
        }
        if dof != 0 {
            notes.push(format!("{name}'s sketch has {dof} degrees of freedom left"));
        }
        features.push(json!({"feature": made["name"], "kind": "extrude", "sketch_on": if on_face || ex.side == Side::Base { "face or base plane" } else { "plane" }, "height_mm": round_len(ex.height()), "sketch_dof": dof}));
    }

    for (k, pocket) in recipe.pockets.iter().enumerate() {
        let name = format!("Pocket {}", k + 1);
        let (plane, _) = face_or_plane(ctx, pocket.level, pocket.down);
        let sketch = Sketch::open(ctx, plane, &format!("{name} sketch"))?;
        sketch.draw(ctx, &pocket.lp, pocket.level)?;
        let (sketch_id, _) = sketch.finish()?;
        let mut args = json!({"sketch": sketch_id, "operation": "cut", "direction": "negative", "targets": [body], "name": name});
        match pocket.depth {
            Some(depth) => args["distance"] = json!(params.add(format!("pocket_{}_depth", k + 1), depth)?),
            None => args["through_all"] = json!(true),
        }
        let made = step("solid.extrude", args)?;
        features.push(json!({"feature": made["name"], "kind": "pocket", "depth_mm": pocket.depth.map(round_len)}));
    }

    build_holes(ctx, &recipe.holes, &mut params, &body, &mut features)?;
    build_fillets(ctx, &recipe.fillets, &|c, h| world(ctx, c, h), &mut params, &body, &mut features)?;
    if ctx.rounds && ctx.settings.round_edges {
        host::progress(0.8, "Rounding the edges");
        crate::rounds::build(ctx, &mut params, &body, &mut features, &mut notes)?;
    }
    Ok(Built { body, features, parameters: params.0, notes })
}

/// Hole features for each group, with their patterns.
pub fn build_holes(ctx: &Context, groups: &[recipe::HoleGroup], params: &mut Params, body: &str, features: &mut Vec<Value>) -> Result<(), String> {
    for (k, g) in groups.iter().enumerate() {
        let n = k + 1;
        let diameter = params.add(format!("hole_{n}_diameter"), 2.0 * g.r)?;
        let depth = match g.depth {
            Some(d) => Some(params.add(format!("hole_{n}_depth"), d)?),
            None => None,
        };
        let mut hole = json!({"diameter": diameter, "targets": [body]});
        if let Some((cb_r, cb_depth)) = g.cb {
            hole["type"] = json!("counterbore");
            hole["cb_diameter"] = json!(params.add(format!("hole_{n}_cb_diameter"), 2.0 * cb_r)?);
            hole["cb_depth"] = json!(params.add(format!("hole_{n}_cb_depth"), cb_depth)?);
        }
        if let Some(depth) = &depth {
            hole["depth"] = json!(depth);
        }
        let seed = match &g.pattern {
            Pattern::Grid { seed, .. } | Pattern::Circular { seed, .. } => Some(*seed),
            Pattern::Points if g.centers.len() == 1 => g.centers.first().copied(),
            Pattern::Points => None,
        };
        let made = match seed {
            Some(seed) => {
                hole["position"] = json!(round3(world(ctx, seed, g.level)));
                step("solid.hole", hole)?
            }
            None => {
                // Holes in no pattern: one sketch of points on the face, one Hole feature.
                let (plane, _) = face_or_plane(ctx, g.level, g.down);
                let sketch = Sketch::open(ctx, plane, &format!("Hole {n} points"))?;
                let mut ids = Vec::new();
                for c in &g.centers {
                    let p = step("sketch.point", json!({"point": sketch.at(world(ctx, *c, g.level))}))?;
                    ids.extend(p["created"]["points"].as_array().cloned().unwrap_or_default());
                }
                let (sketch_id, _) = sketch.finish()?;
                hole["sketch"] = sketch_id;
                hole["points"] = json!(ids);
                step("solid.hole", hole)?
            }
        };
        let hole_name = made["name"].clone();
        features.push(json!({"feature": hole_name, "kind": if g.cb.is_some() { "counterbored hole" } else { "hole" }, "diameter_mm": round_len(2.0 * g.r), "depth_mm": g.depth.map(round_len), "count": g.centers.len()}));
        match &g.pattern {
            Pattern::Grid { dir1, count1, spacing1, dir2, .. } => {
                let s1 = params.add(format!("hole_{n}_spacing_1"), *spacing1)?;
                let mut args = json!({"features": [hole_name], "dir1": round3(vector(ctx, *dir1)), "count1": count1, "spacing1": s1});
                if let Some((d2, c2, sp2)) = dir2 {
                    let s2 = params.add(format!("hole_{n}_spacing_2"), *sp2)?;
                    args["dir2"] = json!(round3(vector(ctx, *d2)));
                    args["count2"] = json!(c2);
                    args["spacing2"] = json!(s2);
                }
                let made = step("solid.pattern.rectangular", args)?;
                features.push(json!({"feature": made["name"], "kind": "rectangular pattern"}));
            }
            Pattern::Circular { center, count, .. } => {
                let axis = json!({"origin": round3(world(ctx, *center, g.level)), "dir": ctx.prism.direction.d});
                let made = step("solid.pattern.circular", json!({"features": [hole_name], "axis": axis, "count": count}))?;
                features.push(json!({"feature": made["name"], "kind": "circular pattern"}));
            }
            Pattern::Points => {}
        }
    }

    Ok(())
}

/// One Fillet feature per radius; `place` puts each edge's corner and height in the world.
pub fn build_fillets(
    _ctx: &Context,
    groups: &[recipe::FilletGroup],
    place: &dyn Fn(P2, f64) -> V3,
    params: &mut Params,
    body: &str,
    features: &mut Vec<Value>,
) -> Result<(), String> {
    for (k, g) in groups.iter().enumerate() {
        let radius = params.add(format!("fillet_{}_radius", k + 1), g.r)?;
        let edges: Vec<V3> = g.edges.iter().map(|(c, h)| round3(place(*c, *h))).collect();
        let made = step("solid.fillet", json!({"edges": edges, "radius": radius, "body": body}))?;
        features.push(json!({"feature": made["name"], "kind": "fillet", "radius_mm": round_len(g.r), "edges": edges.len()}));
    }
    Ok(())
}

/// The flex test: each named parameter changed on its own (+10%), rebuilt in a copy of the
/// design; a change that makes a feature fail is reported.
pub fn flex(parameters: &[(String, f64)]) -> Result<Value, crate::craft::plugin::types::PluginError> {
    if parameters.is_empty() {
        return Ok(Value::Null);
    }
    let variants: Vec<Value> = parameters
        .iter()
        .take(12)
        .map(|(name, v)| {
            // Angles are named `…angle` and kept in degrees; every other parameter is a length.
            let unit = if name.ends_with("angle") { "deg" } else { "mm" };
            json!({"name": format!("{name} +10%"), "set": {name.as_str(): format!("{} {unit}", round_len(v * 1.1))}})
        })
        .collect();
    let reply = host::run("inspect.parameter_variants", &json!({"variants": variants}))?;
    Ok(reply)
}
