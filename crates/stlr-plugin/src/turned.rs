//! Milestone M3: turned parts. One revolve of the half profile most section angles agree on,
//! its rounded corners as Fillet features, then the holes drilled along the axis (bolt circles)
//! read the M2 way. Whatever else the part has (lugs, flats) is left for the report.

use serde_json::json;
use stlr_core::fit;
use stlr_core::geom::{self, V3};
use stlr_core::profile::{self, Loop, P2, Seg};
use stlr_core::program::{self, Plane, WorldPlane};
use stlr_core::recipe::{self, FilletGroup, Options};
use stlr_core::revolve::{self, Axis};

use crate::builder::{self, Outcome};
use crate::features::{self, Params, step};
use crate::host;
use crate::rebuild::{Built, Context, round3};

/// How far apart two fitted curve ends may be and still join.
const CHAIN: f64 = 1e-4;

/// How far past the profile's boundary a cut's sides along it are pushed (mm, at least the
/// tolerance).
const CUT_CLEARANCE: f64 = 0.05;

/// `lp` (lines only; anything else is returned as it is) with each side that lies on one of
/// `reference`'s boundaries moved `by` outward, away from `lp`'s inside, and its corners where
/// the moved and unmoved sides meet again.
fn clear_of(lp: &Loop, reference: &[Loop], by: f64) -> Loop {
    if lp.segs.iter().any(|s| !matches!(s, profile::Seg::Line { .. })) {
        return lp.clone();
    }
    let lp = if lp.signed_area() < 0.0 { lp.reversed() } else { lp.clone() };
    let on = |p: P2| reference.iter().any(|r| r.boundary_distance(p) <= 0.5 * by);
    // Each side as a point and direction, moved when it lies on the reference.
    let lines: Vec<(P2, P2)> = lp
        .segs
        .iter()
        .map(|s| {
            let (a, b) = (s.start(), s.end());
            let d = [b[0] - a[0], b[1] - a[1]];
            let len = d[0].hypot(d[1]).max(1e-12);
            let m = [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])];
            // Outward of a counter-clockwise loop is to the right of each side.
            let shift = if on(a) && on(b) && on(m) { by } else { 0.0 };
            ([a[0] + shift * d[1] / len, a[1] - shift * d[0] / len], [d[0] / len, d[1] / len])
        })
        .collect();
    let n = lines.len();
    let mut corners: Vec<P2> = Vec::with_capacity(n);
    for k in 0..n {
        let (Some(&(p, u)), Some(&(q, v))) = (lines.get((k + n - 1) % n), lines.get(k)) else { return lp };
        let cross = u[0] * v[1] - u[1] * v[0];
        if cross.abs() < 1e-9 {
            // Straight on: the corner stays where the side starts.
            corners.push(q);
            continue;
        }
        let t = ((q[0] - p[0]) * v[1] - (q[1] - p[1]) * v[0]) / cross;
        corners.push([p[0] + t * u[0], p[1] + t * u[1]]);
    }
    Loop { segs: (0..n).filter_map(|k| Some(profile::Seg::Line { a: *corners.get(k)?, b: *corners.get((k + 1) % n)? })).collect() }
}

/// A lug's sector across the axis: its middle angle, its angular width and its area.
type Sector = (f64, f64, f64);

/// How many candidate lug sector sets (one per height read) are tried, each with one section
/// through the axis.
const LUG_TRIES: usize = 6;

/// Angles the profile is read at, in degrees: off the round numbers holes are usually at.
const ANGLES: [f64; 8] = [7.0, 52.0, 97.0, 142.0, 187.0, 232.0, 277.0, 322.0];

fn world_axis(v: V3) -> Option<&'static str> {
    match v {
        [1.0, 0.0, 0.0] => Some("X"),
        [0.0, 1.0, 0.0] => Some("Y"),
        [0.0, 0.0, 1.0] => Some("Z"),
        _ => None,
    }
}

