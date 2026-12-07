//! The one builder (PLAN.md WP4.2): makes the features of a Program (`stlr_core::program`) in
//! SolidCraft. The routes plan each feature as Program data and hand it here, one at a time;
//! the builder makes it with the commands, safety trials and parameter names the routes used to
//! send themselves, and keeps the Program of what it made, with which SolidCraft features and
//! parameters came from each Program feature ([`Log`]).
//!
//! What it decides as it builds, because that depends on the body built so far:
//! - a sketch goes on the body's face when the body has it there ([`program::Sketch::face`]),
//!   else on its plane; a join's sketch moves to the plane when the face's outline splits its
//!   loops;
//! - joins, cuts and fillets are tried (`add_feature_checked`, safe from SolidCraft 0.54 on); one
//!   SolidCraft refuses comes back refused, with its parameters and sketch taken out again;
//! - each hole's start is moved onto the face it lies on; holes the body has already are
//!   skipped, and holes whose face isn't in the body are refused.
//!
//! A parameter is added when its feature is made, named as the Program names it unless the
//! design has that name already (`_2` is added, and the logged Program follows).

use serde_json::{Value, json};
use stlr_core::geom::{self, V3};
use stlr_core::profile::{Loop, Seg};
use stlr_core::program::{self, Axis, Curve, EdgeRef, ExtentDirection, Feature, Hole, Op, Operation, Parameter, Pattern, Plane, Program, Size, Unit};

use crate::features::{Sketch, add_feature_checked, classify, material_profiles, material_profiles_checked, on_body, onto_surface, param_name, step};
use crate::rebuild::{round_len, round3};

/// What one Program feature made in SolidCraft. Kept for the reply and the design (WP4.3), which
/// read it; nothing does yet.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct Made {
    /// The Program feature's id.
    pub id: String,
    /// The SolidCraft features, by name (a patterned hole: the hole, then the pattern).
    pub features: Vec<Value>,
    /// The parameters added for it, as SolidCraft names them.
    pub parameters: Vec<String>,
}

/// The Program of the features the builder made, and what each made.
#[derive(Debug, Clone)]
pub struct Log {
    pub program: Program,
    pub made: Vec<Made>,
    /// The STL's tolerance: how far a hole's start may be moved onto its face.
    pub tolerance: f64,
}

impl Log {
    pub fn new(body_name: &str, tolerance: f64) -> Log {
        Log { program: Program::new(body_name), made: Vec::new(), tolerance }
    }
}

/// The parameters added so far (name and value, in the order added) and the builder's log.
pub struct Params(pub Vec<(String, f64)>, pub Log);

/// How far a build had got, to go back to.
#[derive(Debug, Clone, Copy)]
pub struct Mark {
    parameters: usize,
    features: usize,
    declared: usize,
    made: usize,
}

impl Params {
    pub fn new(body_name: &str, tolerance: f64) -> Params {
        Params(Vec::new(), Log::new(body_name, tolerance))
    }

    /// Add a parameter; a name already used gets `_2`, `_3`… (adding one SolidCraft has already
    /// would end the run).
    pub fn add(&mut self, name: String, value: f64, unit: Unit) -> Result<String, String> {
        let value = round_len(value);
        // A name SolidCraft takes (letters, digits and _, starting with a letter): a refused one
        // ends the run (a pocket label made from a tilted side, `(0.98, 0.00, 0.17) Pocket`, on
        // the user's HYDRO_6_1).
        let name = param_name(&name);
        let mut unique = name.clone();
        let mut k = 2;
        while self.0.iter().any(|(n, _)| *n == unique) {
            unique = format!("{name}_{k}");
            k += 1;
        }
        step("parameters.add", json!({"name": unique, "expression": format!("{value} {}", unit.suffix())}))?;
        self.0.push((unique.clone(), value));
        Ok(unique)
    }

    /// Take back the parameter just added (its feature could not be made).
    pub fn drop_last(&mut self) -> Result<(), String> {
        if let Some((name, _)) = self.0.pop() {
            step("parameters.change", json!({"delete": name}))?;
        }
        Ok(())
    }

