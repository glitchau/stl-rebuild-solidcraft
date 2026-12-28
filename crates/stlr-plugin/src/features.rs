//! Milestone M2: build the feature tree a designer would have drawn, from the recipe `stlr-core`
//! reads out of the STL's sections. Sketches carry snapped, fully constrained profiles; sizes a
//! user would change are named parameters.

use serde_json::{Value, json};
use stlr_core::sample::Held;
use stlr_core::geom::{self, V3};
use stlr_core::fit;
use stlr_core::prism;
use stlr_core::profile::{self, Loop, P2, Seg};
use stlr_core::program::{self, Axis, Curve, EdgeRef, Extent, ExtentDirection, Feature, Op, Operation, Parameter, Plane, Size, Unit, WorldPlane};
use stlr_core::recipe::{self, Options, Pattern, SlabSection, Side};

use crate::builder::{self, Outcome};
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
    read_sections_of(ctx, ctx.reference, &[0.5], true)
}

/// Each slab's section of `body`, fitted by SolidCraft at each of `samples` (fractions of the way
/// up the slab), the one with the most material kept: features from other sides only take
/// material away, so the fullest section is the one they miss. `refit`: refit its arcs and
/// circles to the STL's vertices (for the STL itself; a rebuilt body's are exact already).
pub fn read_sections_of(ctx: &Context, body: &str, samples: &[f64], refit: bool) -> Result<Vec<SlabSection>, String> {
    Ok(read_sections_at(ctx, body, &vec![samples.to_vec(); ctx.prism.slabs.len()], refit)?.into_iter().map(|(s, _)| s).collect())
}

/// As [`read_sections_of`], with each slab's own candidate heights; also says which was used, so
/// another body can be cut at the same place.
pub fn read_sections_at(ctx: &Context, body: &str, samples: &[Vec<f64>], refit: bool) -> Result<Vec<(SlabSection, f64)>, String> {
    read_sections_open(ctx, body, samples, refit, false)
}

/// Whether the plane through `origin` spanned by `x` and `y` misses the STL or only grazes it:
/// within `margin` of its extent along the normal. SolidCraft refuses a section that projects to
/// nothing, and that refusal ends the run; a plane 0.004 mm inside a cylinder's side crosses
/// only the facets' corners (golden turned-pin-blends, a side read on a tilted direction).
pub fn plane_misses(mesh: &stlr_core::mesh::Mesh, origin: V3, x: V3, y: V3, margin: f64) -> bool {
    let Some(n) = geom::unit(geom::cross(x, y)) else { return true };
    let h = geom::dot(origin, n);
    let (lo, hi) = mesh.vertices.iter().map(|v| geom::dot(*v, n)).fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| (lo.min(v), hi.max(v)));
    let margin = margin.max(1e-6 * (1.0 + (hi - lo).abs()));
    !(h > lo + margin && h < hi - margin)
}

/// Whether a plane with normal `n` is square to none of the axes: its trace on a box is not one
/// of the box's own faces, so the box doesn't bound where it meets what is inside.
fn tilted(n: V3) -> bool {
    n.iter().all(|c| c.abs() < 1.0 - 1e-9)
}

/// The section of `body` on the plane through `origin` spanned by `x` and `y`, as
/// `sketch.inspect` reports it (the sketch is cancelled afterwards); `None` when the plane misses
/// the STL or grazes it within half the tolerance ([`plane_misses`]).
pub fn section(ctx: &Context, origin: V3, x: V3, y: V3, name: &str, body: &str) -> Result<Option<Value>, String> {
    if plane_misses(ctx.mesh, origin, x, y, 0.5 * ctx.settings.tolerance) {
        return Ok(None);
    }
    // A section of the rebuild (to compare with the STL's) can miss it where the STL is there:
    // a rebuild shorter than the STL (golden reducer-coupler, decision 222). Its box's corners
    // bound its extent along the plane's normal.
    if body != ctx.reference && let Some(n) = geom::unit(geom::cross(x, y)) {
        let measured = step("inspect.measure", json!({"bodies": [body]}))?;
        let bbox = &measured["bodies"][0]["bbox"];
        let v3 = |v: &Value| -> Option<V3> { Some([v[0].as_f64()?, v[1].as_f64()?, v[2].as_f64()?]) };
        let (Some(lo), Some(hi)) = (v3(&bbox["min"]), v3(&bbox["max"])) else { return Ok(None) };
        let along: Vec<f64> = (0..8).map(|k| geom::dot([if k & 1 == 0 { lo[0] } else { hi[0] }, if k & 2 == 0 { lo[1] } else { hi[1] }, if k & 4 == 0 { lo[2] } else { hi[2] }], n)).collect();
        let (a, b) = along.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)));
        let (h, margin) = (geom::dot(origin, n), 0.5 * ctx.settings.tolerance);
        if !(h > a + margin && h < b - margin) {
            return Ok(None);
        }
        // A plane square to an axis meets the body wherever its box says. A tilted one can cross
        // the box and miss the body; SolidCraft refuses that empty section, and the refusal ends
        // the run (SolidCraft #25682; golden end-cap-drain on 0.67, issue #48). Its extent along
        // the normal comes from its mesh, coarse enough to stay well inside `model.mesh`'s
        // triangle budget: the vertices lie on the body, so a chord only shortens the extent.
        if tilted(n) {
            let size = geom::norm(geom::sub(hi, lo));
            let chord = (size / 200.0).max(ctx.settings.tolerance);
            let mesh = crate::entries::load_body_at(body, Some(chord)).map_err(|e| format!("model.mesh of `{body}`: {e:?}"))?;
            if plane_misses(&mesh, origin, x, y, margin + chord) {
                return Ok(None);
            }
        }
    }
    step("sketch.create", json!({"plane": {"origin": round3(origin), "x_dir": x, "y_dir": y}, "name": name}))?;
    step("sketch.fit_curves_to_section", json!({"body": body}))?;
    let inspected = step("sketch.inspect", json!({}))?;
    step("sketch.cancel", json!({}))?;
    Ok(Some(inspected))
}

/// As [`read_sections_at`]; `skip_open`: a slab whose section never closes is left empty instead
/// of failing.
pub fn read_sections_open(ctx: &Context, body: &str, samples: &[Vec<f64>], refit: bool, skip_open: bool) -> Result<Vec<(SlabSection, f64)>, String> {
    read_sections_with(ctx, body, samples, refit, skip_open, false)
}

/// As [`read_sections_open`]; `union`: each slab's section is the union of those read at its
/// heights where another adds more than the tolerance all round to the fullest one (decision
/// 154): a slab's stock, before other sides' features and blends take material away.
pub fn read_sections_with(ctx: &Context, body: &str, samples: &[Vec<f64>], refit: bool, skip_open: bool, union: bool) -> Result<Vec<(SlabSection, f64)>, String> {
    Ok(read_sections_both(ctx, body, samples, refit, skip_open, true)?.into_iter().map(|(fullest, united, used)| (if union { united } else { fullest }, used)).collect())
}