pub fn build(ctx: &Context, axis: &Axis) -> Result<Built, String> {
    let d = axis.d;
    let tol = ctx.settings.tolerance;
    let positions = world_axis(d).is_some();
    let options = Options::for_tolerance(tol, positions);
    let origin = if positions { axis.origin.map(|v| profile::snap(v, options.snap)) } else { axis.origin };
    let (ex, ey) = stlr_core::prism::sketch_frame(d);

    // Refit arcs to the STL's vertices turned into the profile plane (radius, height): exact for
    // every surface that turns about the axis.
    let pts: Vec<V3> = ctx
        .mesh
        .vertices
        .iter()
        .map(|v| {
            let w = geom::sub(*v, origin);
            let h = geom::dot(w, d);
            [geom::norm(geom::sub(w, geom::scale(d, h))), h, 0.0]
        })
        .collect();
    let projected = fit::Projected::from_points(pts);
    let band = (0.5 * tol).max(0.01);
    // The half profile at each angle, and the one most of them agree on.
    let mut halves: Vec<Vec<Loop>> = Vec::new();
    for (k, deg) in ANGLES.iter().enumerate() {
        host::progress(0.1 + 0.3 * k as f32 / ANGLES.len() as f32, &format!("Reading the profile at {deg}°"));
        let t = deg.to_radians();
        let e = geom::add(geom::scale(ex, t.cos()), geom::scale(ey, t.sin()));
        let Some(inspected) = features::section(ctx, origin, e, d, "STL profile", ctx.reference)? else { continue };
        // An angle whose section doesn't close or crosses the axis on a curve is skipped.
        if let Some(h) = profile::chain(features::segments(&inspected), CHAIN).and_then(|loops| revolve::half(&loops, 1e-4)) {
            halves.push(h.iter().map(|lp| fit::refit_profile(lp, &projected, band)).collect());
        }
    }
    // The profile from the faces that turn about the axis (WP2.3): exact, and blind to holes,
    // lugs and flats. The sections' vote is the fallback.
    let mut notes = Vec::new();
    let mut params = Params::new(&ctx.settings.body_name, ctx.settings.tolerance);
    let same = |a: &[Loop], b: &[Loop]| a.len() == b.len() && a.iter().all(|x| b.iter().any(|y| x.same(y, options.same)));
    let voted = revolve::majority(&halves, options.same).and_then(|(b, v)| halves.get(b).cloned().map(|h| (h, v)));
    // The sections across the axis: for joining rings the faces give apart, and for the holes.
    host::progress(0.42, "Reading the sections across the axis");
    let sections = features::read_sections(ctx);
    let frame = Frame { origin, d, ex, options, band, positions };
    let mut bridges: Vec<serde_json::Value> = Vec::new();
    let mut from_faces: Option<(Vec<Loop>, Revolved, String)> = None;
    match profile_from_faces(ctx, origin, d) {
        Ok(h) => {
            let agree = halves.iter().filter(|x| same(x, &h)).count();
            let agreed = format!("faces ({agree} of {} sections agree)", halves.len());
            let checkpoint = step("edit.checkpoint", json!({}))?["checkpoint"].clone();
            let mark = params.mark();
            let r = revolve_profile(ctx, &frame, &h, &mut params)?;
            if r.bodies.len() == 1 {
                step("edit.restore_checkpoint", json!({"checkpoint": checkpoint, "forget": true}))?;
                from_faces = Some((h, r, agreed));
            } else {
                // Rings joined by material that doesn't turn (spokes, webs): joined by the STL's
                // own sections across the axis where they cross the gap between the rings.
                let joined = match &sections {
                    Ok(secs) => bridge(ctx, secs, &h, &frame, &r.bodies, false, &mut params)?,
                    Err(_) => None,
                };
                match joined {
                    Some(made) => {
                        bridges = made;
                        step("edit.restore_checkpoint", json!({"checkpoint": checkpoint, "forget": true}))?;
                        let body = r.bodies.first().cloned().unwrap_or_default();
                        from_faces = Some((h, Revolved { bodies: vec![body], ..r }, format!("{agreed}; {} rings joined by sections across the axis", 1 + bridges.len().min(1))));
                    }
                    None => {
                        step("edit.restore_checkpoint", json!({"checkpoint": checkpoint}))?;
                        params.restore(mark);
                        notes.push(format!("the faces give {} separate rings, and no section across the axis joins them: the profile was voted from sections", r.bodies.len()));
                    }
                }
            }
        }
        Err(why) => notes.push(format!("the profile was voted from sections, not read from faces: {why}")),
    }
    let (half, revolved, agreed_by) = match (from_faces, voted) {
        (Some(x), _) => x,
        (None, Some((h, v))) => {
            let r = revolve_profile(ctx, &frame, &h, &mut params)?;
            (h, r, format!("{v} of {}", halves.len()))
        }
        (None, None) => return Err("no profile: none from the faces, and no section through the axis could be read".into()),
    };
    let faces_used = agreed_by.starts_with("faces");
    let Revolved { loops, fillets, chamfers, sketch_dof: dof, feature, bodies } = revolved;
    let body = bodies.first().cloned().unwrap_or_else(|| ctx.settings.body_name.clone());
    let place = |p: P2| geom::add(origin, geom::add(geom::scale(ex, p[0]), geom::scale(d, p[1])));
    let mut features_out = vec![json!({
        "feature": feature,
        "kind": "revolve",
        "sketch_dof": dof,
        "profile_agreed_by": agreed_by,
        "profile": loops.iter().map(describe_loop).collect::<Vec<_>>(),
        "profiles_read": halves.iter().map(|h| h.iter().map(describe_loop).collect::<Vec<_>>()).collect::<Vec<_>>(),
    })];
    let bridges_none = bridges.is_empty();
    features_out.extend(bridges);
    if dof != 0 && !crate::features::loose() {
        notes.push(format!("the profile sketch has {dof} degrees of freedom left"));
    }
    features::build_fillets(ctx, &fillets, &|c, _| place(c), &mut params, &body, &mut features_out)?;
    build_chamfers(&chamfers, &|c| place(c), &mut params, &body, &mut features_out)?;

    // Material across a gap of a profile that is already one body (the user's HYDRO_4: four
    // spokes at the bottom between the inner tube and the wall, 3% of its volume): the same
    // sections across the axis, kept only if they bring the rebuild closer to the STL.
    if let (Ok(secs), true, true) = (&sections, faces_used, bridges_none) {
        let before = crate::rebuild::check_quick(ctx.mesh, &body, tol).map_err(|e| format!("check failed: {e:?}"))?;
        let checkpoint = step("edit.checkpoint", json!({}))?["checkpoint"].clone();
        let mark = params.mark();
        let made = bridge(ctx, secs, &half, &frame, std::slice::from_ref(&body), true, &mut params)?.unwrap_or_default();
        let better = !made.is_empty() && {
            let after = crate::rebuild::check_quick(ctx.mesh, &body, tol).map_err(|e| format!("check failed: {e:?}"))?;
            score(&after) < score(&before)
        };
        if better {
            step("edit.restore_checkpoint", json!({"checkpoint": checkpoint, "forget": true}))?;
            features_out.extend(made);
        } else {
            step("edit.restore_checkpoint", json!({"checkpoint": checkpoint}))?;
            params.restore(mark);
            if !made.is_empty() {
                notes.push(format!("{} section(s) across the axis with material between the profile's walls were tried and taken out again: no closer to the STL", made.len()));
            }
        }
    }

    // Holes along the axis, off it: read from the sections across the axis, as for 2.5D parts.
    host::progress(0.65, "Reading holes along the axis");
    match sections {
        Ok(sections) => {
            let recipe = recipe::build(&sections, options);
            let axis_uv = [geom::dot(origin, ctx.prism.x_dir), geom::dot(origin, ctx.prism.y_dir)];
            let off_axis: Vec<recipe::HoleGroup> = recipe
                .holes
                .into_iter()
                .filter(|g| g.centers.iter().all(|c| dist2(*c, axis_uv).sqrt() > g.r.max(tol)))
                .collect();
            features::build_holes(ctx, &off_axis, &mut params, &body, &mut features_out)?;
            // Kept only if they bring the rebuild closer to the STL on average: lugs with a
            // ramp or a twist are not prisms, and a prism for them can add more than it fixes.
            let before = crate::rebuild::check_quick(ctx.mesh, &body, tol).map_err(|e| format!("check failed: {e:?}"))?;
            let checkpoint = step("edit.checkpoint", json!({}))?["checkpoint"].clone();
            let (kept_features, kept_params) = (features_out.len(), params.mark());
            let lug_heights = bump_heights(&halves, &half, band.max(options.same));
            build_lugs(ctx, &sections, &lug_heights, axis_uv, origin, &half, options, band, &projected, &mut params, &body, &mut features_out, &mut notes)?;
            if features_out.len() > kept_features {
                let after = crate::rebuild::check_quick(ctx.mesh, &body, tol).map_err(|e| format!("check failed: {e:?}"))?;
                if score(&after) >= score(&before) {
                    step("edit.restore_checkpoint", json!({"checkpoint": checkpoint}))?;
                    features_out.truncate(kept_features);
                    params.restore(kept_params);
                    notes.push(format!(
                        "material inside the bore (lugs) was tried as straight extrudes and taken out again: it made the rebuild further from the STL on average ({:.4} mm against {:.4} mm), so it is not a straight prism",
                        score(&after),
                        score(&before)
                    ));
                } else {
                    step("edit.restore_checkpoint", json!({"checkpoint": checkpoint, "forget": true}))?;
                }
            }
        }
        Err(why) => notes.push(format!("holes along the axis were not read: {why}")),
    }

    // Blends the profile doesn't hold (WP3.4): rounds and chamfers along lugs, slots and spokes,
    // from the face model, as on the other routes. Kept only if they bring the rebuild closer.
    // (Only the user's setting: a turned choice's `rounds` is the 2.5D rounded route's flag.)
    if ctx.settings.round_edges {
        host::progress(0.8, "Rounding and chamfering edges");
        let before = crate::rebuild::check_quick(ctx.mesh, &body, tol).map_err(|e| format!("check failed: {e:?}"))?;
        let checkpoint = step("edit.checkpoint", json!({}))?["checkpoint"].clone();
        let (kept_features, kept_params, kept_notes) = (features_out.len(), params.mark(), notes.len());
        let made = crate::blend_build::build(ctx, &mut params, &body, &mut features_out, &mut notes)?;
        let keep = features_out.len() > kept_features && {
            let after = crate::rebuild::check_quick(ctx.mesh, &body, tol).map_err(|e| format!("check failed: {e:?}"))?;
            let better = score(&after) < score(&before);
            if !better {
                notes.truncate(kept_notes);
                notes.push(format!(
                    "{made} blend(s) along edges off the profile were tried and taken out again: no closer to the STL ({:.4} mm against {:.4} mm)",
                    score(&after),
                    score(&before)
                ));
            }
            better
        };
        if keep {
            step("edit.restore_checkpoint", json!({"checkpoint": checkpoint, "forget": true}))?;
        } else {
            step("edit.restore_checkpoint", json!({"checkpoint": checkpoint}))?;
            features_out.truncate(kept_features);
            params.restore(kept_params);
        }
    }
    Ok(Built { body, features: features_out, parameters: params.0, notes, log: params.1 })
}

