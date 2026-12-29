//! SolidCraft's own comparison of the rebuilt part with the STL's mesh (`inspect.compare`), beside the
//! plugin's check (issue #431). It samples both surfaces every 0.5 mm, where the check goes by the
//! STL's corners and a mesh of the part of at most 16,384 triangles.

use serde_json::{Value, json};

use crate::features::step;
use crate::rebuild::{round_len, round3};

/// SolidCraft's smallest tolerance for it, in mm.
const FINEST: f64 = 0.001;
/// The most regions listed, the largest first.
const REGIONS: usize = 50;

/// What SolidCraft says of `body` and the mesh `reference`, for the reply's `check.compare`. Nothing
/// is judged by it yet (decision 431-p1.1): where it can't compare the two, it says why.
pub fn compare(body: &str, reference: &str, tolerance: f64) -> Value {
    if tolerance < FINEST {
        return json!({"error": format!("SolidCraft compares to {FINEST} mm at best")});
    }
    match step("inspect.compare", json!({"a": body, "b": reference, "tolerance": tolerance, "measure_regions": false, "max_regions": REGIONS})) {
        Ok(found) => told(&found),
        Err(why) => json!({"error": why}),
    }
}

/// The part of SolidCraft's reply that is kept: the STL's side first, as in the check.
fn told(found: &Value) -> Value {
    let way = |side: &str| {
        let d = &found["deviation"][side];
        let len = |k: &str| d[k].as_f64().map(round_len);
        json!({"max_mm": len("max_mm"), "mean_mm": len("mean_mm"), "beyond_mm2": len("area_beyond_mm2"), "at": d["at"]})
    };
    let point = |v: &Value| serde_json::from_value(v.clone()).ok().map(round3);
    let regions: Vec<Value> = found["regions"].as_array().into_iter().flatten().map(|r| {
        json!({
            "kind": if r["side"] == "only_in_a" { "extra" } else { "missing" },
            "area_mm2": r["area_mm2"].as_f64().map(round_len), "max_mm": r["max_deviation_mm"].as_f64().map(round_len),
            "at": point(&r["at"]), "bbox": {"min": point(&r["bbox"]["min"]), "max": point(&r["bbox"]["max"])},
        })
    }).collect();
    json!({"identical": found["identical"], "stl_to_rebuilt": way("b_to_a"), "rebuilt_to_stl": way("a_to_b"), "regions": regions, "more_regions": found["unlisted_regions"], "warnings": found["warnings"]})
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
        let told = told(&found);
        assert_eq!((&told["stl_to_rebuilt"]["beyond_mm2"], &told["rebuilt_to_stl"]["max_mm"]), (&json!(201.1), &json!(0.7)));
        assert_eq!((&told["regions"][0]["kind"], &told["regions"][0]["at"], &told["more_regions"]), (&json!("extra"), &json!([1.0, 2.0, 3.0]), &json!(2)));
    }
}
