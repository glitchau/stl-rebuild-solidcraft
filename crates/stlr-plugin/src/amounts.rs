//! How much the model is off at a gap that has faces, and which way, from what the check measured
//! there (issue #160, decision 160-p4p.1). A gap the plugin can't name says so in its text.

use serde_json::{json, Value};

/// The share of a gap's area off that has to be off one way for it to be called that way.
const MOST: f64 = 0.9;

/// Keeps in `gap`, as `beyond`, what the check found off in it: `parts` are the check's entries, of
/// the whole gap or of each of its faces, `[missing mm², extra mm², the most in mm, a point that is off]`.
/// The gap's `at`, where its note goes, is then such a point, of the entry with the most off.
pub fn put<'a>(gap: &mut Value, parts: impl IntoIterator<Item = &'a Value>) {
    let one = |p: &Value, i: usize| p[i].as_f64().unwrap_or(0.0);
    let mut place = (0.0, &Value::Null);
    let parts = parts.into_iter().inspect(|p| {
        let area = one(p, 0) + one(p, 1);
        if area > place.0 && p[3].is_array() {
            place = (area, &p[3]);
        }
    });
    let (missing, extra, most) = parts.into_iter().fold((0.0, 0.0, 0.0_f64), |(m, e, d), p| (m + one(p, 0), e + one(p, 1), d.max(one(p, 2))));
    if place.1.is_array() {
        gap["at"] = place.1.clone();
    }
    if missing + extra > 0.0 {
        gap["beyond"] = json!({"off": way(missing, extra), "missing_mm2": crate::rebuild::round_len(missing), "extra_mm2": crate::rebuild::round_len(extra), "max_mm": crate::rebuild::round_len(most)});
    }
}

fn way(missing: f64, extra: f64) -> &'static str {
    let all = missing + extra;
    if missing >= MOST * all {
        "missing"
    } else if extra >= MOST * all {
        "extra"
    } else {
        "mixed"
    }
}

/// Adds to the text of each gap that has no name what [`put`] kept, for all the gaps of one missing
/// feature together.
pub fn tell(gaps: &mut [Value]) {
    let said: Vec<Option<String>> = gaps
        .iter()
        .map(|g| {
            let same = gaps.iter().filter(|x| !g["part_of"].is_null() && x["part_of"] == g["part_of"]);
            let sum = |key: &'static str| same.clone().filter_map(move |x| x["beyond"][key].as_f64());
            let (missing, extra) = (sum("missing_mm2").sum::<f64>(), sum("extra_mm2").sum::<f64>());
            let most = sum("max_mm").fold(0.0, f64::max);
            // A place that the check found has its way in `off`.
            (g["kind"] == "unknown" && g["off"].is_null() && missing + extra > 0.0).then(|| {
                let what = match way(missing, extra) {
                    "missing" => "the model lacks material here",
                    "extra" => "the model has too much material here",
                    _ => "the model is off both ways here",
                };
                // Only a part of it is off: the rest is as it should be.
                let whole: f64 = same.clone().filter_map(|x| x["area_mm2"].as_f64()).sum();
                let part = if missing + extra < MOST * whole { format!(" on {:.1} of its {whole:.1} mm\u{b2}", missing + extra) } else { String::new() };
                format!("{what}{part}, by up to {most:.2} mm")
            })
        })
        .collect();
    for (gap, said) in gaps.iter_mut().zip(said) {
        if let (Some(said), Some(text)) = (said, gap["text"].as_str()) {
            gap["text"] = json!(format!("{text}; {said}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gap_without_a_name_says_which_way_the_model_is_off_and_how_far() {
        let mut gaps = vec![
            json!({"kind": "unknown", "text": "a", "part_of": 0}),
            json!({"kind": "unknown", "text": "a", "part_of": 0}),
            json!({"kind": "pocket", "text": "a pocket", "part_of": 2}),
            json!({"kind": "unknown", "text": "b", "part_of": 3, "off": "extra"}),
            json!({"kind": "unknown", "text": "c", "part_of": 4}),
            json!({"kind": "unknown", "text": "d", "part_of": 5, "area_mm2": 1028.64}),
        ];
        put(&mut gaps[0], &[json!([0.0, 30.0, 1.5])]);
        put(&mut gaps[1], &[json!([0.0, 5.0, 2.25, [1, 2, 3]]), json!([1.0, 9.0, 0.5, [4, 5, 6]])]);
        put(&mut gaps[2], &[json!([0.0, 5.0, 2.0])]);
        put(&mut gaps[4], &[json!([0.0, 0.0, 0.0])]);
        put(&mut gaps[5], &[json!([28.1, 0.0, 0.5])]);
        assert_eq!((gaps[1]["at"].clone(), gaps[0]["at"].is_null()), (json!([4, 5, 6]), true));
        tell(&mut gaps);
        let texts: Vec<&str> = gaps.iter().filter_map(|g| g["text"].as_str()).collect();
        let far = "a; the model has too much material here, by up to 2.25 mm";
        assert_eq!(texts, [far, far, "a pocket", "b", "c", "d; the model lacks material here on 28.1 of its 1028.6 mm\u{b2}, by up to 0.50 mm"]);
        assert_eq!((gaps[0]["beyond"]["off"].as_str(), gaps[4]["beyond"].is_null()), (Some("extra"), true));
        assert_eq!((way(9.5, 0.5), way(5.0, 5.0)), ("missing", "mixed"));
    }
}