    pub fn mark(&self) -> Mark {
        Mark { parameters: self.0.len(), features: self.1.program.features.len(), declared: self.1.program.parameters.len(), made: self.1.made.len() }
    }

    /// Back to `mark`, once the design itself has gone back (`edit.restore_checkpoint`): the
    /// parameters and features made since are forgotten.
    pub fn restore(&mut self, mark: Mark) {
        self.0.truncate(mark.parameters);
        self.1.program.features.truncate(mark.features);
        self.1.program.parameters.truncate(mark.declared);
        self.1.made.truncate(mark.made);
    }
}

/// What came of making a feature.
#[derive(Debug)]
pub enum Outcome {
    Made(Done),
    /// Its sketch has no closed profile.
    NoProfile,
    /// SolidCraft refused it, and why.
    Refused(String),
    /// A hole whose start is on no face of the body (the first such start).
    NoFace(V3),
    /// Holes the body has already: no material at their centres, material all round them (a
    /// hole read on both sides of a slot it crosses, golden clamp-block).
    Drilled,
}

#[derive(Debug)]
pub struct Done {
    /// The SolidCraft features made, by name.
    pub features: Vec<Value>,
    /// Its sketch went on a face of the body (else on a plane).
    pub on_face: bool,
    /// The degrees of freedom its sketch was left with (0 without a sketch).
    pub dof: i64,
    /// The bodies a new extrude or revolve made.
    pub bodies: Vec<String>,
    /// The bodies a join of several merged into another.
    pub removed: Vec<String>,
}

/// Make `feature` on `body`, with the parameters it brings (`declared`: added as it uses them,
/// taken out again when it isn't made). A feature not made leaves the design as it was.
pub fn run(params: &mut Params, body: &str, feature: Feature, declared: Vec<Parameter>) -> Result<Outcome, String> {
    run_on(params, &[body.to_string()], feature, declared)
}