/// Each slab's fullest section and the union of its sections (as [`read_sections_with`] gives
/// them), from one reading, and the height the fullest was read at. `on_walls`: each outline is put
/// on the STL's walls (decision 163); not for sections compared with the rebuild's, which are not.
pub fn read_sections_both(ctx: &Context, body: &str, samples: &[Vec<f64>], refit: bool, skip_open: bool, on_walls: bool) -> Result<Vec<(SlabSection, SlabSection, f64)>, String> {
    let pr = ctx.prism;
    let mut out = Vec::with_capacity(pr.slabs.len());
    let projected = fit::Projected::new(ctx.mesh, pr.direction.d, pr.x_dir, pr.y_dir);
    let band = (0.5 * ctx.settings.tolerance).max(0.01);
    let wide = (8.0 * band).max(0.2);
    // The STL's walls along the direction, for putting each outline on them (decision 163).
    let walls = if WALLS && on_walls && body == ctx.reference { stl_walls(ctx) } else { Vec::new() };
    let within = (2.0 * ctx.settings.tolerance).max(0.05);
    for (i, slab) in pr.slabs.iter().enumerate() {
        host::progress(0.1 + 0.3 * i as f32 / pr.slabs.len().max(1) as f32, &format!("Reading section {} of {}", i + 1, pr.slabs.len()));
        let mut best: Option<(f64, Vec<Loop>, f64)> = None;
        let mut others: Vec<Vec<Loop>> = Vec::new();
        // The first section that closes only with SolidCraft's fit gaps at small corner rounds
        // bridged (up to 2.5 tolerances), from the cuts already made: used only when none closes
        // as it is (decision 157: the user's 20mm, gaps of up to 0.1 mm at every height).
        let bridge = 2.5 * ctx.settings.tolerance;
        let mut bridged: Option<(f64, Vec<Loop>, f64)> = None;
        let mut bridge_from = |inspected: &Value, f: f64| {
            if bridged.is_none() {
                bridged = profile::chain_bridged(segments(inspected), 1e-4, bridge).map(|l| (profile::material_area(&l), l, f));
            }
        };
        for f in samples.get(i).map(Vec::as_slice).unwrap_or(&[0.5]) {
            let h = slab.from + f * (slab.to - slab.from);
            let Some(inspected) = section(ctx, geom::scale(pr.direction.d, h), pr.x_dir, pr.y_dir, "Section", body)? else { continue };
            let Some(loops) = profile::chain(segments(&inspected), 1e-4) else {
                bridge_from(&inspected, *f);
                continue;
            };
            let area = profile::material_area(&loops);
            if best.as_ref().is_none_or(|b| area > b.0 + 1e-6 * area.abs().max(1.0)) {
                if let Some(b) = best.take() {
                    others.push(b.1);
                }
                best = Some((area, loops, *f));
            } else {
                others.push(loops);
            }
        }
        // The union: None while it is the fullest section itself.
        let mut united: Option<(f64, Vec<Loop>)> = None;
        if let Some(b) = best.as_ref() {
            for other in &others {
                let (area, loops) = united.as_ref().map_or((b.0, &b.1), |u| (u.0, &u.1));
                let Some(u) = stlr_core::union::union(&[loops.clone(), other.clone()], 1e-7) else { continue };
                let gain = profile::material_area(&u) - area;
                // Fitting noise between heights adds about nothing; a real difference adds more
                // than the tolerance all round (perno stond's end: 0.8 mm).
                if gain > ctx.settings.tolerance * stlr_core::union::perimeter(loops) {
                    united = Some((area + gain, stlr_core::union::tidy(&u, 0.5 * ctx.settings.tolerance)));
                }
            }
        }
        // None of the heights asked for closed in SolidCraft's fit: cut the STL here at them
        // (decision 162), then try a few more heights before giving up.
        if best.is_none() {
            for f in samples.get(i).map(Vec::as_slice).unwrap_or(&[0.5]) {
                if let Some(loops) = native_section(ctx, body, slab.from + f * (slab.to - slab.from), band) {
                    best = Some((profile::material_area(&loops), loops, *f));
                    break;
                }
            }
        }
        if best.is_none() {
            for f in [0.35, 0.65, 0.1, 0.9] {
                let h = slab.from + f * (slab.to - slab.from);
                if let Some(loops) = native_section(ctx, body, h, band) {
                    best = Some((profile::material_area(&loops), loops, f));
                    break;
                }
                let Some(inspected) = section(ctx, geom::scale(pr.direction.d, h), pr.x_dir, pr.y_dir, "Section", body)? else { continue };
                if let Some(loops) = profile::chain(segments(&inspected), 1e-4) {
                    best = Some((profile::material_area(&loops), loops, f));
                    break;
                }
                bridge_from(&inspected, f);
            }
        }
        if best.is_none() {
            best = bridged;
        }
        let Some((_, loops, used)) = best else {
            if skip_open {
                // Left out (its material is missing from the rebuild, and the check shows it).
                let empty = SlabSection { from: slab.from, to: slab.to, loops: Vec::new() };
                out.push((empty.clone(), empty, 0.5));
                continue;
            }
            return Err(format!("the section of slab {} does not close", i + 1));
        };
        let tidy = |loops: Vec<Loop>| -> Vec<Loop> {
            if refit {
                // Refitted to the STL's vertices, first within a wide band (a cut through a coarse
                // mesh can be a few hundredths off), then a narrow one; a circle cut in pieces made
                // whole.
                let refine = |lp: &Loop| fit::refine(&fit::refine(lp, &projected, slab.from, slab.to, wide), &projected, slab.from, slab.to, band);
                loops
                    .iter()
                    .map(|lp| profile::as_circle(profile::merge_split_arcs(&refine(lp), band), band))
                    .map(|lp| if lp.circle().is_some() { refine(&lp) } else { lp })
                    .collect()
            } else {
                loops.into_iter().map(|lp| profile::as_circle(profile::merge_split_arcs(&lp, band), band)).collect()
            }
        };
        let tidy = |loops: Vec<Loop>| -> Vec<Loop> {
            let loops = tidy(loops);
            if walls.is_empty() {
                return loops;
            }
            loops.iter().map(|lp| stlr_core::walls::onto_walls(lp, &walls, slab.from, slab.to, within)).collect()
        };
        let fullest = tidy(loops);
        let united = match united {
            Some((_, u)) => tidy(u),
            None => fullest.clone(),
        };
        out.push((SlabSection { from: slab.from, to: slab.to, loops: fullest }, SlabSection { from: slab.from, to: slab.to, loops: united }, used));
    }
    Ok(out)
}

/// Outlines put on the STL's walls (WP2.1, decision 163): each line or arc of a section read
/// goes onto the plane or cylinder wall it lies along, where one spans the slab.
pub const WALLS: bool = false;

/// The STL's walls along the context's direction, from its face model.
fn stl_walls(ctx: &Context) -> Vec<stlr_core::walls::Wall> {
    let pr = ctx.prism;
    let model = crate::rebuild::stl_faces(ctx.mesh, crate::blend_build::FACE_WORK);
    stlr_core::walls::walls(ctx.mesh, &model, pr.direction.d, pr.x_dir, pr.y_dir)
}

/// Sections of the STL cut here (WP2.1, decision 162), for a slab none of whose SolidCraft
/// sections closes; SolidCraft's fit stays first, since the steps after it were made for it.
/// Off: the only part it changed (the user's 20mm) then read its Z side whole and built a body
/// SolidCraft would not mesh for the check, which ended the run.
pub const NATIVE_SECTIONS: bool = false;

/// The STL's section at height `h` of the context's direction, cut and read here
/// (`stlr_core::slice`): `None` for another body (the rebuild has no mesh here), a plane that
/// misses the STL, or a cut that does not close (then SolidCraft reads it).
fn native_section(ctx: &Context, body: &str, h: f64, band: f64) -> Option<Vec<Loop>> {
    if !NATIVE_SECTIONS || body != ctx.reference {
        return None;
    }
    let pr = ctx.prism;
    if plane_misses(ctx.mesh, geom::scale(pr.direction.d, h), pr.x_dir, pr.y_dir, 0.5 * ctx.settings.tolerance) {
        return None;
    }
    stlr_core::slice::section(ctx.mesh, pr.direction.d, pr.x_dir, pr.y_dir, h, band).filter(|l| !l.is_empty())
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
}

impl Sketch {
    pub fn open(plane: Value, name: &str) -> Result<Sketch, String> {
        let created = step("sketch.create", json!({"plane": plane, "name": name}))?;
        let inspected = step("sketch.inspect", json!({}))?;
        let v3 = |v: &Value| -> Option<V3> { Some([v[0].as_f64()?, v[1].as_f64()?, v[2].as_f64()?]) };
        let pl = &inspected["plane"];
        let (origin, x, y) = (v3(&pl["origin"]), v3(&pl["x_dir"]), v3(&pl["y_dir"]));
        let (Some(origin), Some(x), Some(y)) = (origin, x, y) else {
            return Err(format!("sketch {name} has no plane to draw on"));
        };
        Ok(Sketch { id: created["sketch"].clone(), origin, x, y })
    }

    /// The sketch plane's normal in the world (x × y).
    pub fn normal(&self) -> V3 {
        geom::cross(self.x, self.y)
    }

    pub fn at(&self, w: V3) -> P2 {
        let v = geom::sub(w, self.origin);
        [round9(geom::dot(v, self.x)), round9(geom::dot(v, self.y))]
    }

