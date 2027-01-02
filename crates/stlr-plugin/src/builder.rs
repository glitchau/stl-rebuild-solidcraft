//! The one builder (DESIGN.md §4.6): makes the features of a Program (`stlr_core::program`) in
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
use stlr_core::profile::{self, Loop, Seg};
use stlr_core::program::{self, Axis, Curve, EdgeRef, ExtentDirection, Feature, Hole, Op, Operation, Parameter, Pattern, Plane, Program, Size, Unit};

use crate::dimensions::Points;
use crate::features::{Sketch, add_feature_checked, classified, classify, material_profiles, material_profiles_checked, on_body, onto_surface, param_name, step, unique_curves};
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
    /// The STL's body in the design, whose sections a section sketch fits.
    pub reference: String,
    /// The features are all of one Program (the designer pipeline): holes take their Program
    /// names, and a parameter several features use is added once. The old routes rename their
    /// own, and use a name again for another size (each side's `hole_1_diameter`).
    pub one_program: bool,
    /// No point of the next sketch may move to make a dimension round. The routes stack many outlines
    /// that touch: 0.01 mm apart, they made the user's 18 DP and perno stond worse. In the designer
    /// tree, only a cut that shares a wall with another (decision 9-p2f.2).
    pub still: bool,
    /// The parameters of the features made: each one's name in the Program, and in SolidCraft.
    pub names: Vec<(String, String)>,
    /// The sizes that sketches measure, as SolidCraft names them, and their values: read-only.
    pub measured: Vec<(String, f64)>,
}

impl Log {
    pub fn new(body_name: &str, tolerance: f64) -> Log {
        Log { program: Program::new(body_name), made: Vec::new(), tolerance, reference: String::new(), one_program: false, still: true, names: Vec::new(), measured: Vec::new() }
    }

    /// How far the next sketch's points may move.
    fn points(&self) -> Points {
        match (self.still, self.one_program) {
            (false, _) => Points::Free,
            (true, true) => Points::Placed,
            (true, false) => Points::Still,
        }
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
    names: usize,
    measured: usize,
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
        let unique = self.unused(&name);
        let mut args = json!({"name": unique, "expression": format!("{value} {}", unit.suffix()).trim_end()});
        if unit == Unit::Count {
            // Without it SolidCraft takes a plain number for a length, and refuses that as a count.
            args["unit"] = json!("");
        }
        step("parameters.add", args)?;
        self.0.push((unique.clone(), value));
        Ok(unique)
    }

    /// `name`, or `name_2`, `name_3`… where a parameter or a measured size has that name.
    fn unused(&self, name: &str) -> String {
        let taken = |n: &str| self.0.iter().chain(&self.1.measured).any(|(t, _)| t == n);
        std::iter::once(name.to_string()).chain((2..).map(|k| format!("{name}_{k}"))).find(|n| !taken(n)).unwrap_or_default()
    }

    /// Take back the parameter just added (its feature could not be made).
    pub fn drop_last(&mut self) -> Result<(), String> {
        if let Some((name, _)) = self.0.pop() {
            step("parameters.change", json!({"delete": name}))?;
        }
        Ok(())
    }

    pub fn mark(&self) -> Mark {
        Mark { parameters: self.0.len(), features: self.1.program.features.len(), declared: self.1.program.parameters.len(), made: self.1.made.len(), names: self.1.names.len(), measured: self.1.measured.len() }
    }

    /// Back to `mark`, once the design itself has gone back (`edit.restore_checkpoint`): the
    /// parameters and features made since are forgotten.
    pub fn restore(&mut self, mark: Mark) {
        self.0.truncate(mark.parameters);
        self.1.program.features.truncate(mark.features);
        self.1.program.parameters.truncate(mark.declared);
        self.1.made.truncate(mark.made);
        self.1.names.truncate(mark.names);
        self.1.measured.truncate(mark.measured);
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
    /// A section sketch of nothing: SolidCraft fitted no curves.
    Empty,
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
    /// The curves its sketch has (0 without one).
    pub curves: usize,
}

/// Make `feature` on `body`, with the parameters it brings (`declared`: added as it uses them,
/// taken out again when it isn't made). A feature not made leaves the design as it was.
pub fn run(params: &mut Params, body: &str, feature: Feature, declared: Vec<Parameter>) -> Result<Outcome, String> {
    run_on(params, &[body.to_string()], feature, declared)
}

/// [`run`] on the bodies so far, when there are several: a join is made on them all, and merges
/// them (the separate rings a turned profile's revolve makes, joined by a bridge).
pub fn run_on(params: &mut Params, targets: &[String], feature: Feature, declared: Vec<Parameter>) -> Result<Outcome, String> {
    let body = targets.first().map(String::as_str).ok_or_else(|| format!("{}: no body to make it on", feature.id))?;
    let mut sizes = Sizes { declared, added: Vec::new(), measured: Vec::new() };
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
            let (id, dof, _, _) = draw(params, &mut sizes, sketch, &name, None, Some((axis, matches!(operation, Operation::New) && angle.is_none())))?;
            let turn = angle.as_ref().map(|a| sizes.get(params, a)).transpose()?;
            if *operation == Operation::New {
                // The first feature: made outright (a body is needed for anything after it).
                let mut args = json!({"sketch": id, "axis": axis_value(axis), "name": name, "operation": "new", "body_name": params.1.program.body_name});
                if let Some(a) = turn {
                    args["angle"] = a;
                }
                if *symmetric {
                    args["direction"] = json!("symmetric");
                }
                let made = step("solid.revolve", args)?;
                Outcome::Made(Done { features: vec![made["name"].clone()], on_face: false, dof, bodies: created(&made), removed: Vec::new(), curves: 0 })
            } else {
                // Tried, as an extrude is: one that SolidCraft refuses is left out (decision 9-p16h.2).
                let op = match operation {
                    Operation::Join => "join",
                    Operation::Cut => "cut",
                    Operation::Intersect => "intersect",
                    Operation::Trim | Operation::New => return Err(format!("{}: a revolve doesn't trim", feature.id)),
                };
                let line = match axis_value(axis) {
                    Value::String(world) => json!({"type": "world", "axis": world}),
                    mut line => {
                        line["type"] = json!("line");
                        line
                    }
                };
                let mut def = json!({"type": "revolve", "name": name, "sketch": id, "axis": line, "operation": op, "targets": [body], "profiles": {"type": "all"},
                    "convention": "sketch_normal", "join_profile_arcs": true, "join_profile_curves": true});
                def["angle"] = turn.map_or(json!("360 deg"), extent_text);
                if *symmetric {
                    def["symmetric"] = json!(true);
                }
                match add_feature_checked(def)? {
                    Ok(_) => Outcome::Made(Done { features: vec![json!(name)], on_face: false, dof, bodies: Vec::new(), removed: Vec::new(), curves: 0 }),
                    Err(why) => {
                        step("timeline.delete", json!({"feature": id}))?;
                        Outcome::Refused(why)
                    }
                }
            }
        }
        Op::Loft(l) => {
            // Each section drawn on its plane, then the loft through them in order. Made outright,
            // as a revolve is (decision 9-p7a.2).
            let (mut sections, mut dof) = (Vec::new(), 0);
            for (k, sk) in l.sections.iter().enumerate() {
                let (id, d, _, _) = draw(params, &mut sizes, sk, &format!("{name} {}", k + 1), None, None)?;
                sections.push(json!({"sketch": id}));
                dof += d;
            }
            let mut args = json!({"sections": sections, "name": name});
            args["operation"] = json!(match l.operation {
                Operation::New => {
                    args["body_name"] = json!(params.1.program.body_name);
                    "new"
                }
                Operation::Join => "join",
                Operation::Cut => "cut",
                Operation::Intersect => "intersect",
                Operation::Trim => return Err(format!("{}: a loft doesn't trim", feature.id)),
            });
            if l.operation != Operation::New {
                args["targets"] = json!(targets);
            }
            let made = step("solid.loft", args)?;
            Outcome::Made(Done { features: vec![made["name"].clone()], on_face: false, dof, bodies: created(&made), removed: Vec::new(), curves: 0 })
        }
        Op::Sweep(sw) => sweep(params, body, &feature, sw, &mut sizes)?,
        Op::Pattern(c) => {
            let mut copied = Vec::new();
            for of in &c.features {
                match params.1.made.iter().find(|m| m.id == *of).and_then(|m| m.features.first()) {
                    Some(f) => copied.push(f.clone()),
                    None => return Err(format!("{}: it copies {of:?}, which was not made", feature.id)),
                }
            }
            match &c.pattern {
                Pattern::Circular { axis, count, counted, angle } => {
                    let count = copies(params, &mut sizes, *count, counted.as_ref())?;
                    let angle = angle.as_ref().map(|a| sizes.get(params, a)).transpose()?;
                    match circular_trial(copied, axis, &count, angle, &name)? {
                        Ok(()) => Outcome::Made(Done { features: vec![json!(name)], on_face: false, dof: 0, bodies: Vec::new(), removed: Vec::new(), curves: 0 }),
                        Err(why) => Outcome::Refused(format!("SolidCraft refused the pattern ({why})")),
                    }
                }
                Pattern::Grid { dir1, count1, spacing1, dir2, count2, spacing2, counted, centred, skip } => {
                    let mut args = json!({"features": copied, "dir1": round3(*dir1), "count1": copies(params, &mut sizes, *count1, counted[0].as_ref())?, "spacing1": sizes.get(params, spacing1)?, "name": name});
                    if let (Some(d2), Some(c2), Some(s2)) = (dir2, count2, spacing2) {
                        args["dir2"] = json!(round3(*d2));
                        args["count2"] = json!(copies(params, &mut sizes, *c2, counted[1].as_ref())?);
                        args["spacing2"] = sizes.get(params, s2)?;
                    }
                    left_out(&mut args, *centred, skip);
                    let made = step("solid.pattern.rectangular", args)?;
                    Outcome::Made(Done { features: vec![made["name"].clone()], on_face: false, dof: 0, bodies: Vec::new(), removed: Vec::new(), curves: 0 })
                }
            }
        }
        Op::Shell(sh) => {
            // Tried on the timeline (a refused command would end the run) and kept there. Its face
            // picks follow the faces when the sizes change from SolidCraft 0.59.1 (#28744); before
            // that the flex test of a shelled part fails, and its golden waits (decision 221).
            let faces: Vec<V3> = sh.faces.iter().map(|p| round3(*p)).collect();
            let thickness = sizes.get(params, &sh.thickness)?;
            let def = json!({"type": "shell", "name": name, "body": body, "faces": faces, "thickness": thickness});
            tried(def, &name)?
        }
        Op::Draft(d) => {
            let (x, y) = geom::frame(d.normal);
            let def = json!({"type": "draft", "name": name, "body": body, "faces": d.faces.iter().map(|p| round3(*p)).collect::<Vec<_>>(), "angle": sizes.get(params, &d.angle)?,
                             "neutral": {"type": "custom", "plane": {"origin": round3(d.origin), "x_dir": x, "y_dir": y}}, "pull": d.normal});
            tried(def, &name)?
        }
        Op::Thread(program::Threaded { groove: Some(g), .. }) => coil(params, body, &feature, g, &mut sizes)?,
        Op::Thread(t) => {
            // A modelled thread on the face's cylinder, from its end at `from`; SolidCraft sets
            // the face to the thread's size first (decision 9-p5b.1).
            let mut def = json!({"type": "thread", "name": name, "face": round3(t.face), "target_bodies": [body], "designation": t.size, "modeled": true, "from": round3(t.from),
                                 "extent": "length", "length": format!("{}", (t.length * 1000.0).round() / 1000.0)});
            // Without its series SolidCraft takes any size for ISO metric coarse, and refuses others.
            if let Some(series) = series(&t.size) {
                def["series"] = json!(series);
            }
            // A thread added to the timeline starts at the fixed angle unless it is told otherwise.
            if t.start.is_some_and(|s| s.on_face) {
                def["start_on_face"] = json!(true);
            }
            if t.left {
                def["hand"] = json!("left");
            }
            if let Some(clearance) = &t.clearance {
                def["clearance"] = json!(sizes.get(params, clearance)?);
            }
            tried(def, &name)?
        }
        Op::Knurl(n) => knurl(params, body, &name, n, &mut sizes)?,
        Op::Coil(c) => wound(params, body, &name, c, &mut sizes)?,
        Op::Mirror(m) => {
            let mut copied = Vec::new();
            for of in &m.features {
                match params.1.made.iter().find(|x| x.id == *of).and_then(|x| x.features.first()) {
                    Some(f) => copied.push(f.clone()),
                    None => return Err(format!("{}: it mirrors {of:?}, which was not made", feature.id)),
                }
            }
            let (origin, x, y) = frame(params, &sizes, &m.plane)?;
            let plane = match &m.plane {
                Plane::World { world, .. } if origin == [0.0; 3] => json!(world),
                _ => json!({"origin": round3(origin), "normal": geom::cross(x, y)}),
            };
            let made = step("solid.mirror", json!({"features": copied, "plane": plane, "name": name}))?;
            Outcome::Made(Done { features: vec![made["name"].clone()], on_face: false, dof: 0, bodies: Vec::new(), removed: Vec::new(), curves: 0 })
        }
    };
    let Outcome::Made(done) = &outcome else {
        for _ in &sizes.added {
            params.drop_last()?;
        }
        return Ok(outcome);
    };
    record(params, feature, &sizes, done.features.clone(), Vec::new());
    Ok(outcome)
}

