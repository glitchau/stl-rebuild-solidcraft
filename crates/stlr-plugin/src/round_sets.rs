//! The edges of one Fillet feature in the sets a designer would pick, when SolidCraft refuses
//! them all at once (decision 9-p21.21), and the corner edges the STL no longer shows
//! (decision 9-p21.22).
//!
//! - **Sets:** the picked edges that meet, all outer or all hollow. The outer sets are rounded
//!   first: a hollow round then runs over them, and rounds the mitre where two of them meet.
//! - **An edge SolidCraft names as too narrow** for its set is rounded first, alone.
//! - **Corner edges:** where two picked edges meet, the third edge there may be all corner: a ball
//!   as wide as the edge is long leaves no strip of its own round, so the face model has no
//!   blend for it. The STL is off its middle as far as a round of that radius is.

use std::cell::RefCell;

use serde_json::Value;
use stlr_core::deviation::Tree;
use stlr_core::geom::{self, V3};
use stlr_core::mesh::Mesh;
use stlr_core::program::{EdgeRef, Feature, Op, Program, Size};

use crate::blend_build::{self, BodyEdge};
use crate::builder::{self, Done, Outcome};
use crate::craft::plugin::types::PluginError;
use crate::features::Params;
use crate::rebuild::round3;

thread_local! {
    /// The STL the run rebuilds.
    static STL: RefCell<Option<Mesh>> = const { RefCell::new(None) };
}

/// Keeps the STL the features built from now on are for.
pub fn reading(mesh: &Mesh) {
    STL.with(|s| *s.borrow_mut() = Some(mesh.clone()));
}

/// An edge of a set: where it is picked, and its ends.
#[derive(Debug, Clone, PartialEq)]
struct Pick {
    at: V3,
    ends: [V3; 2],
    hollow: bool,
    /// Whether it is one of the feature's own picks, not a corner edge found here.
    own: bool,
}

/// The radius of a plain round whose edges are each picked: the only kind taken apart here.
fn plain(feature: &Feature, program: &Program) -> Option<f64> {
    let Op::Fillet(f) = &feature.op else { return None };
    if f.radius2.is_some() || f.corner.is_some() || !f.setbacks.is_empty() || f.tangent_chain || f.edges.len() < 2 {
        return None;
    }
    match &f.radius {
        Size::Number(r) => Some(*r),
        Size::Expr(e) => program.parameters.iter().find(|p| p.name == *e).map(|p| p.value),
    }
}

