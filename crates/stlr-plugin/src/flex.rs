//! The flex test: each named size is made 10% larger and rebuilt in a copy of the design, to say
//! which ones can be changed (#83, #430).
//!
//! - **Alone:** the sizes worth the most first, and all of them where that takes little time.
//! - **In groups:** where it would take long, the rest are changed eight at a time, and a group that
//!   fails is halved until the size that breaks something is alone (decision 430-p1.1).

use std::collections::{HashSet, VecDeque};

use serde_json::{Value, json};

use crate::craft::plugin::types::PluginError;
use crate::features::unit_of;
use crate::host;
use crate::rebuild::round_len;

/// The time the rebuilds may take in all, in ms (decisions 83-p1.1 and 9-p17.18).
const LIMIT_MS: f64 = 60_000.0;

/// The time in which every size is tried alone, in ms: past it, the rest are tried in groups.
const ALONE_MS: f64 = 20_000.0;

/// The variants of the first call, whatever they take: to learn how long one takes. (One size of the
/// owner's 18 DP takes 15 s.)
const FIRST: usize = 2;

/// The sizes tried alone, as far as [`ALONE_MS`] goes, where the rest are tried in groups.
const ALONE: usize = 12;

/// The sizes of one group.
const GROUP: usize = 8;

/// The longest name SolidCraft takes for a variant, in bytes.
const LABEL: usize = 80;

/// Groups are only tried while at most one in this many sizes breaks something: past that, most groups
/// fail, and halving them takes longer than each size alone.
const FEW: usize = 6;

/// The variants SolidCraft takes in one `inspect.parameter_variants` call.
const VARIANTS: usize = 12;

