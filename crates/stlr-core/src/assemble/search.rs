//! The beam search (T4 part 1, #7; DESIGN.md §4.6, decision 7-p1.1): trees chosen by how well they
//! fit, not by the faces they explain. The plugin's entries choose their tree by it, through
//! `assemble::chosen_tree` (decision 7-p2c.1).
//!
//! The search starts where the greedy cover does: each of the bases that explain the most, alone
//! and with each shell. At each step every tree in the beam is grown by one more proposal, of the
//! few that explain the most of what it leaves, and each tree so grown is scored by the tester,
//! both ways against the STL (decision 223). The best few go on, if no further off. The search
//! stops when two steps bring no tree nearer, or when its work is spent: then the nearest tree
//! alone still takes the proposals that bring it nearer ([`finish`]). Its tree is kept only where it is nearer than
//! `assemble`'s. The nearest tree found is cleaned up as `assemble`'s is.

use super::{Ctx, FITS, Once, TESTED_STARTS, Tree, addable, axis_of, build_with, clean_up, cover_of, gain, starts, valid};
use crate::program::Op;
use crate::recognise::{Candidate, Kind, Part};
use crate::time_up::{Stage, at, is_up};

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

/// The share of [`WORK`] that [`finish`] may spend past it.
const FINISH: u64 = 10;

/// The share of [`WORK`] that the second search, with crossing prisms joined, has at least.
const CROSSING: u64 = 4;

/// The tree the beam search finds among `all` candidates, how far off the STL it is both ways
/// (the larger of its surface and volume shares), and the tester's work its trees took. Once
/// that work reaches `work`, no more trees are scored: the search goes on with the nearest found
/// so far, finished ([`finish`]), and `assemble`'s tree is still the fallback.
///
/// Where that tree doesn't fit, the search is made again with the solid prisms that run into each
/// other along the base's axis joined ([`super::crosses`], decision 235-p1.1), and the nearer of
/// the two is kept: a tree that fits without them stays as it is.
pub fn search(part: &Part, all: &[Candidate], body_name: &str, work: u64) -> (Tree, f64, u64) {
    search_once(part, all, body_name, work, &Once::default())
}

/// [`search`], with what is made `once` of these candidates.
pub(super) fn search_once(part: &Part, all: &[Candidate], body_name: &str, work: u64, once: &Once) -> (Tree, f64, u64) {
    let (tree, off, used) = search_with(part, all, body_name, work, false, once);
    if off <= FITS || !super::any_cross(all) || is_up(Stage::Search) {
        return (tree, off, used);
    }
    let (joined, nearer, more) = search_with(part, all, body_name, work.saturating_sub(used).max(work / CROSSING), true, once);
    let used = used.saturating_add(more);
    if nearer < off - FITS { (joined, nearer, used) } else { (tree, off, used) }
}

/// The share of [`WORK`] that [`cut_free`] may spend on each tree it is given, past the search's own.
const FREEING: u64 = 4;

