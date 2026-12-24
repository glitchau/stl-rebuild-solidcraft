//! Near-ties (issue #8 part 1, DESIGN.md §4.9, decision 220): a second tree that fits the STL as
//! well as the one built, that no convention puts behind it, and that a person would see is
//! another design. Only such a pair is worth a question.

use super::{Ctx, FITS, Reading, Tree, Typed, build_with, choose, cover_of, filled};
use crate::recognise::{Candidate, Kind, Part, Shape};

/// The most rivals the tester scores.
const RIVALS: usize = 4;
/// How much larger one outline must be than another for the conventions to tell the two apart.
const TELLS: f64 = 0.05;

/// What the conventions compare (decisions 172, 187 and 197), and what a person sees.
#[derive(Debug, Clone, PartialEq)]
struct Standing {
    /// The faces left unexplained, in steps of 0.2% of the part.
    left: i64,
    shell: bool,
    features: usize,
    /// The base's outline, and the area drawn past the base as a share of it.
    base: f64,
    drawn: f64,
    cuts: usize,
    /// The base's kind, the curves of its outline, and the kinds of all the features, sorted.
    look: (&'static str, usize, Vec<&'static str>),
}

impl Standing {
    /// Whether a convention puts one of the two first.
    fn settled(&self, other: &Standing) -> bool {
        (self.left, self.shell, self.features, self.cuts) != (other.left, other.shell, other.features, other.cuts)
            || (self.base - other.base).abs() > TELLS * self.base.max(other.base)
            || (self.drawn - other.drawn).abs() > TELLS
    }

    /// Whether the two are worth a question: no convention tells them apart, and a person sees they
    /// are not the same design. The same features from the same outline on another axis are only
    /// another sketch plane, which never asks.
    fn asks(&self, other: &Standing) -> bool {
        !self.settled(other) && self.look != other.look
    }
}

/// The standing of `tree`, built from `chosen`.
fn standing(ctx: &mut Ctx, all: &[Candidate], chosen: &[usize], tree: &Tree) -> Option<Standing> {
    let first = &all[*chosen.first()?];
    let cover = cover_of(ctx, all, chosen);
    let left = ctx.total - cover.area(ctx) + filled(ctx, all, chosen, &cover);
    let outline = |i: usize| if let Shape::Prism(p) = &all[i].shape { Some(p.outer.area()) } else { None };
    let base = outline(chosen[0]).unwrap_or(1.0).max(1e-9);
    let past = |i: &usize| if let Shape::Prism(p) = &all[*i].shape { p.outer.area() - p.islands.iter().map(crate::profile::Loop::area).sum::<f64>() } else { 0.0 };
    let mut kinds: Vec<&'static str> = tree.kinds.iter().map(|k| k.1).collect();
    kinds.sort_unstable();
    Some(Standing {
        left: (left / (0.002 * ctx.total)).round() as i64,
        shell: chosen.iter().any(|&i| all[i].kind == Kind::Shell),
        features: tree.program.features.len(),
        base,
        drawn: chosen[1..].iter().map(past).sum::<f64>() / base,
        cuts: chosen.iter().filter(|&&i| matches!(all[i].kind, Kind::Pocket | Kind::Step | Kind::Through)).count(),
        look: (first.kind.name(), if let Shape::Prism(p) = &first.shape { p.outer.segs.len() } else { 0 }, kinds),
    })
}

impl Reading {
    /// The tree that ties with `tree` (decision 8-p1.2), or `None`, as nearly always: another that
    /// passes the tester as `tree` does, that no convention puts behind it, and that a person would
    /// see is another design. One only: a run asks at most one question.
    pub fn near_tie(&self, tree: &Tree, body_name: &str) -> Option<Tree> {
        // A part not wholly rebuilt never asks, and a knurl is left out.
        if self.knurl.is_some() {
            return None;
        }
        let part = Part::new(&self.mesh, &self.model, &self.sharp, &self.blends, self.tol);
        let all = &self.candidates[..];
        let n = part.model.faces.len();
        let wanted: Vec<bool> = (0..n as u32).map(|f| part.sharp.kept(f)).collect();
        let total: f64 = (0..n as u32).filter(|&f| wanted[f as usize]).map(|f| part.area(f)).sum::<f64>().max(1e-12);
        let mut ctx = Ctx { part: &part, dirs: Vec::new(), total, wanted, meets: Default::default(), within: Default::default() };
        let mut typed = Typed::default();
        // Without its threads and what follows the candidates, as the others are built.
        let own = build_with(&part, all, body_name, tree.chosen.clone(), &mut typed);
        let ours = standing(&mut ctx, all, &tree.chosen, &own)?;
        let mut others = choose(&mut ctx, all, false);
        others.extend(choose(&mut ctx, all, true));
        // The tester last: it is nearly all of the cost, and most parts need none of it.
        let rivals: Vec<Tree> = others
            .into_iter()
            .filter_map(|chosen| {
                let other = build_with(&part, all, body_name, chosen.clone(), &mut typed);
                standing(&mut ctx, all, &chosen, &other).filter(|s| ours.asks(s)).map(|_| other)
            })
            .take(RIVALS)
            .collect();
        if rivals.is_empty() || self.off(&own, &[]) > FITS {
            return None;
        }
        let mut rival = rivals.into_iter().find(|t| self.off(t, &[]) <= FITS)?;
        self.finish(&mut rival);
        Some(rival)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plate() -> Standing {
        Standing { left: 0, shell: false, features: 3, base: 1000.0, drawn: 0.30, cuts: 1, look: ("prism", 4, vec!["cut", "extrude", "hole"]) }
    }

    #[test]
    fn only_another_design_no_convention_settles_asks() {
        let ours = plate();
        // The same design, or the same drawn on another plane.
        assert!(!ours.asks(&plate()));
        // Another design, and as good by every convention.
        let revolved = Standing { look: ("revolve", 0, vec!["cut", "hole", "revolve"]), ..plate() };
        assert!(ours.asks(&revolved) && revolved.asks(&ours));
        assert!(ours.asks(&Standing { look: ("prism", 6, vec!["cut", "extrude", "hole"]), base: 1020.0, ..plate() }));
        // Another design that a convention puts first or last.
        for settled in [
            Standing { left: 1, ..revolved.clone() },
            Standing { shell: true, ..revolved.clone() },
            Standing { features: 4, ..revolved.clone() },
            Standing { base: 1100.0, ..revolved.clone() },
            Standing { drawn: 0.4, ..revolved.clone() },
            Standing { cuts: 0, ..revolved.clone() },
        ] {
            assert!(!ours.asks(&settled) && !settled.asks(&ours), "{settled:?}");
        }
    }

    #[test]
    fn a_plain_block_and_a_cube_ask_nothing() {
        for size in [[40.0, 20.0, 10.0], [30.0; 3]] {
            let mesh = crate::mesh::Mesh::weld(&crate::mesh::tests::box_soup([0.0; 3], size), 1e-9);
            let read = Reading::new(&mesh, 0.05, u64::MAX);
            let (tree, _) = read.tree(Some(super::super::search::WORK), "Block", &[]);
            assert!(read.near_tie(&tree, "Block").is_none());
        }
    }
}