/// A size to try: its name, its value, and its unit (none for how many there are of something).
pub type Size = (String, f64, &'static str);

/// The sizes of a tree the plugin built, whose units its names say.
pub fn named(parameters: &[(String, f64)]) -> Vec<Size> {
    parameters.iter().map(|(n, v)| (n.clone(), *v, unit_of(n))).collect()
}

/// Tries every size as far as the time goes, the first `ahead` of them before the others. The reply is SolidCraft's, one result for each size
/// that was tried alone; `together` names those that hold in a group, and `untried` the rest.
pub fn flex(parameters: &[Size], ahead: usize) -> Result<Value, PluginError> {
    if parameters.is_empty() {
        return Ok(Value::Null);
    }
    let total = parameters.len();
    let run = |variants: &[Value], done: usize| {
        host::progress(0.9 + 0.1 * done as f32 / total as f32, &format!("Trying the sizes ({done} of {total})"));
        host::run("inspect.parameter_variants", &json!({"variants": variants}))
    };
    let mut as_built = AsBuilt::default();
    let mut all = Value::Null;
    let mut results: Vec<(usize, Value)> = Vec::new();
    let mut together: Vec<usize> = Vec::new();
    let (mut spent, mut tried) = (0.0, 0);
    let mut left: VecDeque<Vec<usize>> = by_worth(parameters, ahead).into_iter().map(|i| vec![i]).collect();
    let mut grouped = false;
    // The sizes that broke something alone.
    let mut broke_alone = 0;
    while !left.is_empty() {
        let pace = if tried == 0 { 0.0 } else { spent / tried as f64 };
        let few = broke_alone * FEW <= results.len();
        if !grouped && tried > 0 && few && !alone(results.len(), left.len(), spent, pace) {
            let rest: Vec<usize> = left.drain(..).flatten().collect();
            left = groups(parameters, &rest).into();
            grouped = true;
        }
        let mut n = batch(tried, spent, if grouped || !few { LIMIT_MS } else { ALONE_MS }).min(left.len());
        if !grouped && few && spent + pace * left.len() as f64 > ALONE_MS {
            n = n.min(ALONE.saturating_sub(results.len()).max(1));
        }
        if n == 0 {
            break;
        }
        let sets: Vec<Vec<usize>> = left.drain(..n).collect();
        let variants: Vec<Value> = sets.iter().map(|set| variant(parameters, set)).collect();
        let mut reply = run(&variants, results.len() + together.len())?;
        let Some(answers) = reply["results"].as_array_mut().map(std::mem::take) else { break };
        tried += n;
        as_built.look(&answers)?;
        for (set, mut answer) in sets.into_iter().zip(answers) {
            spent += answer["ms"].as_f64().unwrap_or(0.0);
            let broke = broken(&answer, &as_built.features);
            if !broke.is_empty() {
                answer["ok"] = json!(false);
                answer["broke"] = json!(broke);
            }
            match set[..] {
                [one] => {
                    broke_alone += usize::from(!grouped && answer["ok"].as_bool() != Some(true));
                    results.push((one, answer));
                }
                _ if answer["ok"].as_bool() == Some(true) => together.extend(set),
                _ => {
                    let (a, b) = set.split_at(set.len() / 2);
                    left.extend([a.to_vec(), b.to_vec()]);
                }
            }
        }
        if all.is_null() {
            all = reply;
        }
    }
    results.sort_by_key(|r| r.0);
    all["results"] = results.into_iter().map(|r| r.1).collect();
    let names = |mut of: Vec<usize>| -> Vec<&str> {
        of.sort_unstable();
        of.into_iter().map(|i| parameters[i].0.as_str()).collect()
    };
    if !together.is_empty() {
        all["together"] = json!(names(together));
    }
    if !left.is_empty() {
        all["untried"] = json!(names(left.into_iter().flatten().collect()));
    }
    Ok(all)
}

/// `v`, the value of a size, as the test changes it: 10% larger, and one more of what is
/// counted (decision 442-p7.1).
fn larger(v: f64, unit: &str) -> f64 {
    if unit.is_empty() { v + 1.0 } else { round_len(v * 1.1) }
}

/// Every parameter of `set` 10% larger, or one more.
fn variant(parameters: &[Size], set: &[usize]) -> Value {
    let changes: serde_json::Map<String, Value> = set.iter().map(|&i| &parameters[i]).map(|(name, v, unit)| (name.clone(), json!(format!("{} {unit}", larger(*v, unit))))).collect();
    let name = match *set {
        [i] if parameters[i].2.is_empty() && parameters[i].0.len() + 3 <= LABEL => format!("{} +1", parameters[i].0),
        [i] if parameters[i].0.len() + 5 <= LABEL => format!("{} +10%", parameters[i].0),
        _ => format!("{} sizes +10%, from size {}", set.len(), set.first().map_or(0, |i| i + 1)),
    };
    json!({"name": name, "set": changes})
}

/// The parameters in the order of what changing them is worth: the base, walls, diameters and
/// spacings first; rounds, chamfers and depths last. The first `ahead` go before all others.
fn by_worth(parameters: &[Size], ahead: usize) -> Vec<usize> {
    let worth = |name: &str| {
        let has = |parts: &[&str]| parts.iter().any(|p| name.contains(p));
        if has(&["fillet_", "chamfer_", "_depth"]) {
            2
        } else if name.starts_with("base_") || has(&["thickness", "diameter", "spacing"]) {
            0
        } else {
            1
        }
    };
    let mut order: Vec<usize> = (0..parameters.len()).collect();
    order.sort_by_key(|&i| (i >= ahead, worth(&parameters[i].0)));
    order
}

/// Whether the next sizes are tried alone too, after `done` took `spent` ms at `pace` each: when all
/// `left` fit in [`ALONE_MS`], or else the first [`ALONE`].
fn alone(done: usize, left: usize, spent: f64, pace: f64) -> bool {
    spent + pace * left as f64 <= ALONE_MS || done < ALONE && spent + pace <= ALONE_MS
}

/// `rest` in groups of [`GROUP`] at most. The sizes of one feature go into different groups: a change
/// of one can make up for another's.
fn groups(parameters: &[Size], rest: &[usize]) -> Vec<Vec<usize>> {
    // `boss_1_length_2` is Boss 1's.
    let feature = |i: usize| {
        let name = &parameters[i].0;
        let digits = name.find(|c: char| c.is_ascii_digit()).unwrap_or(0);
        name[digits..].find('_').map_or(name.as_str(), |k| &name[..digits + k])
    };
    let mut sorted = rest.to_vec();
    sorted.sort_by_key(|&i| feature(i));
    let n = rest.len().div_ceil(GROUP);
    (0..n).map(|k| sorted.iter().copied().skip(k).step_by(n).collect()).collect()
}

/// How many variants the next call takes, after `tried` took `spent` ms: as many as fit in the rest
/// of `limit` at that pace, and none when no more do.
fn batch(tried: usize, spent: f64, limit: f64) -> usize {
    if tried == 0 {
        return FIRST;
    }
    let each = (spent / tried as f64).max(1.0);
    (((limit - spent) / each).floor().max(0.0) as usize).min(VARIANTS)
}

/// The features whose change warned, as the design has them.
#[derive(Default)]
struct AsBuilt {
    asked: HashSet<u64>,
    features: Value,
}

impl AsBuilt {
    /// Asks for the features that `answers` warn of and that weren't asked for yet.
    fn look(&mut self, answers: &[Value]) -> Result<(), PluginError> {
        let warned = answers.iter().flat_map(|r| r["diagnostics"]["warned"].as_array().into_iter().flatten()).filter_map(|w| w["feature"].as_u64());
        let mut new: Vec<u64> = warned.filter(|f| !self.asked.contains(f)).collect();
        new.sort_unstable();
        new.dedup();
        if new.is_empty() {
            return Ok(());
        }
        let mut told = host::run("timeline.inspect", &json!({"features": new}))?;
        self.asked.extend(new);
        match (self.features.as_array_mut(), told["features"].as_array_mut()) {
            (Some(have), Some(more)) => have.append(more),
            _ => self.features = told["features"].take(),
        }
        Ok(())
    }
}

/// The warnings of a list of features, each with its feature's name, less the numbers in it (a
/// place moves with the sizes).
fn warnings(features: &Value) -> Vec<(&str, String)> {
    let text = |w: &str| w.chars().filter(|c| !c.is_ascii_digit()).collect();
    features.as_array().into_iter().flatten().filter_map(|f| Some((f["name"].as_str()?, text(f["warning"].as_str()?)))).collect()
}

/// The features that a changed size breaks though SolidCraft builds them: each with a warning it
/// doesn't give in the design `as_built`, a list of its features (decisions 131-p1.1 and
/// 131-p1.2). A cut that no longer reaches the part, a lug that comes loose or an outline that
/// crosses itself is a warning there, not a failure. That a rounded edge now comes in pieces, each of
/// them rounded, breaks nothing (decision 131-p4n.1).
fn broken(changed: &Value, as_built: &Value) -> Vec<String> {
    let own = warnings(as_built);
    let mut out: Vec<String> = Vec::new();
    for w in warnings(&changed["diagnostics"]["warned"]) {
        if !own.contains(&w) && !only_split(&w.1) && !out.iter().any(|n| n == w.0) {
            out.push(w.0.to_string());
        }
    }
    out
}

/// Whether the warning says no more than that edges now exist as several pieces, each of them blended:
/// a hole that got wider ran into a chamfered edge, say.
fn only_split(warning: &str) -> bool {
    let blended = |s: &str| s == "every piece is blended";
    let split = |s: &str| s.starts_with("the saved edge ") && s.contains(" now exists as ") && s.ends_with(" pieces");
    warning.split("; ").any(blended) && warning.split("; ").all(|s| blended(s) || split(s))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sizes(names: &[&str]) -> Vec<Size> {
        named(&names.iter().map(|n| (n.to_string(), 10.0)).collect::<Vec<_>>())
    }

    #[test]
    fn the_sizes_are_tried_as_long_as_the_time_goes() {
        assert_eq!(batch(0, 0.0, LIMIT_MS), FIRST);
        // A small part: every call is full. One of 13 s a change: no more than the minute holds.
        assert_eq!(batch(FIRST, 40.0, LIMIT_MS), VARIANTS);
        assert_eq!(batch(4, 40_000.0, LIMIT_MS), 2);
        assert_eq!(batch(4, LIMIT_MS, LIMIT_MS), 0);
        assert_eq!(batch(4, 90_000.0, LIMIT_MS), 0);
        // No times in the reply: every parameter is tried.
        assert_eq!(batch(4, 0.0, LIMIT_MS), VARIANTS);
    }

    #[test]
    fn sizes_are_tried_alone_while_that_is_quick() {
        // 60 sizes at 0.1 s each; at 1 s each, only the first twelve; at 6 s, as many as fit.
        assert!(alone(4, 56, 400.0, 100.0));
        assert!(alone(4, 56, 4_000.0, 1_000.0) && !alone(12, 48, 12_000.0, 1_000.0));
        assert!(!alone(4, 56, 24_000.0, 6_000.0));
    }

    #[test]
    fn every_variant_has_a_short_name_of_its_own() {
        let long = "a".repeat(LABEL);
        let p = sizes(&["boss_1_length", &long, "pocket_12_corner_radius", "holes_3_counterbore_depth", "step_4_depth", "slot_5_length_2"]);
        let sets: [&[usize]; 5] = [&[0], &[1], &[0, 1, 2, 3, 4, 5], &[1, 2, 3], &[2, 3, 4]];
        let names = sets.map(|set| variant(&p, set)["name"].as_str().unwrap_or_default().to_string());
        assert!(names.iter().all(|n| (1..=LABEL).contains(&n.len())), "{names:?}");
        assert_eq!(names.iter().collect::<HashSet<_>>().len(), names.len(), "{names:?}");
        assert_eq!(names[0], "boss_1_length +10%");
    }

    #[test]
    fn a_rounded_edge_in_pieces_is_no_break() {
        let split = "the saved edge `F23:bore:side:0|F7:top` now exists as 2 pieces; every piece is blended; the saved edge `F24:bore:side:0|F7:top@F8.2` now exists as 3 pieces; every piece is blended";
        let changed = |w: &str| json!({"diagnostics": {"warned": [{"name": "Chamfer 1", "warning": w}]}});
        assert!(broken(&changed(split), &json!([])).is_empty());
        // Together with anything else, or with a piece left sharp, it counts.
        assert_eq!(broken(&changed(&format!("{split}; 1 edge is still sharp")), &json!([])), ["Chamfer 1"]);
        assert_eq!(broken(&changed("the saved edge `F7:top` now exists as 2 pieces"), &json!([])), ["Chamfer 1"]);
    }

    #[test]
    fn a_count_gets_one_more() {
        let p = named(&[("hole_1_count".to_string(), 6.0), ("base_length".to_string(), 20.0)]);
        assert_eq!(variant(&p, &[0]), json!({"name": "hole_1_count +1", "set": {"hole_1_count": "7 "}}));
        assert_eq!(variant(&p, &[0, 1])["set"], json!({"hole_1_count": "7 ", "base_length": "22 mm"}));
    }

    #[test]
    fn the_sizes_worth_most_come_first() {
        let p = sizes(&["fillet_1_radius", "boss_1_length", "pocket_1_depth", "hole_1_diameter", "base_height"]);
        assert_eq!(by_worth(&p, 0), [3, 4, 1, 0, 2]);
        // Those that somebody added by hand before all others.
        assert_eq!(by_worth(&p, 2), [1, 0, 3, 4, 2]);
    }

    #[test]
    fn a_features_sizes_go_into_different_groups() {
        let p = sizes(&["boss_1_length", "boss_1_width", "boss_1_height", "boss_10_length", "step_2_depth", "step_2_length", "base_height", "base_width", "slot_1_width"]);
        let all: Vec<usize> = (0..p.len()).collect();
        let made = groups(&p, &all);
        assert_eq!(made.iter().map(Vec::len).collect::<Vec<_>>(), [5, 4]);
        assert!(made.iter().all(|g| !(g.contains(&4) && g.contains(&5))), "{made:?}");
        assert!(groups(&p, &[]).is_empty());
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
}