/// [`run`] on the bodies so far, when there are several: a join is made on them all, and merges
/// them (the separate rings a turned profile's revolve makes, joined by a bridge).
pub fn run_on(params: &mut Params, targets: &[String], mut feature: Feature, declared: Vec<Parameter>) -> Result<Outcome, String> {
    let body = targets.first().map(String::as_str).ok_or_else(|| format!("{}: no body to make it on", feature.id))?;
    let mut sizes = Sizes { declared, added: Vec::new() };
    let name = feature.name.clone().unwrap_or_else(|| feature.id.clone());
    let outcome = match &feature.op {
        Op::Extrude { sketch, extent, operation } => extrude(params, targets, &feature, sketch, extent, *operation, &mut sizes)?,
        Op::Hole(h) => hole(params, body, &feature, h, &mut sizes)?,
        Op::Fillet(fl) => {
            let mut def = json!({"type": "fillet", "name": name, "body": body, "edges": fl.edges.iter().map(pick).collect::<Vec<_>>(), "radius": sizes.get(params, &fl.radius)?});
            if let Some(r2) = &fl.radius2 {
                // As the timeline holds a variable round: its kind, second radius and start in
                // `style`.
                def["style"] = json!({"type": "variable", "radius2": sizes.get(params, r2)?, "start": fl.start.map(round3)});
            }
            if !fl.tangent_chain {
                def["tangent_chain"] = json!(false);
            }
            if let Some(c) = fl.corner {
                def["corner"] = json!(c);
            }
            if !fl.setbacks.is_empty() {
                let mut setbacks = Vec::new();
                for s in &fl.setbacks {
                    setbacks.push(json!({"vertex": round3(s.vertex), "distance": sizes.get(params, &s.distance)?}));
                }
                def["setbacks"] = json!(setbacks);
            }
            tried(def, &name)?
        }
        Op::Chamfer(c) => {
            let mut def = json!({"type": "chamfer", "name": name, "body": body, "edges": c.edges.iter().map(pick).collect::<Vec<_>>(), "distance": sizes.get(params, &c.distance)?});
            if !c.tangent_chain {
                def["tangent_chain"] = json!(false);
            }
            if let Some(d2) = &c.distance2 {
                def["distance2"] = sizes.get(params, d2)?;
            }
            if let Some(a) = &c.angle {
                def["angle"] = sizes.get(params, a)?;
            }
            tried(def, &name)?
        }
        Op::Revolve { sketch, axis, angle, symmetric, operation } => {
            let (id, dof, _) = draw(params, &sizes, sketch, &name, None)?;
            let mut args = json!({"sketch": id, "axis": axis_value(axis), "name": name});
            if let Some(a) = angle {
                args["angle"] = sizes.get(params, a)?;
            }
            if *symmetric {
                args["direction"] = json!("symmetric");
            }
            match operation {
                Operation::New => args["body_name"] = json!(params.1.program.body_name),
                _ => args["targets"] = json!([body]),
            }
            args["operation"] = json!(match operation {
                Operation::New => "new",
                Operation::Join => "join",
                Operation::Cut => "cut",
                Operation::Trim => return Err(format!("{}: a revolve doesn't trim", feature.id)),
            });
            // Made outright, as the turned route always has (a revolve it can't make ends it).
            let made = step("solid.revolve", args)?;
            Outcome::Made(Done { features: vec![made["name"].clone()], on_face: false, dof, bodies: created(&made), removed: Vec::new() })
        }
        Op::Pattern(c) => {
            let mut copied = Vec::new();
            for of in &c.features {
                match params.1.made.iter().find(|m| m.id == *of).and_then(|m| m.features.first()) {
                    Some(f) => copied.push(f.clone()),
                    None => return Err(format!("{}: it copies {of:?}, which was not made", feature.id)),
                }
            }
            match &c.pattern {
                Pattern::Circular { axis, count, angle } => {
                    let mut args = json!({"features": copied, "axis": axis_value(axis), "count": count});
                    if let Some(a) = angle {
                        args["angle"] = sizes.get(params, a)?;
                    }
                    let made = step("solid.pattern.circular", args)?;
                    Outcome::Made(Done { features: vec![made["name"].clone()], on_face: false, dof: 0, bodies: Vec::new(), removed: Vec::new() })
                }
                Pattern::Grid { .. } => return Err(format!("{}: the builder patterns features round an axis only, so far", feature.id)),
            }
        }
    };
    let Outcome::Made(done) = &outcome else {
        for _ in &sizes.added {
            params.drop_last()?;
        }
        return Ok(outcome);
    };
    // The Program as made: its parameters as SolidCraft names them.
    for size in feature.sizes_mut() {
        if let Size::Expr(e) = size {
            for (from, to) in sizes.added.iter().filter(|(f, t)| f != t) {
                *e = program::rename(e, from, to);
            }
        }
    }
    let log = &mut params.1;
    for (from, to) in &sizes.added {
        if let Some(p) = sizes.declared.iter().find(|p| p.name == *from) {
            log.program.parameters.push(Parameter { name: to.clone(), value: round_len(p.value), ..p.clone() });
        }
    }
    let mut id = feature.id.clone();
    let mut k = 2;
    while log.program.features.iter().any(|f| f.id == id) {
        id = format!("{} ({k})", feature.id);
        k += 1;
    }
    feature.id = id.clone();
    log.program.features.push(feature);
    log.made.push(Made { id, features: done.features.clone(), parameters: sizes.added.iter().map(|(_, t)| t.clone()).collect() });
    Ok(outcome)
}

/// A feature's sizes as SolidCraft takes them, adding its parameters as they are first used.
struct Sizes {
    declared: Vec<Parameter>,
    /// Each parameter added: its name in the Program, and in SolidCraft.
    added: Vec<(String, String)>,
}