    /// Draw a loop whose points `to_world` places in the world.
    pub fn draw_mapped(&self, lp: &Loop, to_world: &dyn Fn(P2) -> V3) -> Result<(), String> {
        let at = |p: P2| self.at(to_world(p));
        // A point that is not a number goes to SolidCraft as null, which it refuses, ending the
        // run (golden sensor-lid's sides route, an arc with no centre; decision 222): an error
        // here is one the route falls back from.
        let finite = |p: P2| at(p).iter().all(|x| x.is_finite());
        let points_ok = lp.segs.iter().all(|s| match s {
            Seg::Line { a, b } => finite(*a) && finite(*b),
            Seg::Arc { c, a, b, r, .. } => finite(*c) && finite(*a) && finite(*b) && r.is_finite(),
            Seg::Circle { c, r } => finite(*c) && r.is_finite(),
        });
        if !points_ok {
            return Err("a curve to draw has a point that is not a number".to_string());
        }
        if let Some((c, r)) = lp.circle() {
            step("sketch.circle.center", json!({"center": at(c), "radius": round9(r)}))?;
            return Ok(());
        }
        // Runs of lines as one polyline each; arcs one by one. Shared end points are the same
        // numbers, so SolidCraft joins them.
        let mut run: Vec<P2> = Vec::new();
        let flush = |run: &mut Vec<P2>| -> Result<(), String> {
            if run.len() >= 2 {
                let mut line = json!({"points": run});
                // A regular polygon's corners are shared points, which its constraint needs.
                if crate::dimensions::is_regular(run) {
                    line = json!({"points": run[..run.len() - 1], "closed": true});
                }
                step("sketch.line", line)?;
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
                    // A line SolidCraft would refuse as of no length, which ends the run, is left
                    // out: it takes ends that close for one point anyway.
                    if run.last().is_some_and(|p| too_short(*p, at(*b))) {
                        continue;
                    }
                    run.push(at(*b));
                }
                Seg::Arc { c, a, b, ccw, .. } => {
                    flush(&mut run)?;
                    // Whether the mapping into the sketch mirrors the loop, from the mapping itself:
                    // a turned profile's (radius, height) lands on the sketch swapped, which a
                    // flag for the prism's direction can't know (golden stepped-shaft).
                    let (o, u, v) = (at(*c), at([c[0] + 1.0, c[1]]), at([c[0], c[1] + 1.0]));
                    let det = (u[0] - o[0]) * (v[1] - o[1]) - (u[1] - o[1]) * (v[0] - o[0]);
                    let clockwise = *ccw != (det > 0.0);
                    step("sketch.arc.center_point", json!({"center": at(*c), "start": at(*a), "end": at(*b), "clockwise": clockwise}))?;
                }
                Seg::Circle { .. } => {}
            }
        }
        flush(&mut run)
    }

    /// Constrain from the origin and close the sketch ([`crate::dimensions::finish`], at the STL's
    /// `tolerance`, its points moved as far as they `may`): its id, the degrees of freedom left, and how many closed profiles it has. A
    /// feature on a sketch with none is refused, and a refused command ends the run.
    pub fn finish_counted(self, tolerance: f64, may: crate::dimensions::Points) -> Result<(Value, i64, u64), String> {
        let (dof, profiles) = crate::dimensions::finish(&self.id, tolerance, may)?;
        Ok((self.id, dof, profiles))
    }

    /// Close the sketch with what was drawn since `before` as one group ([`crate::group::finish`]).
    pub fn finish_grouped(self, before: &[String], name: &str) -> Result<(Value, i64, u64), String> {
        let (dof, profiles) = crate::group::finish(before, name)?;
        Ok((self.id, dof, profiles))
    }
}

/// Whether a line between two points of a sketch is too short for SolidCraft: its ends are nearer
/// than the distance at which it makes them one point (0.67.1: 1e-6 mm).
fn too_short(a: P2, b: P2) -> bool {
    (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-6
}

fn round9(v: f64) -> f64 {
    (v * 1e9).round() / 1e9 + 0.0
}

/// The plane a sketch at `level` goes on: the face there facing `up` (along the direction) or
/// down, found from the STL's caps; else a plane at that level facing that way.
/// Whether each point lies on the surface of `body` (`inspect.classify_points`, exact): a hole or
/// a sketch placed on a face that isn't there would be refused, and a refused command ends the run.
pub fn on_body(body: &str, points: &[V3]) -> Result<Vec<bool>, String> {
    Ok(classify(body, points)?.iter().map(|c| c == "on").collect())
}

/// Each point moved along `into` onto the face of `body` it should lie on, where that face is
/// within `limit` of it: a ray from just outside the point, along `into`, gives the exact point.
/// Levels are read from the STL, and the rebuilt face can be a fraction of a micrometre away:
/// a level from the STL's extent (a hole across a round bar) is the outermost mesh vertex,
/// 0.025 µm inside the rebuilt cylinder (golden cross-drilled), and a fitted tab top sat
/// 0.13 µm below the STL's (golden cable-clip). SolidCraft drills only from a point on a face.
/// Only `body` is met: an earlier design can stand in the same place (decision 160-p4c.1).
pub fn onto_surface(body: &str, points: &[V3], into: V3, limit: f64) -> Result<Vec<V3>, String> {
    let reach = 2.0 * limit;
    let rays: Vec<Value> = points.iter().map(|p| json!({"origin": round3(geom::add(*p, geom::scale(into, -reach))), "dir": into})).collect();
    let reply = step("view.pick", json!({"rays": rays, "bodies": [body]}))?;
    let hits = reply["hits"].as_array().cloned().unwrap_or_default();
    Ok(points
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let hit = hits.get(i).filter(|h| h["body"].as_str() == Some(body));
            let depth = hit.and_then(|h| h["depth"].as_f64());
            let point = hit.and_then(|h| serde_json::from_value::<V3>(h["point"].clone()).ok());
            match (depth, point) {
                (Some(d), Some(q)) if (d - reach).abs() <= limit => q,
                _ => *p,
            }
        })
        .collect())
}

/// `inside`, `outside` or `on` for each point, against `body`'s exact faces.
pub fn classify(body: &str, points: &[V3]) -> Result<Vec<String>, String> {
    Ok(classified(body, points)?.iter().map(|r| r["class"].as_str().unwrap_or("").to_string()).collect())
}

/// SolidCraft's whole answer for each point: `class`, and the `face` a point is on.
pub fn classified(body: &str, points: &[V3]) -> Result<Vec<Value>, String> {
    let mut out = Vec::with_capacity(points.len());
    for chunk in points.chunks(256) {
        let pts: Vec<V3> = chunk.iter().map(|p| round3(*p)).collect();
        let reply = step("inspect.classify_points", json!({"body": body, "points": pts}))?;
        let results = reply["results"].as_array().cloned().unwrap_or_default();
        out.extend((0..chunk.len()).map(|i| results.get(i).cloned().unwrap_or(Value::Null)));
    }
    Ok(out)
}

/// [`classify`]'s answer as the comparison takes it (`None`: SolidCraft couldn't say).
pub fn held(class: &str) -> Option<Held> {
    match class {
        "inside" => Some(Held::Inside),
        "outside" => Some(Held::Outside),
        "on" => Some(Held::On),
        _ => None,
    }
}

/// The Program sketch of `loops` (in the prism's frame) at `level`, facing along the direction
/// (`up`) or against it, with the STL's face there (if it has one) to sketch on.
fn plan_sketch(ctx: &Context, loops: &[Loop], level: f64, up: bool) -> program::Sketch {
    let pr = ctx.prism;
    let tol = (0.2 * ctx.settings.tolerance).max(1e-4);
    let face = prism::cap_point(ctx.mesh, pr.direction.d, level, up, tol);
    // Facing against the direction, the frame's x and y swap: the loops' points swap with them,
    // and their arcs turn the other way.
    let swap = |p: P2| if up { p } else { [p[1], p[0]] };
    program::Sketch { name: None, plane: level_frame(ctx, level, up), face, loops: loops.iter().map(|lp| curves(lp, &swap, !up)).collect(), dimensions: Vec::new(), constraints: Vec::new(), curves: Vec::new(), section: false, group: false, regions: Vec::new() }
}

/// The plane at `level` along the prism's direction, facing along it (`up`) or against it.
fn level_frame(ctx: &Context, level: f64, up: bool) -> Plane {
    let pr = ctx.prism;
    let (x, y) = if up { (pr.x_dir, pr.y_dir) } else { (pr.y_dir, pr.x_dir) };
    Plane::Frame { origin: geom::scale(pr.direction.d, level), x_dir: x, y_dir: y }
}

/// The base sketch: on the world plane through the origin when the part sits on it, else on a
/// plane at `level`.
fn plan_base_sketch(ctx: &Context, loops: &[Loop], level: f64) -> program::Sketch {
    let d = ctx.prism.direction.d;
    let plane = match d {
        [0.0, 0.0, 1.0] => Some(WorldPlane::XY),
        [0.0, 1.0, 0.0] => Some(WorldPlane::XZ),
        [1.0, 0.0, 0.0] => Some(WorldPlane::YZ),
        _ => None,
    };
    match plane.filter(|_| level.abs() < 1e-9) {
        Some(w) => {
            // The world plane's frame shares the prism frame's axes (XZ's y is the prism's x
            // turned over): the points' coordinates swap or change sign, exactly.
            let (_, x, y) = w.axes();
            let to = |p: P2| {
                let v = world(ctx, p, level);
                [geom::dot(v, x), geom::dot(v, y)]
            };
            let (o, u, v) = (to([0.0, 0.0]), to([1.0, 0.0]), to([0.0, 1.0]));
            let mirror = (u[0] - o[0]) * (v[1] - o[1]) - (u[1] - o[1]) * (v[0] - o[0]) < 0.0;
            program::Sketch { name: None, plane: Plane::World { world: w, offset: 0.0.into() }, face: None, loops: loops.iter().map(|lp| curves(lp, &to, mirror)).collect(), dimensions: Vec::new(), constraints: Vec::new(), curves: Vec::new(), section: false, group: false, regions: Vec::new() }
        }
        None => plan_sketch_on(ctx, loops, level),
    }
}

