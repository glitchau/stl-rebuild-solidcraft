//! The order in which the edges of a round or chamfer are tried, and what that costs (#428).
//!
//! - **The order:** a small feature as a whole first, a large one set by set. A set SolidCraft refuses
//!   goes on in halves, so one bad edge doesn't take the others out of their feature ([`blend`]).
//! - **The cost:** every try goes through [`run`], which counts and times it for the reply. SolidCraft's
//!   clock counts whole seconds, so one short try reads as 0 or 1 s; the sum over many is right.

use std::cell::RefCell;
use std::collections::VecDeque;

use serde_json::{Value, json};
use stlr_core::program::{Feature, Parameter};

use crate::builder::{self, Done, Outcome};
use crate::craft::plugin::types::PluginError;
use crate::designer;
use crate::features::{Params, refusal};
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

/// From this many edges on, a round is made set by set before it is made as a whole: SolidCraft took
/// 103 s to refuse 28 edges it rounds in seconds when they are asked for in sets. One of eight edges
/// it can make as a whole, and not set by set.
const MANY: usize = 12;

/// Once SolidCraft has spent this long refusing parts of one feature, in seconds, a set it refuses
/// goes on edge by edge at once, and no edge is tried twice.
const REFUSED_S: u64 = 30;

/// A set in two, or `None` where nothing says how.
type Apart<T> = dyn Fn(&[T]) -> Option<[Vec<T>; 2]>;

/// What the order of the tries goes by.
pub struct How<'a, T> {
    /// Whether two edges meet.
    pub meet: &'a dyn Fn(&T, &T) -> bool,
    /// The edge of a set that a refusal names.
    pub named: &'a dyn Fn(&str, &[T]) -> Option<usize>,
    /// Where something else than its chain says how a set is parted: the first part goes first.
    pub apart: &'a Apart<T>,
    /// Whether one set of all the edges is the same try as the whole.
    pub whole: bool,
    /// The edges have corners set back, which are right only where all their edges are made at once:
    /// the whole goes first, however large.
    pub setbacks: bool,
}

/// What came of a round or chamfer.
pub enum Blend<T> {
    /// One feature, as the Program has it.
    Whole(Done),
    /// A feature for each part SolidCraft makes, and the edges it refuses.
    Parts(Vec<Value>, Vec<T>),
    Refused(Outcome),
}

/// Makes the feature begun last on the edges of `sets`: as a whole where SolidCraft takes it so, or
/// else in parts. `whole` makes all of it, and `part` some of its edges.
pub fn blend<T: Clone>(built: &mut Params, sets: Vec<Vec<T>>, how: &How<T>, whole: &mut Whole, part: &mut Part<T>) -> Result<Blend<T>, PluginError> {
    let sets_first = !how.setbacks && sets.len() > 1 && sets.iter().map(Vec::len).sum::<usize>() >= MANY;
    let mut refused = None;
    if !sets_first {
        match whole(built)? {
            Outcome::Made(done) => return Ok(Blend::Whole(done)),
            other => refused = Some(other),
        }
    }
    let known = match &refused {
        Some(Outcome::Refused(why)) if how.whole && sets.len() == 1 => Some(why.clone()),
        _ => None,
    };
    let before = if sets_first { Some((designer::checkpoint()?, built.mark())) } else { None };
    let (mut features, mut last) = (Vec::new(), None);
    let left = pieces(sets, known, how, &|| refused_seconds() >= REFUSED_S, &mut |set| {
        Ok(match part(built, set)? {
            Outcome::Made(done) => {
                features.extend(done.features);
                None
            }
            Outcome::Refused(why) => {
                last = Some(Outcome::Refused(why.clone()));
                Some(why)
            }
            other => Some(refusal(other)),
        })
    })?;
    if let Some((before, mark)) = before {
        // Every set builds: one feature is how a designer has it, and one size changes them all.
        if last.is_none() && left.is_empty() {
            let (parts, params) = (designer::checkpoint()?, Params(built.0.clone(), built.1.clone()));
            designer::go_back(&before, true)?;
            built.restore(mark);
            if let Outcome::Made(done) = whole(built)? {
                designer::forget(&parts)?;
                designer::forget(&before)?;
                return Ok(Blend::Whole(done));
            }
            designer::go_back(&parts, false)?;
            *built = params;
        }
        designer::forget(&before)?;
    }
    if features.is_empty() {
        return Ok(Blend::Refused(refused.or(last).unwrap_or(Outcome::Empty)));
    }
    Ok(Blend::Parts(features, left))
}

