//! Milestone M4: parts made from several sides. The main direction is built the 2.5D way (each
//! slab's fullest section, since features from other sides only take material away); then, side
//! by side, the openings the STL has from that side and the rebuild doesn't (cross holes, side
//! pockets) become Hole and pocket features. Each side is kept only if it brings the rebuild
//! closer to the STL.

use serde_json::{Value, json};
use stlr_core::prism::{self, Direction};
use stlr_core::geom;
use stlr_core::profile::{Loop, P2, Seg};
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

/// A section's outline: its loops that are not inside another (islands in a cavity are left to
/// the main side, which has them).
fn outline(s: &SlabSection) -> Vec<&Loop> {
    s.loops
        .iter()
        .enumerate()
        .filter(|(i, l)| {
            let on = l.segs.first().map(Seg::start).unwrap_or([0.0; 2]);
            !s.loops.iter().enumerate().any(|(j, o)| j != *i && o.contains(on))
        })
        .map(|(_, l)| l)
        .collect()
}

/// Where a side's outline differs from the rebuild's, cut away what the rebuild has outside the
/// STL's outline over those slabs: one sketch of both outlines, cut through the run of slabs
/// with the regions inside the rebuild's outline and outside the STL's. This is how an edge
/// chamfered or rounded along this side (seen from the main side, it is not there) is put back:
/// golden clamp-block's top chamfers, enclosure-lid's rounded edge. The side's features are kept
/// only if they bring the rebuild closer.
fn build_trims(ctx: &Context, stl: &[SlabSection], rebuilt: &[SlabSection], same: f64, body: &str, features_out: &mut Vec<Value>) -> Result<usize, String> {
    let alike = |a: &[&Loop], b: &[&Loop]| -> bool { a.len() == b.len() && a.iter().all(|x| b.iter().any(|y| x.same(y, same))) };
    let pr = ctx.prism;
    let tol = ctx.settings.tolerance.max(0.02);
    let within = |loops: &[&Loop], p: P2, by: f64| -> bool {
        [[0.0, 0.0], [by, 0.0], [-by, 0.0], [0.0, by], [0.0, -by]].iter().any(|o| loops.iter().any(|l| l.contains([p[0] + o[0], p[1] + o[1]])))
    };
    // Slab `i` can be trimmed: the outlines differ, and the cut (inside the rebuild's outline,
    // outside the STL's) holds none of the STL's corners inside the slab. A slab's one reading
    // can miss a boss elsewhere in it, and the cut must not reach it (golden enclosure-lid).
    let trimmable = |i: usize| -> bool {
        let (Some(s), Some(r)) = (stl.get(i), rebuilt.get(i)) else { return false };
        let (keep, have) = (outline(s), outline(r));
        if keep.is_empty() || alike(&keep, &have) {
            return false;
        }
        let (lo, hi) = (s.from + tol, s.to - tol);
        ctx.mesh.vertices.iter().all(|v| {
            let h = geom::dot(*v, pr.direction.d);
            if h <= lo || h >= hi {
                return true;
            }
            let p = [geom::dot(*v, pr.x_dir), geom::dot(*v, pr.y_dir)];
            !(within(&have, p, 0.0) && !within(&keep, p, tol))
        })
    };
    // Runs of trimmable slabs with the same outlines.
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for i in 0..stl.len() {
        if !trimmable(i) {
            continue;
        }
        let joins = runs.last().is_some_and(|&(_, b)| {
            b + 1 == i
                && match (stl.get(b), stl.get(i), rebuilt.get(b), rebuilt.get(i)) {
                    (Some(s0), Some(s1), Some(r0), Some(r1)) => alike(&outline(s0), &outline(s1)) && alike(&outline(r0), &outline(r1)),
                    _ => false,
                }
        });
        match runs.last_mut() {
            Some(run) if joins => run.1 = i,
            _ => runs.push((i, i)),
        }
    }
    let levels = &pr.levels;
    let (first, last) = (levels.first().copied().unwrap_or(0.0), levels.last().copied().unwrap_or(0.0));
    let mut made = 0;
    for (k, &(i, j)) in runs.iter().enumerate() {
        let (Some(s), Some(r)) = (stl.get(i), rebuilt.get(i)) else { continue };
        let (Some(from), Some(to)) = (stl.get(i).map(|s| s.from), stl.get(j).map(|s| s.to)) else { continue };
        // Past the part's ends, so the cut has no face lying on the part's own end faces.
        let from = if (from - first).abs() < 1e-9 { from - 1.0 } else { from };
        let to = if (to - last).abs() < 1e-9 { to + 1.0 } else { to };
        let mid = 0.5 * (from + to);
        let plane = json!({"origin": crate::rebuild::round3(geom::scale(pr.direction.d, mid)), "x_dir": pr.x_dir, "y_dir": pr.y_dir});
        let name = format!("{} trim {}", axis_name(pr.direction.d), k + 1);
        let sketch = features::Sketch::open(plane, &format!("{name} sketch"))?;
        let (keep, have) = (outline(s), outline(r));
        for l in keep.iter().chain(&have) {
            sketch.draw(ctx, l, mid)?;
        }
        let (sketch_id, _, profiles) = sketch.finish_counted()?;
        if profiles == 0 {
            step("timeline.delete", json!({"feature": sketch_id}))?;
            continue;
        }
        // The regions to cut, by a point inside each: its centroid (the sketch's frame is the
        // side's, so its coordinates are the sections'). A region whose centroid falls outside
        // it (a bent sliver) is judged wrongly; the check after the side catches that.
        let inspected = step("sketch.inspect", json!({"sketch": sketch_id}))?;
        let cut: Vec<Value> = inspected["profiles"]
            .as_array()
            .map(|ps| {
                ps.iter()
                    .filter(|p| {
                        let c = [p["centroid_sketch"][0].as_f64().unwrap_or(f64::NAN), p["centroid_sketch"][1].as_f64().unwrap_or(f64::NAN)];
                        // No slivers: two readings a few microns apart make regions the kernel
                        // can't cut (18 DP: an edge 0.4 µm long), and its refusal ends the run.
                        let big = p["area_mm2"].as_f64().is_some_and(|a| a > 10.0 * tol * tol);
                        big && within(&have, c, 0.0) && !within(&keep, c, 0.0)
                    })
                    .map(|p| p["curves"].clone())
                    .collect()
            })
            .unwrap_or_default();
        if cut.is_empty() {
            step("timeline.delete", json!({"feature": sketch_id}))?;
            continue;
        }
        let def = json!({
            "type": "extrude", "name": name, "sketch": sketch_id, "operation": "cut", "targets": [body],
            "extent": {"convention": "total_distance", "direction": "symmetric", "distance": format!("{}", crate::rebuild::round_len(to - from))},
            "profiles": {"type": "curves", "loops": cut},
        });
        if features::try_feature_direct(def)?.is_ok() {
            features_out.push(json!({"feature": name, "kind": "outline trim", "length_mm": crate::rebuild::round_len(to - from)}));
            made += 1;
        } else {
            step("timeline.delete", json!({"feature": sketch_id}))?;
        }
    }
    Ok(made)
}