impl Sizes {
    fn get(&mut self, params: &mut Params, size: &Size) -> Result<Value, String> {
        let e = match size {
            Size::Number(v) => return Ok(json!(v)),
            Size::Expr(e) => e,
        };
        let mut out = e.clone();
        for w in program::words(e) {
            let to = match self.added.iter().find(|(f, _)| f == w) {
                Some((_, t)) => t.clone(),
                None => match self.declared.iter().find(|p| p.name == w) {
                    Some(p) => {
                        let t = params.add(p.name.clone(), p.value, p.unit)?;
                        self.added.push((p.name.clone(), t.clone()));
                        t
                    }
                    None => continue,
                },
            };
            if to != w {
                out = program::rename(&out, w, &to);
            }
        }
        Ok(json!(out))
    }

    /// A size's value without adding anything: a number, or one parameter's (its own, or one
    /// added before).
    fn value(&self, params: &Params, size: &Size) -> Option<f64> {
        match size {
            Size::Number(v) => Some(*v),
            Size::Expr(e) => {
                let e = e.trim();
                self.declared.iter().find(|p| p.name == e).map(|p| p.value).or_else(|| params.0.iter().find(|(n, _)| n == e).map(|(_, v)| *v))
            }
        }
    }
}

/// An axis as SolidCraft takes it: a world axis by name when it is one.
fn axis_value(axis: &Axis) -> Value {
    match (axis.origin == [0.0; 3], axis.dir) {
        (true, [1.0, 0.0, 0.0]) => json!("X"),
        (true, [0.0, 1.0, 0.0]) => json!("Y"),
        (true, [0.0, 0.0, 1.0]) => json!("Z"),
        _ => json!({"origin": round3(axis.origin), "dir": axis.dir}),
    }
}

/// The bodies a feature made.
fn created(made: &Value) -> Vec<String> {
    made["created_bodies"].as_array().map(|a| a.iter().filter_map(|b| b.as_str().map(str::to_string)).collect()).unwrap_or_default()
}

/// Draws `sk` (on its face when `on` is given, else its plane): the sketch, its degrees of
/// freedom and its closed profiles.
fn draw(params: &Params, sizes: &Sizes, sk: &program::Sketch, feature: &str, on: Option<Value>) -> Result<(Value, i64, u64), String> {
    let (origin, x, y) = frame(params, sizes, &sk.plane)?;
    // The plane's points in the world, added as the prism's frame adds them (the same numbers).
    let place = |q: [f64; 2]| geom::add(origin, geom::add(geom::scale(x, q[0]), geom::scale(y, q[1])));
    let name = sk.name.clone().unwrap_or_else(|| format!("{feature} sketch"));
    let sketch = Sketch::open(on.unwrap_or_else(|| plane_value(&sk.plane, origin, x, y)), &name)?;
    for c in &sk.loops {
        sketch.draw_mapped(&to_loop(c), &place)?;
    }
    sketch.finish_counted()
}

/// A feature definition added as a trial: made, or refused with SolidCraft's reason.
fn tried(def: Value, name: &str) -> Result<Outcome, String> {
    Ok(match add_feature_checked(def)? {
        Ok(_) => Outcome::Made(Done { features: vec![json!(name)], on_face: false, dof: 0, bodies: Vec::new(), removed: Vec::new() }),
        Err(why) => Outcome::Refused(why),
    })
}

/// An edge as SolidCraft picks it: a point on it (as given: the routes round theirs).
fn pick(e: &EdgeRef) -> V3 {
    match e {
        EdgeRef::Point(p) => *p,
        EdgeRef::SharpEdge([a, b]) => round3(geom::scale(geom::add(*a, *b), 0.5)),
    }
}

/// A plane's origin, x and y in the world.
fn frame(params: &Params, sizes: &Sizes, plane: &Plane) -> Result<(V3, V3, V3), String> {
    match plane {
        Plane::World { world, offset } => {
            let (n, x, y) = world.axes();
            let off = sizes.value(params, offset).ok_or_else(|| format!("the {world:?} plane's offset has no value"))?;
            Ok((geom::scale(n, off), x, y))
        }
        Plane::Frame { origin, x_dir, y_dir } => Ok((*origin, *x_dir, *y_dir)),
    }
}

