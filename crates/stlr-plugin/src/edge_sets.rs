//! The edges of one refused fillet or chamfer, in the sets that can be made one after the other
//! (decision 9-p16k.1).

use stlr_core::geom::{self, V3};
use stlr_core::program::{Feature, Op, Program, Size};

/// How far apart, in radii, the ends of two edges of one corner are at most: each may have been cut
/// back by the round of the other.
const APART: f64 = 1.5;

/// The edges' own lines, and how far apart two that meet end at most. No lines where they or the
/// size aren't known.
fn lines<'a>(feature: &'a Feature, program: &Program) -> (&'a [Vec<V3>], f64) {
    let (n, size) = match &feature.op {
        Op::Fillet(f) => (f.edges.len(), &f.radius),
        Op::Chamfer(c) => (c.edges.len(), &c.distance),
        _ => return (&[], 0.0),
    };
    let size = match size {
        Size::Number(v) => Some(*v),
        Size::Expr(e) => program.parameters.iter().find(|p| p.name == *e).map(|p| p.value),
    };
    let lines = feature.explains.as_ref().map(|e| e.sharp_edges.as_slice()).unwrap_or_default();
    size.filter(|_| lines.len() == n).map_or((&[], 0.0), |r| (lines, APART * r))
}

/// The edges of `feature` by number, those that meet at a corner together, in the feature's order.
/// Every edge alone where the edges' own lines or the size aren't known.
pub fn sets(feature: &Feature, program: &Program) -> Vec<Vec<usize>> {
    let n = match &feature.op {
        Op::Fillet(f) => f.edges.len(),
        Op::Chamfer(c) => c.edges.len(),
        _ => return Vec::new(),
    };
    match lines(feature, program) {
        ([], _) => (0..n).map(|k| vec![k]).collect(),
        (lines, reach) => joined(lines, reach),
    }
}

/// Whether two edges of `feature`, by number, meet.
pub fn meet<'a>(feature: &'a Feature, program: &Program) -> impl Fn(usize, usize) -> bool + 'a {
    let (lines, reach) = lines(feature, program);
    move |a, b| lines.get(a).zip(lines.get(b)).is_some_and(|(a, b)| touch(a, b, reach))
}

/// `feature` on the edges `set` alone.
pub fn only(feature: &Feature, set: &[usize], id: String) -> Feature {
    fn pick<T: Clone>(all: &mut Vec<T>, set: &[usize], n: usize) {
        if all.len() == n {
            *all = set.iter().filter_map(|&k| all.get(k).cloned()).collect();
        }
    }
    let mut one = feature.clone();
    one.name = Some(id.clone());
    one.id = id;
    let n = match &mut one.op {
        Op::Fillet(f) => {
            let n = f.edges.len();
            pick(&mut f.hollow, set, n);
            pick(&mut f.edges, set, n);
            n
        }
        Op::Chamfer(c) => {
            let n = c.edges.len();
            pick(&mut c.edges, set, n);
            n
        }
        _ => return one,
    };
    if let Some(e) = &mut one.explains {
        pick(&mut e.sharp_edges, set, n);
    }
    one
}

fn touch(a: &[V3], b: &[V3], reach: f64) -> bool {
    let ends = |l: &[V3]| [l.first().copied(), l.last().copied()];
    ends(a).into_iter().flatten().any(|p| ends(b).into_iter().flatten().any(|q| geom::norm(geom::sub(p, q)) <= reach))
}

/// The lines whose ends come within `reach` of each other's, in sets.
fn joined(lines: &[Vec<V3>], reach: f64) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = Vec::new();
    for (k, line) in lines.iter().enumerate() {
        let (with, mut rest): (Vec<_>, Vec<_>) = out.into_iter().partition(|s: &Vec<usize>| s.iter().any(|&i| lines.get(i).is_some_and(|l| touch(l, line, reach))));
        let mut set: Vec<usize> = with.into_iter().flatten().chain([k]).collect();
        set.sort_unstable();
        rest.push(set);
        out = rest;
    }
    out.sort_unstable();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use stlr_core::program::{EdgeRef, Explains, Fillet};

    #[test]
    fn edges_that_meet_are_made_together() {
        // The four edges of a post's top, the corner that comes up to it (cut back by the round),
        // and an edge elsewhere.
        let c = [[0.0, 0.0, 9.0], [5.0, 0.0, 9.0], [5.0, 5.0, 9.0], [0.0, 5.0, 9.0]];
        let mut lines: Vec<Vec<V3>> = vec![vec![c[0], c[1]], vec![[40.0, 0.0, 0.0], [40.0, 0.0, 9.0]]];
        lines.extend([vec![c[1], c[2]], vec![c[2], c[3]], vec![c[3], c[0]], vec![[5.0, 5.0, 0.0], [5.0, 5.0, 8.0]]]);
        assert_eq!(joined(&lines, 1.5), [vec![0, 2, 3, 4, 5], vec![1]]);
        let edges = lines.iter().map(|l| EdgeRef::Point(l[0])).collect();
        let mut f = Feature { id: "Fillet 1".into(), name: None, after: Vec::new(), op: Op::Fillet(Fillet::new(edges, Size::Number(1.0))), explains: None, confidence: 1.0 };
        let p = Program::new("part");
        assert_eq!(sets(&f, &p).len(), 6, "each alone when their lines aren't known");
        f.explains = Some(Explains { faces: Vec::new(), area_mm2: 0.0, sharp_edges: lines.clone() });
        assert_eq!(sets(&f, &p).len(), 2);
        let one = only(&f, &[1], "Fillet 1 edge 2".into());
        let Op::Fillet(r) = &one.op else { panic!("a fillet") };
        assert!(r.edges.len() == 1 && r.edges[0] == EdgeRef::Point(lines[1][0]) && one.explains.unwrap().sharp_edges == [lines[1].clone()]);
    }
}
