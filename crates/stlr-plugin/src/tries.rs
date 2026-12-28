//! What the rounds and chamfers cost: every try of one goes through [`run`], which counts and times
//! it for the reply (#428). SolidCraft's clock counts whole seconds, so one short try reads as 0 or
//! 1 s; the sum over many is right.

use std::cell::RefCell;

use serde_json::{Value, json};
use stlr_core::program::{Feature, Parameter};

use crate::builder::{self, Outcome};
use crate::craft::plugin::types::PluginError;
use crate::features::Params;
use crate::host;

/// The tries of one feature.
#[derive(Debug, Clone, Default)]
struct Tries {
    feature: String,
    /// The edges the Program picks, and those left sharp in the end.
    edges: usize,
    left_sharp: usize,
    tries: usize,
    refused: usize,
    seconds: u64,
    seconds_refused: u64,
}

impl Tries {
    fn count(&mut self, seconds: u64, made: bool) {
        self.tries += 1;
        self.seconds += seconds;
        if !made {
            self.refused += 1;
            self.seconds_refused += seconds;
        }
    }
}

thread_local! {
    static LOG: RefCell<Vec<Tries>> = const { RefCell::new(Vec::new()) };
}

/// Forgets the tries of the run before.
pub fn clear() {
    LOG.with(|l| l.borrow_mut().clear());
}

/// The tries from now on are those of `feature`, which picks `edges`.
pub fn begin(feature: &str, edges: usize) {
    LOG.with(|l| l.borrow_mut().push(Tries { feature: feature.to_string(), edges, ..Tries::default() }));
}

/// `edges` of the feature begun last stay sharp.
pub fn left_sharp(edges: usize) {
    LOG.with(|l| {
        if let Some(t) = l.borrow_mut().last_mut() {
            t.left_sharp = edges;
        }
    });
}

/// Makes `one`, a part or the whole of the feature begun last.
pub fn run(built: &mut Params, body: &str, one: Feature, declared: Vec<Parameter>) -> Result<Outcome, PluginError> {
    let from = host::now();
    let outcome = builder::run(built, body, one, declared).map_err(PluginError::Unsupported)?;
    let seconds = host::now().saturating_sub(from);
    LOG.with(|l| {
        if let Some(t) = l.borrow_mut().last_mut() {
            t.count(seconds, matches!(outcome, Outcome::Made(_)));
        }
    });
    Ok(outcome)
}

/// Every feature's tries, for the reply.
pub fn told() -> Value {
    let one = |t: &Tries| json!({"feature": t.feature, "edges": t.edges, "left_sharp": t.left_sharp, "tries": t.tries, "refused": t.refused, "seconds": t.seconds, "seconds_refused": t.seconds_refused});
    LOG.with(|l| l.borrow().iter().map(one).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_features_tries_are_counted_apart() {
        clear();
        begin("Fillet 1", 28);
        LOG.with(|l| {
            let mut l = l.borrow_mut();
            l[0].count(103, false);
            l[0].count(1, true);
        });
        left_sharp(4);
        begin("Chamfer 1", 2);
        let told = told();
        assert_eq!(told[0], json!({"feature": "Fillet 1", "edges": 28, "left_sharp": 4, "tries": 2, "refused": 1, "seconds": 104, "seconds_refused": 103}));
        assert_eq!((&told[1]["tries"], &told[1]["left_sharp"]), (&json!(0), &json!(0)));
        clear();
        assert_eq!(super::told(), json!([]));
    }
}