/// Makes a plain round of several edges: all at once, or else set by set. `None` when it isn't
/// one, or no set can be read: the caller makes it as before.
pub fn make(built: &mut Params, body: &str, feature: &Feature, program: &Program, notes: &mut Vec<String>) -> Result<Option<Outcome>, PluginError> {
    let Some(r) = plain(feature, program) else { return Ok(None) };
    let Some(mesh) = STL.with(|s| s.borrow().clone()) else { return Ok(None) };
    let edges = blend_build::body_edges(body).map_err(PluginError::Unsupported)?;
    let picks = own_picks(feature, &edges, r, &|p| mesh.contains(p));
    let others: Vec<V3> = program.features.iter().filter(|f| f.id != feature.id).flat_map(|f| picked(&f.op)).collect();
    let tree = crate::rebuild::stl_tree(&mesh);
    let corners = corner_edges(&picks, &edges, &others, r, &tree, &|p| mesh.contains(p));

    let mut all: Vec<Value> = Vec::new();
    let mut count = 0;
    let mut add = |built: &mut Params, set: &[Pick], name: Option<String>| -> Result<Option<String>, PluginError> {
        let mut one = feature.clone();
        if let Some(name) = name {
            one.id.clone_from(&name);
            one.name = Some(name);
        }
        if let Op::Fillet(f) = &mut one.op {
            f.edges = set.iter().map(|p| EdgeRef::Point(p.at)).collect();
            f.hollow = Vec::new();
        }
        Ok(match builder::run(built, body, one, program.parameters.clone()).map_err(PluginError::Unsupported)? {
            Outcome::Made(d) => {
                all.extend(d.features);
                None
            }
            other => Some(crate::features::refusal(other)),
        })
    };

    // All its picks, as they are given.
    let whole = builder::run(built, body, feature.clone(), program.parameters.clone()).map_err(PluginError::Unsupported)?;
    if let Outcome::Made(mut done) = whole {
        // The corners a ball fills, rounded after the edges that run into them.
        let balls: Vec<Pick> = corners.into_iter().filter(|c| picks.iter().any(|p| p.hollow == c.hollow && meet(p, c))).collect();
        if !balls.is_empty() && add(built, &balls, Some(format!("{} corners", feature.id)))?.is_some() {
            for set in sets(&balls) {
                count += 1;
                add(built, &set, Some(format!("{} corner {count}", feature.id)))?;
            }
        }
        done.features.extend(all);
        return Ok(Some(Outcome::Made(done)));
    }
    if picks.len() < 2 {
        return Ok(None);
    }

    let mut later: Vec<Pick> = Vec::new();
    let mut name = |what: &str| {
        count += 1;
        Some(format!("{} {what} {count}", feature.id))
    };
    for mut set in sets(&picks.iter().chain(&corners).cloned().collect::<Vec<_>>()) {
        loop {
            let Some(why) = add(built, &set, name("set"))? else { break };
            // The edge it can't round with the others goes first, alone.
            if set.len() > 1 && let Some(k) = named(&why, &set) {
                let one = set.remove(k);
                if add(built, std::slice::from_ref(&one), name("edge"))?.is_some() {
                    later.push(one);
                }
                continue;
            }
            // The corners a ball fills go after the edges that run into them.
            let (own, found): (Vec<Pick>, Vec<Pick>) = set.into_iter().partition(|p| p.own);
            if !own.is_empty() && !found.is_empty() {
                if add(built, &own, name("set"))?.is_some() {
                    for p in own {
                        if add(built, std::slice::from_ref(&p), name("edge"))?.is_some() {
                            later.push(p);
                        }
                    }
                }
                set = found;
                continue;
            }
            for p in own.into_iter().chain(found) {
                if add(built, std::slice::from_ref(&p), name("edge"))?.is_some() {
                    later.push(p);
                }
            }
            break;
        }
    }
    // Edges that could not be rounded before the ones beside them were.
    let mut refused = 0;
    for p in later {
        if add(built, std::slice::from_ref(&p), name("edge"))?.is_some() && p.own {
            refused += 1;
        }
    }
    if all.is_empty() {
        return Ok(Some(whole));
    }
    if refused > 0 {
        notes.push(format!("{}: SolidCraft refused {refused} of its {} edges, which are left sharp", feature.id, picks.len()));
    }
    Ok(Some(Outcome::Made(Done { features: all, on_face: false, dof: 0, bodies: Vec::new(), removed: Vec::new(), curves: 0 })))
}

/// The points a feature's edges are picked at.
fn picked(op: &Op) -> Vec<V3> {
    let edges = match op {
        Op::Fillet(f) => &f.edges,
        Op::Chamfer(c) => &c.edges,
        _ => return Vec::new(),
    };
    edges.iter().map(middle).collect()
}

fn middle(e: &EdgeRef) -> V3 {
    match e {
        EdgeRef::Point(p) => *p,
        EdgeRef::SharpEdge([a, b]) => geom::scale(geom::add(*a, *b), 0.5),
    }
}