/// [`search`] once: with `crossing`, solid prisms that run into each other along the base's axis join.
fn search_with(part: &Part, all: &[Candidate], body_name: &str, work: u64, crossing: bool, once: &Once) -> (Tree, f64, u64) {
    let n = part.model.faces.len();
    let wanted = super::wanted(part, all);
    let total: f64 = (0..n as u32).filter(|&f| wanted[f as usize]).map(|f| part.area(f)).sum::<f64>().max(1e-12);
    let mut ctx = Ctx { part, dirs: Vec::new(), total, wanted, meets: super::Meets { joining: crossing, ..Default::default() } };
    at(Stage::Search, "test points");
    let (pts, volume) = (&once.points(part).0, once.points(part).1);
    // The tester's answers after the steps the trees share (the same scores, sooner).
    let prefixes = std::cell::RefCell::new(crate::evaluate::Prefixes::default());
    // The candidates' prisms typed, and their regions' points, once for every tree built.
    let typed = std::cell::RefCell::new(super::Typed::default());
    // The search's own steps, and what finishes its tree.
    let doing = std::cell::Cell::new((Stage::Search, "search"));
    let score = |chosen: &[usize]| -> f64 {
        at(doing.get().0, doing.get().1);
        let tree = build_with(part, all, body_name, chosen.to_vec(), &mut typed.borrow_mut());
        crate::evaluate::off(&tree.program, pts, volume, part.tol, &mut prefixes.borrow_mut())
    };
    // The budget is spent, or the caller's time is up: the search ends. What follows it has time
    // of its own, so the nearest tree is still finished (decision 315-p2.1).
    let spent = || prefixes.borrow().work() >= work || is_up(Stage::Search);
    let ended = || is_up(Stage::Finish);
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
    first.extend(once.covers(&mut ctx, all, false).into_iter().take(TESTED_STARTS));
    first.extend(once.covers(&mut ctx, all, true).into_iter().take(GROWN));
    let mut beam: Vec<(Vec<usize>, f64)> = first.into_iter().filter(|s| prefixes.borrow().work() < work && !ended() && key(s)).map(|s| {
        let off = score(&s);
        (s, off)
    }).collect();
    rank(&mut ctx, all, &mut beam);
    beam.truncate(WIDTH);
    let mut best = beam.first().cloned();
    // The nearest tree met from each base: another base's can be the nearest once it is cut free.
    let mut nearest: Vec<(Vec<usize>, f64)> = Vec::new();
    keep_nearest(&mut nearest, &beam);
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
            // Each tree grown by one of the proposals, or with one of its features after the base
            // taken out (the clean-up's step: a reading can explain faces and still be wrong), but
            // not one that another stands on.
            let added = grown_by_one(&mut ctx, all, chosen, BRANCH).into_iter();
            let taken = (1..chosen.len()).map(|k| {
                let mut less = chosen.clone();
                less.remove(k);
                less
            });
            let mut moves: Vec<Vec<usize>> = added.collect();
            moves.extend(taken.filter(|less| !leaves_hanging(&mut ctx, all, chosen, less)));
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
        keep_nearest(&mut nearest, &next);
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
    doing.set((Stage::Finish, "finishing"));
    let last = work.saturating_add(work / FINISH);
    if spent() {
        best = best.map(|b| finish(&mut ctx, all, b, BRANCH, &score, &|| prefixes.borrow().work() < last && !ended()));
    }
    best = best.map(|b| without_idle(&mut ctx, all, b, &score, &|| prefixes.borrow().work() < last && !ended()));
    if let Some(b) = best.take() {
        nearest.retain(|(c, _)| c.first() != b.0.first());
        nearest.sort_by(|x, y| x.1.total_cmp(&y.1));
        nearest.truncate(WIDTH - 1);
        let mut nearer = b;
        for (k, tree) in std::iter::once(nearer.clone()).chain(nearest).enumerate() {
            // Another base's tree is worth the work only where it is nearly as near.
            if k > 0 && (nearer.1 <= FITS || tree.1 > 2.0 * nearer.1) {
                continue;
            }
            let end = prefixes.borrow().work().saturating_add(work / FREEING);
            let freed = cut_free(&mut ctx, all, tree, &score, &|| prefixes.borrow().work() < end && !ended());
            if k == 0 || freed.1 < nearer.1 - FITS {
                nearer = freed;
            }
        }
        best = Some(widened(&mut ctx, all, nearer, &score, &|| prefixes.borrow().work() < last && !ended()));
    }
    let used = prefixes.borrow().work();
    let bare = |chosen: &[usize]| -> f64 {
        let tree = build_with(part, all, body_name, chosen.to_vec(), &mut typed.borrow_mut());
        let blends: Vec<String> = tree.program.features.iter().filter(|f| matches!(f.op, Op::Fillet(_) | Op::Chamfer(_))).map(|f| f.id.clone()).collect();
        let sharp = super::leave_out(&tree.program, &blends).0;
        crate::evaluate::score_with(&sharp, pts, volume, part.tol, &mut prefixes.borrow_mut()).map_or(f64::INFINITY, |(c, _)| c.surface_share.max(c.volume_share))
    };
    let best = best.map(|b| behind_blends(&mut ctx, all, b, &score, &bare));
    let found = best.map(|(chosen, off)| {
        let tree = build_with(part, all, body_name, chosen, &mut typed.borrow_mut());
        if off > FITS { clean_up(part, tree, off, pts, volume, ctx.total, &mut prefixes.borrow_mut()) } else { (tree, off) }
    });
    // `assemble`'s tree, unless the search's is nearer: its trees from a solid base under a shell
    // (decision 234) are not among the search's moves.
    at(Stage::Finish, "greedy trees");
    let greedy = once.greedy(part, all, body_name);
    let greedy_off = crate::evaluate::off(&greedy.program, pts, volume, part.tol, &mut prefixes.borrow_mut());
    let (tree, off) = match found {
        Some((tree, off)) if off < greedy_off - FITS => (tree, off),
        _ => (greedy, greedy_off),
    };
    at(Stage::Finish, "leaner and small");
    let (tree, off) = if off <= FITS { leaner(&mut ctx, all, tree, off, &mut |chosen| {
        let tree = build_with(part, all, body_name, chosen, &mut typed.borrow_mut());
        let off = crate::evaluate::off(&tree.program, pts, volume, part.tol, &mut prefixes.borrow_mut());
        (tree, off)
    }) } else { (tree, off) };
    let (tree, off) = small(&mut ctx, all, tree, off, &mut |chosen| {
        let tree = build_with(part, all, body_name, chosen, &mut typed.borrow_mut());
        let off = crate::evaluate::off(&tree.program, pts, volume, part.tol, &mut prefixes.borrow_mut());
        (tree, off)
    });
    (tree, off, used)
}

/// The most small proposals [`small`] tries, and the facets it samples round each.
const SMALL_TRIED: usize = 60;
const SMALL_POINTS: usize = 250;