/// Makes a feature on all of its edges, and on some.
type Whole<'a> = dyn FnMut(&mut Params) -> Result<Outcome, PluginError> + 'a;
type Part<'a, T> = dyn FnMut(&mut Params, &[T]) -> Result<Outcome, PluginError> + 'a;

/// An edge SolidCraft refused alone.
struct Left<T> {
    edge: T,
    why: String,
    /// How many parts were made before its last try.
    after: usize,
    /// Refused twice for the same reason.
    settled: bool,
}

/// Tries every set with `add`, which says why one is refused, and returns the edges refused in the
/// end. A refused set goes on without the edge its refusal names, or else in halves; `known` is why
/// the first one is refused already. When it is `late`, it goes on edge by edge.
fn pieces<T: Clone>(sets: Vec<Vec<T>>, mut known: Option<String>, how: &How<T>, late: &dyn Fn() -> bool, add: &mut Add<T>) -> Result<Vec<T>, PluginError> {
    // The edges made, part by part, and those refused.
    let mut made: Vec<Vec<T>> = Vec::new();
    let mut left: Vec<Left<T>> = Vec::new();
    for set in sets {
        let mut queue = VecDeque::from([set]);
        let first = left.len();
        while let Some(mut set) = queue.pop_front() {
            let why = match known.take() {
                Some(why) => why,
                None => match add(&set)? {
                    Some(why) => why,
                    None => {
                        made.push(set);
                        continue;
                    }
                },
            };
            if set.len() < 2 {
                left.extend(set.into_iter().map(|edge| Left { edge, why: why.clone(), after: made.len(), settled: false }));
            } else if let Some(k) = (how.named)(&why, &set) {
                // The edge it can't round with the others goes first, alone.
                let one = set.remove(k);
                queue.push_front(set);
                queue.push_front(vec![one]);
            } else if late() {
                set.into_iter().rev().for_each(|one| queue.push_front(vec![one]));
            } else {
                let [a, b] = (how.apart)(&set).unwrap_or_else(|| halves(&set, how.meet));
                queue.push_front(b);
                queue.push_front(a);
            }
        }
        // Those that could not be made before the ones beside them were.
        let mut k = first;
        while k < left.len() {
            if late() {
                break;
            }
            k = if left[k].after < made.len() && !left[k].settled && again(&mut left, k, &mut made, add)? { first } else { k + 1 };
        }
    }
    let mut k = 0;
    while k < left.len() && !late() {
        let one = &left[k];
        let beside = made[one.after..].iter().flatten().any(|e| (how.meet)(e, &one.edge));
        k = if (beside || !one.settled && one.after < made.len()) && again(&mut left, k, &mut made, add)? { k } else { k + 1 };
    }
    Ok(left.into_iter().map(|l| l.edge).collect())
}

/// Makes some edges, or says why SolidCraft refuses them.
type Add<'a, T> = dyn FnMut(&[T]) -> Result<Option<String>, PluginError> + 'a;

/// Tries the refused edge `k` once more. Whether it is made now, and so no longer among `left`.
fn again<T: Clone>(left: &mut Vec<Left<T>>, k: usize, made: &mut Vec<Vec<T>>, add: &mut Add<T>) -> Result<bool, PluginError> {
    let Some(why) = add(std::slice::from_ref(&left[k].edge))? else {
        made.push(vec![left.remove(k).edge]);
        return Ok(true);
    };
    let one = &mut left[k];
    (one.settled, one.after) = (why == one.why, made.len());
    one.why = why;
    Ok(false)
}

/// A set of two edges or more in two, where the fewest edges of one half meet the other's: along its
/// chain, in the middle half of it.
fn halves<T: Clone>(set: &[T], meet: &dyn Fn(&T, &T) -> bool) -> [Vec<T>; 2] {
    // Outwards from one edge, and then again from the one reached last: from an end of the chain.
    let walk = |from: usize| {
        let mut order = vec![from];
        let mut k = 0;
        while order.len() < set.len() {
            let next: Vec<usize> = match order.get(k) {
                Some(&at) => (0..set.len()).filter(|i| !order.contains(i) && meet(&set[*i], &set[at])).collect(),
                None => (0..set.len()).find(|i| !order.contains(i)).into_iter().collect(),
            };
            k += usize::from(k < order.len());
            order.extend(next);
        }
        order
    };
    let order = walk(walk(0).last().copied().unwrap_or(0));
    let n = order.len();
    let across = |cut: usize| order[..cut].iter().flat_map(|&a| order[cut..].iter().map(move |&b| (a, b))).filter(|&(a, b)| meet(&set[a], &set[b])).count();
    let cut = (n.div_ceil(4)..=n - n.div_ceil(4)).min_by_key(|&c| (across(c), (2 * c).abs_diff(n))).unwrap_or(n / 2);
    [&order[..cut], &order[cut..]].map(|half| {
        let mut half = half.to_vec();
        half.sort_unstable();
        half.into_iter().map(|i| set[i].clone()).collect()
    })
}

