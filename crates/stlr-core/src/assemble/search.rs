//! The beam search (T4 part 1, #7; DESIGN.md §4.6, decision 7-p1.1): trees chosen by how well they
//! fit, not by the faces they explain. The plugin's entries choose their tree by it, through
//! `assemble::chosen_tree` (decision 7-p2c.1).
//!
//! The search starts where the greedy cover does: each of the bases that explain the most, alone
//! and with each shell. At each step every tree in the beam is grown by one more proposal, of the
//! few that explain the most of what it leaves, and each tree so grown is scored by the tester,
//! both ways against the STL (decision 223). The best few go on, if no further off. The search
//! stops when two steps bring no tree nearer. Its tree is kept only where it is nearer than
//! `assemble`'s. The nearest tree found is cleaned up as `assemble`'s is.

use super::{Ctx, FITS, TESTED_STARTS, Tree, addable, axis_of, build_with, choose, clean_up, cover_of, gain, starts, valid};
use crate::recognise::{Candidate, Part};

/// The trees kept from one step to the next.
pub const WIDTH: usize = 3;
/// The proposals tried on each tree at each step: those that explain the most of what it leaves.
pub const BRANCH: usize = 4;
/// The greedy cover's trees with branches that the search starts from: more than `assemble` tests,
/// as several can explain every face and only the tester tells them apart (decision 7-p4b.1).
pub const GROWN: usize = 4;
/// The most steps: a tree of the base and this many more features.
pub const DEPTH: usize = 20;
/// Steps without a nearer tree before the search stops.
pub const PATIENCE: usize = 2;
/// The tester's work the search may spend on its trees ([`crate::evaluate::Prefixes::work`]):
/// counted, not timed, so the search ends at the same tree on every machine and in the plugin,
/// which has no clock (decision 7-p2b.1).
pub const WORK: u64 = 400_000_000;

