//! SolidCraft's own comparison of the rebuilt part with the STL's mesh (`inspect.compare`), beside the
//! plugin's check (issue #431). It samples both surfaces every 0.5 mm, where the check goes by the
//! STL's corners and a mesh of the part of at most 16,384 triangles.

use serde_json::{Value, json};
use stlr_core::deviation::{self, Tree};
use stlr_core::geom::{self, V3};
use stlr_core::mesh::Mesh;

use crate::features::step;
use crate::rebuild::{round_len, round3, sag_bounds};

/// SolidCraft's smallest tolerance for it, in mm.
const FINEST: f64 = 0.001;
/// The most regions asked for: each is looked at.
const REGIONS: usize = 1000;
/// The most regions listed in the reply, the largest first.
const LISTED: usize = 50;
/// A facet this near to a point, in mm, holds it.
const TOUCH: f64 = 1e-3;
/// The cosine between two facets of one flat: under a tenth of a degree apart.
const LEVEL: f64 = 0.999_998_5;
/// The verdict of a design that fits.
const WITHIN: &str = "within tolerance";

/// SolidCraft's comparison of `body` and the mesh `reference`, or why it can't compare them. Asked for
/// before the check, which then asks about points only where the two differ ([`Agreed`]).
pub fn ask(body: &str, reference: &str, tolerance: f64) -> Result<Value, String> {
    if tolerance < FINEST {
        return Err(format!("SolidCraft compares to {FINEST} mm at best"));
    }
    step("inspect.compare", json!({"a": body, "b": reference, "tolerance": tolerance, "measure_regions": false, "max_regions": REGIONS}))
}

/// What it `found`, for the reply's `check.compare`, which [`settle`] judges by. `check` is the
/// plugin's own check of the body against `mesh`, which the reference was made from.
pub fn compare(mesh: &Mesh, found: &Result<Value, String>, tolerance: f64, check: &Value) -> Value {
    match found {
        Ok(found) => {
            let sag = check["deviation"]["stl_facet_sag_mm"].as_f64().unwrap_or(0.0);
            let depths = facet_depths(mesh, &points(found), sag);
            told(found, &depths, tolerance)
        }
        Err(why) => json!({"error": why}),
    }
}

/// Where SolidCraft found the two surfaces within the tolerance of each other, without any allowance
/// for the STL's facets: everywhere but in and near its regions.
pub struct Agreed {
    boxes: Vec<(V3, V3)>,
    /// How much a region may be larger than its box: two of the pieces that one sample stands for.
    reach: f64,
}

impl Agreed {
    /// `None` where that isn't known of all of both surfaces: a region without a box or not listed, or
    /// a warning (a face not read, a point not measured or in no region).
    pub fn of(found: &Result<Value, String>) -> Option<Agreed> {
        let found = found.as_ref().ok()?;
        let whole = found["warnings"].as_array().is_some_and(Vec::is_empty) && found["unlisted_regions"].as_u64() == Some(0);
        let spacing = found["sampling"]["spacing_mm"].as_f64()?;
        let side = |r: &Value, k: &str| serde_json::from_value::<V3>(r["bbox"][k].clone()).ok();
        let boxes = found["regions"].as_array()?.iter().map(|r| side(r, "min").zip(side(r, "max"))).collect::<Option<Vec<_>>>()?;
        // SolidCraft 0.77.0 gives a region a box that leaves out some of its faces. It compared two meshes;
        // a version that samples the faces themselves says how many points it took.
        let sound = found["sampling"]["points_a"].is_u64();
        // Without a region it must say so itself.
        (whole && if boxes.is_empty() { found["identical"] == true } else { sound }).then_some(Agreed { boxes, reach: 2.0 * spacing })
    }

    /// Whether the two surfaces agree all over the box round `points`, which are on or near one of
    /// them, and `by` round it.
    pub fn at(&self, points: &[V3], by: f64) -> bool {
        let far = self.reach + by;
        !self.boxes.iter().any(|(lo, hi)| (0..3).all(|k| points.iter().any(|p| p[k] >= lo[k] - far) && points.iter().any(|p| p[k] <= hi[k] + far)))
    }
}