/// `tree` with the proposals too small for the search. The tester has one point for every thousandth
/// of the part, so a ramp of 6 mm2 on a part of 1400 cm2 brings no tree nearer, and one that explains
/// less than [`super::least`] is not tried. Each is tried here at points of its own, close round the
/// faces it explains, and is kept where at least half of what was wrong there comes right and nothing that was right there goes wrong (decision 9-p17.28).
fn small(ctx: &mut Ctx, all: &[Candidate], mut tree: Tree, mut off: f64, build: &mut dyn FnMut(Vec<usize>) -> (Tree, f64)) -> (Tree, f64) {
    use crate::sample::Point;
    let (part, tol) = (ctx.part, ctx.part.tol);
    // What the clean-up took out of the tree stays out.
    if tree.gaps.is_empty() || is_up(Stage::Finish) || build(tree.chosen.clone()).0.program != tree.program {
        return (tree, off);
    }
    let from = tree.chosen.first().and_then(|&b| axis_of(&all[b]));
    // How much of the points' area is right, and which points are not wrong.
    let right = |program: &crate::program::Program, pts: &[Point]| -> Option<(f64, Vec<bool>)> {
        use crate::evaluate::Tri;
        let at = crate::evaluate::expected(program, pts, tol).ok()?;
        let area = at.iter().zip(pts).filter(|((t, _), p)| *t == if p.inside { Tri::In } else { Tri::Out }).map(|(_, p)| p.weight).sum();
        Some((area, at.iter().zip(pts).map(|((t, _), p)| *t != if p.inside { Tri::Out } else { Tri::In }).collect()))
    };
    let least = 100.0 * tol * tol;
    let mut options: Vec<(usize, f64)> = Vec::new();
    let cover = cover_of(ctx, all, &tree.chosen);
    for i in 0..all.len() {
        if addable(ctx, all, &tree.chosen, &cover, i, from) {
            let g = gain(ctx, &cover, &all[i]);
            if g > least {
                options.push((i, g));
            }
        }
    }
    options.sort_by(|a, b| b.1.total_cmp(&a.1));
    for (i, _) in options.into_iter().take(SMALL_TRIED) {
        if is_up(Stage::Finish) {
            break;
        }
        let cover = cover_of(ctx, all, &tree.chosen);
        let g = gain(ctx, &cover, &all[i]);
        if g <= least || !addable(ctx, all, &tree.chosen, &cover, i, from) {
            continue;
        }
        let grown: Vec<usize> = tree.chosen.iter().copied().chain([i]).collect();
        if !valid(ctx, all, &grown) {
            continue;
        }
        let new: Vec<u32> = all[i].faces.iter().copied().filter(|&f| !cover.explained(ctx, f)).collect();
        let corners = || new.iter().flat_map(|&f| &part.verts[f as usize]);
        let margin = 1.0_f64.max(10.0 * tol);
        let lo = corners().fold([f64::INFINITY; 3], |m, p| std::array::from_fn(|k| m[k].min(p[k] - margin)));
        let hi = corners().fold([f64::NEG_INFINITY; 3], |m, p| std::array::from_fn(|k| m[k].max(p[k] + margin)));
        let own: std::collections::HashSet<usize> = new.iter().flat_map(|&f| &part.model.faces[f as usize].triangles).map(|&t| t as usize).collect();
        // Points off the faces it explains, and off all that is near them.
        let on = crate::sample::points_in(part.mesh, tol, (lo, hi), SMALL_POINTS, &|t| own.contains(&t));
        let near = crate::sample::points_in(part.mesh, tol, (lo, hi), SMALL_POINTS, &|t| !own.contains(&t));
        let (t, o) = build(grown);
        let (Some((before, was)), Some((after, is))) = (right(&tree.program, &on), right(&t.program, &on)) else { continue };
        let (Some((_, was_near)), Some((_, is_near))) = (right(&tree.program, &near), right(&t.program, &near)) else { continue };
        let worse = was.iter().chain(&was_near).zip(is.iter().chain(&is_near)).any(|(w, i)| *w && !*i);
        // Each point stands for its facet's area on both sides, and what it takes off or adds is often
        // too thin at one end to be seen there.
        let all_right: f64 = on.iter().map(|p| p.weight).sum();
        let mended = after - before;
        if !worse && mended >= 0.1 * g && mended >= 0.5 * (all_right - before) && o <= off + 0.1 * FITS {
            (tree, off) = (t, o);
        }
    }
    (tree, off)
}

/// `tree`, which fits, without the bodies that lie wholly in the others: it has fewer features
/// without them, explains as much, and is no further off (decision 235-p8.3). The base goes too
/// where a later prism holds all of it; that prism is then the base.
fn leaner(ctx: &mut Ctx, all: &[Candidate], mut tree: Tree, mut off: f64, build: &mut dyn FnMut(Vec<usize>) -> (Tree, f64)) -> (Tree, f64) {
    for k in (0..tree.chosen.len()).rev() {
        if is_up(Stage::Finish) || !all[tree.chosen[k]].adds() || tree.chosen.iter().filter(|&&i| all[i].adds()).count() < 2 {
            continue;
        }
        let mut less = tree.chosen.clone();
        less.remove(k);
        if k == 0 {
            let Some(at) = less.iter().position(|&i| all[i].kind == Kind::Prism && all[i].adds()) else { continue };
            let base = less.remove(at);
            less.insert(0, base);
        }
        if !valid(ctx, all, &less) {
            continue;
        }
        let (t, o) = build(less);
        if o <= off + 1e-9 && t.explained >= tree.explained - 1e-9 && t.gaps.len() <= tree.gaps.len() && t.program.features.len() < tree.program.features.len() {
            (tree, off) = (t, o);
        }
    }
    (tree, off)
}

/// The trees `chosen` grown by one proposal, `most` of them: those that explain the most of what it leaves first.
fn grown_by_one(ctx: &mut Ctx, all: &[Candidate], chosen: &[usize], most: usize) -> Vec<Vec<usize>> {
    let cover = cover_of(ctx, all, chosen);
    let from = chosen.first().and_then(|&b| axis_of(&all[b]));
    let open: Vec<usize> = (0..all.len()).filter(|&i| addable(ctx, all, chosen, &cover, i, from)).collect();
    let mut options: Vec<(usize, f64)> = open.into_iter().filter_map(|i| Some((i, gain(ctx, &cover, &all[i]))).filter(|&(_, g)| g > super::least(ctx, all, i))).collect();
    options.sort_by(|a, b| b.1.total_cmp(&a.1));
    options.into_iter().take(most).map(|(i, _)| chosen.iter().copied().chain([i]).collect()).collect()
}