/// The half profile from the faces turning about the axis: loops that are apart revolve into
/// separate bodies (rings joined by spokes, which don't turn), which [`bridge`] joins.
fn profile_from_faces(ctx: &Context, origin: V3, d: V3) -> Result<Vec<Loop>, String> {
    let all: Vec<usize> = (0..ctx.mesh.triangles.len()).collect();
    let found = crate::rebuild::stl_blends(ctx.mesh, all, crate::blend_build::FACE_WORK);
    let (piece, model, _) = &*found;
    let loops = stlr_core::turn_faces::half_profile(piece, model, origin, d, ctx.settings.tolerance)?;
    Ok(loops)
}

/// What the profile is revolved with: the axis frame and the snapping.
struct Frame {
    origin: V3,
    d: V3,
    ex: V3,
    options: Options,
    band: f64,
    positions: bool,
}

/// A revolved profile: its loops as drawn (rounded corners taken out), the corners to round
/// afterwards, the sketch's degrees of freedom, the feature's name and the bodies it made.
struct Revolved {
    loops: Vec<Loop>,
    fillets: Vec<FilletGroup>,
    /// Equal-leg chamfers, by size (`r` is the leg).
    chamfers: Vec<FilletGroup>,
    sketch_dof: i64,
    feature: serde_json::Value,
    bodies: Vec<String>,
}

