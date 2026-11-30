//! Milestone M3: turned parts. One revolve of the half profile most section angles agree on,
//! its rounded corners as Fillet features, then the holes drilled along the axis (bolt circles)
//! read the M2 way. Whatever else the part has (lugs, flats) is left for the report.

use serde_json::json;
use stlr_core::fit;
use stlr_core::geom::{self, V3};
use stlr_core::profile::{self, Loop, P2};
use stlr_core::recipe::{self, FilletGroup, Options};
use stlr_core::revolve::{self, Axis};

use crate::features::{self, Params, Sketch, step};
use crate::host;
use crate::rebuild::{Built, Context, round3};

/// How far apart two fitted curve ends may be and still join.
const CHAIN: f64 = 1e-4;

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
        step("sketch.create", json!({"plane": {"origin": round3(origin), "x_dir": e, "y_dir": d}, "name": "STL profile"}))?;
        step("sketch.fit_curves_to_section", json!({"body": ctx.reference}))?;
        let inspected = step("sketch.inspect", json!({}))?;
        step("sketch.cancel", json!({}))?;
        // An angle whose section doesn't close or crosses the axis on a curve is skipped.
        if let Some(h) = profile::chain(features::segments(&inspected), CHAIN).and_then(|loops| revolve::half(&loops, 1e-4)) {
            halves.push(h.iter().map(|lp| fit::refit_profile(lp, &projected, band)).collect());
        }
    }
    let (best, votes) = revolve::majority(&halves, options.same).ok_or("no section through the axis could be read")?;
    let half = halves.get(best).cloned().ok_or("no profile")?;

    let mut loops = Vec::new();
    let mut fillets = Vec::new();
    for lp in &half {
        let (sharp, found) = if lp.circle().is_some() { (lp.clone(), Vec::new()) } else { profile::remove_fillets(lp) };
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
        loops.push(snapped);
    }

    // The profile sketch, on the world plane through the axis when there is one.
    host::progress(0.45, "Revolving the profile");
    let at_origin = origin.iter().all(|v| *v == 0.0);
    let plane = match (at_origin, world_axis(d), world_axis(ex)) {
        (true, Some(a), Some(b)) => {
            let mut names = [a, b];
            names.sort_unstable();
            json!(format!("{}{}", names[0], names[1]))
        }
        _ => json!({"origin": round3(origin), "x_dir": ex, "y_dir": d}),
    };
    let place = |p: P2| geom::add(origin, geom::add(geom::scale(ex, p[0]), geom::scale(d, p[1])));
    let sketch = Sketch::open(ctx, plane, "Profile")?;
    for lp in &loops {
        sketch.draw_mapped(lp, &place)?;
    }
    let (sketch_id, dof) = sketch.finish()?;
    let axis_arg = match (at_origin, world_axis(d)) {
        (true, Some(name)) => json!(name),
        _ => json!({"origin": round3(origin), "dir": d}),
    };
    let made = step(
        "solid.revolve",
        json!({"sketch": sketch_id, "axis": axis_arg, "operation": "new", "body_name": ctx.settings.body_name, "name": "Revolve"}),
    )?;
    let body = made["created_bodies"][0].as_str().map_or_else(|| ctx.settings.body_name.clone(), str::to_string);
    let mut features_out = vec![json!({
        "feature": made["name"],
        "kind": "revolve",
        "sketch_dof": dof,
        "profile_agreed_by": format!("{votes} of {}", halves.len()),
        "profile": loops.iter().map(describe_loop).collect::<Vec<_>>(),
        "profiles_read": halves.iter().map(|h| h.iter().map(describe_loop).collect::<Vec<_>>()).collect::<Vec<_>>(),
    })];
    let mut notes = Vec::new();
    if dof != 0 {
        notes.push(format!("the profile sketch has {dof} degrees of freedom left"));
    }
    let mut params = Params(Vec::new());
    features::build_fillets(ctx, &fillets, &|c, _| place(c), &mut params, &body, &mut features_out)?;

    // Holes along the axis, off it: read from the sections across the axis, as for 2.5D parts.
    host::progress(0.65, "Reading holes along the axis");
    match features::read_sections(ctx) {
        Ok(sections) => {
            let recipe = recipe::build(&sections, options);
            let axis_uv = [geom::dot(origin, ctx.prism.x_dir), geom::dot(origin, ctx.prism.y_dir)];
            let off_axis: Vec<recipe::HoleGroup> = recipe
                .holes
                .into_iter()
                .filter(|g| g.centers.iter().all(|c| dist2(*c, axis_uv).sqrt() > g.r.max(tol)))
                .collect();
            features::build_holes(ctx, &off_axis, &mut params, &body, &mut features_out)?;
        }
        Err(why) => notes.push(format!("holes along the axis were not read: {why}")),
    }
    Ok(Built { body, features: features_out, parameters: params.0, notes })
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