/// The plane as `sketch.create` takes it.
fn plane_value(plane: &Plane, origin: V3, x: V3, y: V3) -> Value {
    match plane {
        Plane::World { world, .. } if origin == [0.0; 3] => json!(world),
        _ => json!({"origin": round3(origin), "x_dir": x, "y_dir": y}),
    }
}

/// Whether the body has a face at `p` (a point of the plane `x`, `y`): `p` and points a little
/// to each side are on its surface (a point on an edge is on two faces, and SolidCraft refuses
/// it as ambiguous).
fn face_there(body: &str, p: V3, x: V3, y: V3) -> bool {
    let e = 0.05;
    let around = [p, geom::add(p, geom::scale(x, e)), geom::add(p, geom::scale(x, -e)), geom::add(p, geom::scale(y, e)), geom::add(p, geom::scale(y, -e))];
    on_body(body, &around).is_ok_and(|on| on.iter().all(|x| *x))
}

fn to_loop(curves: &[Curve]) -> Loop {
    Loop {
        segs: curves
            .iter()
            .map(|c| match c {
                Curve::Line([a, b]) => Seg::Line { a: *a, b: *b },
                Curve::Arc { center, radius, start, end, ccw } => Seg::Arc { c: *center, r: *radius, a: *start, b: *end, ccw: *ccw },
                Curve::Circle { center, radius } => Seg::Circle { c: *center, r: *radius },
            })
            .collect(),
    }
}

fn extrude(params: &mut Params, targets: &[String], f: &Feature, sk: &program::Sketch, extent: &program::Extent, operation: Operation, sizes: &mut Sizes) -> Result<Outcome, String> {
    let body = targets[0].as_str();
    // A join on several bodies merges them: made outright, with every region of its sketch.
    let merge = operation == Operation::Join && targets.len() > 1;
    let name = f.name.clone().unwrap_or_else(|| f.id.clone());
    let (_, x, y) = frame(params, sizes, &sk.plane)?;
    let face = sk.face.filter(|p| face_there(body, *p, x, y));
    let mut on_face = face.is_some();
    let (mut id, mut dof, mut profiles) = draw(params, sizes, sk, &name, face.map(|p| json!({"face": round3(p)})))?;
    let mut chosen = json!({"type": "all"});
    if operation == Operation::Join && !merge && profiles > 0 {
        let (sel, complete) = material_profiles_checked(&id)?;
        chosen = sel;
        // The face's outline splits what was drawn (it is not quite the section here: a round
        // runs through the slab, golden enclosure-lid): sketch on the plane instead.
        if !complete && on_face {
            step("timeline.delete", json!({"feature": id}))?;
            on_face = false;
            (id, dof, profiles) = draw(params, sizes, sk, &name, None)?;
            if profiles > 0 {
                chosen = material_profiles(&id)?;
            }
        }
    }
    if profiles == 0 {
        step("timeline.delete", json!({"feature": id}))?;
        return Ok(Outcome::NoProfile);
    }
    let distance = extent.distance.as_ref().map(|d| sizes.get(params, d)).transpose()?;
    let direction = match extent.direction {
        ExtentDirection::Positive => "positive",
        ExtentDirection::Negative => "negative",
        ExtentDirection::Symmetric => "symmetric",
    };
    if operation == Operation::New {
        // The first feature: made outright (a body is needed for anything after it).
        let mut args = json!({"sketch": id, "name": name, "operation": "new", "body_name": params.1.program.body_name});
        args["distance"] = distance.unwrap_or(json!(0));
        if extent.direction != ExtentDirection::Positive {
            args["direction"] = json!(direction);
        }
        if extent.distance.is_none() {
            args["through_all"] = json!(true);
        }
        let made = step("solid.extrude", args)?;
        return Ok(Outcome::Made(Done { features: vec![made["name"].clone()], on_face, dof, bodies: created(&made), removed: Vec::new() }));
    }
    if merge {
        // As the turned route's bridges always were: a refusal here ends the run.
        let mut args = json!({"sketch": id, "distance": distance.clone().unwrap_or(json!(0)), "direction": direction, "operation": "join", "targets": targets, "name": name});
        if extent.distance.is_none() {
            args["through_all"] = json!(true);
        }
        let made = step("solid.extrude", args)?;
        let removed = made["removed_bodies"].as_array().map(|a| a.iter().filter_map(|b| b.as_str().map(str::to_string)).collect()).unwrap_or_default();
        return Ok(Outcome::Made(Done { features: vec![made["name"].clone()], on_face, dof, bodies: created(&made), removed }));
    }
    let mut ext = json!({"convention": "total_distance", "direction": direction});
    match distance {
        Some(d) => ext["distance"] = d,
        None => {
            ext["distance"] = json!("0");
            ext["through_all"] = json!(true);
        }
    }
    let (op, profiles) = match operation {
        Operation::Join => ("join", chosen),
        Operation::Cut => ("cut", json!({"type": "all"})),
        Operation::Trim | Operation::New => return Err(format!("{}: the builder makes no trims yet", f.id)),
    };
    let def = json!({"type": "extrude", "name": name, "sketch": id, "operation": op, "targets": [body], "extent": ext, "profiles": profiles});
    match add_feature_checked(def)? {
        Ok(_) => Ok(Outcome::Made(Done { features: vec![json!(name)], on_face, dof, bodies: Vec::new(), removed: Vec::new() })),
        Err(why) => {
            step("timeline.delete", json!({"feature": id}))?;
            Ok(Outcome::Refused(why))
        }
    }
}

