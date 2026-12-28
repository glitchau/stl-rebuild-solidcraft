//! Steep tapers in steps (#436 part 5): a bin's foot widens at 45 degrees, goes straight up and
//! widens again to the bin. No end of the pieces in between shows as a flat of its own, so each has
//! an outline from its walls alone. A piece is joined to the one beside it, on from the largest.
//!
//! Outlines are compared with their corners sharp: the straight pieces' rounds are fillets of their
//! own, and a tapered piece's are arcs of its outline.

use crate::geom;
use crate::profile::{Loop, Seg};

use super::tower::{same, tapered_to};
use super::trace::{Trace, dist};
use super::{Candidate, Frame, Kind, Part, Shape, WallSpan};

/// A piece of the stack: its candidate, and the level and sharp outline of its foot and its top.
struct Piece<'a> {
    from: &'a Candidate,
    tapers: bool,
    ends: [(f64, Loop); 2],
}

fn piece<'a>(c: &'a Candidate, frame: &Frame) -> Option<Piece<'a>> {
    let Shape::Prism(p) = &c.shape else { return None };
    let to = p.to?;
    let plain = p.adds && c.kind == Kind::Prism && p.draft.is_none() && p.islands.is_empty() && geom::dot(p.frame.normal, frame.normal) > super::CAP_COS;
    if !plain || c.walls.is_empty() || to <= p.sketch || p.outer.segs.iter().any(|s| !matches!(s, Seg::Line { .. })) {
        return None;
    }
    let tapers = p.taper != 0.0;
    let top = if tapers { tapered_to(&p.outer, (to - p.sketch) * p.taper.to_radians().tan())? } else { p.outer.clone() };
    Some(Piece { from: c, tapers, ends: [(p.sketch, p.outer.clone()), (to, top)] })
}

/// The pieces beside the largest of each stack along `d`, as bosses: `straight` and `tapered` are the
/// prisms found along it.
pub fn stepped(part: &Part, d: geom::V3, straight: &[Candidate], tapered: &[Candidate]) -> Vec<Candidate> {
    let frame = Frame::along(d);
    let tol = part.tol.max(1e-3);
    let mut pieces: Vec<Piece> = Vec::new();
    for x in straight.iter().chain(tapered).filter_map(|c| piece(c, &frame)) {
        let known = |y: &Piece| (0..2).all(|k| (x.ends[k].0 - y.ends[k].0).abs() <= 2.0 * tol && same(&x.ends[k].1, &y.ends[k].1, tol));
        if !pieces.iter().any(known) {
            pieces.push(x);
        }
    }
    if !pieces.iter().any(|p| p.tapers) {
        return Vec::new();
    }
    let meets = |a: &Piece, b: &Piece| [(1, 0), (0, 1)].into_iter().any(|(i, j)| (a.ends[i].0 - b.ends[j].0).abs() <= 2.0 * tol && same(&a.ends[i].1, &b.ends[j].1, tol));
    let volume = |p: &Piece| (p.ends[1].0 - p.ends[0].0) * 0.5 * (p.ends[0].1.area() + p.ends[1].1.area());
    let mut order: Vec<usize> = (0..pieces.len()).filter(|&i| !pieces[i].tapers).collect();
    order.sort_by(|&a, &b| volume(&pieces[b]).total_cmp(&volume(&pieces[a])));
    let mut taken = vec![false; pieces.len()];
    let mut out = Vec::new();
    for root in order {
        if taken[root] {
            continue;
        }
        taken[root] = true;
        let mut stack = vec![root];
        let mut k = 0;
        while let Some(&i) = stack.get(k) {
            k += 1;
            for j in 0..pieces.len() {
                // Two straight pieces that meet are one.
                if taken[j] || !(pieces[i].tapers || pieces[j].tapers) || !meets(&pieces[i], &pieces[j]) {
                    continue;
                }
                taken[j] = true;
                stack.push(j);
                let mut c = pieces[j].from.clone();
                c.kind = Kind::Boss;
                c.needs = vec![pieces[i].from.walls[0].face];
                // Drawn where it meets the one before, so that a longer one grows away from it.
                if (pieces[j].ends[1].0 - pieces[i].ends[0].0).abs() <= 2.0 * tol
                    && let Shape::Prism(p) = &mut c.shape
                {
                    let [(lo, _), (hi, top)] = &pieces[j].ends;
                    (p.sketch, p.to, p.outer, p.towards, p.taper) = (*hi, Some(*lo), top.clone(), -1.0, -p.taper);
                }
                if pieces[j].tapers {
                    rounded(part, &frame, &mut c);
                }
                out.push(c);
            }
        }
    }
    out
}

/// Puts an arc in each corner of a tapered piece's outline that a cone rounds, and has it explain them.
fn rounded(part: &Part, frame: &Frame, c: &mut Candidate) {
    let tol = part.tol.max(1e-3);
    let Shape::Prism(p) = &mut c.shape else { return };
    let Some(to) = p.to else { return };
    for &f in &part.blends.drafted {
        let (lo, hi) = part.sharp_span(f, frame.normal);
        let (foot, top) = (p.sketch.min(to), p.sketch.max(to));
        if lo < foot - 2.0 * tol || hi > top + 2.0 * tol {
            continue;
        }
        let Some(Trace::Circle { c: m, r }) = part.surface(f).and_then(|s| Trace::at(s, frame, p.sketch)) else { continue };
        let n = p.outer.segs.len();
        // The corner between two lines that both touch the circle.
        let touch = |s: &Seg| match s {
            Seg::Line { a, b } => {
                let l = dist(*a, *b);
                let t = [(b[0] - a[0]) / l, (b[1] - a[1]) / l];
                let along = (m[0] - a[0]) * t[0] + (m[1] - a[1]) * t[1];
                let q = [a[0] + along * t[0], a[1] + along * t[1]];
                (along > -tol && along < l + tol && (dist(q, m) - r).abs() <= tol).then_some(q)
            }
            _ => None,
        };
        let Some((i, x, y)) = (0..n).find_map(|i| Some((i, touch(&p.outer.segs[i])?, touch(&p.outer.segs[(i + 1) % n])?))) else { continue };
        let ccw = p.outer.signed_area() > 0.0;
        let j = (i + 1) % n;
        let (a, b) = (p.outer.segs[i].start(), p.outer.segs[j].end());
        p.outer.segs[i] = Seg::Line { a, b: x };
        p.outer.segs[j] = Seg::Line { a: y, b };
        p.outer.segs.insert(i + 1, Seg::Arc { c: m, r, a: x, b: y, ccw });
        c.walls.push(WallSpan { face: f, dir: frame.normal, lo: foot, hi: top });
    }
}
