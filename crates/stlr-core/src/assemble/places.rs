//! Where in the tree the rounds and chamfers stand (#429): after the features that make the faces
//! they run between, and before the next feature that cuts into them or stands on them.
//!
//! - **Sets:** blends that meet, of any size, are made at one place, in the order they have there.
//! - **A set's place** is between the last feature that makes one of its walls and the first later
//!   one that touches it. Within that, the sets share as few places as they can (decision 429-p1.1).

use crate::blends::Blend;
use crate::geom::{self, V3};
use crate::recognise::{Candidate, Part, Shape};

/// A blend made before the end of the tree.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Place {
    pub blend: usize,
    /// The place in the order it stands straight after.
    pub after: usize,
    /// Whether another piece picks it: the edge they are pieces of is still whole there.
    pub picked: bool,
}

/// The blends of `last` (none of which has a place by a rule of its own) that are made before the
/// end. `made`: the chosen candidates in the tree's order, each with the place it is made at (a
/// pattern's copies with their first).
pub(super) fn places(part: &Part, all: &[Candidate], made: &[(usize, usize)], last: &[usize]) -> Vec<Place> {
    let blends = &part.blends.blends;
    let Some(end) = made.len().checked_sub(1).filter(|&e| e > 0 && !last.is_empty()) else { return Vec::new() };
    let faces = |i: usize| all[i].faces.iter().copied().chain(all[i].walls.iter().map(|w| w.face));
    // The last feature that makes a wall. A piece that goes on flush with it makes it too: rounded
    // before, the edge would run on under the piece.
    let maker = |s: u32| -> Option<usize> {
        let own = made.iter().filter(|m| faces(m.0).any(|f| f == s)).map(|m| m.1).max()?;
        let flush = made.iter().filter(|m| adds(&all[m.0]) && faces(m.0).any(|g| part.one_surface(s, g))).map(|m| m.1).max();
        Some(own.max(flush.unwrap_or(0)))
    };
    // What a blend's face is beside, but for its walls: what cuts it or stands on it.
    let beside = |b: usize| -> Vec<u32> {
        let others = part.model.loops.get(blends[b].face as usize).into_iter().flatten().flat_map(|l| l.edges.iter().map(|e| e.other));
        others.filter(|f| part.sharp.kept(*f) && !blends[b].supports.contains(f)).collect()
    };
    // Beside a freeform face that nothing explains, a corner patch too, it isn't known what the round runs into.
    let unknown = |b: usize| {
        let mut others = part.model.loops.get(blends[b].face as usize).into_iter().flatten().flat_map(|l| l.edges.iter().map(|e| e.other));
        others.any(|f| {
            part.surface(f).is_none() && !blends.iter().any(|x| x.face == f) && !made.iter().any(|m| faces(m.0).any(|g| g == f))
        })
    };
    let touches = |i: usize, near: &[u32]| faces(i).any(|f| near.contains(&f));
    // Each set with the first and the last place it can stand at.
    let mut ranges: Vec<(Vec<usize>, usize, usize)> = Vec::new();
    for set in sets(part, last) {
        let walls = set.iter().flat_map(|&b| blends[b].supports).filter(|s| !set.iter().any(|&o| blends[o].face == *s));
        let Some(from) = walls.map(maker).collect::<Option<Vec<_>>>().and_then(|v| v.into_iter().max()) else { continue };
        if set.iter().any(|&b| goes_on_sharp(part, &blends[b]) || unknown(b)) {
            continue;
        }
        let near: Vec<u32> = set.iter().flat_map(|&b| beside(b)).collect();
        let to = made.iter().filter(|&&(i, at)| at > from && touches(i, &near)).map(|m| m.1 - 1).min().unwrap_or(end);
        ranges.push((set, from, to));
    }
    // The fewest places: the one that must be made first stands as late as it may, with every
    // other that can stand there.
    ranges.sort_by_key(|r| r.2);
    let mut out: Vec<Place> = Vec::new();
    let mut at = None;
    for (set, from, to) in ranges {
        let after = at.filter(|&a| a >= from).unwrap_or(to);
        at = Some(after);
        if after < end {
            out.extend(set.into_iter().map(|blend| Place { blend, after, picked: false }));
        }
    }
    // Of the pieces of one edge that a later feature cuts apart, one is picked.
    for k in 0..out.len() {
        let (a, near) = (out[k], beside(out[k].blend));
        let cut_later = |b: usize| {
            let other = beside(b);
            made.iter().any(|&(i, at)| at > a.after && touches(i, &near) && touches(i, &other))
        };
        out[k].picked = out[..k].iter().any(|p| !p.picked && p.after == a.after && one_edge(part, &blends[a.blend], &blends[p.blend]) && cut_later(p.blend));
    }
    out
}

fn adds(c: &Candidate) -> bool {
    match &c.shape {
        Shape::Revolve(r) => r.adds,
        _ => c.adds(),
    }
}