/// Revolves `half` about the axis: its rounded corners taken out for Fillet features, its values
/// snapped to round numbers.
fn revolve_profile(ctx: &Context, f: &Frame, half: &[Loop], params: &mut Params) -> Result<Revolved, String> {
    let (origin, d, ex, options, band, positions) = (f.origin, f.d, f.ex, f.options, f.band, f.positions);
    let mut loops = Vec::new();
    let mut fillets = Vec::new();
    let mut chamfers = Vec::new();
    for lp in half {
        let (sharp, found) = if lp.circle().is_some() || !ctx.fillets { (lp.clone(), Vec::new()) } else { profile::remove_fillets_keeping(lp, &ctx.keep_arcs) };
        // Square corners cut at 45° become Chamfer features too (WP3.4); one SolidCraft refuses
        // is kept drawn, as a refused fillet is kept an arc.
        let (sharp, cut) = if lp.circle().is_some() || !ctx.fillets { (sharp, Vec::new()) } else { profile::remove_chamfers_keeping(&sharp, &ctx.keep_arcs, 1e-3) };
        let moves = options.moves.max(band);
        let Some(snapped) = profile::snap_loop(&sharp, options.snap, moves, positions).or_else(|| profile::snap_loop(&sharp, 0.0, moves, positions)) else {
            // Keep the loop as read, rounded corners and all.
            loops.push(lp.clone());
            continue;
        };
        let joints: Vec<P2> = snapped.segs.iter().map(profile::Seg::end).collect();
        for f in found {
            let corner = joints
                .iter()
                .copied()
                .min_by(|a, b| dist2(*a, f.corner).total_cmp(&dist2(*b, f.corner)))
                .unwrap_or(f.corner);
            let r = profile::snap(f.r, options.snap);
            match fillets.iter_mut().find(|g: &&mut FilletGroup| (g.r - r).abs() <= options.snap) {
                Some(g) => g.edges.push((corner, 0.0)),
                None => fillets.push(FilletGroup { r, edges: vec![(corner, 0.0)] }),
            }
        }
        for c in cut {
            let corner = joints.iter().copied().min_by(|a, b| dist2(*a, c.corner).total_cmp(&dist2(*b, c.corner))).unwrap_or(c.corner);
            let size = profile::snap(c.d, options.snap);
            match chamfers.iter_mut().find(|g: &&mut FilletGroup| (g.r - size).abs() <= options.snap) {
                Some(g) => g.edges.push((corner, 0.0)),
                None => chamfers.push(FilletGroup { r: size, edges: vec![(corner, 0.0)] }),
            }
        }
        loops.push(snapped);
    }

    // The profile sketch, on the world plane through the axis when there is one.
    host::progress(0.45, "Revolving the profile");
    let at_origin = origin.iter().all(|v| *v == 0.0);
    let world = match (at_origin, world_axis(d), world_axis(ex)) {
        (true, Some(a), Some(b)) => match if a < b { (a, b) } else { (b, a) } {
            ("X", "Y") => Some(WorldPlane::XY),
            ("X", "Z") => Some(WorldPlane::XZ),
            _ => Some(WorldPlane::YZ),
        },
        _ => None,
    };
    let sketch = match world {
        Some(w) => {
            // The world plane's frame shares the profile frame's axes: the points' coordinates
            // swap or change sign, exactly.
            let (_, x, y) = w.axes();
            let place = |p: P2| geom::add(origin, geom::add(geom::scale(ex, p[0]), geom::scale(d, p[1])));
            let to = |p: P2| [geom::dot(place(p), x), geom::dot(place(p), y)];
            let (o, u, v) = (to([0.0, 0.0]), to([1.0, 0.0]), to([0.0, 1.0]));
            let mirror = (u[0] - o[0]) * (v[1] - o[1]) - (u[1] - o[1]) * (v[0] - o[0]) < 0.0;
            program::Sketch { name: Some("Profile".into()), plane: Plane::World { world: w, offset: 0.0.into() }, face: None, loops: loops.iter().map(|lp| features::curves(lp, &to, mirror)).collect(), dimensions: Vec::new(), constraints: Vec::new(), curves: Vec::new(), section: false, regions: Vec::new() }
        }
        None => program::Sketch {
            name: Some("Profile".into()),
            plane: Plane::Frame { origin, x_dir: ex, y_dir: d },
            face: None,
            loops: loops.iter().map(|lp| features::curves(lp, &|p| p, false)).collect(),
            dimensions: Vec::new(),
            constraints: Vec::new(),
            curves: Vec::new(),
            section: false,
            regions: Vec::new(),
        },
    };
    let op = program::Op::Revolve { sketch, axis: program::Axis { origin, dir: d }, angle: None, symmetric: false, operation: program::Operation::New };
    let Outcome::Made(done) = builder::run(params, &ctx.settings.body_name, features::feature("Revolve", op), Vec::new())? else {
        return Err("the profile could not be revolved".to_string());
    };
    let feature = done.features.first().cloned().unwrap_or_default();
    Ok(Revolved { loops, fillets, chamfers, sketch_dof: done.dof, feature, bodies: done.bodies })
}