/// Where every hole of `h` starts: its points, and the pattern's copies of them.
fn every_start(params: &Params, sizes: &Sizes, h: &Hole) -> Vec<V3> {
    let mut out = h.at.clone();
    match &h.pattern {
        Some(Pattern::Grid { dir1, count1, spacing1, dir2, count2, spacing2 }) => {
            let (Some(s1), s2) = (sizes.value(params, spacing1), spacing2.as_ref().and_then(|s| sizes.value(params, s))) else { return out };
            let (n2, d2, s2) = match (dir2, count2, s2) {
                (Some(d), Some(n), Some(s)) => (*n, *d, s),
                _ => (1, [0.0; 3], 0.0),
            };
            out = h
                .at
                .iter()
                .flat_map(|p| (0..*count1).flat_map(move |i| (0..n2).map(move |j| geom::add(*p, geom::add(geom::scale(*dir1, s1 * i as f64), geom::scale(d2, s2 * j as f64))))))
                .collect();
        }
        Some(Pattern::Circular { axis, count, angle: None }) => {
            let k = geom::scale(axis.dir, 1.0 / geom::norm(axis.dir));
            out = h
                .at
                .iter()
                .flat_map(|p| {
                    let v = geom::sub(*p, axis.origin);
                    (0..*count).map(move |i| {
                        let t = std::f64::consts::TAU * i as f64 / *count as f64;
                        let (s, c) = t.sin_cos();
                        let along = geom::scale(k, geom::dot(k, v) * (1.0 - c));
                        geom::add(axis.origin, geom::add(geom::add(geom::scale(v, c), geom::scale(geom::cross(k, v), s)), along))
                    })
                })
                .collect();
        }
        _ => {}
    }
    out
}

