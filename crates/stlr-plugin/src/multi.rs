//! Milestone M4: parts made from several sides. The main direction is built the 2.5D way (each
//! slab's fullest section, since features from other sides only take material away); then, side
//! by side, the openings the STL has from that side and the rebuild doesn't (cross holes, side
//! pockets) become Hole and pocket features. Each side is kept only if it brings the rebuild
//! closer to the STL.

use serde_json::{Value, json};
use stlr_core::prism::{self, Direction};
use stlr_core::profile::Loop;
use stlr_core::recipe::{self, Options, SlabSection};

use crate::features::{self, Params, step};
use crate::host;
use crate::rebuild::{self, Built, Context};

/// The heights (fractions of a slab) its section is read at in the main direction.
const SAMPLES: [f64; 3] = [0.5, 0.2, 0.8];

fn axis_name(d: [f64; 3]) -> String {
    match d {
        [1.0, 0.0, 0.0] => "X".into(),
        [0.0, 1.0, 0.0] => "Y".into(),
        [0.0, 0.0, 1.0] => "Z".into(),
        _ => format!("({:.2}, {:.2}, {:.2})", d[0], d[1], d[2]),
    }
}

/// The STL's sections with only the openings the rebuilt body's sections don't have: its outer
/// loops, and inner loops with no match among the rebuild's loops in the same slab.
fn new_openings(stl: &[SlabSection], rebuilt: &[SlabSection], same: f64) -> Vec<SlabSection> {
    stl.iter()
        .zip(rebuilt)
        .map(|(s, r)| {
            let depth = |i: usize, l: &Loop| -> usize {
                let on = l.segs.first().map(stlr_core::profile::Seg::start).unwrap_or([0.0; 2]);
                s.loops.iter().enumerate().filter(|(j, o)| *j != i && o.contains(on)).count()
            };
            let loops = s
                .loops
                .iter()
                .enumerate()
                .filter(|(i, l)| depth(*i, l) % 2 == 0 || !r.loops.iter().any(|q| q.same(l, same)))
                .map(|(_, l)| l.clone())
                .collect();
            SlabSection { from: s.from, to: s.to, loops }
        })
        .collect()
}

/// Mean deviation both ways: the score each side must improve.
fn score(check: &Value) -> f64 {
    let dv = &check["deviation"];
    dv["stl_to_rebuilt"]["mean_mm"].as_f64().unwrap_or(f64::INFINITY) + dv["rebuilt_to_stl"]["mean_mm"].as_f64().unwrap_or(f64::INFINITY)
}

pub fn build(ctx: &Context, others: &[Direction]) -> Result<Built, String> {
    let tol = ctx.settings.tolerance;
    let all = vec![SAMPLES.to_vec(); ctx.prism.slabs.len()];
    let sections: Vec<SlabSection> = features::read_sections_open(ctx, ctx.reference, &all, true, true)?.into_iter().map(|(s, _)| s).collect();
    let open = sections.iter().filter(|s| s.loops.is_empty()).count();
    let main = features::build_from(ctx, &sections)?;
    let body = main.body.clone();
    let mut features_out = main.features;
    let mut notes = main.notes;
    let mut params = Params(main.parameters);
    notes.push(format!("built from the {} side first", axis_name(ctx.prism.direction.d)));
    if open > 0 {
        notes.push(format!("{open} slab(s) of the main side had sections that would not close and were left out"));
    }

    let mut current = rebuild::check(ctx.mesh, &body, tol).map_err(|e| format!("check failed: {e:?}"))?;
    for dir in others {
        let name = axis_name(dir.d);
        host::progress(0.6, &format!("Features from the {name} side"));
        let merge = (0.1 * tol).max(1e-5);
        let side = prism::slabs(ctx.mesh, dir.clone(), merge);
        if side.slabs.is_empty() {
            continue;
        }
        let side_ctx = Context { rounds: false, fillets: false, mesh: ctx.mesh, prism: &side, reference: ctx.reference, settings: ctx.settings };
        // The STL's fullest section in each slab (a hole from another side can cut a section
        // in two), and the rebuild cut at the same height.
        let all = vec![SAMPLES.to_vec(); side.slabs.len()];
        let read = match features::read_sections_at(&side_ctx, ctx.reference, &all, true) {
            Ok(r) => r,
            Err(why) => {
                notes.push(format!("the {name} side was not read: {why}"));
                continue;
            }
        };
        let used: Vec<Vec<f64>> = read.iter().map(|(_, f)| vec![*f]).collect();
        let stl: Vec<SlabSection> = read.into_iter().map(|(s, _)| s).collect();
        let rebuilt: Vec<SlabSection> = match features::read_sections_at(&side_ctx, &body, &used, false) {
            Ok(r) => r.into_iter().map(|(s, _)| s).collect(),
            Err(why) => {
                notes.push(format!("the rebuild's {name} side was not read: {why}"));
                continue;
            }
        };
        let world = dir.d.iter().filter(|v| **v == 0.0).count() == 2;
        let options = Options { windows: false, ..Options::for_tolerance(tol, world) };
        let found = recipe::build(&new_openings(&stl, &rebuilt, (5.0 * options.same).max(0.05)), options);
        if found.holes.is_empty() && found.pockets.is_empty() {
            continue;
        }
        let checkpoint = step("edit.checkpoint", json!({}))?["checkpoint"].clone();
        let (kept_features, kept_params) = (features_out.len(), params.0.len());
        features::build_pockets(&side_ctx, &found.pockets, &format!("{name} pocket"), &mut params, &body, &mut features_out)?;
        features::build_holes(&side_ctx, &found.holes, &mut params, &body, &mut features_out)?;
        let after = rebuild::check(ctx.mesh, &body, tol).map_err(|e| format!("check failed: {e:?}"))?;
        if score(&after) < score(&current) {
            notes.push(format!("{} feature(s) from the {name} side", features_out.len() - kept_features));
            current = after;
        } else {
            step("edit.restore_checkpoint", json!({"checkpoint": checkpoint}))?;
            features_out.truncate(kept_features);
            params.0.truncate(kept_params);
            notes.push(format!("openings from the {name} side were tried and taken out again: they made the rebuild no closer to the STL"));
        }
    }
    Ok(Built { body, features: features_out, parameters: params.0, notes })
}