/// The profile's chamfers as Chamfer features, one per size, each through a safe trial. One
/// SolidCraft refuses is reported as a "fillet (not made)" with its corners, so the route is
/// built again with them kept drawn in the profile (`rebuild::keeping_refused_arcs`).
fn build_chamfers(groups: &[FilletGroup], place: &dyn Fn(P2) -> V3, params: &mut Params, body: &str, features: &mut Vec<serde_json::Value>) -> Result<(), String> {
    for (k, g) in groups.iter().enumerate() {
        let name = format!("Chamfer {}", k + 1);
        let distance = format!("chamfer_{}_distance", k + 1);
        let world: Vec<V3> = g.edges.iter().map(|(c, _)| round3(place(*c))).collect();
        let chamfer = program::Chamfer::new(features::edges(&world), features::named(&distance));
        match builder::run(params, body, features::feature(&name, program::Op::Chamfer(chamfer)), vec![features::length(&distance, g.r, "chamfer.distance")])? {
            Outcome::Made(_) => features.push(json!({"feature": name, "kind": "chamfer", "distance_mm": crate::rebuild::round_len(g.r), "edges": world.len()})),
            other => features.push(json!({"feature": null, "kind": "fillet (not made)", "radius_mm": crate::rebuild::round_len(g.r), "why": format!("chamfer: {}", features::refusal(other)), "corners": g.edges.iter().map(|(c, _)| [crate::rebuild::round_len(c[0]), crate::rebuild::round_len(c[1])]).collect::<Vec<_>>()})),
        }
    }
    Ok(())
}

/// Joins the separate bodies a revolve of rings made (`bodies`) with the STL's own sections
/// across the axis: each slab whose section has material in a gap between the rings (spokes, a
/// web) is extruded through its height and joined to them all. The features made, when the
/// bodies end as one; `None` (with nothing undone: the caller restores) when they don't, or the
/// sections aren't along the axis.
fn bridge(ctx: &Context, sections: &[recipe::SlabSection], half: &[Loop], f: &Frame, bodies: &[String], all: bool, params: &mut Params) -> Result<Option<Vec<serde_json::Value>>, String> {
    let prism = ctx.prism;
    if geom::dot(prism.direction.d, f.d) < 1.0 - 1e-9 {
        return Ok(None);
    }
    let h0 = geom::dot(f.origin, f.d);
    let axis_uv = [geom::dot(f.origin, prism.x_dir), geom::dot(f.origin, prism.y_dir)];
    let reach = half.iter().flat_map(|l| l.segs.iter().map(|s| s.start()[0])).fold(0.0, f64::max);
    let covered = |r: f64, h: f64| half.iter().any(|l| l.contains([r, h]));
    let mut left: Vec<String> = bodies.to_vec();
    let mut made = Vec::new();
    for (i, sec) in sections.iter().enumerate() {
        if !all && left.len() < 2 {
            break;
        }
        let h = 0.5 * (sec.from + sec.to) - h0;
        // Material in a gap: a section boundary point whose radius no ring covers at this height,
        // with ring material both inside and outside that radius.
        let rings: Vec<f64> = (0..=400).map(|k| reach * k as f64 / 400.0).filter(|r| covered(*r, h)).collect();
        let (Some(lo), Some(hi)) = (rings.first().copied(), rings.last().copied()) else { continue };
        let in_gap = sec.loops.iter().flat_map(|l| l.segs.iter()).any(|s| {
            let (a, b) = (s.start(), s.end());
            let m = [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])];
            let r = (m[0] - axis_uv[0]).hypot(m[1] - axis_uv[1]);
            r > lo && r < hi && !covered(r, h) && !covered(r - f.band, h) && !covered(r + f.band, h)
        });
        if !in_gap {
            continue;
        }
        let name = format!("Bridge {}", made.len() + 1);
        let op = program::Op::Extrude {
            sketch: features::plan_sketch_on(ctx, &sec.loops, 0.5 * (sec.from + sec.to)),
            extent: program::Extent { distance: Some(crate::rebuild::round_len(sec.to - sec.from).into()), direction: program::ExtentDirection::Symmetric, ..Default::default() },
            operation: program::Operation::Join,
        };
        // On several bodies, made outright and merging them; on one, a trial.
        let Outcome::Made(joined) = builder::run_on(params, &left, features::feature(&name, op), Vec::new())? else { continue };
        left.retain(|b| !joined.removed.contains(b));
        made.push(json!({"feature": joined.features[0], "kind": "bridge (section across the axis)", "slab": i + 1, "from_mm": crate::rebuild::round_len(sec.from), "to_mm": crate::rebuild::round_len(sec.to)}));
    }
    Ok((all || left.len() == 1).then_some(made))
}