/// Outline trims are tried only on a body of at most this many features so far. A trim the
/// kernel refuses ends the whole run, however it is added (decision 85): on 18 DP (11 extrudes)
/// and second_box the cuts met near-coincident edges and did. A heuristic, not a guarantee.
const MAX_FEATURES_TO_TRIM: usize = 8;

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
        let same = (5.0 * options.same).max(0.05);

        // The outline first: an edge chamfered or rounded along this side. Small parts only: a
        // cut the kernel refuses ends the whole run, and on a complex body that is likelier
        // (second_box, 18 DP).
        let checkpoint = step("edit.checkpoint", json!({}))?["checkpoint"].clone();
        let kept_features = features_out.len();
        let trims = if features_out.len() <= MAX_FEATURES_TO_TRIM {
            build_trims(&side_ctx, &stl, &rebuilt, same, &body, &mut features_out)?
        } else {
            0
        };
        if trims > 0 {
            let after = rebuild::check(ctx.mesh, &body, tol).map_err(|e| format!("check failed: {e:?}"))?;
            if score(&after) < score(&current) {
                notes.push(format!("{trims} outline trim(s) from the {name} side"));
                current = after;
            } else {
                step("edit.restore_checkpoint", json!({"checkpoint": checkpoint}))?;
                features_out.truncate(kept_features);
                notes.push(format!("outline trims from the {name} side were tried and taken out again: they made the rebuild no closer to the STL"));
            }
        }

        let found = recipe::build(&new_openings(&stl, &rebuilt, same), options);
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