/// [`plan_sketch`] facing along the direction, without looking for a face.
pub fn plan_sketch_on(ctx: &Context, loops: &[Loop], level: f64) -> program::Sketch {
    program::Sketch { name: None, plane: level_frame(ctx, level, true), face: None, loops: loops.iter().map(|lp| curves(lp, &|p| p, false)).collect(), dimensions: Vec::new(), constraints: Vec::new(), curves: Vec::new(), section: false, group: false, regions: Vec::new() }
}

/// A loop's curves in a plane's coordinates: `to` maps the prism frame's points; `mirror` when
/// it turns the plane over.
pub fn curves(lp: &Loop, to: &dyn Fn(P2) -> P2, mirror: bool) -> Vec<Curve> {
    lp.segs
        .iter()
        .map(|s| match s {
            Seg::Line { a, b } => Curve::Line([to(*a), to(*b)]),
            Seg::Arc { c, r, a, b, ccw } => Curve::Arc { center: to(*c), radius: *r, start: to(*a), end: to(*b), ccw: *ccw != mirror },
            Seg::Circle { c, r } => Curve::Circle { center: to(*c), radius: *r },
        })
        .collect()
}

/// A Program feature with its own name as its id.
pub fn feature(name: &str, op: Op) -> Feature {
    Feature { id: name.to_string(), name: Some(name.to_string()), after: Vec::new(), op, explains: None, confidence: 1.0 }
}

/// A size given by the parameter `name` (as SolidCraft will name it).
pub fn named(name: &str) -> Size {
    Size::Expr(param_name(name))
}

/// Edges picked at these points.
pub fn edges(points: &[V3]) -> Vec<EdgeRef> {
    points.iter().map(|p| EdgeRef::Point(*p)).collect()
}

/// Why a feature wasn't made, for a note.
pub fn refusal(outcome: Outcome) -> String {
    match outcome {
        Outcome::Refused(why) => why,
        Outcome::NoProfile => "its sketch has no closed profile".to_string(),
        Outcome::Empty => "its section is empty".to_string(),
        Outcome::NoFace(at) => format!("there is no face to start on at {:?}", round3(at)),
        Outcome::Drilled => "the body has it already".to_string(),
        Outcome::Made(_) => "it was made".to_string(),
    }
}

/// A length parameter a feature brings, named as SolidCraft will take it.
pub fn length(name: &str, value: f64, role: &str) -> Parameter {
    Parameter { name: param_name(name), value: round_len(value), role: role.to_string(), comment: String::new(), unit: Unit::Mm }
}

/// An angle parameter (in degrees) a feature brings.
pub fn angle(name: &str, degrees: f64, role: &str) -> Parameter {
    Parameter { unit: Unit::Deg, ..length(name, degrees, role) }
}

/// Add a feature without risking the run: a feature that fails to compute through its own
/// command (`solid.fillet` too big for the faces beside it, say) ends the whole plugin run, so it
/// is added suppressed (`timeline.add`, nothing computed), switched on, and looked at; a failed
/// one is deleted again, with SolidCraft's reason.
/// The regions of a finished sketch that are material, as an extrude's `profiles`: a loop inside
/// another is its hole, and a loop inside that hole is material again (an island: a boss inside a
/// shell's cavity, golden enclosure-lid). `{"type": "all"}` would fill the holes too, and
/// `timeline.add` won't take an extrude without `profiles`.
///
/// The nesting is worked out from the loops the plugin drew (by geometry), never from the
/// sketch's regions: a sketch on a face also holds the face's outline, which overlaps and splits
/// the drawn loops. Each material loop is named by its curves; SolidCraft takes the region whose
/// outer loop is those curves "or pieces of them", with the loops inside it as its holes.
/// Whether `curves` (a region's outer curves, as `sketch.inspect` lists them) bound only one of
/// the sketch's regions: SolidCraft refuses a `{"type": "curves"}` pick that fits several.
pub fn unique_curves(inspected: &Value, curves: &Value) -> bool {
    let key = |v: &Value| -> Vec<String> {
        let mut k: Vec<String> = v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default();
        k.sort();
        k
    };
    let want = key(curves);
    inspected["profiles"].as_array().is_some_and(|ps| ps.iter().filter(|p| key(&p["curves"]) == want).count() == 1)
}

/// A sketch curve's shape, to tell a face outline's copy of a drawn curve from another curve.
enum Geo {
    Line(P2, P2),
    /// An arc or a circle: centre and radius.
    Round(P2, f64),
}