/// How long SolidCraft took to refuse parts of the feature begun last, in seconds.
fn refused_seconds() -> u64 {
    LOG.with(|l| l.borrow().last().map_or(0, |t| t.seconds_refused))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The parts asked for one after the other, and the edges left, where `refuse` says why a part
    /// (with what was made before it) is refused. Edges are numbers, and neighbours meet.
    fn tried(sets: &[&[i32]], late: bool, refuse: impl Fn(&[i32], &[i32]) -> Option<String>) -> (Vec<Vec<i32>>, Vec<i32>) {
        let named = |why: &str, set: &[i32]| why.strip_prefix("edge ").and_then(|n| set.iter().position(|e| e.to_string() == n));
        let how = How { meet: &|a: &i32, b: &i32| a.abs_diff(*b) == 1, named: &named, apart: &|_| None, whole: true, setbacks: false };
        let (mut asked, mut have) = (Vec::new(), Vec::new());
        let left = pieces(sets.iter().map(|s| s.to_vec()).collect(), None, &how, &|| late, &mut |set| {
            asked.push(set.to_vec());
            let why = refuse(set, &have);
            if why.is_none() {
                have.extend(set);
            }
            Ok(why)
        });
        (asked, left.unwrap_or_default())
    }

    #[test]
    fn a_refused_set_goes_on_in_halves() {
        let bad = |set: &[i32], _: &[i32]| set.contains(&2).then(|| "no".to_string());
        let (asked, left) = tried(&[&[1, 2, 3, 4, 5, 6, 7, 8], &[20, 21]], false, bad);
        // The good half and the other set are whole, and edge 2 has one more try beside its neighbours.
        assert!([vec![5, 6, 7, 8], vec![3, 4], vec![20, 21]].iter().all(|s| asked.contains(s)), "{asked:?}");
        assert_eq!((left, asked.iter().filter(|s| **s == [2]).count()), (vec![2], 2));
        // Once much time went into refusals: edge by edge, and each once.
        let (asked, left) = tried(&[&[1, 2, 3, 4]], true, bad);
        assert_eq!((asked, left), (vec![vec![1, 2, 3, 4], vec![1], vec![2], vec![3], vec![4]], vec![2]));
    }

    #[test]
    fn an_edge_a_refusal_names_goes_first_and_the_rest_stay_together() {
        let (asked, left) = tried(&[&[1, 2, 3, 4]], false, |set, _| (set.len() > 1 && set.contains(&3)).then(|| "edge 3".to_string()));
        assert_eq!((asked, left), (vec![vec![1, 2, 3, 4], vec![3], vec![1, 2, 4]], vec![]));
    }

    #[test]
    fn a_refused_edge_is_tried_again_after_the_ones_beside_it() {
        // Edge 1 needs edge 2, and edge 2 edge 3; edge 9 needs edge 10, of a later set.
        let after = |set: &[i32], have: &[i32]| set.iter().find(|e| [1, 2, 9].contains(*e) && !have.contains(&(**e + 1))).map(|e| format!("needs {}", e + 1));
        let (asked, left) = tried(&[&[1, 2, 3], &[9], &[10, 11]], false, after);
        assert!(left.is_empty(), "{asked:?}");
    }

    #[test]
    fn a_chain_is_cut_where_it_is_weakest() {
        let meet = |a: &i32, b: &i32| a.abs_diff(*b) == 1;
        assert_eq!(halves(&[1, 2, 3, 4, 5, 6], &meet), [vec![4, 5, 6], vec![1, 2, 3]]);
        // Two chains: between them, not in the middle.
        assert_eq!(halves(&[1, 2, 3, 7, 8], &meet).map(|h| h.len()), [2, 3]);
        assert_eq!(halves(&[4, 5], &meet).map(|h| h.len()), [1, 1]);
    }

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