/// Whether a boss of `less` stood on a face that `chosen` explained and `less` no longer does. Such
/// a tree can look nearer: the tester doesn't know what a piece joined to nothing is, so the
/// points it is off at no longer count (decision 9-p20.7).
fn leaves_hanging(ctx: &mut Ctx, all: &[Candidate], chosen: &[usize], less: &[usize]) -> bool {
    let (before, after) = (cover_of(ctx, all, chosen), cover_of(ctx, all, less));
    let bosses = less.iter().skip(1).filter(|&&i| all[i].kind == Kind::Boss);
    bosses.flat_map(|&i| &all[i].needs).any(|&f| before.explained(ctx, f) && !after.explained(ctx, f))
}

/// The search's nearest tree once its work is spent, with each proposal that still brings it
/// nearer added, while there is `more` work: the search can stop a step before a feature it has
/// room for, such as a hole it took out on the way (decision 9-p3e.1).
fn finish(ctx: &mut Ctx, all: &[Candidate], mut best: (Vec<usize>, f64), most: usize, score: &dyn Fn(&[usize]) -> f64, more: &dyn Fn() -> bool) -> (Vec<usize>, f64) {
    while best.1 > FITS {
        let nearer = grown_by_one(ctx, all, &best.0, most).into_iter().find_map(|grown| {
            if !more() || !valid(ctx, all, &grown) {
                return None;
            }
            let off = score(&grown);
            (off < best.1 - FITS).then_some((grown, off))
        });
        let Some(next) = nearer else { break };
        best = next;
    }
    best
}

/// The search's nearest tree, or a nearer one that starts from it without the bodies that add
/// nothing. A wall beside a cut can also be read as a body of its own. After the cut that body only
/// fills what is solid already, but it explains the faces of a notch in the wall, so the notch is
/// not proposed (decision 9-p19.10).
fn without_idle(ctx: &mut Ctx, all: &[Candidate], best: (Vec<usize>, f64), score: &dyn Fn(&[usize]) -> f64, more: &dyn Fn() -> bool) -> (Vec<usize>, f64) {
    let mut left = best.0.clone();
    for &i in best.0.iter().skip(1).rev() {
        if best.1 <= FITS || !more() {
            return best;
        }
        let less: Vec<usize> = left.iter().copied().filter(|&k| k != i).collect();
        if all[i].adds() && valid(ctx, all, &less) && score(&less) == best.1 {
            left = less;
        }
    }
    if left.len() == best.0.len() {
        return best;
    }
    // Every proposal is tried: the idle bodies come first by what they explain.
    let nearer = finish(ctx, all, (left, best.1), usize::MAX, score, more);
    if nearer.1 < best.1 - FITS { nearer } else { best }
}

/// `nearest` with those of `trees` that are the nearest met from their base.
fn keep_nearest(nearest: &mut Vec<(Vec<usize>, f64)>, trees: &[(Vec<usize>, f64)]) {
    for t in trees {
        match nearest.iter_mut().find(|n| n.0.first() == t.0.first()) {
            Some(n) if t.1 < n.1 => *n = t.clone(),
            Some(_) => {}
            None => nearest.push(t.clone()),
        }
    }
}

/// The tree with each cut that brings it nearer though it explains nothing new. A body can explain
/// a wall's round top while another body of the tree fills the corners beside that round. The cuts
/// of those corners then have no face left to explain, so no other step of the search tries them
/// (decision 9-p16i.1).
fn cut_free(ctx: &mut Ctx, all: &[Candidate], mut best: (Vec<usize>, f64), score: &dyn Fn(&[usize]) -> f64, more: &dyn Fn() -> bool) -> (Vec<usize>, f64) {
    let from = best.0.first().and_then(|&b| axis_of(&all[b]));
    let cuts = best.0.clone();
    for i in (0..all.len()).filter(|&i| all[i].kind == Kind::Step && !all[i].adds()) {
        if best.1 <= FITS || !more() {
            break;
        }
        let cover = cover_of(ctx, all, &best.0);
        // A cut that explained something from the start was the search's to try. One that does so only
        // since a cut was added here, as the other corner beside the same round, is tried (9-p16i.2).
        let was_tried = best.0.len() == cuts.len() && gain(ctx, &cover, &all[i]) > super::least(ctx, all, i);
        if !addable(ctx, all, &best.0, &cover, i, from) || was_tried {
            continue;
        }
        let grown: Vec<usize> = best.0.iter().copied().chain([i]).collect();
        if !valid(ctx, all, &grown) {
            continue;
        }
        let off = score(&grown);
        if off < best.1 - 0.1 * FITS {
            best = (grown, off);
        }
    }
    // A cut whose place such a cut has taken whole: it removes nothing, and explains nothing alone.
    if best.0.len() > cuts.len() {
        for i in cuts.into_iter().skip(1).filter(|&i| all[i].kind == Kind::Step && !all[i].adds()) {
            let less: Vec<usize> = best.0.iter().copied().filter(|&k| k != i).collect();
            let cover = cover_of(ctx, all, &less);
            if more() && gain(ctx, &cover, &all[i]) <= super::least(ctx, all, i) && valid(ctx, all, &less) && score(&less) <= best.1 + 0.1 * FITS {
                best.0 = less;
            }
        }
    }
    best
}