/// Whether region curve `c` is drawn curve `d`, or the face outline's copy of it, or a piece of
/// it (a line lying along it).
fn same_curve(geo: &[(String, Geo)], c: &str, d: &str) -> bool {
    if c == d {
        return true;
    }
    let find = |id: &str| geo.iter().find(|(i, _)| i == id).map(|(_, g)| g);
    let close = |a: P2, b: P2| (a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6;
    match (find(c), find(d)) {
        (Some(Geo::Round(c1, r1)), Some(Geo::Round(c2, r2))) => close(*c1, *c2) && (r1 - r2).abs() < 1e-6,
        (Some(Geo::Line(a, b)), Some(Geo::Line(p, q))) => {
            // Both of c's ends on segment d.
            let on = |x: P2| {
                let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
                let len2 = dx * dx + dy * dy;
                if len2 <= 0.0 {
                    return false;
                }
                let t = ((x[0] - p[0]) * dx + (x[1] - p[1]) * dy) / len2;
                let off = ((x[0] - p[0]) * dy - (x[1] - p[1]) * dx).abs() / len2.sqrt();
                off < 1e-6 && (-1e-9..=1.0 + 1e-9).contains(&t)
            };
            on(*a) && on(*b)
        }
        _ => false,
    }
}

pub fn material_profiles(sketch: &Value) -> Result<Value, String> {
    Ok(material_profiles_checked(sketch)?.0)
}

/// As [`material_profiles`], also saying whether every material loop drawn was found as a region
/// (false when a face's outline splits one: the extrude would then miss part of it).
pub fn material_profiles_checked(sketch: &Value) -> Result<(Value, bool), String> {
    let inspected = step("sketch.inspect", json!({"sketch": sketch}))?;
    let p2 = |v: &Value| -> Option<P2> { Some([v[0].as_f64()?, v[1].as_f64()?]) };
    // The drawn curves: id, ends (none for a circle), and points along it for containment.
    struct Curve {
        id: String,
        ends: Option<(P2, P2)>,
        points: Vec<P2>,
    }
    let mut geo: Vec<(String, Geo)> = Vec::new();
    for c in inspected["curves"].as_array().map(Vec::as_slice).unwrap_or(&[]) {
        let Some(id) = c["id"].as_str() else { continue };
        let g = match c["type"].as_str() {
            Some("line") => p2(&c["start_at"]).zip(p2(&c["end_at"])).map(|(a, b)| Geo::Line(a, b)),
            Some("arc" | "circle") => p2(&c["center_at"]).zip(c["radius"].as_f64()).map(|(ctr, r)| Geo::Round(ctr, r)),
            _ => None,
        };
        if let Some(g) = g {
            geo.push((id.to_string(), g));
        }
    }
    let mut curves: Vec<Curve> = Vec::new();
    for c in inspected["curves"].as_array().map(Vec::as_slice).unwrap_or(&[]) {
        if !c["link"].is_null() || c["construction"].as_bool().unwrap_or(false) {
            continue;
        }
        let Some(id) = c["id"].as_str().map(str::to_string) else { continue };
        match c["type"].as_str() {
            Some("line") => {
                let (Some(a), Some(b)) = (p2(&c["start_at"]), p2(&c["end_at"])) else { continue };
                curves.push(Curve { id, ends: Some((a, b)), points: vec![a, b] });
            }
            Some("arc") => {
                let (Some(ctr), Some(r), Some(a), Some(b)) = (p2(&c["center_at"]), c["radius"].as_f64(), p2(&c["start_at"]), p2(&c["end_at"])) else { continue };
                // Counter-clockwise from start to end, as SolidCraft's arcs run.
                let t0 = (a[1] - ctr[1]).atan2(a[0] - ctr[0]);
                let mut t1 = (b[1] - ctr[1]).atan2(b[0] - ctr[0]);
                if t1 <= t0 {
                    t1 += std::f64::consts::TAU;
                }
                let points = (0..=8).map(|k| t0 + (t1 - t0) * f64::from(k) / 8.0).map(|t| [ctr[0] + r * t.cos(), ctr[1] + r * t.sin()]).collect();
                curves.push(Curve { id, ends: Some((a, b)), points });
            }
            Some("circle") => {
                let (Some(ctr), Some(r)) = (p2(&c["center_at"]), c["radius"].as_f64()) else { continue };
                let points = (0..16).map(|k| f64::from(k) * std::f64::consts::TAU / 16.0).map(|t| [ctr[0] + r * t.cos(), ctr[1] + r * t.sin()]).collect();
                curves.push(Curve { id, ends: None, points });
            }
            _ => {}
        }
    }
    // Chain the curves into loops by their shared ends.
    let near = |a: P2, b: P2| (a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6;
    let mut used = vec![false; curves.len()];
    let mut loops: Vec<(Vec<String>, Vec<P2>)> = Vec::new();
    for i in 0..curves.len() {
        if used.get(i).copied().unwrap_or(true) {
            continue;
        }
        if let Some(u) = used.get_mut(i) {
            *u = true;
        }
        let Some(first) = curves.get(i) else { continue };
        let mut ids = vec![first.id.clone()];
        let mut pts = first.points.clone();
        if let Some((start, mut end)) = first.ends {
            while !near(end, start) {
                let next = (0..curves.len()).find(|&j| {
                    !used.get(j).copied().unwrap_or(true) && curves.get(j).and_then(|c| c.ends).is_some_and(|(a, b)| near(a, end) || near(b, end))
                });
                let Some(j) = next else { break };
                if let Some(u) = used.get_mut(j) {
                    *u = true;
                }
                let Some(c) = curves.get(j) else { break };
                let Some((a, b)) = c.ends else { break };
                ids.push(c.id.clone());
                if near(a, end) {
                    pts.extend(c.points.iter().copied());
                    end = b;
                } else {
                    pts.extend(c.points.iter().rev().copied());
                    end = a;
                }
            }
        }
        loops.push((ids, pts));
    }
    let inside = |p: P2, poly: &[P2]| -> bool {
        let mut odd = false;
        for (a, b) in poly.iter().zip(poly.iter().cycle().skip(1)) {
            let (a, b) = (*a, *b);
            if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1]) {
                odd = !odd;
            }
        }
        odd
    };
    let wanted = loops
        .iter()
        .enumerate()
        .filter(|(i, (_, pts))| {
            let Some(&on) = pts.first() else { return false };
            loops.iter().enumerate().filter(|(j, (_, other))| j != i && inside(on, other)).count() % 2 == 0
        })
        .count();
    let material: Vec<Value> = loops
        .iter()
        .enumerate()
        .filter(|(i, (_, pts))| {
            let Some(&on) = pts.first() else { return false };
            let depth = loops.iter().enumerate().filter(|(j, (_, other))| j != i && inside(on, other)).count();
            depth % 2 == 0
        })
        .map(|(_, (ids, _))| ids)
        // Named by the region of the sketch it bounds, with that region's own curves: on a face,
        // the face's outline can be the very curve drawn (a boss's end face), and then the region
        // is bounded by the face's copy. A loop no region is bounded by is left out: SolidCraft
        // refuses it, and a refusal ends the whole run.
        .filter_map(|ids| {
            inspected["profiles"].as_array()?.iter().find_map(|p| {
                let cs: Vec<&str> = p["curves"].as_array()?.iter().filter_map(Value::as_str).collect();
                (!cs.is_empty() && cs.iter().all(|c| ids.iter().any(|i| same_curve(&geo, c, i)))).then(|| json!(cs))
            })
        })
        // A set of curves that bounds two regions is refused as ambiguous, ending the run.
        .filter(|cs| unique_curves(&inspected, cs))
        .collect();
    let complete = material.len() == wanted;
    if material.is_empty() {
        return Ok((json!({"type": "all"}), false));
    }
    Ok((json!({"type": "curves", "loops": material}), complete))
}

/// Adds a feature (suppressed, then switched on) and returns its error if it reports one; a
/// failed feature is deleted again.
///
/// **A safe trial from SolidCraft 0.54.0 on** (tangency-labs/solidcraft#24815, fixed by #24906;
/// decision 119): a feature that fails comes back with its error and the run carries on, and the
/// run is refused only if a failing feature is still there when it commits. On 0.53.0 and older a
/// failure here ends the whole run instead.
pub fn add_feature_checked(definition: Value) -> Result<Result<Value, String>, String> {
    let mut definition = definition;
    definition["suppressed"] = json!(true);
    let added = step("timeline.add", json!({"feature": definition}))?;
    let id = added["feature"].clone();
    step("timeline.suppress", json!({"feature": id, "suppressed": false}))?;
    let state = step("timeline.inspect", json!({"feature": id}))?;
    match state["error"].as_str() {
        None => Ok(Ok(added)),
        Some(why) => {
            step("timeline.delete", json!({"feature": id}))?;
            Ok(Err(why.to_string()))
        }
    }
}

pub use crate::builder::Params;

/// `name` as a parameter name: each run of other characters one `_`, no `_` at either end, and
/// `p_` in front unless it starts with a letter.
pub fn param_name(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with('_') {
            out.push('_');
        }
    }
    let out = out.trim_matches('_').to_string();
    if out.starts_with(|c: char| c.is_ascii_alphabetic()) { out } else { format!("p_{out}") }
}

pub fn build(ctx: &Context) -> Result<Built, String> {
    let sections = read_sections(ctx)?;
    build_from(ctx, &sections)
}

/// The feature tree from sections already read.
pub fn build_from(ctx: &Context, sections: &[SlabSection]) -> Result<Built, String> {
    let d = ctx.prism.direction.d;
    let world_axis = d.iter().filter(|v| **v == 0.0).count() == 2;
    let options = Options { fillets: ctx.fillets, keep_arcs: ctx.keep_arcs, ..Options::for_tolerance(ctx.settings.tolerance, world_axis) };
    let recipe = recipe::build(sections, options);
    if !recipe.problems.is_empty() {
        return Err(recipe.problems.join("; "));
    }
    // No extrude, no body: everything after would name a body that isn't there, and a command
    // refused for that ends the whole run (golden l-bracket, read from a side 4.6 degrees off).
    if !recipe.extrudes.iter().any(|e| e.side == Side::Base) {
        return Err("the sections read give no base extrude".to_string());
    }
    let mut params = Params::new(&ctx.settings.body_name, ctx.settings.tolerance);
    let mut features = Vec::new();
    let mut notes = Vec::new();
    let mut body = ctx.settings.body_name.clone();

    host::progress(0.45, "Building the feature tree");
    for (k, ex) in recipe.extrudes.iter().enumerate() {
        let base = ex.side == Side::Base;
        let (name, param) = if base { ("Base".to_string(), "base_height".to_string()) } else { (format!("Extrude {}", k + 1), format!("extrude_{}_height", k + 1)) };
        let sketch = if base { plan_base_sketch(ctx, &ex.loops, ex.from) } else { plan_sketch(ctx, &ex.loops, ex.sketch_level(), ex.side == Side::Up) };
        let extent = Extent { distance: Some(param.as_str().into()), direction: ExtentDirection::Positive, ..Default::default() };
        let op = Op::Extrude { sketch, extent, operation: if base { Operation::New } else { Operation::Join } };
        match builder::run(&mut params, &body, feature(&name, op), vec![length(&param, ex.height(), "extrude.height")])? {
            Outcome::Made(done) => {
                if let Some(b) = done.bodies.first() {
                    body = b.clone();
                }
                if done.dof != 0 {
                    notes.push(format!("{name}'s sketch has {} degrees of freedom left", done.dof));
                }
                features.push(json!({"feature": done.features[0], "kind": "extrude", "sketch_on": if done.on_face || base { "face or base plane" } else { "plane" }, "height_mm": round_len(ex.height()), "sketch_dof": done.dof}));
            }
            Outcome::NoProfile if base => return Err(format!("{name}'s sketch has no closed profile")),
            Outcome::NoProfile => notes.push(format!("{name} was left out: its sketch has no closed profile")),
            Outcome::Refused(why) => notes.push(format!("{name} could not be joined: {why}")),
            Outcome::NoFace(_) | Outcome::Drilled | Outcome::Empty => {}
        }
    }

    // A designer's order: the outline's rounded corners before the pockets and holes that
    // could eat into the faces beside them.
    // Corners whose round meets a rolling-ball corner are left to the blend builder, to be made
    // with the cap edges' rounds.
    let leave = crate::blend_build::for_rolling_corners(ctx, &body, &recipe.fillets, &|c, h| world(ctx, c, h))?;
    let fillets: Vec<recipe::FilletGroup> = recipe
        .fillets
        .iter()
        .zip(&leave)
        .map(|(g, l)| recipe::FilletGroup { r: g.r, edges: g.edges.iter().zip(l).filter(|(_, l)| !**l).map(|(e, _)| *e).collect() })
        .filter(|g| !g.edges.is_empty())
        .collect();
    build_fillets(ctx, &fillets, &|c, h| world(ctx, c, h), &mut params, &body, &mut features)?;
    build_pockets(ctx, &recipe.pockets, "Pocket", &mut params, &body, &mut features)?;
    build_fillets(ctx, &recipe.pocket_fillets, &|c, h| world(ctx, c, h), &mut params, &body, &mut features)?;
    build_holes(ctx, &recipe.holes, &mut params, &body, &mut features)?;
    if ctx.rounds && ctx.settings.round_edges {
        host::progress(0.8, "Rounding the edges");
        // The face model's blends first (WP3.3), then the cap edges it left measured as before.
        crate::blend_build::build(ctx, &mut params, &body, &mut features, &mut notes)?;
        crate::rounds::build(ctx, &mut params, &body, &mut features, &mut notes)?;
    }
    Ok(Built { body, features, parameters: params.0, notes, log: params.1 })
}