/// What the check answers where its own mesh made a right design look off: `confirmed` says whether
/// SolidCraft found nothing off at any place in doubt. It is "within tolerance" only where the
/// comparison of the two whole surfaces finds nothing off either (decision 431-p3.1). Each has seen
/// designs as off that the other passed, so neither gives the verdict alone.
pub fn settle(check: &mut Value, confirmed: bool) {
    if check["verdict"] == WITHIN {
        return;
    }
    check["confirmed"] = json!(confirmed);
    if confirmed && fits(&check["compare"]) {
        check["verdict"] = json!(WITHIN);
    }
}

/// Whether SolidCraft compared all of both surfaces, and found nothing off that counts.
fn fits(compare: &Value) -> bool {
    compare["counted"] == 0 && compare["warnings"].as_array().is_some_and(Vec::is_empty)
}

/// Where each region is furthest off.
fn points(found: &Value) -> Vec<Option<V3>> {
    found["regions"].as_array().into_iter().flatten().map(|r| serde_json::from_value(r["at"].clone()).ok()).collect()
}

/// How far the STL's own facets at each point can lie off the round they stand for (decision
/// 431-p2.1): what their bend to their neighbours allows, and never over `sag`, the most that the check
/// found on facets whose corners are on the model. A flat facet, and a point not known, have none.
/// A neighbour 30 to 60 degrees off is an edge or a very coarse round: such a facet has all of `sag`, as
/// in the check. The two triangles of one flat strip each see the bend on one side only, so both are asked.
fn facet_depths(mesh: &Mesh, at: &[Option<V3>], sag: f64) -> Vec<f64> {
    if at.is_empty() || sag <= 0.0 {
        return vec![0.0; at.len()];
    }
    let beside = mesh.neighbours();
    let bounds = sag_bounds(mesh, &beside);
    let corners: Vec<[V3; 3]> = (0..mesh.triangles.len()).map(|t| mesh.corners(t).unwrap_or_default()).collect();
    let boxes: Vec<(V3, V3)> = corners.iter().map(|c| {
        let side = |pick: fn(f64, f64) -> f64| std::array::from_fn(|k| pick(pick(c[0][k], c[1][k]), c[2][k]));
        (side(f64::min), side(f64::max))
    }).collect();
    let level = |t: usize, u: usize| mesh.normal_area(t).zip(mesh.normal_area(u)).is_some_and(|(a, b)| geom::dot(a.0, b.0) > LEVEL);
    let whole = Tree::new(corners.clone());
    let deepest = |p: V3| {
        let (_, on, _) = whole.nearest_triangle(p)?;
        let touches = |t: &usize| {
            let (lo, hi) = boxes[*t];
            let [a, b, c] = corners[*t];
            (0..3).all(|k| on[k] >= lo[k] - TOUCH && on[k] <= hi[k] + TOUCH) && geom::norm(geom::sub(deviation::closest_on_triangle(on, a, b, c), on)) <= TOUCH
        };
        let strip = |t: usize| std::iter::once(t).chain(beside[t].iter().flatten().map(|u| *u as usize).filter(move |u| level(t, *u)));
        (0..corners.len()).filter(touches).flat_map(strip).map(|t| bounds[t].1).reduce(f64::max)
    };
    at.iter().map(|p| p.and_then(deepest).unwrap_or(0.0).min(sag)).collect()
}