/// The tree the beam search finds among `all` candidates, how far off the STL it is both ways
/// (the larger of its surface and volume shares), and the tester's work its trees took. Once
/// that work reaches `work`, no more trees are scored: the search goes on with the nearest found
/// so far, and `assemble`'s tree is still the fallback.
pub fn search(part: &Part, all: &[Candidate], body_name: &str, work: u64) -> (Tree, f64, u64) {
    let n = part.model.faces.len();
    let wanted: Vec<bool> = (0..n as u32).map(|f| part.sharp.kept(f)).collect();
    let total: f64 = (0..n as u32).filter(|&f| wanted[f as usize]).map(|f| part.area(f)).sum::<f64>().max(1e-12);
    let mut ctx = Ctx { part, dirs: Vec::new(), total, wanted, meets: Default::default() };
    let (pts, volume) = (crate::sample::points(part.mesh, part.tol, 1500, 1000, 1.5e8), part.mesh.stats().volume.abs());
    // The tester's answers after the steps the trees share (the same scores, sooner).
    let prefixes = std::cell::RefCell::new(crate::evaluate::Prefixes::default());
    // The candidates' prisms typed, and their regions' points, once for every tree built.
    let typed = std::cell::RefCell::new(super::Typed::default());
    let score = |chosen: &[usize]| -> f64 {
        let tree = build_with(part, all, body_name, chosen.to_vec(), &mut typed.borrow_mut());
        crate::evaluate::score_with(&tree.program, &pts, volume, part.tol, &mut prefixes.borrow_mut()).map_or(f64::INFINITY, |(c, _)| c.surface_share.max(c.volume_share))
    };
    // The budget is spent: no more trees are scored.
    let spent = || prefixes.borrow().work() >= work;
    // Trees met already, as sorted sets: one reached in two orders is grown once.
    let mut seen: Vec<Vec<usize>> = Vec::new();
    let mut key = |chosen: &[usize]| {
        let mut k = chosen.to_vec();
        k.sort_unstable();
        if seen.contains(&k) {
            false
        } else {
            seen.push(k);
            true
        }
    };
    // From the bare starts, and from the trees the greedy cover grows from them (with and without
    // branches), so the search ends no further off than `assemble` before its clean-up.
    let mut first = starts(&mut ctx, all);
    first.extend(choose(&mut ctx, all, false).into_iter().take(TESTED_STARTS));
    first.extend(choose(&mut ctx, all, true).into_iter().take(GROWN));
    let mut beam: Vec<(Vec<usize>, f64)> = first.into_iter().filter(|s| !spent() && key(s)).map(|s| {
        let off = score(&s);
        (s, off)
    }).collect();
    rank(&mut ctx, all, &mut beam);
    beam.truncate(WIDTH);
    let mut best = beam.first().cloned();
    let floor = 1e-4 * ctx.total;
    // Steps since the best tree last came nearer.
    let mut idle = 0;
    for _ in 0..DEPTH {
        if best.as_ref().is_some_and(|b| b.1 <= FITS) {
            break;
        }
        let mut next: Vec<(Vec<usize>, f64)> = Vec::new();
        for (chosen, off) in &beam {
            if spent() {
                break;
            }
            let cover = cover_of(&mut ctx, all, chosen);
            let from = chosen.first().and_then(|&b| axis_of(&all[b]));
            let open: Vec<usize> = (0..all.len()).filter(|&i| addable(&ctx, all, chosen, &cover, i, from)).collect();
            let mut options: Vec<(usize, f64)> = open.into_iter().map(|i| (i, gain(&mut ctx, &cover, &all[i]))).filter(|(_, g)| *g > floor).collect();
            options.sort_by(|a, b| b.1.total_cmp(&a.1));
            // Each tree grown by one of the proposals, or with one of its features after the base
            // taken out (the clean-up's step: a reading can explain faces and still be wrong).
            let added = options.into_iter().take(BRANCH).map(|(i, _)| {
                let mut grown = chosen.clone();
                grown.push(i);
                grown
            });
            let taken = (1..chosen.len()).map(|k| {
                let mut less = chosen.clone();
                less.remove(k);
                less
            });
            let moves: Vec<Vec<usize>> = added.chain(taken).collect();
            for grown in moves {
                if spent() {
                    break;
                }
                if !key(&grown) || !valid(&mut ctx, all, &grown) {
                    continue;
                }
                let o = score(&grown);
                // A step that leaves the fit no worse goes on too: a boss can be needed before the
                // hole in it helps.
                if o <= off + FITS {
                    next.push((grown, o));
                }
            }
        }
        if next.is_empty() {
            break;
        }
        rank(&mut ctx, all, &mut next);
        next.truncate(WIDTH);
        if best.as_ref().is_none_or(|b| next[0].1 < b.1 - FITS) {
            best = next.first().cloned();
            idle = 0;
        } else {
            idle += 1;
            if idle >= PATIENCE {
                break;
            }
        }
        beam = next;
        if spent() {
            break;
        }
    }
    let used = prefixes.borrow().work();
    let found = best.map(|(chosen, off)| {
        let tree = build_with(part, all, body_name, chosen, &mut typed.borrow_mut());
        if off > FITS { clean_up(part, tree, off, &pts, volume, ctx.total, &mut prefixes.borrow_mut()) } else { (tree, off) }
    });
    // `assemble`'s tree, unless the search's is nearer: its trees from a solid base under a shell
    // (decision 234) are not among the search's moves.
    let greedy = super::assemble(part, all, body_name);
    let greedy_off = crate::evaluate::score_with(&greedy.program, &pts, volume, part.tol, &mut prefixes.borrow_mut()).map_or(f64::INFINITY, |(c, _)| c.surface_share.max(c.volume_share));
    match found {
        Some((tree, off)) if off < greedy_off - FITS => (tree, off, used),
        _ => (greedy, greedy_off, used),
    }
}