/// A quick check's mean deviation both ways, plus 0.01 mm for each percent of volume off: lower
/// is closer to the STL. Material whose every vertex lies on the rebuild's surfaces already (the
/// user's HYDRO_4: spokes between two walls, 3% of its volume) shows only in the volume.
fn score(c: &serde_json::Value) -> f64 {
    let dv = &c["deviation"];
    let volume = c["volume_mm3"]["difference_percent"].as_f64().map_or(0.0, f64::abs);
    dv["stl_to_rebuilt"]["mean_mm"].as_f64().unwrap_or(f64::INFINITY) + dv["rebuilt_to_stl"]["mean_mm"].as_f64().unwrap_or(f64::INFINITY) + 0.01 * volume
}

fn dist2(a: P2, b: P2) -> f64 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)
}

/// A loop in words, for the report: each segment's kind and ends (radius, height).
fn describe_loop(lp: &Loop) -> serde_json::Value {
    let r = |p: P2| [crate::rebuild::round_len(p[0]), crate::rebuild::round_len(p[1])];
    json!(lp
        .segs
        .iter()
        .map(|s| match s {
            profile::Seg::Line { a, b } => json!(["line", r(*a), r(*b)]),
            profile::Seg::Arc { c, r: rad, a, b, .. } => json!(["arc", r(*c), crate::rebuild::round_len(*rad), r(*a), r(*b)]),
            profile::Seg::Circle { c, r: rad } => json!(["circle", r(*c), crate::rebuild::round_len(*rad)]),
        })
        .collect::<Vec<_>>())
}