/// The series of SolidCraft's thread catalogue that the size `designation` belongs to, or `None` for
/// a metric one, whose name says enough.
fn series(designation: &str) -> Option<&'static str> {
    [("Custom ", "custom"), ("G", "bspp_g"), ("Tr", "trapezoidal"), ("R ", "bspt_r"), ("Rc ", "bspt_r")].iter().find(|s| designation.starts_with(s.0)).or_else(|| [(" UNC", "unc"), (" UNF", "unf"), (" NPT", "npt")].iter().find(|s| designation.ends_with(s.0))).map(|s| s.1)
}

/// Log `feature` as made: in the Program with its parameters as SolidCraft named them (and an
/// id of its own), and which SolidCraft features (`made`) and parameters (its own, and `extra`
/// the builder added for it) came from it.
fn record(params: &mut Params, mut feature: Feature, sizes: &Sizes, made: Vec<Value>, extra: Vec<String>) {
    params.1.names.extend(sizes.added.iter().chain(&sizes.measured).cloned());
    let names = if params.1.one_program { &params.1.names } else { &sizes.added };
    for size in feature.sizes_mut() {
        if let Size::Expr(e) = size {
            for (from, to) in names.iter().filter(|(f, t)| f != t) {
                *e = program::rename(e, from, to);
            }
        }
    }
    let log = &mut params.1;
    for (from, to) in sizes.added.iter().chain(&sizes.measured) {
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
    log.made.push(Made { id, features: made, parameters: sizes.added.iter().map(|(_, t)| t.clone()).chain(extra).collect() });
}

/// Draws `sk` for a feature tried parked (decision 89): on its plane moved along `along` by the
/// parameter `offset` (far along the side, where the feature meets nothing). Its loose curves
/// are drawn one by one. The sketch, its degrees of freedom and its closed profiles.
pub fn sketch_parked(params: &Params, sk: &program::Sketch, feature: &str, offset: &str, along: V3) -> Result<(Value, i64, u64), String> {
    let sizes = Sizes { declared: Vec::new(), added: Vec::new(), measured: Vec::new() };
    let (origin, x, y) = frame(params, &sizes, &sk.plane)?;
    let o = round3(origin);
    let moved: Vec<String> = (0..3).map(|i| format!("({}) + ({}) * {offset}", o[i], along[i])).collect();
    let place = |q: [f64; 2]| geom::add(origin, geom::add(geom::scale(x, q[0]), geom::scale(y, q[1])));
    let name = sk.name.clone().unwrap_or_else(|| format!("{feature} sketch"));
    let sketch = Sketch::open(json!({"origin": moved, "x_dir": x, "y_dir": y}), &name)?;
    for c in &sk.loops {
        sketch.draw_mapped(&to_loop(c), &place)?;
    }
    for c in &sk.curves {
        sketch.draw_mapped(&to_loop(std::slice::from_ref(c)), &place)?;
    }
    // It meets faces that are there already: 0.01 mm off them, SolidCraft refuses the feature.
    sketch.finish_counted(params.1.tolerance, Points::Still)
}

/// Makes `feature`, a symmetric join or cut whose sketch was drawn parked ([`sketch_parked`]),
/// with the regions `picked` (each by its outer curves; the feature's sketch names them by
/// point). The sketch is moved into place (`offset` at 0) and the feature tried on the timeline;
/// it is kept only if SolidCraft takes it, it leaves as many bodies as before (a cut leaving a
/// piece of its own, decision 152) and it changes the volume. Otherwise the feature, its sketch
/// and `offset` are taken out again, and the reason given for a note.
pub fn extrude_parked(params: &mut Params, body: &str, feature: Feature, sketch: &Value, picked: Vec<Value>, offset: &str) -> Result<Outcome, String> {
    let name = feature.name.clone().unwrap_or_else(|| feature.id.clone());
    let Op::Extrude { extent, operation, .. } = &feature.op else { return Err(format!("{}: only an extrude is tried parked", feature.id)) };
    let mut sizes = Sizes { declared: Vec::new(), added: Vec::new(), measured: Vec::new() };
    let distance = extent.distance.as_ref().map(|d| sizes.get(params, d)).transpose()?.unwrap_or(json!(0));
    let op = match operation {
        Operation::Join => "join",
        Operation::Cut => "cut",
        _ => return Err(format!("{}: only a join or a cut is tried parked", feature.id)),
    };
    let def = json!({
        "type": "extrude", "name": name, "sketch": sketch, "operation": op, "targets": [body],
        "extent": {"convention": "total_distance", "direction": "symmetric", "distance": extent_text(distance)},
        "profiles": {"type": "curves", "loops": picked},
    });
    let give_up = |feature: Option<&Value>| -> Result<(), String> {
        if let Some(f) = feature {
            step("timeline.delete", json!({"feature": f}))?;
        }
        step("timeline.delete", json!({"feature": sketch}))?;
        step("parameters.delete", json!({"name": offset}))?;
        Ok(())
    };
    // The part before, to judge the change by. The sketch is moved into place first (a sketch
    // alone can't be refused), then the feature is tried on the timeline, SolidCraft's safe trial
    // (decision 221: no longer rebuilt parked in a copy, #25682's workaround).
    let pre = step("inspect.measure", json!({}))?;
    step("parameters.change", json!({"name": offset, "expression": "0"}))?;
    let added = match add_feature_checked(def)? {
        Ok(added) => added,
        Err(why) => {
            give_up(None)?;
            return Ok(Outcome::Refused(format!("{name} was tried and left out: SolidCraft refused it ({why})")));
        }
    };
    let after_measure = step("inspect.measure", json!({}))?;
    let before = pre["total"]["volume_mm3"].as_f64().unwrap_or(f64::NAN);
    let after = after_measure["total"]["volume_mm3"].as_f64().unwrap_or(f64::NAN);
    // And it changes the part (a cut that removes nothing, a join that adds nothing, is no use),
    // leaving as many bodies as before (a cut leaving a piece of its own, decision 152).
    let changes = (after - before).abs() > 1e-6 * before.abs().max(1.0);
    if after_measure["body_count"] != pre["body_count"] || !changes {
        let why = if after_measure["body_count"] != pre["body_count"] {
            format!("it would leave {} bodies where there are {}", after_measure["body_count"], pre["body_count"])
        } else {
            "it changes nothing".to_string()
        };
        give_up(Some(&added["feature"]))?;
        return Ok(Outcome::Refused(format!("{name} was tried and left out: {why}")));
    }
    record(params, feature, &sizes, vec![json!(name)], vec![offset.to_string()]);
    Ok(Outcome::Made(Done { features: vec![json!(name)], on_face: false, dof: 0, bodies: Vec::new(), removed: Vec::new(), curves: 0 }))
}

/// An extent's distance as `timeline.add` takes it: an expression, so a plain number is sent
/// as its text (as the routes always sent it; a number is refused).
fn extent_text(v: Value) -> Value {
    match v.as_f64() {
        Some(f) => json!(format!("{f}")),
        None => v,
    }
}

/// A feature's sizes as SolidCraft takes them, adding its parameters as they are first used.
struct Sizes {
    declared: Vec<Parameter>,
    /// Each parameter added: its name in the Program, and in SolidCraft.
    added: Vec<(String, String)>,
    /// Each size its sketch measures, the same.
    measured: Vec<(String, String)>,
}

impl Sizes {
    fn get(&mut self, params: &mut Params, size: &Size) -> Result<Value, String> {
        let e = match size {
            Size::Number(v) => return Ok(json!(v)),
            Size::Expr(e) => e,
        };
        let mut out = e.clone();
        for w in program::words(e) {
            // Added by this feature, or by an earlier one of the same Program.
            let earlier = if params.1.one_program { &params.1.names[..] } else { &[] };
            let to = match self.added.iter().chain(earlier).find(|(f, _)| f == w) {
                Some((_, t)) => t.clone(),
                None => match self.declared.iter().find(|p| p.name == w) {
                    // Nothing measures it here (the base was made another way): its number.
                    Some(p) if p.role == program::MEASURED => format!("{}", p.value),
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

    /// A size's value without adding anything: a number, or an expression of its own parameters
    /// and those added before.
    fn value(&self, params: &Params, size: &Size) -> Option<f64> {
        match size {
            Size::Number(v) => Some(*v),
            Size::Expr(e) => {
                // Its own go in last: they stand before one of that name added earlier.
                let known = params.0.iter().chain(&params.1.measured).map(|(n, v)| (n.as_str(), *v)).chain(self.declared.iter().map(|p| (p.name.as_str(), p.value)));
                stlr_core::evaluate::expression(e, &known.collect()).ok()
            }
        }
    }
}

/// A circular pattern tried on the timeline (SolidCraft's safe trial): a pattern its kernel check
/// refuses (golden sensor-lid's, B-spline cusps) comes back as a reason instead of ending the run
/// (#25682; decision 222). `Err` holds the reason, and nothing is left on the timeline.
fn circular_trial(features: Vec<Value>, axis: &Axis, count: &str, angle: Option<Value>, name: &str) -> Result<Result<(), String>, String> {
    let angle = match angle {
        None => json!("360 deg"),
        Some(Value::Number(n)) => json!(format!("{n} deg")),
        Some(other) => other,
    };
    let def = json!({"type": "pattern", "name": name, "features": features,
                     "pattern": {"type": "circular", "axis": axis.dir, "origin": round3(axis.origin), "count": count, "angle": angle}});
    Ok(add_feature_checked(def)?.map(|_| ()))
}

/// How many copies a pattern has, as SolidCraft takes it: the size that says so, or the number.
fn copies(params: &mut Params, sizes: &mut Sizes, count: u32, counted: Option<&Size>) -> Result<String, String> {
    Ok(match counted.map(|c| sizes.get(params, c)).transpose()? {
        Some(Value::String(e)) => e,
        _ => count.to_string(),
    })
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

/// Draws `sk` (on its face when `on` is given, else its plane), with its named dimensions: the
/// sketch, its degrees of freedom, its closed profiles, and whether the sketch's normal is the
/// plane's (a face's sketch can face the other way).
/// `axis`: a revolve's, whose sketch holds the lines drawn on it there (decision 237), and whether
/// it is the base, whose foot is held too.
fn draw(params: &mut Params, sizes: &mut Sizes, sk: &program::Sketch, feature: &str, on: Option<Value>, axis: Option<(&Axis, bool)>) -> Result<(Value, i64, u64, bool), String> {
    let (origin, x, y) = frame(params, sizes, &sk.plane)?;
    // The plane's points in the world, added as the prism's frame adds them (the same numbers).
    let place = |q: [f64; 2]| geom::add(origin, geom::add(geom::scale(x, q[0]), geom::scale(y, q[1])));
    let name = sk.name.clone().unwrap_or_else(|| format!("{feature} sketch"));
    let at = match on {
        Some(face) => face,
        None => following(params, sizes, &sk.plane, plane_value(&sk.plane, origin, x, y))?,
    };
    let sketch = Sketch::open(at, &name)?;
    let same_way = geom::dot(sketch.normal(), geom::cross(x, y)) >= 0.0;
    let before = if sk.group { crate::group::curves()? } else { Vec::new() };
    if let Some(e) = &sk.ellipse {
        draw_ellipse(params, sizes, e, &|q| sketch.at(place(q)))?;
    } else {
        for (k, c) in sk.loops.iter().enumerate() {
            draw_loop(c, sk.free.iter().filter(|f| f.of == k), &sketch, &place, 0.5 * params.1.tolerance)?;
        }
    }
    // Loose curves one by one, as they are.
    for c in &sk.curves {
        sketch.draw_mapped(&to_loop(std::slice::from_ref(c)), &place)?;
    }
    if sk.group {
        let (id, dof, profiles) = sketch.finish_grouped(&before, feature)?;
        return Ok((id, dof, profiles, same_way));
    }
    if !sk.dimensions.is_empty() || !sk.constraints.is_empty() {
        dimension(params, sizes, sk, &sketch, &place)?;
    }
    if let Some((axis, stands)) = axis {
        hold_on_axis(&sketch, axis)?;
        if stands {
            hold_foot(&sketch, axis)?;
        }
    }
    let (id, dof, profiles) = sketch.finish_counted(params.1.tolerance, params.1.points())?;
    Ok((id, dof, profiles, same_way))
}

/// The loop `lp`, its `free` curves each as one spline within `off` of their arcs.
fn draw_loop<'a>(lp: &[Curve], free: impl Iterator<Item = &'a program::FreeCurve>, sketch: &Sketch, place: &dyn Fn([f64; 2]) -> V3, off: f64) -> Result<(), String> {
    let n = lp.len();
    let mut free: Vec<_> = free.collect();
    free.sort_by_key(|f| f.first);
    let Some(from) = free.first().map(|f| f.first) else { return sketch.draw_mapped(&to_loop(lp), place) };
    let round = |i: usize, count: usize| -> Vec<Curve> { (i..i + count).map(|k| lp[k % n].clone()).collect() };
    for (k, f) in free.iter().enumerate() {
        let mut points = stlr_core::free_curve::points(&round(f.first, f.count));
        let closed = f.count == n;
        if closed {
            points.pop();
        }
        let points: Vec<_> = points.into_iter().map(|q| sketch.at(place(q))).collect();
        step("sketch.spline.fit_tolerance", json!({"points": points, "tolerance": off, "periodic": closed}))?;
        let i = f.first + f.count;
        let next = free.get(k + 1).map_or(from + n, |g| g.first);
        if next > i {
            sketch.draw_mapped(&to_loop(&round(i, next - i)), place)?;
        }
    }
    Ok(())
}

/// A Program's ellipse as many short lines, as [`regions`] reads the drawn one.
fn ellipse_loop(params: &Params, sizes: &Sizes, e: &program::Ellipse) -> Result<Loop, String> {
    let [a, b] = [&e.length, &e.width].map(|s| sizes.value(params, s).map(|v| 0.5 * v));
    let (a, b) = a.zip(b).ok_or("an ellipse's size has no value")?;
    let (s, c) = e.angle.to_radians().sin_cos();
    let ps = stlr_core::ellipse::points(e.center, [a * c, a * s], b);
    Ok(Loop { segs: (0..ps.len()).map(|k| Seg::Line { a: ps[k], b: ps[(k + 1) % ps.len()] }).collect() })
}

/// An ellipse with its axes, its length and width held by their parameters: auto-constrain places and
/// turns it by the long axis.
fn draw_ellipse(params: &mut Params, sizes: &mut Sizes, e: &program::Ellipse, at: &dyn Fn([f64; 2]) -> [f64; 2]) -> Result<(), String> {
    let half = 0.5 * sizes.value(params, &e.length).ok_or("an ellipse's length has no value")?;
    let (s, c) = e.angle.to_radians().sin_cos();
    let (length, width) = (sizes.get(params, &e.length)?, sizes.get(params, &e.width)?);
    let minor = width.as_str().map_or_else(|| json!(0.5 * width.as_f64().unwrap_or(0.0)), |w| json!(format!("({w}) / 2")));
    let made = step("sketch.ellipse", json!({"center": at(e.center), "major": at([e.center[0] + half * c, e.center[1] + half * s]), "minor_radius": minor, "axes": true}))?;
    let axis = made["created"]["curves"][1].clone();
    step("sketch.dimension", json!({"entities": [axis], "type": "length", "value": length, "if_redundant": "driven", "scale_sketch": false}))?;
    Ok(())
}

/// A turned base's sketch: the end the part stands on, a line across the axis through the sketch's
/// origin, is held there (decision 131-p4f.1). What is drawn beside it stands on the same plane.
/// Auto-constrain held the profile by another corner, so a size that moved that end along the axis
/// left the ribs under it in the air. An end elsewhere, or a shoulder at the origin, is left alone.
fn hold_foot(sketch: &Sketch, axis: &Axis) -> Result<(), String> {
    let o = sketch.at(axis.origin);
    let e = sketch.at(geom::add(axis.origin, axis.dir));
    let Some((k, name)) = [(1, "x"), (0, "y")].into_iter().find(|&(k, _)| (e[k] - o[k]).abs() > 1.0 - 1e-6) else { return Ok(()) };
    let inspected = step("sketch.inspect", json!({}))?;
    for point in foot(&inspected["curves"], k) {
        step("sketch.constraint.coincident", json!({"a": point, "b": name, "if_redundant": "skip"}))?;
    }
    Ok(())
}

/// The ends of the drawn lines across the axis at 0 along it (the sketch's coordinate `k`), when
/// that is an end of the whole profile.
fn foot(curves: &Value, k: usize) -> Vec<String> {
    const ON: f64 = 1e-4;
    // The profile's own lines: an angle's dimension draws the axis itself too, 100 mm to both sides.
    let drawn = curves.as_array().into_iter().flatten().filter(|c| c["construction"].as_bool() != Some(true));
    let lines = drawn.filter_map(|c| {
        let place = |v: &Value| v[k].as_f64();
        Some((place(&c["start_at"])?, place(&c["end_at"])?, c))
    });
    let lines: Vec<_> = lines.collect();
    let is_end = lines.iter().all(|l| l.0.min(l.1) >= -ON) || lines.iter().all(|l| l.0.max(l.1) <= ON);
    let at_foot = lines.iter().filter(|l| is_end && l.2["type"].as_str() == Some("line") && l.0.abs() <= ON && l.1.abs() <= ON);
    at_foot.flat_map(|l| [&l.2["start"], &l.2["end"]]).filter_map(|p| p.as_str().map(str::to_string)).collect()
}

/// A revolve's sketch: each line drawn on the revolve's axis is held on it, when the axis is one
/// of the sketch's own (decision 237). Auto-constrain placed such a line by the lengths of the
/// lines that meet it, so a size that moved them moved it off the axis, and SolidCraft refused
/// the revolve: "the profile crosses the revolve axis". An arc's centre on the axis is held on it
/// too (decision 9-p4c.1): a dome stays a sphere when the knob's diameter changes.
fn hold_on_axis(sketch: &Sketch, axis: &Axis) -> Result<(), String> {
    let o = sketch.at(axis.origin);
    let e = sketch.at(geom::add(axis.origin, axis.dir));
    let d = [e[0] - o[0], e[1] - o[1]];
    // Within 0.0001 mm: a slanted axis's plane is drawn through rounded directions, which put
    // points 100 mm along it a few hundred-thousandths off (the hub's second branch: 0.000016).
    const ON: f64 = 1e-4;
    let on = |k: usize| o[1 - k].abs() <= ON && d[1 - k].abs() <= 1e-6 && d[k].abs() > 0.5;
    // Along the sketch's y the line has x = 0 (the "y" axis), along its x it has y = 0.
    let Some((k, name)) = [(1, "y"), (0, "x")].into_iter().find(|&(k, _)| on(k)) else { return Ok(()) };
    let inspected = step("sketch.inspect", json!({}))?;
    let p2 = |v: &Value| -> Option<[f64; 2]> { Some([v[0].as_f64()?, v[1].as_f64()?]) };
    for c in inspected["curves"].as_array().into_iter().flatten() {
        if c["type"].as_str() == Some("arc")
            && let (Some(m), Some(point)) = (p2(&c["center_at"]), c["center"].as_str())
            && m[1 - k].abs() <= ON
        {
            step("sketch.constraint.coincident", json!({"a": point, "b": name, "if_redundant": "skip"}))?;
        }
        if c["type"].as_str() != Some("line") {
            continue;
        }
        let (Some(a), Some(b)) = (p2(&c["start_at"]), p2(&c["end_at"])) else { continue };
        if a[1 - k].abs() > ON || b[1 - k].abs() > ON {
            continue;
        }
        for end in [&c["start"], &c["end"]] {
            let Some(point) = end.as_str() else { continue };
            step("sketch.constraint.coincident", json!({"a": point, "b": name, "if_redundant": "skip"}))?;
        }
    }
    Ok(())
}

/// The sketch's named dimensions (M1a, decision 175): each Program curve found among the drawn
/// ones by its geometry and dimensioned by its parameter, before auto-constrain does the rest. A
/// dimension the sketch already fixes is placed as a driven one (a refused command would end the
/// run).
fn dimension(params: &mut Params, sizes: &mut Sizes, sk: &program::Sketch, sketch: &Sketch, place: &dyn Fn([f64; 2]) -> V3) -> Result<(), String> {
    let curves: Vec<&Curve> = sk.loops.iter().flatten().chain(sk.curves.iter()).collect();
    let inspected = step("sketch.inspect", json!({}))?;
    let drawn = inspected["curves"].as_array().cloned().unwrap_or_default();
    let p2 = |v: &Value| -> Option<[f64; 2]> { Some([v[0].as_f64()?, v[1].as_f64()?]) };
    let near = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).abs() <= 1e-5 && (a[1] - b[1]).abs() <= 1e-5;
    let at = |q: [f64; 2]| sketch.at(place(q));
    // The drawn curve that is the Program's `c`: its id.
    let id_of = |c: &Curve| -> Option<String> {
        drawn
            .iter()
            .find(|x| match (c, x["type"].as_str()) {
                (Curve::Line([a, b]), Some("line")) => match (p2(&x["start_at"]), p2(&x["end_at"])) {
                    (Some(s), Some(e)) => (near(s, at(*a)) && near(e, at(*b))) || (near(s, at(*b)) && near(e, at(*a))),
                    _ => false,
                },
                // Concentric circles (a tube's section) share a centre: a circle is found by its
                // radius too.
                (Curve::Circle { center, radius }, Some("circle")) => p2(&x["center_at"]).is_some_and(|q| near(q, at(*center))) && x["radius"].as_f64().is_none_or(|r| (r - radius).abs() <= 1e-4),
                // Concentric arcs share a centre: an arc is also found by its ends.
                (Curve::Arc { center, start, end, .. }, Some("arc")) => {
                    p2(&x["center_at"]).is_some_and(|q| near(q, at(*center)))
                        && match (p2(&x["start_at"]), p2(&x["end_at"])) {
                            (Some(s), Some(e)) => (near(s, at(*start)) && near(e, at(*end))) || (near(s, at(*end)) && near(e, at(*start))),
                            _ => true,
                        }
                }
                _ => false,
            })
            .and_then(|x| x["id"].as_str().map(str::to_string))
    };
    // Whether the drawn sketch's axes are the Program's: on its plane, not moved onto a face's own.
    let same_axes = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]].iter().all(|q| near(at(*q), *q));
    // The drawn point at the Program's `q`: its id.
    let point_of = |q: [f64; 2]| -> Option<String> {
        drawn.iter().flat_map(|x| [("start", "start_at"), ("end", "end_at")].map(|(id, at_)| (x[id].as_str(), p2(&x[at_])))).find(|(_, p)| p.is_some_and(|p| near(p, at(q)))).and_then(|(id, _)| id.map(str::to_string))
    };
    // A regular polygon, before its one size (decision 438-p3.1).
    for c in &sk.constraints {
        let program::Constraint::Regular(sides) = c else { continue };
        let ids: Vec<String> = sides.iter().filter_map(|&i| curves.get(i).and_then(|c| id_of(c))).collect();
        if ids.len() == sides.len() {
            crate::dimensions::hold_polygon(&ids)?;
        }
    }
    // Lines held in line with each other, before the sizes that count on it (decision 9-p4d.1).
    for c in &sk.constraints {
        let program::Constraint::Collinear([a, b]) = c else { continue };
        let (Some(a), Some(b)) = (curves.get(*a).and_then(|c| id_of(c)), curves.get(*b).and_then(|c| id_of(c))) else { continue };
        step("sketch.constraint.collinear", json!({"a": a, "b": b}))?;
    }
    // Curves of one size: a rounded rectangle's corners (decision 436-p2.1).
    for c in &sk.constraints {
        let program::Constraint::Equal([a, b]) = c else { continue };
        let (Some(a), Some(b)) = (curves.get(*a).and_then(|c| id_of(c)), curves.get(*b).and_then(|c| id_of(c))) else { continue };
        step("sketch.constraint.equal", json!({"curves": [a, b]}))?;
    }
    // Smooth joins, and arcs about one middle (decision 442-p5.1).
    let middle_of = |c: &Curve| -> Option<String> {
        let id = id_of(c)?;
        drawn.iter().find(|x| x["id"].as_str() == Some(id.as_str())).and_then(|x| x["center"].as_str().map(str::to_string))
    };
    for c in &sk.constraints {
        let (kind, ids) = match c {
            program::Constraint::Tangent([a, b]) => ("tangent", [a, b].map(|&i| curves.get(i).and_then(|c| id_of(c)))),
            program::Constraint::Concentric([a, b]) => ("coincident", [a, b].map(|&i| curves.get(i).and_then(|c| middle_of(c)))),
            program::Constraint::Radial(c) if same_axes => ("coincident", [Some("origin".to_string()), curves.get(*c).and_then(|c| id_of(c))]),
            program::Constraint::Centered { curve, on } if same_axes => ("coincident", [curves.get(*curve).and_then(|c| middle_of(c)), Some(if *on == program::SketchAxis::XAxis { "x" } else { "y" }.to_string())]),
            _ => continue,
        };
        let [Some(a), Some(b)] = ids else { continue };
        // Arcs drawn about one place share its point already.
        if a == b {
            continue;
        }
        let mut args = json!({"a": a, "b": b});
        if matches!(c, program::Constraint::Radial(_)) {
            args["if_redundant"] = json!("skip");
        }
        step(&format!("sketch.constraint.{kind}"), args)?;
    }
    // Two corners at one place along an axis (decision 131-p4.1).
    for c in &sk.constraints {
        let program::Constraint::Level { ends: [a, b], along } = c else { continue };
        if !same_axes {
            break;
        }
        let (Some(a), Some(b)) = (curves.get(*a).and_then(|c| point_of(c.end())), curves.get(*b).and_then(|c| point_of(c.end()))) else { continue };
        let kind = if *along == program::SketchAxis::YAxis { "horizontal" } else { "vertical" };
        step(&format!("sketch.constraint.{kind}"), json!({"points": [a, b]}))?;
    }
    for d in &sk.dimensions {
        let Some(c) = curves.get(d.curve) else { continue };
        let Some(id) = id_of(c) else { continue };
        // Along one of the sketch's axes (a turned profile's point and slope, decision 9-p4c.1): an
        // angle from it, or the run along it to the curve's end from `to`'s end or the origin.
        if let Some(axis) = d.along {
            if !same_axes {
                continue;
            }
            let line = if axis == program::SketchAxis::XAxis { "x" } else { "y" };
            let (entities, kind) = if d.kind == program::DimensionKind::Angle {
                (vec![id, line.to_string()], "angle")
            } else {
                let from = match d.to {
                    Some(t) => curves.get(t).and_then(|c| point_of(c.end())),
                    None => Some("origin".to_string()),
                };
                let to = if d.kind == program::DimensionKind::Middle { middle_of(c) } else { point_of(c.end()) };
                let (Some(from), Some(to)) = (from, to) else { continue };
                (vec![from, to], if axis == program::SketchAxis::XAxis { "horizontal" } else { "vertical" })
            };
            let value = sizes.get(params, &Size::Expr(d.name.clone()))?;
            step("sketch.dimension", json!({"entities": entities, "type": kind, "value": value, "if_redundant": "driven", "scale_sketch": false}))?;
            continue;
        }
        // A distance between two curves (across a hexagon's flats), or from the sketch's origin
        // (a turned profile's line from the axis through it, decision 9-p4a.1).
        let mut entities = vec![id];
        if let Some(t) = d.to {
            let Some(other) = curves.get(t).and_then(|c| id_of(c)) else { continue };
            entities.push(other);
        } else if d.kind == program::DimensionKind::Distance {
            // Only where the drawn sketch's origin is the Program's.
            if !same_axes {
                continue;
            }
            entities.insert(0, "origin".to_string());
            // A circle's is its middle's.
            if let Curve::Circle { center, .. } = c {
                let Some(middle) = drawn.iter().find(|x| x["id"].as_str() == Some(entities[1].as_str())).and_then(|x| x["center"].as_str()) else { continue };
                entities[1] = middle.to_string();
                debug_assert!(center[0].abs().min(center[1].abs()) < 1e-6);
            }
        }
        let kind = match d.kind {
            program::DimensionKind::Length => "length",
            program::DimensionKind::Radius => "radius",
            program::DimensionKind::Diameter => "diameter",
            program::DimensionKind::Distance | program::DimensionKind::Middle => "distance",
            program::DimensionKind::Angle => "angle",
        };
        let value = sizes.get(params, &Size::Expr(d.name.clone()))?;
        step("sketch.dimension", json!({"entities": entities, "type": kind, "value": value, "if_redundant": "driven", "scale_sketch": false}))?;
    }
    // Where a corner is, measured, for what is made level with it (decision 131-p4l.1).
    for c in &sk.constraints {
        let program::Constraint::Measured { end, along, name } = c else { continue };
        if !same_axes || !params.1.one_program {
            break;
        }
        let Some(value) = sizes.declared.iter().find(|p| p.name == *name).map(|p| p.value) else { continue };
        let Some(point) = curves.get(*end).and_then(|c| point_of(c.end())) else { continue };
        let kind = if *along == program::SketchAxis::XAxis { "horizontal" } else { "vertical" };
        let unique = params.unused(name);
        step("sketch.dimension", json!({"entities": ["origin", point], "type": kind, "driven": true, "name": unique}))?;
        params.1.measured.push((unique.clone(), value));
        sizes.measured.push((name.clone(), unique));
    }
    // Symmetry about the sketch's axes (a base centred on the origin), only where the drawn
    // sketch's axes are the Program's: on its plane, not moved onto a face's own axes.
    for c in &sk.constraints {
        let program::Constraint::Symmetric { curves: [a, b], about } = c else { continue };
        if !same_axes {
            break;
        }
        let (Some(a), Some(b)) = (curves.get(*a).and_then(|c| id_of(c)), curves.get(*b).and_then(|c| id_of(c))) else { continue };
        let line = match about {
            program::SketchAxis::XAxis => "x",
            program::SketchAxis::YAxis => "y",
        };
        // A constraint the sketch can't take is left out: auto-constrain does the rest.
        let _ = step("sketch.constraint.symmetry", json!({"a": a, "b": b, "line": line, "mode": "lines"}));
    }
    Ok(())
}

/// A section sketch: SolidCraft fits the STL's section on the plane into it, unconstrained. The
/// sketch and its curves; `None` (the sketch cancelled) when it fitted nothing.
fn draw_section(params: &Params, sizes: &Sizes, sk: &program::Sketch, feature: &str) -> Result<Option<(Value, usize)>, String> {
    let (origin, x, y) = frame(params, sizes, &sk.plane)?;
    let name = sk.name.clone().unwrap_or_else(|| format!("{feature} sketch"));
    let created = step("sketch.create", json!({"plane": plane_value(&sk.plane, origin, x, y), "name": name}))?;
    let fitted = step("sketch.fit_curves_to_section", json!({"body": params.1.reference}))?;
    let curves = fitted["curves"].as_array().map_or(0, Vec::len);
    if curves == 0 {
        step("sketch.cancel", json!({}))?;
        return Ok(None);
    }
    step("sketch.finish", json!({}))?;
    Ok(Some((created["sketch"].clone(), curves)))
}

/// The material regions of a finished section sketch, as `{"type": "curves", "loops": ...}`
/// picks: each region's outer curves, for the regions at an even depth (a hole's hole is
/// material again). A region is a hole of another when that one lists its outer curves among its
/// holes. Regions whose curves bound more than one region are left out (SolidCraft refuses the
/// pick). `None`: no material region.
fn material_loops(inspected: &Value) -> Option<Value> {
    let key = |v: &Value| -> Vec<String> {
        let mut k: Vec<String> = v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default();
        k.sort();
        k
    };
    let profiles = inspected["profiles"].as_array()?;
    let outer: Vec<Vec<String>> = profiles.iter().map(|p| key(&p["curves"])).collect();
    let parent = |i: usize| -> Option<usize> {
        profiles.iter().position(|q| q["holes"].as_array().is_some_and(|hs| hs.iter().any(|h| key(h) == outer[i])))
    };
    let loops: Vec<Value> = (0..profiles.len())
        .filter(|&i| {
            let (mut depth, mut at) = (0usize, i);
            while let Some(up) = parent(at) {
                depth += 1;
                at = up;
                if depth > profiles.len() {
                    break;
                }
            }
            depth % 2 == 0
        })
        .map(|i| profiles[i]["curves"].clone())
        .filter(|c| unique_curves(inspected, c))
        .collect();
    (!loops.is_empty()).then(|| json!({"type": "curves", "loops": loops}))
}

/// A sketch curve as a segment (SolidCraft's arcs run counter-clockwise from start to end), an
/// ellipse or a spline as short lines, enough to say what lies inside it.
fn segs_of(c: &Value) -> Option<Vec<Seg>> {
    if let Some((ps, round)) = crate::features::points_along(c) {
        let n = if round { ps.len() } else { ps.len() - 1 };
        return Some((0..n).map(|k| Seg::Line { a: ps[k], b: ps[(k + 1) % ps.len()] }).collect());
    }
    let p2 = |v: &Value| -> Option<[f64; 2]> { Some([v[0].as_f64()?, v[1].as_f64()?]) };
    match c["type"].as_str()? {
        "line" => Some(vec![Seg::Line { a: p2(&c["start_at"])?, b: p2(&c["end_at"])? }]),
        "arc" => Some(vec![Seg::Arc { c: p2(&c["center_at"])?, r: c["radius"].as_f64()?, a: p2(&c["start_at"])?, b: p2(&c["end_at"])?, ccw: true }]),
        "circle" => Some(vec![Seg::Circle { c: p2(&c["center_at"])?, r: c["radius"].as_f64()? }]),
        _ => None,
    }
}

/// The stretch of the curve `c` that bounds a region: a `piece` of an inspected profile, which says
/// where it starts and ends and which way it runs along the curve. `None` for a curve that is
/// neither a line, an arc nor a circle.
fn stretch(c: &Value, piece: &Value) -> Option<Seg> {
    let p2 = |v: &Value| -> Option<[f64; 2]> { Some([v[0].as_f64()?, v[1].as_f64()?]) };
    let (a, b) = (p2(&piece["start"])?, p2(&piece["end"])?);
    let along = piece["params"][1].as_f64()? - piece["params"][0].as_f64()?;
    match c["type"].as_str()? {
        "line" => Some(Seg::Line { a, b }),
        "circle" if along.abs() > 1.0 - 1e-9 => Some(Seg::Circle { c: p2(&c["center_at"])?, r: c["radius"].as_f64()? }),
        "arc" | "circle" => Some(Seg::Arc { c: p2(&c["center_at"])?, r: c["radius"].as_f64()?, a, b, ccw: along > 0.0 }),
        _ => None,
    }
}

/// An inspected sketch's regions: each profile's outer curves (as SolidCraft names them), its
/// outer loop and its holes. A loop is made of the stretches of its curves that bound the region:
/// where a curve crosses another, the rest of it bounds a different one. A profile whose curves
/// don't chain into loops is left out.
pub fn regions(inspected: &Value) -> Vec<(Value, Loop, Vec<Loop>)> {
    let by_id: Vec<(&str, Vec<Seg>)> = inspected["curves"].as_array().map(Vec::as_slice).unwrap_or(&[]).iter().filter_map(|c| Some((c["id"].as_str()?, segs_of(c)?))).collect();
    let chained = |ids: &Value| -> Option<Loop> {
        let segs: Vec<Seg> = ids.as_array()?.iter().filter_map(|id| by_id.iter().find(|(k, _)| Some(*k) == id.as_str()).map(|(_, s)| s.clone())).flatten().collect();
        profile::chain(segs, 1e-6)?.into_iter().next()
    };
    let curves = inspected["curves"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    let pieced = |pieces: &Value| -> Option<Loop> {
        let segs: Option<Vec<Seg>> = pieces.as_array()?.iter().map(|q| stretch(curves.iter().find(|c| c["id"] == q["curve"])?, q)).collect();
        profile::chain(segs?, 1e-6)?.into_iter().next()
    };
    inspected["profiles"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or(&[])
        .iter()
        .filter_map(|p| {
            let outer = pieced(&p["outer_pieces"]).or_else(|| chained(&p["curves"]))?;
            let hole = |(i, h): (usize, &Value)| pieced(&p["hole_pieces"][i]).or_else(|| chained(h));
            let holes = p["holes"].as_array().map(|hs| hs.iter().enumerate().filter_map(hole).collect()).unwrap_or_default();
            Some((p["curves"].clone(), outer, holes))
        })
        .collect()
}

/// A point naming each of `picked` (profiles' outer curves) among the inspected sketch's
/// regions, for the Program; `None` when one can't be named.
pub fn region_points(inspected: &Value, picked: &[Value]) -> Option<Vec<[f64; 2]>> {
    let all = regions(inspected);
    picked.iter().map(|c| all.iter().find(|r| r.0 == *c).and_then(|(_, outer, holes)| outer.region_point(holes))).collect()
}

/// The sketch's regions holding `points` (in the world), as `{"type": "curves", "loops": ...}`
/// picks; `None` when a point is in none. The points go into the sketch's own frame: a sketch on a
/// face has the face's origin and axes, not the Program plane's (the user's 18 DP lost five
/// pockets to that). With what was `drawn` (its loops, in the frame of the origin and axes after
/// them), `None` too when a region is only a piece of its loop.
fn regions_at(sketch: &Value, points: &[V3], drawn: Option<(&[Loop], V3, V3, V3)>) -> Result<Option<Value>, String> {
    let inspected = step("sketch.inspect", json!({"sketch": sketch}))?;
    let v3 = |v: &Value| -> Option<V3> { Some([v[0].as_f64()?, v[1].as_f64()?, v[2].as_f64()?]) };
    let pl = &inspected["plane"];
    let (Some(origin), Some(x), Some(y)) = (v3(&pl["origin"]), v3(&pl["x_dir"]), v3(&pl["y_dir"])) else { return Ok(None) };
    let all = regions(&inspected);
    let mut loops = Vec::new();
    for w in points {
        let v = geom::sub(*w, origin);
        let p = &[geom::dot(v, x), geom::dot(v, y)];
        let holding = all.iter().filter(|(_, outer, holes)| outer.contains(*p) && !holes.iter().any(|h| h.contains(*p))).min_by(|a, b| a.1.area().total_cmp(&b.1.area()));
        // How large a spline's region is, its points say only roughly. But a face's edge that cuts a
        // piece off it bounds that piece, and is linked to the face.
        let curve = |id: &Value| inspected["curves"].as_array().into_iter().flatten().find(|c| c["id"] == *id);
        let around = |ids: &Value| -> Vec<Value> { ids.as_array().into_iter().flatten().filter_map(curve).cloned().collect() };
        match holding {
            Some((ids, _, _)) if around(ids).iter().any(|c| c["type"].as_str() == Some("spline")) => {
                if drawn.is_some() && around(ids).iter().any(|c| !c["link"].is_null()) {
                    return Ok(None);
                }
                loops.push(ids.clone());
            }
            Some((_, outer, _)) if drawn.is_some_and(|(d, o, x, y)| is_a_piece(outer, d, [geom::dot(geom::sub(*w, o), x), geom::dot(geom::sub(*w, o), y)])) => return Ok(None),
            Some((curves, _, _)) => loops.push(curves.clone()),
            None => return Ok(None),
        }
    }
    Ok(Some(json!({"type": "curves", "loops": loops})))
}

/// Whether the region with this `outer` loop is only a piece of the loop drawn round `at`: a sketch
/// on a face has the face's edges too, and a hole's edge splits a cut that widens the hole
/// (golden keyed-pulley's bore and keyway, decision 7-p3b.1).
fn is_a_piece(outer: &Loop, drawn: &[Loop], at: [f64; 2]) -> bool {
    drawn.iter().filter(|l| l.contains(at)).map(Loop::area).min_by(f64::total_cmp).is_some_and(|whole| outer.area() < whole * (1.0 - 1e-4))
}

/// A feature definition added as a trial: made, or refused with SolidCraft's reason.
fn tried(def: Value, name: &str) -> Result<Outcome, String> {
    Ok(match add_feature_checked(def)? {
        Ok(_) => Outcome::Made(Done { features: vec![json!(name)], on_face: false, dof: 0, bodies: Vec::new(), removed: Vec::new(), curves: 0 }),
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
        Plane::Moved { origin, x_dir, y_dir, offset } => {
            let off = sizes.value(params, offset).ok_or("a plane's offset has no value")?;
            Ok((geom::add(*origin, geom::scale(geom::cross(*x_dir, *y_dir), off)), *x_dir, *y_dir))
        }
    }
}

/// `value` ([`plane_value`]) with the plane's offset as its expression, when it is one, so the
/// sketch follows the parameter (decisions 9-p2b.1 and 131-p3b.1).
fn following(params: &mut Params, sizes: &mut Sizes, plane: &Plane, mut value: Value) -> Result<Value, String> {
    if let Plane::World { world, offset: offset @ Size::Expr(_) } = plane {
        let (n, x, y) = world.axes();
        let e = sizes.get(params, offset)?;
        value = json!({"origin": n.map(|c| if c == 0.0 { json!(0) } else { e.clone() }), "x_dir": x, "y_dir": y});
    }
    if let Plane::Moved { origin, x_dir, y_dir, offset: offset @ Size::Expr(_) } = plane {
        let e = sizes.get(params, offset)?;
        value["origin"] = json!(moved(*origin, geom::cross(*x_dir, *y_dir), e.as_str().unwrap_or_default()));
    }
    Ok(value)
}

/// `origin` moved by the size `by` along `n`, each coordinate as SolidCraft takes it.
fn moved(origin: V3, n: V3, by: &str) -> [Value; 3] {
    std::array::from_fn(|i| {
        // Twelve places: a part a metre out is still right to a millionth of a mm.
        let c = (n[i] * 1e12).round() / 1e12;
        let from = round3(origin)[i];
        match (c == 0.0, from == 0.0) {
            (true, _) => json!(from),
            (false, true) => json!(format!("({by}) * ({c})")),
            (false, false) => json!(format!("{from} + ({by}) * ({c})")),
        }
    })
}

/// Where a hole starts: on a world plane a size moves, that coordinate is the size, so the hole goes
/// with the face it is drilled in (decision 131-p3.1).
/// The first of a pattern round a circle is placed by that circle's diameter (decision 442-p3.1).
fn position(params: &mut Params, sizes: &mut Sizes, h: &Hole, at: V3) -> Result<Value, String> {
    let plane = h.plane.as_ref();
    let mut p = json!(round3(at));
    if let Some((across @ Size::Expr(_), middle, out)) = h.placed(at)
        && let Some(d) = sizes.get(params, across)?.as_str()
    {
        p = json!(moved(middle, out, &format!("({d}) / 2")));
    }
    if let Some(Plane::World { world, offset: offset @ Size::Expr(_) }) = plane {
        let n = world.axes().0;
        if let Some(i) = (0..3).find(|i| n[*i] != 0.0)
            && sizes.value(params, offset).is_some_and(|v| (v - at[i]).abs() <= 1e-5)
        {
            p[i] = sizes.get(params, offset)?;
        }
    }
    Ok(p)
}

/// Draws a hole of a pair at `at` in the sketch: half of `apart` from `middle`, the way `out`, so the
/// pair moves apart evenly (decision 442-p8.1). It is dimensioned from the sketch's origin, or, level
/// with the origin, placed by an expression, as a distance of nothing has no side. It is not joined
/// to a point it is drawn on (the origin, a round's middle on the face): it is to move.
fn spread(sketch: &Sketch, at: V3, middle: V3, out: V3, apart: &str) -> Result<Value, String> {
    let (p, m, e) = (sketch.at(at), sketch.at(middle), sketch.at(geom::add(middle, out)));
    // In line with neither of the sketch's axes, the pair stays where it was read.
    let along = (0..2).find(|k| (e[*k] - m[*k]).abs() > 1.0 - 1e-6);
    let mut point = json!(p);
    if let Some(k) = along.filter(|k| p[*k].abs() < 1e-6) {
        point[k] = json!(on_axis(m[k], e[k] - m[k], apart));
    }
    let made = step("sketch.point", json!({"point": point, "connect": false}))?;
    if let (Some(k), [drawn]) = (along.filter(|k| p[*k].abs() >= 1e-6), &made["created"]["points"].as_array().cloned().unwrap_or_default()[..]) {
        step("sketch.dimension", json!({"entities": ["origin", drawn], "type": if k == 0 { "distance_x" } else { "distance_y" }, "value": from_origin(m[k], e[k] - m[k], apart), "scale_sketch": false}))?;
    }
    Ok(made)
}

/// The coordinate that lies half of `apart` from `middle`, up or down as `way` says.
fn on_axis(middle: f64, way: f64, apart: &str) -> String {
    // Twelve places, as in [`moved`].
    let m = (middle * 1e12).round() / 1e12;
    format!("{m} {} ({apart}) / 2", if way > 0.0 { '+' } else { '-' })
}

/// How far from the origin a place is that lies half of `apart` from `middle`, up or down as `way` says.
/// SolidCraft takes such a distance without its sign.
fn from_origin(middle: f64, way: f64, apart: &str) -> String {
    // Twelve places, as in [`moved`].
    let m = (middle.abs() * 1e12).round() / 1e12;
    match (m == 0.0, (middle > 0.0) == (way > 0.0)) {
        (true, _) => format!("({apart}) / 2"),
        (false, true) => format!("{m} + ({apart}) / 2"),
        // Between the origin and the middle, or past the origin: the second is told by its size.
        (false, false) => format!("abs({m} - ({apart}) / 2)"),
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
/// it as ambiguous). The face as `sketch.create` takes it, by its body and its place among the
/// body's faces: an earlier design in the same place has a face at the point too (decision
/// 160-p4c.1).
fn face_there(body: &str, p: V3, x: V3, y: V3) -> Option<Value> {
    let e = 0.05;
    let around = [p, geom::add(p, geom::scale(x, e)), geom::add(p, geom::scale(x, -e)), geom::add(p, geom::scale(y, e)), geom::add(p, geom::scale(y, -e))];
    let there = classified(body, &around).ok().filter(|on| on.iter().all(|c| c["class"] == "on"))?;
    // Met from just outside it, along its normal.
    let out: V3 = serde_json::from_value(there[0]["normal"].clone()).ok()?;
    let ray = json!({"origin": geom::add(p, geom::scale(out, 0.01)), "dir": geom::scale(out, -1.0)});
    let reply = step("view.pick", json!({"rays": [ray], "bodies": [body]})).ok()?;
    face_pick(body, p, &reply["hits"][0])
}

/// The face a ray met at `p`, as `sketch.create` takes it; `None` where it met another place.
fn face_pick(body: &str, p: V3, hit: &Value) -> Option<Value> {
    let near = hit["depth"].as_f64().is_some_and(|d| (d - 0.01).abs() < 0.005);
    let index = hit["face"].as_u64().filter(|_| near && hit["body"] == body)?;
    Some(json!({"face": round3(p), "body": body, "index": index}))
}

pub fn to_loop(curves: &[Curve]) -> Loop {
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

/// The name of the sketch that holds a scattered set of holes' points: from the feature's name,
/// which says which body it is of (`Program::of_body`), where the id does not.
fn points_sketch(f: &Feature) -> String {
    format!("{} points", f.name.as_deref().unwrap_or(&f.id))
}

/// A stretch of a sweep's path in a sketch of its own; its curves, in order, go on `ids`.
fn path_sketch(params: &mut Params, sizes: &mut Sizes, part: &program::SweepPath, name: &str, of: &str, ids: &mut Vec<Value>) -> Result<Value, String> {
    let (origin, x, y) = frame(params, sizes, &part.plane)?;
    let place = |q: [f64; 2]| geom::add(origin, geom::add(geom::scale(x, q[0]), geom::scale(y, q[1])));
    let at = following(params, sizes, &part.plane, plane_value(&part.plane, origin, x, y))?;
    let path = Sketch::open(at, name)?;
    path.draw_mapped(&to_loop(&part.curves), &place)?;
    // Each Program curve's ends in the sketch, to find its id among the drawn curves.
    let ends: Vec<([f64; 2], [f64; 2])> = part.curves.iter().map(|c| (path.at(place(c.start())), path.at(place(c.end())))).collect();
    let sketch = if part.dimensions.is_empty() {
        path.finish_counted(params.1.tolerance, Points::Still)?.0
    } else {
        // Its sizes, and the relations that keep it smooth when one changes (decision 439-p6.1).
        let sized = program::Sketch { dimensions: part.dimensions.clone(), ..program::Sketch::new(part.plane.clone(), vec![part.curves.clone()]) };
        dimension(params, sizes, &sized, &path, &place)?;
        path.finish_counted(params.1.tolerance, params.1.points())?.0
    };
    let inspected = step("sketch.inspect", json!({"sketch": sketch}))?;
    let p2 = |v: &Value| -> Option<[f64; 2]> { Some([v[0].as_f64()?, v[1].as_f64()?]) };
    let near = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).abs() <= 1e-5 && (a[1] - b[1]).abs() <= 1e-5;
    for (s, e) in ends {
        let found = inspected["curves"].as_array().into_iter().flatten().find(|c| match (p2(&c["start_at"]), p2(&c["end_at"])) {
            (Some(a), Some(b)) => (near(a, s) && near(b, e)) || (near(a, e) && near(b, s)),
            _ => false,
        });
        match found.and_then(|c| c["id"].as_str()) {
            Some(id) => ids.push(json!({"sketch": sketch, "curve": id})),
            None => return Err(format!("{of}: a curve of the path was not drawn")),
        }
    }
    Ok(sketch)
}

/// A sweep (decision 9-p8a.1): its path drawn in a sketch for each plane it runs in, then its profile,
/// swept along the path's curves in order. Made outright, as a revolve is.
fn sweep(params: &mut Params, body: &str, f: &Feature, sw: &program::Swept, sizes: &mut Sizes) -> Result<Outcome, String> {
    let name = f.name.clone().unwrap_or_else(|| f.id.clone());
    let (mut sketches, mut ids) = (Vec::new(), Vec::new());
    for (k, part) in std::iter::once(&sw.path).chain(&sw.then).enumerate() {
        let id = path_sketch(params, sizes, part, &if k == 0 { format!("{name} path") } else { format!("{name} path {}", k + 1) }, &f.id, &mut ids)?;
        sketches.push(id);
    }
    // The section goes along where a size moves the path.
    let mut section_at = None;
    if let (Plane::World { world, offset: offset @ Size::Expr(_) }, Plane::Frame { origin, x_dir, y_dir }) = (&sw.path.plane, &sw.sketch.plane) {
        let n = world.axes().0;
        let by = sizes.value(params, offset).ok_or_else(|| format!("{}: the path's plane has no value", f.id))?;
        let e = sizes.get(params, offset)?;
        section_at = Some(json!({"origin": moved(geom::sub(*origin, geom::scale(n, by)), n, e.as_str().unwrap_or_default()), "x_dir": x_dir, "y_dir": y_dir}));
    }
    let (id, dof, profiles, _) = draw(params, sizes, &sw.sketch, &name, section_at, None)?;
    if profiles == 0 {
        for id in std::iter::once(&id).chain(sketches.iter().rev()) {
            step("timeline.delete", json!({"feature": id}))?;
        }
        return Ok(Outcome::NoProfile);
    }
    let mut args = json!({"sketch": id, "path_sketch": sketches[0], "path": ids, "name": name});
    match sw.operation {
        Operation::New => args["body_name"] = json!(params.1.program.body_name),
        _ => args["targets"] = json!([body]),
    }
    args["operation"] = json!(match sw.operation {
        Operation::New => "new",
        Operation::Join => "join",
        Operation::Cut => "cut",
        Operation::Intersect => "intersect",
        Operation::Trim => return Err(format!("{}: a sweep doesn't trim", f.id)),
    });
    let made = step("solid.sweep", args)?;
    Ok(Outcome::Made(Done { features: vec![made["name"].clone()], on_face: false, dof, bodies: created(&made), removed: Vec::new(), curves: 0 }))
}

/// A knurl (decision 9-p20.13): one groove drawn from its sizes and patterned round the axis, inside
/// a circle past the part's outside, and what lies between swept along the axis with a twist as one
/// cut for each way the grooves wind. All of it is taken back when a cut is refused.
fn knurl(params: &mut Params, body: &str, name: &str, n: &program::Knurled, sizes: &mut Sizes) -> Result<Outcome, String> {
    let mut size = |s: &Size| -> Result<String, String> {
        Ok(match sizes.get(params, s)? {
            Value::String(e) => format!("({e})"),
            v => format!("({v} mm)"),
        })
    };
    let (length, diameter, depth, lead) = (size(&n.length)?, size(&n.diameter)?, size(&n.depth)?, size(&n.lead)?);
    let (from, dir) = (round3(n.from), geom::unit(n.dir).ok_or_else(|| format!("{name}: no direction"))?);
    // Each corner of the groove, its bottom and the teeth beside it, follows the sizes.
    let half = format!("180 deg / {}", n.teeth);
    let tooth = |sign: &str| json!([format!("{diameter} / 2 * cos({half})"), format!("{sign}{diameter} / 2 * sin({half})")]);
    let draw = |name: String, x: V3, y: V3, normal: V3| step("sketch.create", json!({"plane": {"origin": from, "normal": normal, "x_dir": x, "y_dir": y}, "name": name})).map(|m| m["sketch"].clone());
    let grooves = |name: String, at: V3| -> Result<Value, String> {
        let id = draw(name, at, geom::cross(dir, at), dir)?;
        let drawn = step("sketch.line", json!({"points": [tooth("-"), [format!("{diameter} / 2 - {depth}"), "0"], tooth("")], "infer": false}))?;
        step("sketch.pattern.circular", json!({"entities": drawn["created"]["curves"], "center": "origin", "count": n.teeth}))?;
        step("sketch.circle.center", json!({"center": "origin", "diameter": format!("{diameter} * 1.1")}))?;
        step("sketch.finish", json!({}))?;
        Ok(id)
    };
    let first = grooves(format!("{name} sketch"), n.groove)?;
    let mut sketches = vec![first.clone()];
    let left = match n.left_groove {
        Some(at) => {
            let id = grooves(format!("{name} left sketch"), at)?;
            sketches.push(id.clone());
            id
        }
        None => first.clone(),
    };
    let path = draw(format!("{name} path"), n.groove, dir, geom::cross(n.groove, dir))?;
    let line = step("sketch.line", json!({"points": [[0, 0], ["0", length]], "infer": false}))?["created"]["curves"].clone();
    step("sketch.finish", json!({}))?;
    sketches.push(path.clone());
    let ways: &[(&str, &str, &Value)] = match n.hand {
        program::Hand::Right => &[("", "", &first)],
        program::Hand::Left => &[("", "-", &first)],
        program::Hand::Both => &[("", "", &first), (" left", "-", &left)],
    };
    let mut made: Vec<Value> = Vec::new();
    for (more, sign, sketch) in ways {
        let name = format!("{name}{more}");
        let def = json!({"type": "sweep", "name": name, "operation": "cut", "sketch": sketch, "path_sketch": path, "path": line, "twist": format!("{sign}360 deg * {length} / {lead}"),
                         "profiles": {"type": "drawn_material_filled"}, "targets": [body], "whole_curves": true});
        if let Err(why) = add_feature_checked(def)? {
            for f in made.iter().rev().chain(sketches.iter().rev()) {
                step("timeline.delete", json!({"feature": f}))?;
            }
            return Ok(Outcome::Refused(why));
        }
        made.push(json!(name));
    }
    let dof = sketches.iter().map(|s| step("sketch.inspect", json!({"sketch": s})).map(|r| r["dof"].as_i64().unwrap_or(0))).sum::<Result<i64, _>>()?;
    Ok(Outcome::Made(Done { features: made, on_face: false, dof, bodies: Vec::new(), removed: Vec::new(), curves: 0 }))
}

/// A thread whose groove is not its size's: the groove, wound round the axis as one cut (decision
/// 9-p20.1).
fn coil(params: &mut Params, body: &str, f: &Feature, g: &program::Groove, sizes: &mut Sizes) -> Result<Outcome, String> {
    let Op::Thread(t) = &f.op else { return Err(format!("{}: a groove is a thread's", f.id)) };
    let name = f.name.clone().unwrap_or_else(|| f.id.clone());
    let (origin, _, y) = frame(params, sizes, &g.sketch.plane)?;
    let (id, dof, profiles, _) = draw(params, sizes, &g.sketch, &name, None, None)?;
    if profiles == 0 {
        step("timeline.delete", json!({"feature": id}))?;
        return Ok(Outcome::NoProfile);
    }
    let args = json!({"sketch": id, "base": origin, "axis": y, "turns": g.turns, "pitch": t.pitch, "clockwise": t.left, "operation": "cut", "targets": [body], "name": name});
    let made = step("solid.coil", args)?;
    Ok(Outcome::Made(Done { features: vec![made["name"].clone()], on_face: false, dof, bodies: Vec::new(), removed: Vec::new(), curves: 0 }))
}

/// A section wound round an axis (decision 440-p2.1).
fn wound(params: &mut Params, body: &str, name: &str, c: &program::Coiled, sizes: &mut Sizes) -> Result<Outcome, String> {
    let (base, _, axis) = frame(params, sizes, &c.sketch.plane)?;
    let (id, dof, profiles, _) = draw(params, sizes, &c.sketch, name, None, None)?;
    if profiles == 0 {
        step("timeline.delete", json!({"feature": id}))?;
        return Ok(Outcome::NoProfile);
    }
    let mut def = json!({"sketch": id, "base": base, "axis": axis, "pitch": sizes.get(params, &c.pitch)?, "height": sizes.get(params, &c.height)?, "clockwise": c.left, "name": name});
    match c.operation {
        Operation::New => def["body_name"] = json!(params.1.program.body_name),
        _ => def["targets"] = json!([body]),
    }
    def["operation"] = json!(match c.operation {
        Operation::New => "new",
        Operation::Join => "join",
        Operation::Intersect => "intersect",
        Operation::Cut | Operation::Trim => "cut",
    });
    let made = step("solid.coil", def)?;
    Ok(Outcome::Made(Done { features: vec![made["name"].clone()], on_face: false, dof, bodies: if c.operation == Operation::New { created(&made) } else { Vec::new() }, removed: Vec::new(), curves: 0 }))
}

/// An outline that turns on its way (decision 440-p4.1): SolidCraft's extrude has no twist, so it is
/// swept along a line drawn from the point it turns about.
fn twisted(params: &mut Params, body: &str, name: &str, sk: &program::Sketch, extent: &program::Extent, operation: Operation, sizes: &mut Sizes) -> Result<Outcome, String> {
    let twist = extent.twist.as_ref().ok_or_else(|| format!("{name}: no twist"))?;
    let (o, x, y) = frame(params, sizes, &sk.plane)?;
    let (id, dof, profiles, _) = draw(params, sizes, sk, name, None, None)?;
    if profiles == 0 {
        step("timeline.delete", json!({"feature": id}))?;
        return Ok(Outcome::NoProfile);
    }
    let n = geom::cross(x, y);
    let up = if extent.direction == ExtentDirection::Negative { geom::scale(n, -1.0) } else { n };
    let from = geom::add(o, geom::add(geom::scale(x, twist.about[0]), geom::scale(y, twist.about[1])));
    // It starts where the sketch is, also when a size moves that.
    let origin = match &sk.plane {
        Plane::World { offset: offset @ Size::Expr(_), .. } => {
            let by = sizes.value(params, offset).ok_or_else(|| format!("{name}: the plane has no value"))?;
            json!(moved(geom::sub(from, geom::scale(n, by)), n, sizes.get(params, offset)?.as_str().unwrap_or_default()))
        }
        _ => json!(round3(from)),
    };
    let path = step("sketch.create", json!({"plane": {"origin": origin, "x_dir": x, "y_dir": up}, "name": format!("{name} path")}))?["sketch"].clone();
    let long = extent.distance.as_ref().ok_or_else(|| format!("{name}: a twist needs a distance"))?;
    let long = sizes.get(params, long)?;
    let line = step("sketch.line", json!({"points": [[0, 0], [json!(0), long]], "infer": false}))?["created"]["curves"].clone();
    step("sketch.finish", json!({}))?;
    let angle = match sizes.get(params, &twist.angle)? {
        Value::String(e) => e,
        v => format!("{v} deg"),
    };
    let mut args = json!({"sketch": id, "path_sketch": path, "path": line, "twist": angle, "name": name});
    match operation {
        Operation::New => args["body_name"] = json!(params.1.program.body_name),
        _ => args["targets"] = json!([body]),
    }
    args["operation"] = json!(match operation {
        Operation::New => "new",
        Operation::Join => "join",
        Operation::Cut => "cut",
        Operation::Intersect => "intersect",
        Operation::Trim => return Err(format!("{name}: a twist doesn't trim")),
    });
    let made = step("solid.sweep", args)?;
    Ok(Outcome::Made(Done { features: vec![made["name"].clone()], on_face: false, dof, bodies: created(&made), removed: Vec::new(), curves: 0 }))
}

fn extrude(params: &mut Params, targets: &[String], f: &Feature, sk: &program::Sketch, extent: &program::Extent, operation: Operation, sizes: &mut Sizes) -> Result<Outcome, String> {
    let body = targets[0].as_str();
    // A join on several bodies merges them: made outright, with every region of its sketch.
    let merge = operation == Operation::Join && targets.len() > 1;
    let name = f.name.clone().unwrap_or_else(|| f.id.clone());
    if extent.twist.is_some() {
        return twisted(params, body, &name, sk, extent, operation, sizes);
    }
    let (o, x, y) = frame(params, sizes, &sk.plane)?;
    let points: Vec<V3> = sk.regions.iter().map(|q| geom::add(o, geom::add(geom::scale(x, q[0]), geom::scale(y, q[1])))).collect();
    // Loose curves bound regions of their own: only whole loops say what one region should be.
    let drawn: Vec<Loop> = match &sk.ellipse {
        Some(e) => vec![ellipse_loop(params, sizes, e)?],
        None if sk.curves.is_empty() => sk.loops.iter().map(|l| to_loop(l)).collect(),
        None => Vec::new(),
    };
    let face = sk.face.and_then(|p| face_there(body, p, x, y));
    let mut on_face = face.is_some();
    // The regions to use, when the sketch says (a section's material, or regions by point).
    let mut picked: Option<Value> = None;
    let (mut id, mut dof, mut profiles, curves);
    let mut same_way = true;
    if sk.section {
        let Some((sketch, n)) = draw_section(params, sizes, sk, &name)? else { return Ok(Outcome::Empty) };
        let inspected = step("sketch.inspect", json!({"sketch": sketch}))?;
        picked = material_loops(&inspected);
        (id, dof, profiles, curves) = (sketch, 0, u64::from(picked.is_some()), n);
    } else {
        (id, dof, profiles, same_way) = draw(params, sizes, sk, &name, face, None)?;
        curves = sk.loops.iter().map(Vec::len).sum::<usize>() + sk.curves.len();
        if profiles > 0 && !sk.regions.is_empty() {
            picked = regions_at(&id, &points, if on_face { Some((&drawn, o, x, y)) } else { None })?;
            // The face's outline splits what was drawn: on the plane instead, as for a join below.
            if picked.is_none() && on_face {
                step("timeline.delete", json!({"feature": id}))?;
                on_face = false;
                (id, dof, profiles, same_way) = draw(params, sizes, sk, &name, None, None)?;
                if profiles > 0 {
                    picked = regions_at(&id, &points, None)?;
                }
            }
            profiles = u64::from(picked.is_some());
        }
    }
    let mut chosen = picked.clone().unwrap_or_else(|| json!({"type": "all"}));
    if operation == Operation::Join && !merge && profiles > 0 && picked.is_none() {
        let (sel, complete) = material_profiles_checked(&id)?;
        chosen = sel;
        // The face's outline splits what was drawn (it is not quite the section here: a round
        // runs through the slab, golden enclosure-lid): sketch on the plane instead.
        if !complete && on_face {
            step("timeline.delete", json!({"feature": id}))?;
            on_face = false;
            (id, dof, profiles, same_way) = draw(params, sizes, sk, &name, None, None)?;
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
    // Along the Program plane's normal: flipped where the face's sketch faces the other way.
    let direction = match (extent.direction, same_way) {
        (ExtentDirection::Symmetric, _) => "symmetric",
        (ExtentDirection::Positive, true) | (ExtentDirection::Negative, false) => "positive",
        _ => "negative",
    };
    // The rest of the extent: taper, up to a face, a second side (M1a).
    let mut more = serde_json::Map::new();
    if let Some(t) = &extent.taper {
        more.insert("taper".into(), sizes.get(params, t)?);
    }
    if let Some(p) = extent.to {
        more.insert("to".into(), json!(round3(p)));
    }
    if let Some(d2) = &extent.distance2 {
        more.insert("distance2".into(), sizes.get(params, d2)?);
    }
    if extent.through_all2 {
        more.insert("through_all2".into(), json!(true));
    }
    let up_to = extent.to.is_some();
    if operation == Operation::New {
        // The first feature: made outright (a body is needed for anything after it).
        let mut args = json!({"sketch": id, "name": name, "operation": "new", "body_name": params.1.program.body_name});
        if !up_to {
            args["distance"] = distance.unwrap_or(json!(0));
        }
        if direction != "positive" {
            args["direction"] = json!(direction);
        }
        if extent.distance.is_none() && !up_to {
            args["through_all"] = json!(true);
        }
        for (k, v) in &more {
            args[k] = v.clone();
        }
        let made = step("solid.extrude", args)?;
        return Ok(Outcome::Made(Done { features: vec![made["name"].clone()], on_face, dof, bodies: created(&made), removed: Vec::new(), curves }));
    }
    if merge {
        // As the turned route's bridges always were: a refusal here ends the run.
        let mut args = json!({"sketch": id, "distance": distance.clone().unwrap_or(json!(0)), "direction": direction, "operation": "join", "targets": targets, "name": name});
        if extent.distance.is_none() {
            args["through_all"] = json!(true);
        }
        let made = step("solid.extrude", args)?;
        let removed = made["removed_bodies"].as_array().map(|a| a.iter().filter_map(|b| b.as_str().map(str::to_string)).collect()).unwrap_or_default();
        return Ok(Outcome::Made(Done { features: vec![made["name"].clone()], on_face, dof, bodies: created(&made), removed, curves }));
    }
    let mut ext = json!({"convention": "total_distance", "direction": direction});
    match distance {
        Some(d) => ext["distance"] = extent_text(d),
        None if up_to => {}
        None => {
            ext["distance"] = json!("0");
            ext["through_all"] = json!(true);
        }
    }
    // `timeline.add` takes sizes as text, as it does a distance.
    for (k, v) in more {
        ext[k.as_str()] = match v.as_f64() {
            Some(x) => json!(format!("{x}")),
            None => v,
        };
    }
    let (op, profiles) = match operation {
        Operation::Join => ("join", chosen),
        Operation::Cut => ("cut", picked.unwrap_or_else(|| json!({"type": "all"}))),
        Operation::Intersect => ("intersect", picked.unwrap_or_else(|| json!({"type": "all"}))),
        Operation::Trim | Operation::New => return Err(format!("{}: the builder makes no trims yet", f.id)),
    };
    let def = json!({"type": "extrude", "name": name, "sketch": id, "operation": op, "targets": [body], "extent": ext, "profiles": profiles});
    match add_feature_checked(def)? {
        Ok(_) => Ok(Outcome::Made(Done { features: vec![json!(name)], on_face, dof, bodies: Vec::new(), removed: Vec::new(), curves })),
        Err(why) => {
            step("timeline.delete", json!({"feature": id}))?;
            Ok(Outcome::Refused(why))
        }
    }
}

/// Has a rectangular pattern go out both ways from the original and leave places out.
fn left_out(args: &mut Value, centred: bool, skip: &[u32]) {
    if centred {
        args["alignment"] = json!("center");
        args["alignment2"] = json!("center");
    }
    if !skip.is_empty() {
        args["skip"] = json!(skip);
    }
}

/// Where every hole of `h` starts: its points, and the pattern's copies of them.
fn every_start(params: &Params, sizes: &Sizes, h: &Hole) -> Vec<V3> {
    let mut out = h.at.clone();
    match &h.pattern {
        Some(Pattern::Grid { dir1, count1, spacing1, dir2, count2, spacing2, centred, skip, .. }) => {
            let (Some(s1), s2) = (sizes.value(params, spacing1), spacing2.as_ref().and_then(|s| sizes.value(params, s))) else { return out };
            let (n2, d2, s2) = match (dir2, count2, s2) {
                (Some(d), Some(n), Some(s)) => (*n, *d, s),
                _ => (1, [0.0; 3], 0.0),
            };
            out = h
                .at
                .iter()
                .flat_map(|p| {
                    let places = stlr_core::lattice::places([*count1, n2], *centred).zip(1u32..).filter(|(_, k)| !skip.contains(k));
                    places.map(move |([i, j], _)| geom::add(*p, geom::add(geom::scale(*dir1, s1 * f64::from(i)), geom::scale(d2, s2 * f64::from(j)))))
                })
                .collect();
        }
        Some(Pattern::Circular { axis, count, angle, .. }) => {
            // A full turn shared out, or a spread from the first copy to the last.
            let each = match angle {
                None => std::f64::consts::TAU / *count as f64,
                Some(a) => match sizes.value(params, a) {
                    Some(deg) => deg.to_radians() / (*count as f64 - 1.0).max(1.0),
                    None => return out,
                },
            };
            let k = geom::scale(axis.dir, 1.0 / geom::norm(axis.dir));
            out = h
                .at
                .iter()
                .flat_map(|p| {
                    let v = geom::sub(*p, axis.origin);
                    (0..*count).map(move |i| {
                        let t = each * i as f64;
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

/// How many points of a hole's axis are looked at for the body it is to be drilled into.
const AHEAD: usize = 16;

/// [`AHEAD`] points on the axis of each hole from `starts`, evenly over its `depth`.
fn down_the_axis(starts: &[V3], into: V3, depth: f64) -> Vec<V3> {
    starts.iter().flat_map(|p| (0..AHEAD).map(move |k| geom::add(*p, geom::scale(into, depth * (k as f64 + 0.5) / AHEAD as f64)))).collect()
}

/// Whether there is material on the axis of each hole, given the class of each of its [`AHEAD`] points.
fn every_way_meets(ways: &[String]) -> bool {
    ways.chunks(AHEAD).all(|way| way.iter().any(|c| c == "inside"))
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
    // A single or patterned blind hole can be drilled from a start in the air (below), where the
    // body lies on its axis.
    let depth = h.depth.as_ref().and_then(|d| sizes.value(params, d)).filter(|_| h.counterbore.is_none() && h.countersink.is_none() && (h.pattern.is_some() || h.at.len() == 1));
    let meets = || match depth {
        Some(depth) => classify(body, &down_the_axis(&starts, into, depth)).map(|ways| every_way_meets(&ways)),
        None => Ok(false),
    };
    if inside.iter().all(|c| c == "outside") {
        let r = 1.3 * 0.5 * sizes.value(params, &h.diameter).unwrap_or(0.0);
        let ring: Vec<V3> = behind.iter().flat_map(|p| [geom::scale(x, r), geom::scale(x, -r), geom::scale(y, r), geom::scale(y, -r)].map(|v| geom::add(*p, v))).collect();
        // Air with material round it is the hole itself, unless there is material further down its
        // axis: a narrow hole that goes on from a wider one's drill point starts in such air too.
        if classify(body, &ring)?.iter().all(|c| c == "inside") && !meets()? {
            return Ok(Outcome::Drilled);
        }
    }
    // A start on no face: a mouth on a slope or in another hole's drill point has only air on its
    // axis. SolidCraft drills from there all the same, with the depth measured from the point, where
    // the drill meets the body (decision 9-p22.6).
    let on_face = on_body(body, &starts)?.iter().all(|on| *on) && inside.iter().all(|c| c == "inside");
    if !on_face && !meets()? {
        return Ok(Outcome::NoFace(starts[0]));
    }
    // A counterbore is drilled into material for its whole depth, wider than the hole and, for a
    // blind hole, shallower than it (`solid.hole`'s documented rule; a refused command ends the
    // run). A reading that breaks it is not a counterbore (the end cap's open interior read as one
    // of its 7 mm drain, decision 222): the hole is left out, and its faces become a gap.
    if let Some(cb) = &h.counterbore {
        let dia = sizes.value(params, &h.diameter).unwrap_or(f64::NAN);
        let (cb_dia, cb_depth) = (sizes.value(params, &cb.diameter).unwrap_or(f64::NAN), sizes.value(params, &cb.depth).unwrap_or(f64::NAN));
        let depth = h.depth.as_ref().and_then(|d| sizes.value(params, d));
        // Points down the counterbore and just past its floor, where the narrow hole goes on: a
        // through hole whose counterbore reaches the far side is no counterbore (the end cap's
        // body was 20 mm deep there, and so was its "counterbore").
        let past = (2.0 * params.1.tolerance).max(0.05);
        let along: Vec<V3> = starts
            .iter()
            .flat_map(|p| {
                let n = (cb_depth / 0.25).ceil().clamp(4.0, 200.0) as usize;
                (1..=n).map(move |k| geom::add(*p, geom::scale(into, cb_depth * k as f64 / n as f64 + if k == n { past } else { 0.0 })))
            })
            .collect();
        let solid = cb_depth.is_finite() && classify(body, &along)?.iter().all(|c| c == "inside");
        if !(cb_dia > dia && cb_depth > 0.0 && depth.is_none_or(|d| cb_depth < d) && solid) {
            let why = if !solid { "its counterbore would run out of the material it is drilled into" } else { "its counterbore is not wider and shallower than the hole" };
            return Ok(Outcome::Refused(format!("{why} (counterbore {} mm wide, {} mm deep; hole {} mm)", round_len(cb_dia), round_len(cb_depth), round_len(dia))));
        }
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
        let at = if on_face { onto_surface(body, &[first], into, limit)?[0] } else { first };
        cmd["position"] = position(params, sizes, h, at)?;
        if !on_face {
            cmd["direction"] = json!(into);
            cmd["measure_from"] = json!("position");
        }
        step("solid.hole", cmd)?
    } else {
        // Holes in no pattern: one sketch of points on the face, one Hole feature.
        let (origin, px, py) = plane.unwrap_or((first, x, y));
        let on_plane = h.plane.as_ref().map_or_else(|| json!({"origin": round3(origin), "x_dir": px, "y_dir": py}), |p| plane_value(p, origin, px, py));
        let on = h.face.and_then(|p| face_there(body, p, px, py)).unwrap_or(on_plane);
        let sketch = Sketch::open(on, &points_sketch(f))?;
        let mut ids = Vec::new();
        for p in &h.at {
            let made = match h.placed(*p) {
                Some((apart @ Size::Expr(_), middle, out)) => {
                    let by = sizes.get(params, apart)?;
                    spread(&sketch, *p, middle, out, by.as_str().unwrap_or_default())?
                }
                _ => step("sketch.point", json!({"point": sketch.at(*p)}))?,
            };
            ids.extend(made["created"]["points"].as_array().cloned().unwrap_or_default());
        }
        let (sketch_id, _, _) = sketch.finish_counted(params.1.tolerance, if params.1.one_program { Points::Free } else { Points::Still })?;
        cmd["sketch"] = sketch_id;
        cmd["points"] = json!(ids);
        step("solid.hole", cmd)?
    };
    // Named as the Program names it (`solid.hole` takes no name).
    let label = f.name.clone().unwrap_or_else(|| f.id.clone());
    let made = match made["name"].as_str() {
        Some(old) if old != label && params.1.one_program => {
            step("timeline.rename", json!({"feature": old, "name": label}))?;
            json!({"name": label})
        }
        _ => made,
    };
    let mut features = vec![made["name"].clone()];
    match &h.pattern {
        Some(Pattern::Grid { dir1, count1, spacing1, dir2, count2, spacing2, counted, centred, skip }) => {
            let mut args = json!({"features": [made["name"]], "dir1": round3(*dir1), "count1": copies(params, sizes, *count1, counted[0].as_ref())?, "spacing1": sizes.get(params, spacing1)?});
            if params.1.one_program {
                args["name"] = json!(format!("{label} pattern"));
            }
            if let (Some(d2), Some(c2), Some(s2)) = (dir2, count2, spacing2) {
                args["dir2"] = json!(round3(*d2));
                args["count2"] = json!(copies(params, sizes, *c2, counted[1].as_ref())?);
                args["spacing2"] = sizes.get(params, s2)?;
            }
            left_out(&mut args, *centred, skip);
            features.push(step("solid.pattern.rectangular", args)?["name"].clone());
        }
        Some(Pattern::Circular { axis, count, counted, angle }) => {
            let count = copies(params, sizes, *count, counted.as_ref())?;
            let angle = angle.as_ref().map(|a| sizes.get(params, a)).transpose()?;
            let name = format!("{label} pattern");
            if let Err(why) = circular_trial(vec![made["name"].clone()], axis, &count, angle, &name)? {
                // The hole alone is no use where its copies are refused: its faces become a gap.
                step("timeline.delete", json!({"feature": made["name"]}))?;
                return Ok(Outcome::Refused(format!("SolidCraft refused its pattern ({why})")));
            }
            features.push(json!(name));
        }
        None => {}
    }
    Ok(Outcome::Made(Done { features, on_face: false, dof: 0, bodies: Vec::new(), removed: Vec::new(), curves: 0 }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use stlr_core::program::{Axis, WorldPlane};

    fn holes(at: V3, pattern: Pattern) -> Hole {
        Hole { at: vec![at], direction: Some([0.0, 0.0, -1.0]), diameter: 3.0.into(), depth: None, counterbore: None, countersink: None, tip_angle: None, circle: None, spacing: None, pattern: Some(pattern), plane: None, face: None }
    }

    #[test]
    fn a_pair_moves_apart_from_its_middle() {
        assert_eq!(from_origin(0.0, 1.0, "s"), "(s) / 2");
        assert_eq!(from_origin(5.0, 1.0, "s"), "5 + (s) / 2");
        assert_eq!(from_origin(-5.0, -1.0, "s"), "5 + (s) / 2");
        // The hole on the origin's side, at 5 less half the spacing: on either side of the origin.
        assert_eq!(from_origin(5.0, -1.0, "s"), "abs(5 - (s) / 2)");
        // Level with the origin: a coordinate, with its sign.
        assert_eq!(on_axis(40.0, -1.0, "s"), "40 - (s) / 2");
        assert_eq!(on_axis(-40.0, 1.0, "s"), "-40 + (s) / 2");
    }

    #[test]
    fn two_bodies_hole_points_are_sketched_under_two_names() {
        // Golden bracket-pair: each body has a scattered set of holes called `Holes 2`.
        let scattered = Hole { at: vec![[0.0; 3], [9.0, 0.0, 0.0], [9.0, 4.0, 0.0]], pattern: None, ..holes([0.0; 3], Pattern::Grid { dir1: [1.0, 0.0, 0.0], count1: 1, spacing1: 1.0.into(), dir2: None, count2: None, spacing2: None, counted: [None, None], centred: false, skip: Vec::new() }) };
        let mut tree = Program::new("Part");
        tree.features.push(Feature { id: "Holes 2".into(), name: None, after: Vec::new(), op: Op::Hole(scattered), explains: None, confidence: 1.0 });
        let name = |k: usize| {
            let mut own = tree.clone();
            own.of_body(k);
            points_sketch(&own.features[0])
        };
        assert_eq!((name(1), name(2)), ("Holes 2 (1) points".to_string(), "Holes 2 (2) points".to_string()));
        assert_eq!(points_sketch(&tree.features[0]), "Holes 2 points");
    }

    #[test]
    fn a_face_is_picked_on_its_own_body() {
        // Golden slotted-link built twice: at one point, a face of each design (issue #160).
        let hit = |body: &str, depth: f64| json!({"body": body, "face": 3, "depth": depth});
        let p = [35.8333333, -5.3333333, 6.0];
        assert_eq!(face_pick("Link 2", p, &hit("Link 2", 0.01)), Some(json!({"face": round3(p), "body": "Link 2", "index": 3})));
        assert_eq!(face_pick("Link 2", p, &hit("Link", 0.01)), None);
        assert_eq!(face_pick("Link 2", p, &hit("Link 2", 4.0)), None);
        assert_eq!(face_pick("Link 2", p, &Value::Null), None);
    }

    #[test]
    fn an_extent_goes_to_timeline_add_as_text() {
        // `timeline.add` refuses a number for an extent's distance, which ends the run (a
        // single-body bridge on the user's HYDRO_4; every slab join).
        assert_eq!(extent_text(json!(2.0)), json!("2"));
        assert_eq!(extent_text(json!(29.970387)), json!("29.970387"));
        assert_eq!(extent_text(json!("t / 2")), json!("t / 2"));
    }

    #[test]
    fn every_hole_of_a_pattern_is_checked_where_the_pattern_puts_it() {
        let params = Params::new("Part", 0.01);
        let sizes = Sizes { declared: vec![Parameter { name: "s".into(), value: 10.0, role: String::new(), comment: String::new(), unit: Unit::Mm }], added: Vec::new(), measured: Vec::new() };
        let grid = Pattern::Grid { dir1: [1.0, 0.0, 0.0], count1: 3, spacing1: "s".into(), dir2: Some([0.0, 1.0, 0.0]), count2: Some(2), spacing2: Some(4.0.into()), counted: [None, None], centred: false, skip: Vec::new() };
        let starts = every_start(&params, &sizes, &holes([0.0, 0.0, 5.0], grid));
        assert_eq!(starts.len(), 6);
        assert!(starts.contains(&[20.0, 4.0, 5.0]) && starts.contains(&[0.0, 0.0, 5.0]));
        let round = Pattern::Circular { axis: Axis { origin: [1.0, 1.0, 0.0], dir: [0.0, 0.0, 2.0] }, count: 4, angle: None, counted: None };
        let starts = every_start(&params, &sizes, &holes([11.0, 1.0, 5.0], round));
        let want = [[11.0, 1.0, 5.0], [1.0, 11.0, 5.0], [-9.0, 1.0, 5.0], [1.0, -9.0, 5.0]];
        for (s, w) in starts.iter().zip(want) {
            assert!(geom::norm(geom::sub(*s, w)) < 1e-9, "{s:?} is not {w:?}");
        }
        // Out from the middle, but for the place on its left (decision 437-p1.1).
        let round = Pattern::Grid { dir1: [1.0, 0.0, 0.0], count1: 3, spacing1: "s".into(), dir2: Some([0.0, 1.0, 0.0]), count2: Some(3), spacing2: Some("s".into()), counted: [None, None], centred: true, skip: vec![7] };
        let starts = every_start(&params, &sizes, &holes([0.0; 3], round));
        assert_eq!((starts.len(), starts[0]), (8, [0.0; 3]));
        assert!(starts.contains(&[-10.0, -10.0, 0.0]) && !starts.contains(&[-10.0, 0.0, 0.0]), "{starts:?}");
        // A spacing with no value to read: the seeds alone.
        let unknown = Pattern::Grid { dir1: [1.0, 0.0, 0.0], count1: 3, spacing1: "2 * t".into(), dir2: None, count2: None, spacing2: None, counted: [None, None], centred: false, skip: Vec::new() };
        assert_eq!(every_start(&params, &sizes, &holes([0.0; 3], unknown)), vec![[0.0; 3]]);
    }

    #[test]
    fn a_hole_from_the_air_is_looked_for_down_its_own_axis() {
        let along = down_the_axis(&[[0.0, 0.0, 5.0], [9.0, 0.0, 5.0]], [0.0, 0.0, -1.0], 8.0);
        assert_eq!(along.len(), 2 * AHEAD);
        assert!(along[..AHEAD].iter().all(|p| p[0] == 0.0 && p[2] < 5.0 && p[2] > -3.0), "{along:?}");
        assert_eq!((along[AHEAD], along[2 * AHEAD - 1]), ([9.0, 0.0, 4.75], [9.0, 0.0, -2.75]));
    }

    #[test]
    fn each_hole_needs_material_on_its_own_axis() {
        let way = |inside: usize| (0..AHEAD).map(move |k| if k >= AHEAD - inside { "inside" } else { "outside" }.to_string());
        let ways = |a: usize, b: usize| way(a).chain(way(b)).collect::<Vec<_>>();
        assert!(every_way_meets(&ways(12, 1)));
        assert!(!every_way_meets(&ways(12, 0)));
    }

    #[test]
    fn a_parameter_of_an_earlier_feature_is_used_again_in_one_program() {
        let mut params = Params::new("Part", 0.01);
        params.1.one_program = true;
        params.1.names.push(("hole_1_diameter".into(), "hole_1_diameter_2".into()));
        let declared = vec![Parameter { name: "hole_1_diameter".into(), value: 3.0, role: String::new(), comment: String::new(), unit: Unit::Mm }];
        let mut sizes = Sizes { declared, added: Vec::new(), measured: Vec::new() };
        // Nothing is added: the host (there is none in a test) isn't asked.
        assert_eq!(sizes.get(&mut params, &"hole_1_diameter / 2".into()), Ok(json!("hole_1_diameter_2 / 2")));
        assert!(sizes.added.is_empty() && params.0.is_empty(), "so a refused feature takes nothing away from the first");
        // Going back to before the first feature forgets it.
        let mark = Params::new("Part", 0.01).mark();
        params.restore(mark);
        assert!(params.1.names.is_empty());
    }

    #[test]
    fn a_drawn_ellipse_is_a_region_and_a_hole_in_the_face_round_it() {
        let line = |id: &str, a: [f64; 2], b: [f64; 2]| json!({"id": id, "type": "line", "start_at": a, "end_at": b});
        let c = [[-40.0, -30.0], [40.0, -30.0], [40.0, 30.0], [-40.0, 30.0]];
        let mut curves: Vec<Value> = (0..4).map(|k| line(&format!("l{k}"), c[k], c[(k + 1) % 4])).collect();
        curves.push(json!({"id": "e1", "type": "ellipse", "center_at": [12.0, 7.0], "major_at": [12.0, 27.0], "minor_radius": 10.0}));
        let inspected = json!({"curves": curves, "profiles": [{"curves": ["l0", "l1", "l2", "l3"], "holes": [["e1"]]}, {"curves": ["e1"], "holes": []}]});
        let found = regions(&inspected);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].2.len(), 1);
        let oval = &found[1].1;
        assert!(oval.contains([12.0, 26.0]) && !oval.contains([23.0, 7.0]), "{oval:?}");
        assert!((oval.area() / (200.0 * std::f64::consts::PI) - 1.0).abs() < 1e-3);
        // As the Program's own ellipse is read.
        let e = program::Ellipse { center: [12.0, 7.0], angle: 90.0, length: 40.0.into(), width: 20.0.into() };
        let sizes = Sizes { declared: Vec::new(), added: Vec::new(), measured: Vec::new() };
        let drawn = ellipse_loop(&Params::new("Part", 0.05), &sizes, &e).expect("numbers");
        assert!(!is_a_piece(oval, &[drawn], [12.0, 7.0]));
    }

    /// A circle drawn across the edge of a 10 x 4 mm face: the face without the half disc, that
    /// half, and the half beyond the edge. Each is as large as SolidCraft says (the user's 18 DP,
    /// whose last letter hangs over its face: the whole face was cut in place of the letters).
    #[test]
    fn a_region_ends_where_its_curves_cross() {
        let line = |id: &str, a: [f64; 2], b: [f64; 2]| json!({"id": id, "type": "line", "start_at": a, "end_at": b});
        let piece = |id: &str, a: [f64; 2], b: [f64; 2], t: [f64; 2]| json!({"curve": id, "start": a, "end": b, "params": t});
        let inspected = json!({
            "curves": [line("l1", [0.0, 0.0], [10.0, 0.0]), line("l2", [10.0, 0.0], [10.0, 4.0]), line("l3", [10.0, 4.0], [0.0, 4.0]), line("l4", [0.0, 4.0], [0.0, 0.0]),
                {"id": "c1", "type": "circle", "center_at": [10.0, 2.0], "radius": 1.0}],
            "profiles": [
                {"curves": ["l1", "l2", "c1", "l3", "l4"], "holes": [], "outer_pieces": [
                    piece("l1", [0.0, 0.0], [10.0, 0.0], [0.0, 1.0]), piece("l2", [10.0, 0.0], [10.0, 1.0], [0.0, 0.25]), piece("c1", [10.0, 1.0], [10.0, 3.0], [0.75, 0.25]),
                    piece("l2", [10.0, 3.0], [10.0, 4.0], [0.75, 1.0]), piece("l3", [10.0, 4.0], [0.0, 4.0], [0.0, 1.0]), piece("l4", [0.0, 4.0], [0.0, 0.0], [0.0, 1.0])]},
                {"curves": ["l2", "c1"], "holes": [], "outer_pieces": [piece("l2", [10.0, 3.0], [10.0, 1.0], [0.75, 0.25]), piece("c1", [10.0, 1.0], [10.0, 3.0], [0.75, 0.25])]},
                {"curves": ["l2", "c1"], "holes": [], "outer_pieces": [piece("l2", [10.0, 3.0], [10.0, 1.0], [0.75, 0.25]), piece("c1", [10.0, 1.0], [10.0, 3.0], [-0.25, 0.25])]},
            ]});
        let found = regions(&inspected);
        let half = std::f64::consts::FRAC_PI_2;
        let areas: Vec<f64> = found.iter().map(|r| r.1.area()).collect();
        assert!(areas.len() == 3 && areas.iter().zip([40.0 - half, half, half]).all(|(a, b)| (a - b).abs() < 1e-9), "{areas:?}");
        assert!(!found[0].1.contains([9.5, 2.0]) && found[1].1.contains([9.5, 2.0]) && found[2].1.contains([10.5, 2.0]));
    }

    #[test]
    fn a_region_a_faces_edge_cuts_off_is_a_piece_of_its_loop() {
        let rect = |x0: f64, y0: f64, x1: f64, y1: f64| to_loop(&[Curve::Line([[x0, y0], [x1, y0]]), Curve::Line([[x1, y0], [x1, y1]]), Curve::Line([[x1, y1], [x0, y1]]), Curve::Line([[x0, y1], [x0, y0]])]);
        let drawn = [rect(0.0, 0.0, 10.0, 4.0), rect(2.0, 1.0, 4.0, 3.0)];
        // The face's edge at x = 6 splits the loop drawn; whole, it isn't a piece.
        assert!(is_a_piece(&rect(0.0, 0.0, 6.0, 4.0), &drawn, [1.0, 2.0]));
        assert!(!is_a_piece(&drawn[0], &drawn, [1.0, 2.0]));
        // Inside the smaller loop, that one is the whole.
        assert!(!is_a_piece(&drawn[1], &drawn, [3.0, 2.0]));
        // Nothing drawn there: nothing to compare with.
        assert!(!is_a_piece(&drawn[1], &drawn, [20.0, 2.0]));
    }

    #[test]
    fn a_plane_moved_by_an_expression_has_a_place() {
        let wall = |name: &str, value: f64| Parameter { name: name.into(), value, role: String::new(), comment: String::new(), unit: Unit::Mm };
        let mut params = Params::new("Part", 0.01);
        params.0.push(("d".into(), 10.0));
        params.0.push(("t".into(), 3.0));
        // The feature's own `d`, and `t` from an earlier one.
        let sizes = Sizes { declared: vec![wall("d", 64.0)], added: Vec::new(), measured: Vec::new() };
        let plane = |by: &str| Plane::World { world: WorldPlane::YZ, offset: by.into() };
        assert_eq!(frame(&params, &sizes, &plane("d / 2 - t - 1")).map(|f| f.0), Ok([28.0, 0.0, 0.0]));
        assert_eq!(frame(&params, &sizes, &plane("-(d / 2)")).map(|f| f.0), Ok([-32.0, 0.0, 0.0]));
        assert!(frame(&params, &sizes, &plane("other / 2")).is_err());
        // A tilted one, along its own normal (0.6, 0, -0.8).
        let tilted = Plane::Moved { origin: [0.0, 5.0, 0.0], x_dir: [0.8, 0.0, 0.6], y_dir: [0.0, 1.0, 0.0], offset: "d / 2 + 3".into() };
        let o = frame(&params, &sizes, &tilted).expect("frame").0;
        assert!(geom::norm(geom::sub(o, [-21.0, 5.0, 28.0])) < 1e-9, "{o:?}");
        assert_eq!(moved([0.0, 5.0, 1.5], [-0.6, 0.0, 0.8], "d / 2"), [json!("(d / 2) * (-0.6)"), json!(5.0), json!("1.5 + (d / 2) * (0.8)")]);
    }

    #[test]
    fn world_planes_through_the_origin_are_sketched_on_by_name() {
        let xz = Plane::World { world: WorldPlane::XZ, offset: 0.0.into() };
        let (params, sizes) = (Params::new("Part", 0.01), Sizes { declared: Vec::new(), added: Vec::new(), measured: Vec::new() });
        let (o, x, y) = frame(&params, &sizes, &xz).expect("frame");
        assert_eq!(plane_value(&xz, o, x, y), json!("XZ"));
        assert_eq!((x, y), ([1.0, 0.0, 0.0], [0.0, 0.0, -1.0]));
        let up = Plane::World { world: WorldPlane::XY, offset: 2.5.into() };
        let (o, x, y) = frame(&params, &sizes, &up).expect("frame");
        assert_eq!(plane_value(&up, o, x, y), json!({"origin": [0.0, 0.0, 2.5], "x_dir": [1.0, 0.0, 0.0], "y_dir": [0.0, 1.0, 0.0]}));
    }

    #[test]
    fn a_turned_bases_foot_is_its_end_at_the_origin() {
        let line = |id: &str, a: [f64; 2], b: [f64; 2]| json!({"type": "line", "start": format!("{id}.start"), "end": format!("{id}.end"), "start_at": a, "end_at": b});
        // A cup's section about Y: its rim 40 up, its spigot's end and its tray's both at 0.
        let cup = |by: f64| json!([line("l1", [30.0, 40.0 + by], [30.0, by]), line("l2", [30.0, by], [27.0, by]), line("l3", [27.0, by], [12.0, 5.0 + by]), line("l4", [12.0, 5.0 + by], [12.0, by]), line("l5", [12.0, by], [0.0, by])]);
        assert_eq!(foot(&cup(0.0), 1), ["l2.start", "l2.end", "l5.start", "l5.end"]);
        // The axis is drawn too, as a construction line, once a slope has an angle.
        let mut angled = cup(0.0);
        let mut across = line("l6", [0.0, -100.0], [0.0, 100.0]);
        across["construction"] = json!(true);
        angled.as_array_mut().expect("curves").push(across);
        assert_eq!(foot(&angled, 1), foot(&cup(0.0), 1));
        // Its end somewhere else, or a shoulder at the origin with the part on both sides of it.
        assert!(foot(&cup(3.0), 1).is_empty());
        assert!(foot(&cup(-5.0), 1).is_empty());
        // The end at the top, with the part hanging below.
        assert_eq!(foot(&cup(-40.0), 1), Vec::<String>::new(), "a corner, no line across");
    }
}