/// Nearest first; within the tester's resolution, the tree that explains more of the part's faces
/// (a reading that fits as well and explains its faces is the one a designer drew), then the tree
/// of fewer features.
fn rank(ctx: &mut Ctx, all: &[Candidate], trees: &mut [(Vec<usize>, f64)]) {
    let bucket = 0.002 * ctx.total;
    let explained: Vec<i64> = trees.iter().map(|(c, _)| (cover_of(ctx, all, c).area(ctx) / bucket).round() as i64).collect();
    let mut order: Vec<usize> = (0..trees.len()).collect();
    order.sort_by(|&a, &b| {
        let (x, y) = (&trees[a], &trees[b]);
        (x.1 / FITS).round().total_cmp(&(y.1 / FITS).round()).then(explained[b].cmp(&explained[a])).then(x.0.len().cmp(&y.0.len()))
    });
    let sorted: Vec<(Vec<usize>, f64)> = order.into_iter().map(|i| trees[i].clone()).collect();
    trees.clone_from_slice(&sorted);
}

/// [`search`] on `mesh`, from the face model up, through [`super::chosen_tree`] (threads pressed
/// first and added after): `budget` for the face model, `work` for the search.
pub fn search_tree(mesh: &crate::mesh::Mesh, tol: f64, budget: u64, work: u64, body_name: &str) -> (Tree, f64, u64) {
    let (tree, _, _, searched) = super::chosen_tree(mesh, tol, budget, Some(work), body_name);
    let (off, used) = searched.unwrap_or((f64::INFINITY, 0));
    (tree, off, used)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_is_searched_to_one_extrude_that_fits() {
        let mesh = crate::mesh::Mesh::weld(&crate::mesh::tests::box_soup([0.0; 3], [40.0, 20.0, 10.0]), 1e-9);
        let (tree, off, _) = search_tree(&mesh, 0.05, u64::MAX, WORK, "Block");
        assert!(off <= FITS, "{off}");
        assert_eq!(tree.program.features.len(), 1, "{:?}", tree.program.features.iter().map(|f| &f.id).collect::<Vec<_>>());
        assert!(tree.gaps.is_empty());
    }

    #[test]
    fn a_refused_base_is_read_another_way() {
        // A block is an extrude any of three ways: with one refused, another is as near.
        let mesh = crate::mesh::Mesh::weld(&crate::mesh::tests::box_soup([0.0; 3], [40.0, 20.0, 10.0]), 1e-9);
        let read = super::super::Reading::new(&mesh, 0.05, u64::MAX);
        let (tree, _) = read.tree(Some(WORK), "Block", &[]);
        assert_eq!(read.sources(&tree, "Base"), tree.chosen);
        let mut without = Vec::new();
        let (next, used) = read.again(&tree, &["Base".to_string()], WORK, "Block", &mut without).expect("another way");
        assert!(used > 0 && read.off(&next, &[]) <= FITS && read.off(&tree, &["Base".to_string()]) > 0.5);
        assert_eq!(without, tree.chosen);
        assert!(next.chosen.len() == 1 && next.chosen != tree.chosen, "{:?} {:?}", next.chosen, tree.chosen);
        // A feature the tree doesn't have, or one refused before: nothing to read again.
        assert!(read.again(&tree, &["Chamfer 1".to_string()], WORK, "Block", &mut without).is_none());
        assert!(read.again(&tree, &["Base".to_string()], WORK, "Block", &mut without).is_none());
    }

    #[test]
    fn a_search_out_of_work_stops_at_the_same_place_and_keeps_a_tree_that_fits() {
        let mesh = crate::mesh::Mesh::weld(&crate::mesh::tests::box_soup([0.0; 3], [40.0, 20.0, 10.0]), 1e-9);
        let (_, _, all_work) = search_tree(&mesh, 0.05, u64::MAX, u64::MAX, "Block");
        // One unit of work: the first tree is scored, and no other.
        let (tree, off, used) = search_tree(&mesh, 0.05, u64::MAX, 1, "Block");
        assert!(used > 0 && used < all_work, "{used} of {all_work}");
        assert_eq!(search_tree(&mesh, 0.05, u64::MAX, 1, "Block").2, used, "counted, not timed");
        assert!(off <= FITS, "{off}");
        assert_eq!(tree.program.features.len(), 1);
    }
}