/// Material inside the bore the revolve lacks (lugs): found in the sections across the axis as
/// sectors off the bore circle (their angular width and where they are), and drawn from one more
/// section through the axis at the first one's middle, as what bulges from the agreed profile.
/// Each is a revolve through its width, symmetric about that section, joined to the body; equal
/// ones evenly round the axis become one and a circular pattern.
#[allow(clippy::too_many_arguments)]
fn build_lugs(
    ctx: &Context,
    sections: &[recipe::SlabSection],
    heights: &[f64],
    axis_uv: P2,
    origin: V3,
    profile_loops: &[Loop],
    options: Options,
    band: f64,
    projected: &fit::Projected,
    params: &mut Params,
    body: &str,
    features_out: &mut Vec<serde_json::Value>,
    notes: &mut Vec<String>,
) -> Result<(), String> {
    let d = ctx.prism.direction.d;
    let sectors_of = |loops: &[Loop]| -> Vec<(f64, f64, f64)> {
        loops
            .iter()
            .filter(|l| l.circle().is_none())
            .filter_map(|lp| revolve::lugs(lp, axis_uv, (4.0 * band).max(0.05)))
            .flatten()
            .filter(|l| radial_sides(l, axis_uv))
            .map(|l| {
                let (mid, width) = revolve::sector(&l, axis_uv);
                (mid, width, l.area())
            })
            .collect()
    };
    // Lug sectors: first across the axis at the heights where some profile bulged from the
    // agreed one (lugs with ramps have no flat faces, so no slab is cut through their middle),
    // then in the slabs' own sections.
    // Each height's sectors are a candidate set; the first whose section through the axis at
    // its middle shows material beyond the profile is taken. (The user's HYDRO_4: the first
    // height's sectors were the bottom ring's slots, whose section has no lug.)
    // Each with the heights it was read at (relative to the profile's origin): only material
    // there counts as its lugs.
    let h0 = geom::dot(origin, d);
    let mut candidates: Vec<(Vec<Sector>, f64, f64)> = Vec::new();
    for h in heights {
        let Some(inspected) = features::section(ctx, geom::scale(d, *h), ctx.prism.x_dir, ctx.prism.y_dir, "STL lug section", ctx.reference)? else { continue };
        if let Some(loops) = profile::chain(features::segments(&inspected), CHAIN) {
            let found = sectors_of(&loops);
            if !found.is_empty() {
                candidates.push((found, *h, *h));
            }
        }
    }
    candidates.extend(sections.iter().map(|sec| (sectors_of(&sec.loops), sec.from - h0, sec.to - h0)).filter(|f| !f.0.is_empty()));
    if candidates.is_empty() {
        return Ok(());
    }
    // Every distinct set of lugs (the user's HYDRO_4 has two: three in the bore and three on
    // the bottom ring).
    let mut chosen: Vec<(Vec<Sector>, Vec<Loop>)> = Vec::new();
    let mut tried: Vec<f64> = Vec::new();
    for (sectors, lo, hi) in candidates.into_iter().take(LUG_TRIES) {
        let Some(&(mid, _, _)) = sectors.first() else { continue };
        if tried.iter().any(|t| (t - mid).abs() < 1e-3) {
            continue;
        }
        tried.push(mid);
        // The section through the axis at the lug's middle, and what it has beyond the profile.
        let e = geom::add(geom::scale(ctx.prism.x_dir, mid.cos()), geom::scale(ctx.prism.y_dir, mid.sin()));
        let Some(inspected) = features::section(ctx, origin, e, d, "STL lug profile", ctx.reference)? else { continue };
        let Some(half) = profile::chain(features::segments(&inspected), CHAIN).and_then(|l| revolve::half(&l, 1e-4)) else { continue };
        // The section is this set's when some bump spans the height its sectors were read at;
        // then every bump in it is (a lug and a rib below it, at the same angle).
        let mut bumps = Vec::new();
        let mut at_height = false;
        for lp in &half {
            let lp = fit::refit_profile(lp, projected, band);
            for reference in profile_loops {
                for b in revolve::bumps(&lp, reference, band.max(options.same)) {
                    let hs = b.segs.iter().map(|s| s.start()[1]);
                    let (blo, bhi) = hs.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, z), h| (a.min(h), z.max(h)));
                    at_height |= bhi >= lo - band && blo <= hi + band;
                    if let Some(b) = profile::snap_loop(&b, options.snap, options.moves.max(band), true).or_else(|| profile::snap_loop(&b, 0.0, options.moves.max(band), false)) {
                        let seen = chosen.iter().flat_map(|(_, bs)| bs.iter()).any(|x| x.same(&b, band.max(options.same)));
                        if !seen {
                            bumps.push(b);
                        }
                    }
                }
            }
        }
        if at_height && !bumps.is_empty() {
            chosen.push((sectors, bumps));
        }
    }
    if chosen.is_empty() {
        notes.push(format!("material inside the bore (lugs) was found, but no section through the axis at {} of its sectors showed its profile", tried.len()));
        return Ok(());
    }
    for (k, (sectors, bumps)) in chosen.iter().enumerate() {
        build_lug_set(ctx, k, sectors, bumps, profile_loops, origin, params, body, features_out, notes)?;
    }
    Ok(())
}