/// The part of SolidCraft's reply that is kept: the STL's side first, as in the check. A region counts
/// where it is further off than the tolerance and the depth of the STL's facet there. One that
/// SolidCraft did not list counts too.
fn told(found: &Value, depths: &[f64], tolerance: f64) -> Value {
    let way = |side: &str| {
        let d = &found["deviation"][side];
        let len = |k: &str| d[k].as_f64().map(round_len);
        json!({"max_mm": len("max_mm"), "mean_mm": len("mean_mm"), "beyond_mm2": len("area_beyond_mm2"), "at": d["at"]})
    };
    let point = |v: &Value| serde_json::from_value(v.clone()).ok().map(round3);
    let all = found["regions"].as_array().map_or(&[][..], Vec::as_slice);
    let counts = |i: usize, r: &Value| r["max_deviation_mm"].as_f64().is_none_or(|d| d > tolerance + depths.get(i).copied().unwrap_or(0.0));
    let unlisted = found["unlisted_regions"].as_u64().unwrap_or(0);
    let counted = all.iter().enumerate().filter(|(i, r)| counts(*i, r)).count() as u64 + unlisted;
    // Those that count come first.
    let mut order: Vec<usize> = (0..all.len()).collect();
    order.sort_by_key(|i| !counts(*i, &all[*i]));
    let regions: Vec<Value> = order.iter().take(LISTED).map(|&i| {
        let r = &all[i];
        json!({
            "counts": counts(i, r), "stl_facet_mm": depths.get(i).map(|d| round_len(*d)),
            "kind": if r["side"] == "only_in_a" { "extra" } else { "missing" },
            "area_mm2": r["area_mm2"].as_f64().map(round_len), "max_mm": r["max_deviation_mm"].as_f64().map(round_len),
            "at": point(&r["at"]), "bbox": {"min": point(&r["bbox"]["min"]), "max": point(&r["bbox"]["max"])},
        })
    }).collect();
    json!({"identical": found["identical"], "stl_to_rebuilt": way("b_to_a"), "rebuilt_to_stl": way("a_to_b"), "counted": counted, "regions": regions, "more_regions": all.len().saturating_sub(LISTED) as u64 + unlisted, "warnings": found["warnings"]})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stls_side_comes_first_and_extra_is_the_models() {
        let found = json!({
            "identical": false, "unlisted_regions": 2, "warnings": [],
            "deviation": {"a_to_b": {"max_mm": 0.7, "mean_mm": 0.01, "area_beyond_mm2": 301.2}, "b_to_a": {"max_mm": 0.6, "mean_mm": 0.0, "area_beyond_mm2": 201.1}},
            "regions": [{"side": "only_in_a", "area_mm2": 502.3, "max_deviation_mm": 0.7, "at": [1.0, 2.0, 3.0], "bbox": {"min": [0.0, 0.0, 0.0], "max": [2.0, 4.0, 6.0]}}],
        });
        let told = told(&found, &[0.0], 0.05);
        assert_eq!((&told["stl_to_rebuilt"]["beyond_mm2"], &told["rebuilt_to_stl"]["max_mm"]), (&json!(201.1), &json!(0.7)));
        assert_eq!((&told["regions"][0]["kind"], &told["regions"][0]["at"], &told["more_regions"]), (&json!("extra"), &json!([1.0, 2.0, 3.0]), &json!(2)));
    }

    #[test]
    fn a_region_counts_past_the_tolerance_and_the_stls_facet_there() {
        let region = |off: f64| json!({"side": "only_in_b", "max_deviation_mm": off});
        let found = json!({"unlisted_regions": 1, "regions": [region(0.07), region(0.09), region(0.07)]});
        let told = told(&found, &[0.03, 0.03, 0.0], 0.05);
        // The second is too far off even so, the third is on a flat facet, and one is not listed.
        assert_eq!(told["counted"], json!(3));
        assert_eq!(told["regions"].as_array().unwrap().iter().map(|r| r["counts"] == true).collect::<Vec<_>>(), [true, true, false]);
    }

    #[test]
    fn a_confirmed_design_is_within_only_where_the_comparison_finds_nothing() {
        let after = |compare: Value, confirmed: bool| {
            let mut check = json!({"verdict": "outside tolerance", "compare": compare});
            settle(&mut check, confirmed);
            (check["verdict"] == WITHIN, check["confirmed"] == true)
        };
        let clean = json!({"counted": 0, "warnings": []});
        assert_eq!(after(clean.clone(), true), (true, true));
        // Something is off at a place in doubt, whatever the comparison says.
        assert_eq!(after(clean, false), (false, false));
        // A region counts, a face could not be read, SolidCraft could not compare, or was not asked to.
        for compare in [json!({"counted": 1, "warnings": []}), json!({"counted": 0, "warnings": ["a face"]}), json!({"error": "no"}), Value::Null] {
            assert_eq!(after(compare, true), (false, true));
        }
    }

    #[test]
    fn the_surfaces_agree_away_from_every_region() {
        let found = |regions: Value, more: u64, warnings: Value| Ok(json!({"identical": regions == json!([]), "regions": regions, "unlisted_regions": more, "warnings": warnings, "sampling": {"spacing_mm": 0.5, "points_a": 900}}));
        let region = json!([{"bbox": {"min": [0.0, 0.0, 0.0], "max": [2.0, 4.0, 6.0]}}]);
        let agreed = Agreed::of(&found(region.clone(), 0, json!([]))).unwrap();
        // The samples are 0.5 mm apart, so what is off can reach past the box.
        assert!(!agreed.at(&[[1.0, 1.0, 1.0]], 0.1) && !agreed.at(&[[3.05, 1.0, 1.0]], 0.1) && agreed.at(&[[3.15, 1.0, 1.0]], 0.1));
        // A long facet that reaches over the region, with its corners and its middle outside.
        assert!(!agreed.at(&[[-9.0, 1.0, 1.0], [30.0, 1.0, 1.0], [30.0, 2.0, 1.0]], 0.1));
        assert!(Agreed::of(&found(json!([]), 0, json!([]))).unwrap().at(&[[0.0; 3]], 1.0));
        // Not all of it was compared, or nothing says where a region is.
        assert!(Agreed::of(&found(region.clone(), 1, json!([]))).is_none() && Agreed::of(&found(region, 0, json!(["a face"]))).is_none());
        // SolidCraft 0.77.0: its boxes are too small, but "no region" holds.
        let older = |regions: Value| found(regions, 0, json!([])).map(|mut f| { f["sampling"] = json!({"spacing_mm": 0.5, "triangles_a": 12}); f });
        assert!(Agreed::of(&older(json!([{"bbox": {"min": [0, 0, 0], "max": [1, 1, 1]}}]))).is_none() && Agreed::of(&older(json!([]))).is_some());
        assert!(Agreed::of(&found(json!([{"side": "only_in_a"}]), 0, json!([]))).is_none() && Agreed::of(&Err("no".to_string())).is_none());
    }

    #[test]
    fn only_a_facet_of_a_round_has_a_depth_and_never_over_what_was_measured() {
        // A drum of 24 sides, 10 mm in radius and high: its facets lie up to 0.086 mm inside the round.
        let rim = |i: usize, z: f64| { let a = (i % 24) as f64 * std::f64::consts::TAU / 24.0; [10.0 * a.cos(), 10.0 * a.sin(), z] };
        let mut triangles = Vec::new();
        for i in 0..24 {
            let [a, b, c, d] = [rim(i, 0.0), rim(i + 1, 0.0), rim(i + 1, 10.0), rim(i, 10.0)];
            triangles.extend([[a, b, c], [a, c, d], [[0.0; 3], b, a], [[0.0, 0.0, 10.0], d, c]]);
        }
        let mesh = Mesh::weld(&stlr_core::stl::Soup { triangles, ascii: false }, 1e-9);
        let (side, top) = (Some([9.95, 0.6, 5.0]), Some([3.0, 1.0, 10.0]));
        let deep = facet_depths(&mesh, &[side, top, None], 1.0);
        assert!(deep[0] > 0.086 && deep[1] < 0.001 && deep[2] == 0.0, "{deep:?}");
        assert_eq!(facet_depths(&mesh, &[side], 0.02), [0.02]);
    }
}