/// The blends of `last` that meet, in sets: at an end of their edges, in a chain, or one on the
/// other. One that meets a blend outside `last` stays with that one: its set is left out.
fn sets(part: &Part, last: &[usize]) -> Vec<Vec<usize>> {
    let blends = &part.blends.blends;
    let ends = |b: &Blend| [b.sharp_edge.first().copied(), b.sharp_edge.last().copied()];
    let near = |p: V3, q: V3| geom::norm(geom::sub(p, q)) <= part.tol;
    let meet = |a: &Blend, b: &Blend| a.supports.contains(&b.face) || b.supports.contains(&a.face) || ends(a).iter().flatten().any(|p| ends(b).iter().flatten().any(|q| near(*p, *q)));
    let chained = |a: usize, b: usize| part.blends.chains.iter().any(|c| c.blends.contains(&a) && c.blends.contains(&b));
    let known: Vec<usize> = (0..blends.len()).filter(|&b| part.sharp.blend_of.get(blends[b].face as usize).copied().flatten() == Some(b)).collect();
    let mut left = known;
    let mut out = Vec::new();
    while let Some(b) = left.pop() {
        let mut set = vec![b];
        let mut next = 0;
        while let Some(&b) = set.get(next) {
            next += 1;
            left.retain(|&o| {
                let with = meet(&blends[b], &blends[o]) || chained(b, o);
                if with {
                    set.push(o);
                }
                !with
            });
        }
        set.sort_unstable();
        if set.iter().all(|b| last.contains(b)) && !set.iter().any(|&b| part.blends.deep.iter().any(|d| meet(&blends[b], d))) {
            out.push(set);
        }
    }
    out.sort();
    out
}

/// Whether the edge `b` rounds goes on somewhere in the STL as a sharp one: then not all of it is
/// rounded, and it can't be picked before what ends the round is there.
fn goes_on_sharp(part: &Part, b: &Blend) -> bool {
    let [s, t] = b.supports;
    let next = |f: u32| part.model.loops.get(f as usize).into_iter().flatten().flat_map(|l| l.edges.iter().map(|e| e.other));
    (0..part.model.faces.len() as u32).filter(|&f| part.one_surface(s, f)).any(|f| next(f).any(|g| part.one_surface(t, g)))
}

/// Whether two blends are pieces of one edge: between the same surfaces, and for straight ones on
/// one line.
fn one_edge(part: &Part, a: &Blend, b: &Blend) -> bool {
    let line = |x: &Blend| -> Option<(V3, V3)> {
        let (p, q) = (*x.sharp_edge.first()?, *x.sharp_edge.last()?);
        let d = geom::unit(geom::sub(q, p))?;
        x.sharp_edge.iter().all(|m| geom::norm(geom::cross(geom::sub(*m, p), d)) <= part.tol).then_some((p, d))
    };
    let along = match (line(a), line(b)) {
        (Some((p, d)), Some((q, e))) => geom::norm(geom::cross(d, e)) <= 1e-3 && geom::norm(geom::cross(geom::sub(q, p), d)) <= part.tol,
        (None, None) => true,
        _ => false,
    };
    along && super::one_rim(part, a, b)
}

#[cfg(test)]
mod tests {
    use crate::program::Op;

    /// A bar 60 long, 20 wide and 10 high, the edge along its top chamfered by 2, and a slot 10 wide
    /// and 5 deep through the middle of that edge.
    fn slotted() -> crate::mesh::Mesh {
        let whole = [[0.0, 0.0], [20.0, 0.0], [20.0, 5.0], [20.0, 8.0], [18.0, 10.0], [5.0, 10.0], [0.0, 10.0]];
        let low = [[0.0, 0.0], [20.0, 0.0], [20.0, 5.0], [5.0, 5.0], [5.0, 10.0], [0.0, 10.0]];
        let high = [[5.0, 10.0], [5.0, 5.0], [20.0, 5.0], [20.0, 8.0], [18.0, 10.0]];
        let mut soup = crate::stl::Soup::default();
        let mut walls = |p: &[[f64; 2]], x: [f64; 2]| {
            for (k, a) in p.iter().enumerate() {
                let b = p[(k + 1) % p.len()];
                let q = [[x[0], a[0], a[1]], [x[1], a[0], a[1]], [x[1], b[0], b[1]], [x[0], b[0], b[1]]];
                soup.triangles.extend([[q[0], q[2], q[1]], [q[0], q[3], q[2]]]);
            }
        };
        walls(&whole, [0.0, 25.0]);
        walls(&low, [25.0, 35.0]);
        walls(&whole, [35.0, 60.0]);
        // An end, fanned from where the slot's back meets the top, facing along x or against it.
        let mut end = |p: &[[f64; 2]], x: f64, along: bool| {
            let k = p.iter().position(|q| *q == [5.0, 10.0]).unwrap();
            let at = |i: usize| p[(k + i) % p.len()];
            for i in 1..p.len() - 1 {
                let [a, b, c] = [at(0), at(i), at(i + 1)].map(|q| [x, q[0], q[1]]);
                soup.triangles.push(if along { [a, b, c] } else { [a, c, b] });
            }
        };
        end(&whole, 0.0, false);
        end(&high, 25.0, true);
        end(&high, 35.0, false);
        end(&whole, 60.0, true);
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    #[test]
    fn a_chamfer_is_made_before_the_slot_that_cuts_it_in_two() {
        let mesh = slotted();
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (tree, _, _) = crate::assemble::tree(&mesh, 0.05, u64::MAX, "Bar");
        let f = &tree.program.features;
        let at = f.iter().position(|x| matches!(x.op, Op::Chamfer(_))).expect("a chamfer");
        assert!(at == 1 && f.len() == 3, "{:?}", f.iter().map(|x| &x.id).collect::<Vec<_>>());
        // Its edge is whole there, so it is picked once.
        let Op::Chamfer(c) = &f[at].op else { panic!("a chamfer") };
        assert_eq!(c.edges.len(), 1);
        assert!(tree.gaps.is_empty(), "{:?}", tree.gaps);
    }
}