/// One set of lugs: the bumps revolved through the sector's width about its middle, joined, and
/// patterned round the axis when the sectors are equal and evenly spaced.
#[allow(clippy::too_many_arguments)]
fn build_lug_set(
    ctx: &Context,
    k: usize,
    sectors: &[Sector],
    bumps: &[Loop],
    profile_loops: &[Loop],
    origin: V3,
    params: &mut Params,
    body: &str,
    features_out: &mut Vec<serde_json::Value>,
    notes: &mut Vec<String>,
) -> Result<(), String> {
    let d = ctx.prism.direction.d;
    let Some(&(mid, width, area)) = sectors.first() else { return Ok(()) };
    let equal: Vec<f64> = sectors.iter().filter(|s| (s.2 - area).abs() <= 0.02 * area && (s.1 - width).abs() < 0.01).map(|s| s.0).collect();
    let mut angles = equal.clone();
    angles.sort_by(f64::total_cmp);
    let pitch = std::f64::consts::TAU / equal.len().max(1) as f64;
    let even = equal.len() >= 2
        && angles.windows(2).all(|w| ((w[1] - w[0]) - pitch).abs() < 0.01)
        && angles.first().zip(angles.last()).is_some_and(|(a, b)| ((a + std::f64::consts::TAU - b) - pitch).abs() < 0.01);
    let e = geom::add(geom::scale(ctx.prism.x_dir, mid.cos()), geom::scale(ctx.prism.y_dir, mid.sin()));
    let (name, param) = if k == 0 { ("Lug".to_string(), "lug_angle".to_string()) } else { (format!("Lug {}", k + 1), format!("lug_{}_angle", k + 1)) };
    let deg = profile::snap_steps(width.to_degrees(), 0.05, &[5.0, 1.0, 0.5, 0.1, 0.01]);
    // The angle parameter: brought by the first revolve made, used by the second as named then.
    let mut declared = vec![features::angle(&param, deg, "revolve.angle")];
    let mut angle = features::named(&param);
    let axis = program::Axis { origin, dir: d };
    // A bump inside the profile's material is where the section has less (a slot through a
    // ring, the user's HYDRO_4): cut, not joined.
    let (cuts, joins): (Vec<&Loop>, Vec<&Loop>) = bumps.iter().partition(|b| profile_loops.iter().any(|r| r.contains(b.interior_point())));
    // A cut's sides along the profile's own boundary are pushed out past it into the empty
    // space beyond: a cut face lying exactly on a face of the body leaves a sheet of no
    // thickness behind (HYDRO_4's slots kept the skirt's top as one, 2.5 mm off the STL).
    let cuts: Vec<Loop> = cuts.into_iter().map(|b| clear_of(b, profile_loops, CUT_CLEARANCE.max(ctx.settings.tolerance))).collect();
    let joins: Vec<Loop> = joins.into_iter().cloned().collect();
    for (group, cut) in [(joins, false), (cuts, true)] {
        if group.is_empty() {
            continue;
        }
        let name = if cut { format!("{name} slot") } else { name.clone() };
        let sketch = program::Sketch {
            name: None,
            plane: Plane::Frame { origin, x_dir: e, y_dir: d },
            face: None,
            loops: group.iter().map(|b| features::curves(b, &|p| p, false)).collect(),
            dimensions: Vec::new(),
            constraints: Vec::new(),
            curves: Vec::new(),
            section: false,
            regions: Vec::new(),
        };
        let operation = if cut { program::Operation::Cut } else { program::Operation::Join };
        let op = program::Op::Revolve { sketch, axis: axis.clone(), angle: Some(angle.clone()), symmetric: true, operation };
        // Made outright, as a revolve always is: one SolidCraft refuses ends the run.
        let Outcome::Made(made) = builder::run(params, body, features::feature(&name, op), std::mem::take(&mut declared))? else { continue };
        if let Some(used) = params.1.made.last().and_then(|m| m.parameters.first()) {
            angle = features::named(used);
        }
        let kind = if cut { "slot (partial revolve cut)" } else { "lug (partial revolve)" };
        features_out.push(json!({"feature": made.features[0], "kind": kind, "angle_deg": deg, "count": if even { equal.len() } else { 1 }, "at_deg": crate::rebuild::round_len(mid.to_degrees()), "profile": group.iter().map(describe_loop).collect::<Vec<_>>()}));
        if even {
            let copies = program::Pattern::Circular { axis: axis.clone(), count: equal.len() as u32, angle: None };
            let op = program::Op::Pattern(program::Copies { features: vec![params.1.made.last().map(|m| m.id.clone()).unwrap_or_default()], pattern: copies });
            if let Outcome::Made(pattern) = builder::run(params, body, program::Feature { name: None, ..features::feature(&format!("{name} pattern"), op) }, Vec::new())? {
                features_out.push(json!({"feature": pattern.features[0], "kind": "circular pattern"}));
            }
        } else if sectors.len() > 1 {
            notes.push(format!("{} lugs were found but are not equal and evenly spaced; only one was built", sectors.len()));
        }
    }
    Ok(())
}

/// Whether a sector's straight sides point at the axis, as a partial revolve's do: a keyway or
/// flat seen across the axis has sides parallel to each other instead (golden keyed-shaft: 19°
/// off radial, cut as a turned slot under the side trim's own keyway). A side that is an arc (a
/// lug's rounded edge) is not judged.
fn radial_sides(l: &Loop, c: P2) -> bool {
    // The sector's last segment is the closing arc on the bore; its sides are the first segment
    // and the one before that arc.
    let n = l.segs.len();
    if n < 3 {
        return true;
    }
    [&l.segs[0], &l.segs[n - 2]].iter().all(|s| match s {
        Seg::Line { a, b } => {
            let (d, r) = ([b[0] - a[0], b[1] - a[1]], [a[0] - c[0], a[1] - c[1]]);
            let (ld, lr) = (d[0].hypot(d[1]), r[0].hypot(r[1]));
            ld <= 1e-9 || lr <= 1e-9 || (d[0] * r[1] - d[1] * r[0]).abs() / (ld * lr) <= 5f64.to_radians().sin()
        }
        _ => true,
    })
}

/// The heights (along the axis) at the middle of each bulge some profile has beyond the agreed
/// one: where material that doesn't turn all the way round (lugs) is.
fn bump_heights(halves: &[Vec<Loop>], agreed: &[Loop], tol: f64) -> Vec<f64> {
    let mut out: Vec<f64> = Vec::new();
    for half in halves {
        for lp in half {
            for reference in agreed {
                for b in revolve::bumps(lp, reference, tol) {
                    let hs: Vec<f64> = b.segs.iter().map(|s| s.start()[1]).collect();
                    let (lo, hi) = hs.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), h| (lo.min(*h), hi.max(*h)));
                    let mid = 0.5 * (lo + hi);
                    if mid.is_finite() && !out.iter().any(|h| (h - mid).abs() < 1e-3) {
                        out.push(mid);
                    }
                }
            }
        }
    }
    out
}