fn hole(params: &mut Params, body: &str, f: &Feature, h: &Hole, sizes: &mut Sizes) -> Result<Outcome, String> {
    let Some(&first) = h.at.first() else { return Err(format!("{}: a hole needs a point", f.id)) };
    let plane = h.plane.as_ref().map(|p| frame(params, sizes, p)).transpose()?;
    let into = match (h.direction, plane) {
        (Some(d), _) => d,
        (None, Some((_, x, y))) => geom::cross(y, x),
        (None, None) => return Err(format!("{}: a hole needs a direction or a plane", f.id)),
    };
    let (x, y) = match plane {
        Some((_, x, y)) => (x, y),
        None => geom::frame(into),
    };
    let limit = (0.5 * params.1.tolerance).max(1e-3);
    let starts = onto_surface(body, &every_start(params, sizes, h), into, limit)?;
    // On a face of the body, with material just behind it (a point on an edge is "on" too, and
    // SolidCraft drills only from inside a face).
    let behind: Vec<V3> = starts.iter().map(|p| geom::add(*p, geom::scale(into, 0.01))).collect();
    let inside = classify(body, &behind)?;
    if inside.iter().all(|c| c == "outside") {
        let r = 1.3 * 0.5 * sizes.value(params, &h.diameter).unwrap_or(0.0);
        let ring: Vec<V3> = behind.iter().flat_map(|p| [geom::scale(x, r), geom::scale(x, -r), geom::scale(y, r), geom::scale(y, -r)].map(|v| geom::add(*p, v))).collect();
        if classify(body, &ring)?.iter().all(|c| c == "inside") {
            return Ok(Outcome::Drilled);
        }
    }
    if !on_body(body, &starts)?.iter().all(|on| *on) || !inside.iter().all(|c| c == "inside") {
        return Ok(Outcome::NoFace(starts[0]));
    }
    let mut cmd = json!({"diameter": sizes.get(params, &h.diameter)?, "targets": [body]});
    let depth = h.depth.as_ref().map(|d| sizes.get(params, d)).transpose()?;
    if let Some(cs) = &h.countersink {
        cmd["type"] = json!("countersink");
        cmd["cs_diameter"] = sizes.get(params, &cs.diameter)?;
        if sizes.value(params, &cs.angle) != Some(90.0) {
            cmd["cs_angle"] = sizes.get(params, &cs.angle)?;
        }
    }
    if let Some(cb) = &h.counterbore {
        cmd["type"] = json!("counterbore");
        cmd["cb_diameter"] = sizes.get(params, &cb.diameter)?;
        cmd["cb_depth"] = sizes.get(params, &cb.depth)?;
    }
    if let Some(depth) = depth {
        cmd["depth"] = depth;
    }
    if let Some(t) = &h.tip_angle {
        cmd["tip_angle"] = sizes.get(params, t)?;
    }
    let made = if h.pattern.is_some() || h.at.len() == 1 {
        // On the body's face, as the starts above are: SolidCraft 0.56 refuses a position on no
        // face (the level can sit a hair off the face that was built: the user's perno stond and
        // Dyson mount).
        let at = onto_surface(body, &[first], into, limit)?[0];
        cmd["position"] = json!(round3(at));
        step("solid.hole", cmd)?
    } else {
        // Holes in no pattern: one sketch of points on the face, one Hole feature.
        let (origin, px, py) = plane.unwrap_or((first, x, y));
        let on_plane = h.plane.as_ref().map_or_else(|| json!({"origin": round3(origin), "x_dir": px, "y_dir": py}), |p| plane_value(p, origin, px, py));
        let on = match h.face.filter(|p| face_there(body, *p, px, py)) {
            Some(p) => json!({"face": round3(p)}),
            None => on_plane,
        };
        let sketch = Sketch::open(on, &format!("{} points", f.id))?;
        let mut ids = Vec::new();
        for p in &h.at {
            let made = step("sketch.point", json!({"point": sketch.at(*p)}))?;
            ids.extend(made["created"]["points"].as_array().cloned().unwrap_or_default());
        }
        let (sketch_id, _) = sketch.finish()?;
        cmd["sketch"] = sketch_id;
        cmd["points"] = json!(ids);
        step("solid.hole", cmd)?
    };
    let mut features = vec![made["name"].clone()];
    match &h.pattern {
        Some(Pattern::Grid { dir1, count1, spacing1, dir2, count2, spacing2 }) => {
            let mut args = json!({"features": [made["name"]], "dir1": round3(*dir1), "count1": count1, "spacing1": sizes.get(params, spacing1)?});
            if let (Some(d2), Some(c2), Some(s2)) = (dir2, count2, spacing2) {
                args["dir2"] = json!(round3(*d2));
                args["count2"] = json!(c2);
                args["spacing2"] = sizes.get(params, s2)?;
            }
            features.push(step("solid.pattern.rectangular", args)?["name"].clone());
        }
        Some(Pattern::Circular { axis, count, angle }) => {
            let mut args = json!({"features": [made["name"]], "axis": {"origin": round3(axis.origin), "dir": axis.dir}, "count": count});
            if let Some(a) = angle {
                args["angle"] = sizes.get(params, a)?;
            }
            features.push(step("solid.pattern.circular", args)?["name"].clone());
        }
        None => {}
    }
    Ok(Outcome::Made(Done { features, on_face: false, dof: 0, bodies: Vec::new(), removed: Vec::new() }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use stlr_core::program::{Axis, WorldPlane};

    fn holes(at: V3, pattern: Pattern) -> Hole {
        Hole { at: vec![at], direction: Some([0.0, 0.0, -1.0]), diameter: 3.0.into(), depth: None, counterbore: None, countersink: None, tip_angle: None, pattern: Some(pattern), plane: None, face: None }
    }

    #[test]
    fn every_hole_of_a_pattern_is_checked_where_the_pattern_puts_it() {
        let params = Params::new("Part", 0.01);
        let sizes = Sizes { declared: vec![Parameter { name: "s".into(), value: 10.0, role: String::new(), comment: String::new(), unit: Unit::Mm }], added: Vec::new() };
        let grid = Pattern::Grid { dir1: [1.0, 0.0, 0.0], count1: 3, spacing1: "s".into(), dir2: Some([0.0, 1.0, 0.0]), count2: Some(2), spacing2: Some(4.0.into()) };
        let starts = every_start(&params, &sizes, &holes([0.0, 0.0, 5.0], grid));
        assert_eq!(starts.len(), 6);
        assert!(starts.contains(&[20.0, 4.0, 5.0]) && starts.contains(&[0.0, 0.0, 5.0]));
        let round = Pattern::Circular { axis: Axis { origin: [1.0, 1.0, 0.0], dir: [0.0, 0.0, 2.0] }, count: 4, angle: None };
        let starts = every_start(&params, &sizes, &holes([11.0, 1.0, 5.0], round));
        let want = [[11.0, 1.0, 5.0], [1.0, 11.0, 5.0], [-9.0, 1.0, 5.0], [1.0, -9.0, 5.0]];
        for (s, w) in starts.iter().zip(want) {
            assert!(geom::norm(geom::sub(*s, w)) < 1e-9, "{s:?} is not {w:?}");
        }
        // A spacing with no value to read: the seeds alone.
        let unknown = Pattern::Grid { dir1: [1.0, 0.0, 0.0], count1: 3, spacing1: "2 * t".into(), dir2: None, count2: None, spacing2: None };
        assert_eq!(every_start(&params, &sizes, &holes([0.0; 3], unknown)), vec![[0.0; 3]]);
    }

    #[test]
    fn world_planes_through_the_origin_are_sketched_on_by_name() {
        let xz = Plane::World { world: WorldPlane::XZ, offset: 0.0.into() };
        let (params, sizes) = (Params::new("Part", 0.01), Sizes { declared: Vec::new(), added: Vec::new() });
        let (o, x, y) = frame(&params, &sizes, &xz).expect("frame");
        assert_eq!(plane_value(&xz, o, x, y), json!("XZ"));
        assert_eq!((x, y), ([1.0, 0.0, 0.0], [0.0, 0.0, -1.0]));
        let up = Plane::World { world: WorldPlane::XY, offset: 2.5.into() };
        let (o, x, y) = frame(&params, &sizes, &up).expect("frame");
        assert_eq!(plane_value(&up, o, x, y), json!({"origin": [0.0, 0.0, 2.5], "x_dir": [1.0, 0.0, 0.0], "y_dir": [0.0, 1.0, 0.0]}));
    }
}