/// How far `p` is from an edge, through its start, middle and end.
fn from_edge(p: V3, (a, m, b): &BodyEdge) -> f64 {
    let to = |a: V3, b: V3| {
        let ab = geom::sub(b, a);
        let l = geom::dot(ab, ab);
        let t = if l > 0.0 { (geom::dot(geom::sub(p, a), ab) / l).clamp(0.0, 1.0) } else { 0.0 };
        geom::norm(geom::sub(p, geom::add(a, geom::scale(ab, t))))
    };
    to(*a, *m).min(to(*m, *b))
}

/// The feature's picks, each at the middle of the edge nearest it, once an edge. One with no edge
/// within half the radius stays where it is, and meets no other.
fn own_picks(feature: &Feature, edges: &[BodyEdge], r: f64, inside: &dyn Fn(V3) -> bool) -> Vec<Pick> {
    let mut out: Vec<Pick> = Vec::new();
    for p in picked(&feature.op) {
        let near = edges.iter().map(|e| (from_edge(p, e), e)).filter(|(d, _)| *d <= 0.5 * r).min_by(|a, b| a.0.total_cmp(&b.0));
        let (at, ends) = near.map_or((p, [p, p]), |(_, e)| (round3(e.1), [e.0, e.2]));
        if !out.iter().any(|q| q.at == at) {
            out.push(Pick { at, ends, hollow: inside(at), own: true });
        }
    }
    out
}

/// Whether two edges have an end in one place.
fn meet(a: &Pick, b: &Pick) -> bool {
    a.ends.iter().any(|p| b.ends.iter().any(|q| geom::norm(geom::sub(*p, *q)) <= 1e-3))
}

/// The edges of the body no feature picks, at a corner where two of `picks` of one kind meet, whose
/// middle is as far off the STL as a round of radius `r` leaves it: 0.41 of the radius at a square
/// edge, up to 0.6 where the ball of a corner takes it.
fn corner_edges(picks: &[Pick], edges: &[BodyEdge], others: &[V3], r: f64, stl: &Tree, inside: &dyn Fn(V3) -> bool) -> Vec<Pick> {
    let at = |p: V3, q: V3| geom::norm(geom::sub(p, q)) <= 1e-3;
    let two = |end: V3| [true, false].iter().any(|h| picks.iter().filter(|p| p.hollow == *h && p.ends.iter().any(|q| at(end, *q))).count() >= 2);
    edges
        .iter()
        .filter(|e| !at(e.0, e.2) && (two(e.0) || two(e.2)))
        .filter(|e| !picks.iter().any(|p| p.at == round3(e.1)) && !others.iter().any(|p| from_edge(*p, e) <= 0.3 * r))
        .filter(|e| stl.nearest(e.1).is_some_and(|(d, _)| (0.35 * r..=0.6 * r).contains(&d)))
        .map(|e| Pick { at: round3(e.1), ends: [e.0, e.2], hollow: inside(e.1), own: false })
        .collect()
}

/// The picks that meet, all outer or all hollow: the outer ones first.
fn sets(picks: &[Pick]) -> Vec<Vec<Pick>> {
    let mut out: Vec<Vec<Pick>> = Vec::new();
    let mut left = picks.to_vec();
    while !left.is_empty() {
        let mut set = vec![left.remove(0)];
        while let Some(k) = left.iter().position(|p| set.iter().any(|q| q.hollow == p.hollow && meet(p, q))) {
            set.push(left.remove(k));
        }
        out.push(set);
    }
    out.sort_by_key(|s| s[0].hollow);
    out
}