/// Pocket cuts, each sketched on the face it opens from; `label` names them ("Pocket 1").
pub fn build_pockets(ctx: &Context, pockets: &[recipe::Pocket], label: &str, params: &mut Params, body: &str, features: &mut Vec<Value>) -> Result<(), String> {
    for (k, pocket) in pockets.iter().enumerate() {
        let name = format!("{label} {}", k + 1);
        let sketch = plan_sketch(ctx, std::slice::from_ref(&pocket.lp), pocket.level, pocket.down);
        // Cut from the face it opens from (`timeline.add`: a cut SolidCraft refuses, on
        // second_box into a rounded body, is reported instead of ending the run; SolidCraft 0.54,
        // decision 125).
        let param = format!("{}_{}_depth", label.to_lowercase().replace(' ', "_"), k + 1);
        let declared: Vec<Parameter> = pocket.depth.map(|d| length(&param, d, "pocket.depth")).into_iter().collect();
        let extent = Extent { distance: declared.first().map(|p| Size::from(p.name.as_str())), direction: ExtentDirection::Negative, ..Default::default() };
        let op = Op::Extrude { sketch, extent, operation: Operation::Cut };
        match builder::run(params, body, feature(&name, op), declared)? {
            Outcome::Made(_) => features.push(json!({"feature": name, "kind": "pocket", "depth_mm": pocket.depth.map(round_len)})),
            Outcome::NoProfile => features.push(json!({"feature": null, "kind": "pocket (not made)", "why": "its sketch has no closed profile"})),
            Outcome::Refused(why) => features.push(json!({"feature": null, "kind": "pocket (not made)", "why": why})),
            Outcome::NoFace(_) | Outcome::Drilled | Outcome::Empty => {}
        }
    }
    Ok(())
}

/// A 90° countersink round a hole of radius `r` whose mouth is at `c` on the face at `level`: its
/// diameter on the face, when the STL has a circle of corners there larger than the hole and the
/// cone meets the hole as deep as a 90° countersink would.
fn countersink(ctx: &Context, c: P2, level: f64, down: bool, r: f64) -> Option<f64> {
    let tol = ctx.settings.tolerance.max(1e-3);
    let mouth = world(ctx, c, level);
    let into = geom::scale(ctx.prism.direction.d, if down { -1.0 } else { 1.0 });
    // Each corner near the hole: its depth below the face and its distance from the axis.
    // (Less than 3r deep and 3r out, so within 3√2 r < 4.25 r of the mouth: the grid's cube of
    // that half-width holds them, whatever the hole's direction.)
    let grid = crate::rebuild::stl_grid(ctx.mesh);
    let near: Vec<(f64, f64)> = grid
        .near(mouth, 4.25 * r + tol)
        .into_iter()
        .filter_map(|i| ctx.mesh.vertices.get(i))
        .filter_map(|v| {
            let w = geom::sub(*v, mouth);
            let h = geom::dot(w, into);
            let rad = geom::norm(geom::sub(w, geom::scale(into, h)));
            (h > -tol && h < 3.0 * r && rad < 3.0 * r).then_some((h, rad))
        })
        .collect();
    // The widest circle on the face round the hole: enough corners at one radius.
    let mut on_face: Vec<f64> = near.iter().filter(|(h, rad)| h.abs() <= tol && *rad > r + 2.0 * tol).map(|(_, rad)| *rad).collect();
    on_face.sort_by(f64::total_cmp);
    // The countersink's rim is the first ring of corners out from the hole; a face's own corners
    // round it lie at every radius, so a run of radii that spreads is not a ring.
    let top = on_face
        .chunk_by(|a, b| (b - a).abs() <= tol)
        .find(|g| g.len() >= 6 && g.last().zip(g.first()).is_some_and(|(hi, lo)| hi - lo <= 2.0 * tol))
        .and_then(|g| g.get(g.len() / 2).copied())?;
    // The cone itself: facets between that circle and the hole, sloping at 45° to the axis, with
    // most of the area a 90° cone there has. A circle alone is not enough: a boss round the hole
    // puts one on the face too (the flange and plate-boss tests).
    let depth = top - r;
    let mut sloped = 0.0;
    for t in 0..ctx.mesh.triangles.len() {
        let (Some((n, area)), Some(corners)) = (ctx.mesh.normal_area(t), ctx.mesh.corners(t)) else { continue };
        if (geom::dot(n, into).abs() - std::f64::consts::FRAC_1_SQRT_2).abs() > 0.05 {
            continue;
        }
        let w = geom::sub(geom::scale(geom::add(geom::add(corners[0], corners[1]), corners[2]), 1.0 / 3.0), mouth);
        let h = geom::dot(w, into);
        let rad = geom::norm(geom::sub(w, geom::scale(into, h)));
        if h > -tol && h < depth + tol && rad > r - tol && rad < top + tol && (rad - (top - h)).abs() <= 2.0 * tol + 0.02 * top {
            sloped += area;
        }
    }
    let cone = std::f64::consts::PI * (top * top - r * r) * std::f64::consts::SQRT_2;
    (depth > tol && sloped >= 0.8 * cone).then_some(crate::rebuild::round_len(profile::snap(2.0 * top, 1e-3)))
}

/// A hole group's radius, counterbore, depth and countersink.
type HoleSizes = (f64, Option<(f64, f64)>, Option<f64>, Option<f64>);