/// The tree with the wider form of each cut that has one, where that brings it nearer: beside a
/// hinge's leaf the knuckles stand taller than the cut between them was drawn (decision 235-p32.1).
fn widened(ctx: &mut Ctx, all: &[Candidate], mut best: (Vec<usize>, f64), score: &dyn Fn(&[usize]) -> f64, more: &dyn Fn() -> bool) -> (Vec<usize>, f64) {
    let forms = ctx.meets.wider.get_or_init(|| super::wider_forms(all)).clone();
    for k in 1..best.0.len() {
        let Some(&wide) = forms.get(&best.0[k]) else { continue };
        if best.1 <= FITS || !more() {
            break;
        }
        let mut swapped = best.0.clone();
        swapped[k] = wide;
        if valid(ctx, all, &swapped) {
            let off = score(&swapped);
            if off < best.1 - 0.1 * FITS {
                best = (swapped, off);
            }
        }
    }
    best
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

/// The search's nearest tree with the bodies that a blend hides from the tester. Its answers are
/// unknown in the band round a blend, so a body there, such as the flat between two walls' round
/// tops behind their corner's fillet, brings the tree no nearer. One that explains a face nothing
/// else does is added where the tree without its blends comes nearer for it, and the tree with
/// them is no further off (decision 9-p16f.1).
fn behind_blends(ctx: &mut Ctx, all: &[Candidate], mut best: (Vec<usize>, f64), score: &dyn Fn(&[usize]) -> f64, bare: &dyn Fn(&[usize]) -> f64) -> (Vec<usize>, f64) {
    let floor = 1e-4 * ctx.total;
    let from = best.0.first().and_then(|&b| axis_of(&all[b]));
    let mut sharp = None;
    for i in (0..all.len()).filter(|&i| all[i].adds()) {
        let cover = cover_of(ctx, all, &best.0);
        if is_up(Stage::Finish) || best.0.contains(&i) || !addable(ctx, all, &best.0, &cover, i, from) || gain(ctx, &cover, &all[i]) <= floor {
            continue;
        }
        let grown: Vec<usize> = best.0.iter().copied().chain([i]).collect();
        if !valid(ctx, all, &grown) {
            continue;
        }
        let (before, after) = (*sharp.get_or_insert_with(|| bare(&best.0)), bare(&grown));
        if after >= before - FITS {
            continue;
        }
        let off = score(&grown);
        if off <= best.1 + 0.1 * FITS {
            best = (grown, off);
            sharp = Some(after);
        }
    }
    best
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
    use crate::assemble::choose;

    /// A lever: a hub, a cross 24 over all, from z 0 to 20, and an end, a cross 18 over all, from
    /// z 3 to 17, joined by an arm 10 wide from z 6 to 14.
    fn lever() -> crate::mesh::Mesh {
        let zs = [0.0, 3.0, 6.0, 14.0, 17.0, 20.0];
        let xs = [-12.0, -7.0, 7.0, 12.0, 60.0, 64.0, 74.0, 78.0];
        let ys = [-12.0, -9.0, -7.0, -5.0, 5.0, 7.0, 9.0, 12.0];
        crate::recognise::extrude::walled_tests::cells(&xs, &ys, &zs, &|i, j, k| {
            let mid = |v: &[f64], n: i32| 0.5 * (v[n as usize] + v[n as usize + 1]);
            let (x, y, z) = (mid(&xs, i), mid(&ys, j).abs(), mid(&zs, k));
            let cross = |x: f64, half: f64, wide: f64| x.abs() < half && y < wide || x.abs() < wide && y < half;
            cross(x, 12.0, 7.0) || cross(x - 69.0, 9.0, 5.0) && (3.0..17.0).contains(&z) || (0.0..69.0).contains(&x) && y < 5.0 && (6.0..14.0).contains(&z)
        })
    }

    #[test]
    fn a_levers_hub_and_end_join_its_arm() {
        // The hub and the end stand out past the arm above and below.
        let mesh = lever();
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (tree, off, _) = search_tree(&mesh, 0.05, u64::MAX, WORK, "Lever");
        let made: Vec<&String> = tree.program.features.iter().map(|f| &f.id).collect();
        assert!(off <= FITS && tree.gaps.is_empty() && made.len() == 3, "{off}, {made:?}");
    }

    #[test]
    fn when_time_is_up_there_is_still_a_tree() {
        use crate::time_up::ask_with;
        let mesh = lever();
        let whole = search_tree(&mesh, 0.05, u64::MAX, WORK, "Lever");
        ask_with(Some(|s| s == Stage::Search));
        let (tree, off, used) = search_tree(&mesh, 0.05, u64::MAX, WORK, "Lever");
        assert!(!tree.program.features.is_empty() && off <= whole.1 + FITS, "the nearest start is finished: {off}");
        assert!(used <= whole.2);
        ask_with(Some(|s| s != Stage::Faces));
        let (tree, _, used) = search_tree(&mesh, 0.05, u64::MAX, WORK, "Lever");
        ask_with(None);
        assert!(!tree.program.features.is_empty());
        assert_eq!(used, 0, "no tree is scored for the search");

        // A face model that ends early still has a face for every triangle.
        ask_with(Some(|s| s == Stage::Faces));
        let model = crate::faces::faces_within(&mesh, u64::MAX);
        ask_with(None);
        assert!(!model.complete);
        assert!(model.of.iter().all(|&f| (f as usize) < model.faces.len()));
        assert!(crate::faces::faces_within(&mesh, u64::MAX).complete);
    }

    #[test]
    fn a_block_is_searched_to_one_extrude_that_fits() {
        let mesh = crate::mesh::Mesh::weld(&crate::mesh::tests::box_soup([0.0; 3], [40.0, 20.0, 10.0]), 1e-9);
        let (tree, off, _) = search_tree(&mesh, 0.05, u64::MAX, WORK, "Block");
        assert!(off <= FITS, "{off}");
        assert_eq!(tree.program.features.len(), 1, "{:?}", tree.program.features.iter().map(|f| &f.id).collect::<Vec<_>>());
        assert!(tree.gaps.is_empty());
    }

    #[test]
    fn a_pocket_too_small_for_the_tester_is_in_the_tree() {
        // 5 mm2 of a part of 96,000: no point of the search's lies on it.
        let (xs, zs) = ([0.0, 100.0, 101.0, 200.0], [0.0, 19.0, 20.0]);
        let mesh = crate::recognise::extrude::walled_tests::cells(&xs, &xs, &zs, &|i, j, k| (i, j, k) != (1, 1, 1) && (0..3).contains(&i) && (0..3).contains(&j) && (0..2).contains(&k));
        let (tree, off, _) = search_tree(&mesh, 0.05, u64::MAX, WORK, "Plate");
        assert!(off <= FITS && tree.gaps.is_empty(), "{off} {:?}", tree.gaps);
        assert_eq!(tree.program.features.len(), 2, "{:?}", tree.program.features.iter().map(|f| &f.id).collect::<Vec<_>>());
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

    #[test]
    fn a_boss_another_stands_on_is_not_taken_out() {
        // A plate, a block on it and a smaller block on that.
        let across = [0.0, 10.0, 20.0, 30.0, 40.0, 50.0];
        let inside = |i: i32, by: i32| (by..5 - by).contains(&i);
        let mesh = crate::recognise::extrude::walled_tests::cells(&across, &across, &[0.0, 4.0, 10.0, 15.0], &|i, j, k| inside(i, k) && inside(j, k));
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (_, model, _) = super::super::tree_and_candidates(&mesh, 0.05, u64::MAX, "Steps");
        let blends = crate::blends::blends(&mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let part = Part::new(&mesh, &model, &sharp, &blends, 0.05);
        let all = crate::recognise::candidates(&part, 6);
        let wanted: Vec<bool> = (0..model.faces.len() as u32).map(|f| part.sharp.kept(f)).collect();
        let mut ctx = Ctx { part: &part, dirs: Vec::new(), total: 1.0, wanted, meets: Default::default() };
        let top = (0..all.len()).find(|&i| all[i].kind == Kind::Boss && all[i].needs.iter().any(|&f| part.level(f, [0.0, 0.0, 1.0]) == 10.0)).expect("the top block");
        let under = (0..all.len()).find(|&i| i != top && all[top].needs.iter().all(|f| all[i].faces.contains(f)) && all[i].kind == Kind::Boss).expect("the block under it");
        let base = (0..all.len()).find(|&i| all[i].kind == Kind::Prism && all[under].needs.iter().all(|f| all[i].faces.contains(f))).expect("the plate");
        assert!(leaves_hanging(&mut ctx, &all, &[base, under, top], &[base, top]));
        assert!(!leaves_hanging(&mut ctx, &all, &[base, under, top], &[base, under]));
        // One that stood on nothing before is no worse off.
        assert!(!leaves_hanging(&mut ctx, &all, &[base, top], &[base, top]));
    }

    /// A plate 50 x 30 x 4 with two posts 10 x 10 on it, up to z 10 and z 15.
    fn posts() -> crate::mesh::Mesh {
        let h = |i: i32, j: i32| match (i, j) {
            (1, 1) => 10.0,
            (3, 1) => 15.0,
            (0..=4, 0..=2) => 4.0,
            _ => 0.0,
        };
        let at = |i: i32, j: i32, z: f64| [10.0 * f64::from(i), 10.0 * f64::from(j), z];
        let mut soup = crate::stl::Soup::default();
        let mut quad = |a, b, c, d| soup.triangles.extend([[a, b, c], [a, c, d]]);
        for (i, j) in (0..5).flat_map(|i| (0..3).map(move |j| (i, j))) {
            let z = h(i, j);
            quad(at(i, j, z), at(i + 1, j, z), at(i + 1, j + 1, z), at(i, j + 1, z));
            quad(at(i, j, 0.0), at(i, j + 1, 0.0), at(i + 1, j + 1, 0.0), at(i + 1, j, 0.0));
            // The cell's walls down to a lower neighbour, each from its first corner to its second.
            for (n, a, b) in [((i, j - 1), (i, j), (i + 1, j)), ((i + 1, j), (i + 1, j), (i + 1, j + 1)), ((i, j + 1), (i + 1, j + 1), (i, j + 1)), ((i - 1, j), (i, j + 1), (i, j))] {
                let low = h(n.0, n.1);
                if low < z {
                    quad(at(a.0, a.1, low), at(b.0, b.1, low), at(b.0, b.1, z), at(a.0, a.1, z));
                }
            }
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_round_top_that_another_body_explains_is_still_cut_free() {
        // The wall as a square block, and its own section with the round top inside that block.
        let mesh = crate::mesh::Mesh::weld(&crate::recognise::full_round::tests::wall(), 1e-9);
        let model = crate::faces::faces_within(&mesh, u64::MAX);
        let blends = crate::blends::blends(&mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let part = Part::new(&mesh, &model, &sharp, &blends, 0.05);
        let mut all = crate::recognise::candidates(&part, 6);
        let wanted = vec![true; model.faces.len()];
        let total = (0..model.faces.len() as u32).map(|f| part.area(f)).sum();
        let mut ctx = Ctx { part: &part, dirs: Vec::new(), total, wanted, meets: Default::default() };
        let typed = std::cell::RefCell::new(super::super::Typed::default());
        let score = |chosen: &[usize]| {
            let tree = build_with(&part, &all, "Wall", chosen.to_vec(), &mut typed.borrow_mut());
            crate::evaluate::score(&tree.program, &mesh, 0.05).map_or(f64::INFINITY, |(c, _)| c.surface_share.max(c.volume_share))
        };
        let along = |k: usize| all.iter().position(|c| c.adds() && axis_of(c).is_some_and(|d| d[k].abs() > 0.99)).expect("a body");
        let tree = vec![along(2), along(1)];
        let off = score(&tree);
        assert!(off > FITS, "{off}");
        assert_eq!(grown_by_one(&mut ctx, &all, &tree, usize::MAX), Vec::<Vec<usize>>::new(), "nothing is left to explain");
        assert_eq!(cut_free(&mut ctx, &all, (tree.clone(), off), &score, &|| false), (tree.clone(), off), "no work left");
        let (freed, nearer) = cut_free(&mut ctx, &all, (tree, off), &score, &|| true);
        assert!(freed.len() == 4 && nearer < 0.2 * off, "{freed:?} {off} {nearer}");
        // The second corner's cut explains a face by itself, once the first is in the tree.
        let second = freed[3];
        let own = (0..model.faces.len() as u32).find(|&f| part.area(f) > super::super::least(&ctx, &all, second) && !all[second].faces.contains(&f)).expect("a face");
        for c in &mut all {
            c.faces.retain(|&f| f != own);
            c.walls.retain(|w| w.face != own);
        }
        all[second].faces.push(own);
        let score = |chosen: &[usize]| {
            let tree = build_with(&part, &all, "Wall", chosen.to_vec(), &mut typed.borrow_mut());
            crate::evaluate::score(&tree.program, &mesh, 0.05).map_or(f64::INFINITY, |(c, _)| c.surface_share.max(c.volume_share))
        };
        let (both, _) = cut_free(&mut ctx, &all, (freed[..2].to_vec(), off), &score, &|| true);
        assert_eq!(both, freed);
    }

    #[test]
    fn a_tree_out_of_work_still_takes_the_features_that_bring_it_nearer() {
        let mesh = posts();
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let model = crate::faces::faces_within(&mesh, u64::MAX);
        let blends = crate::blends::blends(&mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let part = Part::new(&mesh, &model, &sharp, &blends, 0.05);
        let all = crate::recognise::candidates(&part, 6);
        let wanted = vec![true; model.faces.len()];
        let total = (0..model.faces.len() as u32).map(|f| part.area(f)).sum();
        let mut ctx = Ctx { part: &part, dirs: Vec::new(), total, wanted, meets: Default::default() };
        let typed = std::cell::RefCell::new(super::super::Typed::default());
        let score = |chosen: &[usize]| {
            let tree = build_with(&part, &all, "Posts", chosen.to_vec(), &mut typed.borrow_mut());
            crate::evaluate::score(&tree.program, &mesh, 0.05).map_or(f64::INFINITY, |(c, _)| c.surface_share.max(c.volume_share))
        };
        // The plate alone, as if the work ran out there.
        let plate = choose(&mut ctx, &all, false)[0][..1].to_vec();
        let off = score(&plate);
        assert!(off > FITS, "{off}");
        assert_eq!(finish(&mut ctx, &all, (plate.clone(), off), BRANCH, &score, &|| false), (plate.clone(), off), "no work left");
        let (tree, off) = finish(&mut ctx, &all, (plate, off), BRANCH, &score, &|| true);
        assert!(tree.len() == 3 && off <= FITS, "{tree:?} {off}");
        // As if a blend hid the posts: the tester sees no change, and only the tree without its
        // blends can speak for them.
        let hidden = |_: &[usize]| 0.2;
        assert_eq!(behind_blends(&mut ctx, &all, (tree[..1].to_vec(), 0.2), &hidden, &hidden).0, tree[..1], "nothing speaks for them");
        let (found, off) = behind_blends(&mut ctx, &all, (tree[..1].to_vec(), 0.2), &hidden, &score);
        assert!(found.len() == 3 && off == 0.2 && score(&found) <= FITS, "{found:?} {off}");
        // Nor is a body added that the tester finds further off.
        let worse = |c: &[usize]| 0.2 + 0.1 * c.len() as f64;
        assert_eq!(behind_blends(&mut ctx, &all, (tree[..1].to_vec(), 0.2), &worse, &score).0, tree[..1]);
    }

    #[test]
    fn a_body_that_adds_nothing_makes_way_for_the_notch_it_hides() {
        // A block with a trough along it, and a notch in the top of one of the trough's walls.
        let solid = |[i, j, k]: [usize; 3]| !(j == 1 && k >= 1) && !(i == 1 && j == 0 && k == 2);
        let mesh = crate::mesh::tests::cells([&[0.0, 15.0, 25.0, 40.0], &[0.0, 4.0, 26.0, 30.0], &[0.0, 6.0, 12.0, 20.0]], &solid, &|p| p);
        let model = crate::faces::faces_within(&mesh, u64::MAX);
        let blends = crate::blends::blends(&mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let part = Part::new(&mesh, &model, &sharp, &blends, 0.05);
        let all = crate::recognise::candidates(&part, 6);
        let wanted = vec![true; model.faces.len()];
        let total = (0..model.faces.len() as u32).map(|f| part.area(f)).sum();
        let mut ctx = Ctx { part: &part, dirs: Vec::new(), total, wanted, meets: Default::default() };
        let typed = std::cell::RefCell::new(super::super::Typed::default());
        let score = |chosen: &[usize]| {
            let tree = build_with(&part, &all, "Block", chosen.to_vec(), &mut typed.borrow_mut());
            crate::evaluate::score(&tree.program, &mesh, 0.05).map_or(f64::INFINITY, |(c, _)| c.surface_share.max(c.volume_share))
        };
        // The block and its trough, and the wall on both sides of the notch as a body of its own.
        let runs = |adds: bool, from: f64, to: f64| -> Vec<usize> {
            let up = |c: &Candidate| matches!(&c.shape, crate::recognise::Shape::Prism(p) if p.adds == adds && p.frame.normal[2] > 0.9 && p.sketch == from && p.to == Some(to));
            (0..all.len()).filter(|&i| up(&all[i])).collect()
        };
        let (base, trough, posts, notch) = (runs(true, 0.0, 20.0)[0], runs(false, 20.0, 6.0)[0], runs(true, 12.0, 20.0), runs(false, 20.0, 12.0)[0]);
        assert_eq!(posts.len(), 2);
        let tree = vec![base, trough, posts[0], posts[1]];
        let off = score(&tree);
        assert!(off > FITS, "{off}");
        assert_eq!(without_idle(&mut ctx, &all, (tree.clone(), off), &score, &|| false), (tree.clone(), off), "no work left");
        let (tree, off) = without_idle(&mut ctx, &all, (tree, off), &score, &|| true);
        assert!(tree == [base, trough, notch] && off <= FITS, "{tree:?} {off}");
    }

    #[test]
    fn a_body_that_lies_in_another_is_left_out() {
        // An L along x, and the same L's foot and a slice of the L as bodies of their own.
        let ring = [[0.0, 0.0], [30.0, 0.0], [30.0, 4.0], [5.0, 4.0], [5.0, 25.0], [0.0, 25.0]];
        let mut soup = crate::stl::Soup::default();
        for k in 0..6 {
            let at = |x: f64, k: usize| [x, ring[k % 6][0], ring[k % 6][1]];
            soup.triangles.extend([[at(0.0, k), at(0.0, k + 1), at(40.0, k + 1)], [at(0.0, k), at(40.0, k + 1), at(40.0, k)]]);
            // The ends, as fans round the inner corner.
            if k != 2 && k != 3 {
                soup.triangles.extend([[at(0.0, 3), at(0.0, k + 1), at(0.0, k)], [at(40.0, 3), at(40.0, k), at(40.0, k + 1)]]);
            }
        }
        let mesh = crate::mesh::Mesh::weld(&soup, 1e-9);
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let model = crate::faces::faces_within(&mesh, u64::MAX);
        let blends = crate::blends::blends(&mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let part = Part::new(&mesh, &model, &sharp, &blends, 0.05);
        let all = crate::recognise::candidates(&part, 6);
        let wanted = vec![true; model.faces.len()];
        let total = (0..model.faces.len() as u32).map(|f| part.area(f)).sum();
        let mut ctx = Ctx { part: &part, dirs: Vec::new(), total, wanted, meets: Default::default() };
        let mut build = |chosen: Vec<usize>| {
            let tree = build_with(&part, &all, "Block", chosen, &mut super::super::Typed::default());
            let off = crate::evaluate::score(&tree.program, &mesh, 0.05).map_or(f64::INFINITY, |(c, _)| c.surface_share.max(c.volume_share));
            (tree, off)
        };
        let prism = |along: usize| (0..all.len()).filter(|&i| all[i].kind == Kind::Prism && all[i].adds() && matches!(&all[i].shape, crate::recognise::Shape::Prism(p) if p.frame.normal[along].abs() > 0.9)).collect::<Vec<_>>();
        let (whole, foot) = (prism(0)[0], prism(2)[0]);
        let (tree, off) = build(vec![foot, whole]);
        assert!(off <= FITS && tree.program.features.len() == 2, "{off} {:?}", tree.program.features);
        let (tree, off) = leaner(&mut ctx, &all, tree, off, &mut build);
        assert!(off <= FITS && tree.chosen == [whole] && tree.program.features.len() == 1, "{off} {:?}", tree.chosen);
        // The foot and the wall each hold something of their own: both stay.
        let wall = prism(1).into_iter().find(|&i| matches!(&all[i].shape, crate::recognise::Shape::Prism(p) if p.outer.area() > 900.0)).expect("the wall");
        let (tree, off) = build(vec![foot, wall]);
        assert!(off <= FITS, "{off}");
        assert_eq!(leaner(&mut ctx, &all, tree, off, &mut build).0.chosen, [foot, wall]);
    }
}