/// Which edge of `set` SolidCraft's refusal names as the one it can't round.
fn named(why: &str, set: &[Pick]) -> Option<usize> {
    let at = why.split(", at the edge at (").nth(1)?.split(')').next()?;
    let at: Vec<f64> = at.split(',').filter_map(|v| v.trim().parse().ok()).collect();
    let at: V3 = at.try_into().ok()?;
    let far = |p: &Pick| from_edge(at, &(p.ends[0], p.at, p.ends[1]));
    let (k, d) = set.iter().map(far).enumerate().min_by(|a, b| a.1.total_cmp(&b.1))?;
    (d <= 0.01).then_some(k)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The edges of a box from the origin.
    fn boxed([x, y, z]: V3) -> Vec<BodyEdge> {
        let c = |k: usize| [if k & 1 == 1 { x } else { 0.0 }, if k & 2 == 2 { y } else { 0.0 }, if k & 4 == 4 { z } else { 0.0 }];
        let mut out = Vec::new();
        for a in 0..8 {
            for bit in [1, 2, 4] {
                if a & bit == 0 {
                    let (p, q) = (c(a), c(a | bit));
                    out.push((p, geom::scale(geom::add(p, q), 0.5), q));
                }
            }
        }
        out
    }

    fn pick(e: &BodyEdge, hollow: bool) -> Pick {
        Pick { at: e.1, ends: [e.0, e.2], hollow, own: true }
    }

    #[test]
    fn edges_that_meet_are_one_set_and_the_outer_ones_come_first() {
        let b = boxed([10.0, 20.0, 30.0]);
        let find = |m: V3| b.iter().find(|e| e.1 == m).copied().unwrap();
        // Two outer edges at one corner, one at the far side, and a hollow one at the first two's corner.
        let (one, two, hollow, far) = (find([5.0, 0.0, 0.0]), find([0.0, 10.0, 0.0]), find([0.0, 0.0, 15.0]), find([5.0, 20.0, 30.0]));
        let picks = [pick(&hollow, true), pick(&one, false), pick(&far, false), pick(&two, false)];
        let middles: Vec<Vec<V3>> = sets(&picks).iter().map(|s| s.iter().map(|p| p.at).collect()).collect();
        assert_eq!(middles, [vec![one.1, two.1], vec![far.1], vec![hollow.1]]);
    }

    #[test]
    fn a_refusal_names_the_edge_that_goes_first() {
        let b = boxed([10.0, 20.0, 30.0]);
        let set: Vec<Pick> = b.iter().map(|e| pick(e, false)).collect();
        let why = "not supported yet: the fillet is larger than the faces beside its edges allow, at the edge at (2.500, 20.000, 30.000), limited by the face containing (0.000, 1.000, 2.000): it builds at a radius of 2.6 mm";
        assert_eq!(named(why, &set).map(|k| set[k].at), Some([5.0, 20.0, 30.0]));
        assert_eq!(named("not supported yet: the fillet is larger than the faces beside its edges allow", &set), None);
        assert_eq!(named(&why.replace("2.500, 20.000", "2.500, 12.000"), &set), None, "no edge of the set");
    }

    #[test]
    fn a_corner_edge_is_one_the_stl_rounds_and_nothing_picks() {
        let b = boxed([3.0, 20.0, 30.0]);
        let find = |m: V3| b.iter().find(|e| e.1 == m).copied().unwrap();
        let (long, high, short) = (find([0.0, 10.0, 0.0]), find([0.0, 0.0, 15.0]), find([1.5, 0.0, 0.0]));
        let picks = [pick(&long, false), pick(&high, false)];
        // The STL near the short edge: a triangle this far from its middle.
        let stl = |d: f64| Tree::new(vec![[[-9.0, -9.0, d], [9.0, -9.0, d], [0.0, 9.0, d]]]);
        let found = |d: f64, others: &[V3]| corner_edges(&picks, &b, others, 3.0, &stl(d), &|_| false);
        assert_eq!(found(1.5, &[]), [Pick { at: short.1, ends: [short.0, short.2], hollow: false, own: false }]);
        assert!(found(0.0, &[]).is_empty(), "the STL is sharp there");
        assert!(found(2.5, &[]).is_empty(), "off by more than the round");
        assert!(found(1.5, &[short.1]).is_empty(), "another round has it");
        assert!(corner_edges(&picks[..1], &b, &[], 3.0, &stl(1.5), &|_| false).is_empty(), "one round only runs past it");
    }
}