/// Hole features for each group, with their patterns. Groups of equal holes share their sizes.
pub fn build_holes(ctx: &Context, groups: &[recipe::HoleGroup], params: &mut Params, body: &str, features: &mut Vec<Value>) -> Result<(), String> {
    // The sizes of each group made, and its parameters as SolidCraft names them: an equal group
    // after it (another ring of the same holes) uses the same ones.
    let mut sized: Vec<(HoleSizes, Vec<(String, String)>)> = Vec::new();
    for (k, g) in groups.iter().enumerate() {
        let n = k + 1;
        // A degenerate circle (a sliver cut through a corner) is no hole; SolidCraft would refuse it.
        if g.r < 1e-3 {
            continue;
        }
        let d = ctx.prism.direction.d;
        // A countersink the sections can't see (its cone is neither wall nor cap): read from the
        // STL round each hole's mouth, the same at every hole of the group (golden
        // countersunk-strip).
        let cs = if g.cb.is_none() {
            let found: Vec<Option<f64>> = g.centers.iter().map(|c| countersink(ctx, *c, g.level, g.down, g.r)).collect();
            match found.first().copied().flatten() {
                Some(d) if found.iter().all(|f| f.is_some_and(|x| (x - d).abs() < 2.0 * ctx.settings.tolerance)) => Some(d),
                _ => None,
            }
        } else {
            None
        };
        let p = |what: &str, value: f64, role: &str| length(&format!("hole_{n}_{what}"), value, role);
        let mut declared = vec![p("diameter", 2.0 * g.r, "hole.diameter")];
        declared.extend(g.depth.map(|v| p("depth", v, "hole.depth")));
        declared.extend(cs.map(|v| p("cs_diameter", v, "hole.countersink_diameter")));
        if let Some((cb_r, cb_depth)) = g.cb {
            declared.extend([p("cb_diameter", 2.0 * cb_r, "hole.counterbore_diameter"), p("cb_depth", cb_depth, "hole.counterbore_depth")]);
        }
        let sizes: HoleSizes = (g.r, g.cb, g.depth, cs);
        let shared = sized.iter().find(|(s, _)| *s == sizes).map(|(_, names)| names.clone());
        if shared.is_some() {
            declared.clear();
        }
        let named = |what: &str| {
            let of = shared.iter().flatten().find(|(w, _)| w == what).map(|(_, name)| name.clone());
            Size::Expr(of.unwrap_or_else(|| param_name(&format!("hole_{n}_{what}"))))
        };
        // Where the holes start: the pattern's seed, or each hole; the face they start on faces
        // against the drill, and holes in no pattern are sketched on it.
        let (at, pattern, face) = match &g.pattern {
            Pattern::Grid { seed, dir1, count1, spacing1, dir2 } => {
                declared.push(p("spacing_1", *spacing1, "pattern.spacing"));
                declared.extend(dir2.map(|(_, _, sp2)| p("spacing_2", sp2, "pattern.spacing")));
                let grid = program::Pattern::Grid {
                    dir1: vector(ctx, *dir1),
                    count1: *count1 as u32,
                    spacing1: named("spacing_1"),
                    dir2: dir2.map(|(d2, _, _)| vector(ctx, d2)),
                    count2: dir2.map(|(_, c2, _)| c2 as u32),
                    spacing2: dir2.map(|_| named("spacing_2")),
                };
                (vec![world(ctx, *seed, g.level)], Some(grid), None)
            }
            Pattern::Circular { seed, center, count } => {
                let axis = Axis { origin: world(ctx, *center, g.level), dir: d };
                (vec![world(ctx, *seed, g.level)], Some(program::Pattern::Circular { axis, count: *count as u32, angle: None }), None)
            }
            Pattern::Points if g.centers.len() == 1 => (vec![world(ctx, g.centers[0], g.level)], None, None),
            Pattern::Points => {
                let tol = (0.2 * ctx.settings.tolerance).max(1e-4);
                (g.centers.iter().map(|c| world(ctx, *c, g.level)).collect(), None, prism::cap_point(ctx.mesh, d, g.level, g.down, tol))
            }
        };
        let hole = program::Hole {
            at,
            direction: Some(geom::scale(d, if g.down { -1.0 } else { 1.0 })),
            diameter: named("diameter"),
            depth: g.depth.map(|_| named("depth")),
            counterbore: g.cb.map(|_| program::Counterbore { diameter: named("cb_diameter"), depth: named("cb_depth") }),
            countersink: cs.map(|_| program::Countersink { diameter: named("cs_diameter"), angle: 90.0.into() }),
            tip_angle: None,
            pattern,
            plane: Some(level_frame(ctx, g.level, g.down)),
            face,
        };
        let id = format!("Hole {n}");
        let named_before = params.1.names.len();
        let made = builder::run(params, body, Feature { name: None, ..feature(&id, Op::Hole(hole)) }, declared)?;
        match made {
            Outcome::Made(done) => {
                if shared.is_none() {
                    let prefix = format!("hole_{n}_");
                    let own = &params.1.names[named_before..];
                    sized.push((sizes, own.iter().filter_map(|(from, to)| Some((from.strip_prefix(&prefix)?.to_string(), to.clone()))).collect()));
                }
                features.push(json!({"feature": done.features[0], "kind": if g.cb.is_some() { "counterbored hole" } else if cs.is_some() { "countersunk hole" } else { "hole" }, "diameter_mm": round_len(2.0 * g.r), "depth_mm": g.depth.map(round_len), "count": g.centers.len()}));
                if let Some(copies) = done.features.get(1) {
                    let kind = if matches!(g.pattern, Pattern::Circular { .. }) { "circular pattern" } else { "rectangular pattern" };
                    features.push(json!({"feature": copies, "kind": kind}));
                }
            }
            Outcome::NoFace(at) => features.push(json!({"feature": null, "kind": "hole (not made)", "diameter_mm": round_len(2.0 * g.r), "count": g.centers.len(), "why": format!("the face it starts on is not in the rebuild there, at {:?}", round3(at))})),
            Outcome::Drilled | Outcome::NoProfile | Outcome::Refused(_) | Outcome::Empty => {}
        }
    }

    Ok(())
}

/// One Fillet feature per radius; `place` puts each edge's corner and height in the world.
///
/// A radius SolidCraft refuses is tried again corner by corner (the edges of all slabs at one
/// sharp corner together), so one bad corner doesn't take the others' fillets with it. Each
/// corner still refused is listed with its point in the plane (`corners`), for the build to keep
/// it as an arc next time (decision 126).
pub fn build_fillets(
    _ctx: &Context,
    groups: &[recipe::FilletGroup],
    place: &dyn Fn(P2, f64) -> V3,
    params: &mut Params,
    body: &str,
    features: &mut Vec<Value>,
) -> Result<(), String> {
    let try_one = |name: String, param: String, r: f64, edges: &[(P2, f64)], params: &mut Params| -> Result<Result<usize, String>, String> {
        let picks: Vec<EdgeRef> = edges.iter().map(|(c, h)| EdgeRef::Point(round3(place(*c, *h)))).collect();
        let op = Op::Fillet(program::Fillet::new(picks, Size::Expr(param_name(&param))));
        Ok(match builder::run(params, body, feature(&name, op), vec![length(&param, r, "fillet.radius")])? {
            Outcome::Made(_) => Ok(edges.len()),
            other => Err(refusal(other)),
        })
    };
    for (k, g) in groups.iter().enumerate() {
        let name = format!("Fillet {}", k + 1);
        let why = match try_one(name.clone(), format!("fillet_{}_radius", k + 1), g.r, &g.edges, params)? {
            Ok(n) => {
                features.push(json!({"feature": name, "kind": "fillet", "radius_mm": round_len(g.r), "edges": n}));
                continue;
            }
            Err(why) => why,
        };
        let corners = corner_groups(&g.edges);
        if corners.len() < 2 {
            features.push(json!({"feature": null, "kind": "fillet (not made)", "radius_mm": round_len(g.r), "why": why, "corners": corners.iter().map(|(c, _)| round3_2(*c)).collect::<Vec<_>>()}));
            continue;
        }
        let mut refused: Vec<P2> = Vec::new();
        let mut last = why;
        for (j, (corner, edges)) in corners.iter().enumerate() {
            let name = format!("Fillet {}.{}", k + 1, j + 1);
            match try_one(name.clone(), format!("fillet_{}_{}_radius", k + 1, j + 1), g.r, edges, params)? {
                Ok(n) => features.push(json!({"feature": name, "kind": "fillet", "radius_mm": round_len(g.r), "edges": n})),
                Err(why) => {
                    refused.push(*corner);
                    last = why;
                }
            }
        }
        if !refused.is_empty() {
            features.push(json!({"feature": null, "kind": "fillet (not made)", "radius_mm": round_len(g.r), "why": last, "corners": refused.iter().map(|c| round3_2(*c)).collect::<Vec<_>>()}));
        }
    }
    Ok(())
}

/// The edges grouped by their sharp corner in the plane (the same corner in several slabs is
/// one vertical run of edges), in the order first met.
fn corner_groups(edges: &[(P2, f64)]) -> Vec<(P2, Vec<(P2, f64)>)> {
    let mut out: Vec<(P2, Vec<(P2, f64)>)> = Vec::new();
    for &(c, h) in edges {
        match out.iter_mut().find(|(k, _)| (k[0] - c[0]).hypot(k[1] - c[1]) < stlr_core::profile::KEEP_WITHIN) {
            Some((_, v)) => v.push((c, h)),
            None => out.push((c, vec![(c, h)])),
        }
    }
    out
}

fn round3_2(p: P2) -> [f64; 2] {
    [(p[0] * 1e3).round() / 1e3, (p[1] * 1e3).round() / 1e3]
}

/// A parameter's unit, from its name: angles are named `…angle`, a part's second `…angle_2` and so
/// on, and kept in degrees; every other parameter is a length.
pub fn unit_of(name: &str) -> &'static str {
    let base = name.trim_end_matches(|c: char| c.is_ascii_digit());
    let base = if base.len() < name.len() { base.strip_suffix('_').unwrap_or(name) } else { name };
    if base.ends_with("angle") { "deg" } else { "mm" }
}

/// The flex test: each named parameter changed on its own (+10%), rebuilt in a copy of the
/// design; a change that makes a feature fail is reported, or that breaks one SolidCraft still
/// builds ([`broken`]). Every parameter is tried, as many at a time as [`FLEX_MS`] leaves room for;
/// `untried` names the rest (#83).
pub fn flex(parameters: &[(String, f64)]) -> Result<Value, crate::craft::plugin::types::PluginError> {
    if parameters.is_empty() {
        return Ok(Value::Null);
    }
    let variants: Vec<Value> = parameters
        .iter()
        .map(|(name, v)| {
            let unit = unit_of(name);
            json!({"name": format!("{name} +10%"), "set": {name.as_str(): format!("{} {unit}", round_len(v * 1.1))}})
        })
        .collect();
    let mut replies: Vec<Value> = Vec::new();
    let mut tried = 0;
    while tried < variants.len() {
        let n = batch(tried, spent(&replies)).min(variants.len() - tried);
        if n == 0 {
            break;
        }
        host::progress(0.9 + 0.1 * tried as f32 / variants.len() as f32, &format!("Trying the sizes ({} of {})", tried + n, variants.len()));
        replies.push(host::run("inspect.parameter_variants", &json!({"variants": variants[tried..tried + n]}))?);
        tried += n;
    }
    let untried: Vec<&str> = parameters[tried..].iter().map(|(name, _)| name.as_str()).collect();
    let mut all = joined(replies);
    // The features whose change warned: what each warns of as built.
    let mut warned: Vec<u64> = all["results"].as_array().into_iter().flatten().flat_map(|r| r["diagnostics"]["warned"].as_array().into_iter().flatten()).filter_map(|w| w["feature"].as_u64()).collect();
    warned.sort_unstable();
    warned.dedup();
    if !warned.is_empty() {
        let as_built = host::run("timeline.inspect", &json!({"features": warned}))?;
        for r in all["results"].as_array_mut().into_iter().flatten() {
            let broke = broken(r, &as_built["features"]);
            if !broke.is_empty() {
                r["ok"] = json!(false);
                r["broke"] = json!(broke);
            }
        }
    }
    if !untried.is_empty() {
        all["untried"] = json!(untried);
    }
    Ok(all)
}

/// The time the flex test's rebuilds may take, in ms (decisions 83-p1.1 and 9-p17.18).
const FLEX_MS: f64 = 60_000.0;

/// How many variants the next call takes, after `tried` took `spent` ms: as many as fit in the rest
/// of [`FLEX_MS`] at that pace, and none when no more do. The first call is a few, to learn it.
fn batch(tried: usize, spent: f64) -> usize {
    if tried == 0 {
        return FIRST;
    }
    let each = (spent / tried as f64).max(1.0);
    (((FLEX_MS - spent) / each).floor().max(0.0) as usize).min(VARIANTS)
}

/// The variants of the first call, whatever they take.
const FIRST: usize = 4;

/// The time the variants of `replies` took to rebuild, in ms.
fn spent(replies: &[Value]) -> f64 {
    replies.iter().filter_map(|r| r["results"].as_array()).flatten().filter_map(|x| x["ms"].as_f64()).sum()
}

/// The variants SolidCraft takes in one `inspect.parameter_variants` call.
const VARIANTS: usize = 12;

/// The warnings of a list of features, each with its feature's name, less the numbers in it (a
/// place moves with the sizes).
fn warnings(features: &Value) -> Vec<(&str, String)> {
    let text = |w: &str| w.chars().filter(|c| !c.is_ascii_digit()).collect();
    features.as_array().into_iter().flatten().filter_map(|f| Some((f["name"].as_str()?, text(f["warning"].as_str()?)))).collect()
}

/// The features that a changed size breaks though SolidCraft builds them: each with a warning it
/// doesn't give in the design `as_built`, a list of its features (decisions 131-p1.1 and
/// 131-p1.2). A cut that no longer reaches the part, a lug that comes loose or an outline that
/// crosses itself is a warning there, not a failure.
fn broken(changed: &Value, as_built: &Value) -> Vec<String> {
    let own = warnings(as_built);
    let mut out: Vec<String> = Vec::new();
    for w in warnings(&changed["diagnostics"]["warned"]) {
        if !own.contains(&w) && !out.iter().any(|n| n == w.0) {
            out.push(w.0.to_string());
        }
    }
    out
}

/// The replies of several calls as one: the first's, with every call's results.
fn joined(replies: Vec<Value>) -> Value {
    let mut replies = replies.into_iter();
    let mut all = replies.next().unwrap_or(Value::Null);
    for mut more in replies {
        if let (Some(a), Some(b)) = (all["results"].as_array_mut(), more["results"].as_array_mut()) {
            a.append(b);
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::{FIRST, FLEX_MS, VARIANTS, batch, broken, joined, param_name, spent, tilted, unit_of};
    use serde_json::json;

    #[test]
    fn the_flex_test_keeps_to_its_time() {
        assert_eq!(batch(0, 0.0), FIRST);
        // A small part: every call is full. One of 13 s a change: no more than the minute holds.
        assert_eq!(batch(FIRST, 40.0), VARIANTS);
        assert_eq!(batch(4, 40_000.0), 2);
        assert_eq!(batch(4, FLEX_MS), 0);
        assert_eq!(batch(4, 90_000.0), 0);
        // No times in the reply: every parameter is tried.
        assert_eq!(batch(4, 0.0), VARIANTS);
    }

    #[test]
    fn a_second_angle_is_an_angle_too() {
        assert!(["base_angle", "slot_1_angle", "slot_1_angle_2", "boss_1_draft_angle", "base_angle_12"].iter().all(|n| unit_of(n) == "deg"));
        assert!(["base_length_2", "hole_1_spacing2", "wall_thickness", "angle_1_length", "base_2"].iter().all(|n| unit_of(n) == "mm"));
    }

    #[test]
    fn the_flex_tests_calls_are_one_reply_with_every_result() {
        let reply = |names: &[&str]| json!({"baseline": {"bodies": 1}, "results": names.iter().map(|n| json!({"name": n, "ok": true})).collect::<Vec<_>>()});
        let all = joined(vec![reply(&["a", "b"]), reply(&["c"])]);
        assert_eq!(all, reply(&["a", "b", "c"]));
        assert_eq!(joined(vec![reply(&["a"])]), reply(&["a"]));
        // Their time is the rebuilds' together.
        assert_eq!(spent(&[json!({"results": [{"ms": 1.5}, {"ms": 2.0, "ok": false}]}), json!({"results": [{"ms": 4.0}]})]), 7.5);
        assert_eq!(spent(&[]), 0.0);
    }

    #[test]
    fn a_change_that_warns_of_something_new_breaks_that_feature() {
        let reply = |warned: &[(&str, &str)]| json!({"ok": true, "diagnostics": {"failed": [], "warned": warned.iter().map(|(n, w)| json!({"name": n, "warning": w})).collect::<Vec<_>>()}});
        let changed = reply(&[
            ("Slot 1", "the cut removes no material"),
            ("Slot 1 pattern", "3 of 3 cut copies remove no material"),
            ("Slot 1", "the profile is cut by another curve"),
            ("Chamfer 1", "4 edges are still sharp; a point on each: (66.000, 0.000)"),
        ]);
        // The chamfer's warning is the design's own: only its places have moved.
        let built = json!([{"name": "Slot 1", "warning": null}, {"name": "Chamfer 1", "warning": "4 edges are still sharp; a point on each: (60.000, 0.000)"}]);
        assert_eq!(broken(&changed, &built), ["Slot 1", "Slot 1 pattern"]);
        assert_eq!(broken(&changed, &json!([])).len(), 3);
        assert!(broken(&reply(&[]), &built).is_empty());
    }

    #[test]
    fn only_a_plane_square_to_no_axis_is_tilted() {
        assert!(!tilted([0.0, 0.0, 1.0]));
        assert!(!tilted([-1.0, 0.0, 0.0]));
        // Square to Y but turned 30 degrees about it (golden end-cap-drain's refused section).
        assert!(tilted([-0.5, 0.0, 0.866_025_403_784_438_6]));
        assert!(tilted([0.577, 0.577, 0.577]));
    }

    #[test]
    fn parameter_names_are_ones_solidcraft_takes() {
        assert_eq!(param_name("(0.98, 0.00, 0.17)_pocket_1_depth"), "p_0_98_0_00_0_17_pocket_1_depth");
        assert_eq!(param_name("pocket_1_depth"), "pocket_1_depth");
        assert_eq!(param_name("Side pocket 2"), "Side_pocket_2");
    }

    #[test]
    fn a_line_between_one_point_and_itself_is_too_short() {
        assert!(super::too_short([12.5, 3.0], [12.5, 3.0]));
        assert!(super::too_short([12.5, 3.0], [12.5, 3.0000005]));
        assert!(!super::too_short([12.5, 3.0], [12.5, 3.00001]));
    }
}
