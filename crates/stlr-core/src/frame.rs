//! The part's own frame (#433): three square directions and an origin that belong to the part, not to
//! the way it lies in its STL. A part that lies askew is read in it, as a designer would have drawn
//! it, and its tree is then placed where the STL is.

use std::collections::HashMap;

mod place;

use crate::geom::{self, V3};
use crate::mesh::Mesh;

/// The directions looked at: those with the most area square to them.
const DIRECTIONS: usize = 24;

/// Two directions are square to each other to this (the cosine between them).
const SQUARE: f64 = 1e-4;

/// The world's directions are the part's own where they have this share of the area that the best
/// three have. So a part that a designer drew square to the axes is never turned.
const WORLD: f64 = 0.95;

/// The share of the surface that the cylinders about a part's main axis have at least, with those
/// about one that crosses it.
const MAIN: f64 = 0.07;

/// The crossing axis has this share of the main one's area at least.
const CROSSING: f64 = 0.5;

/// A place on a whole number of these, in mm, is one a designer chose.
const PLACE: f64 = 0.1;

/// And no further from the origin than this many times the part's size.
const NEAR: f64 = 3.0;

/// Two sides square to each other have this share of the area of all the sides round them at least,
/// to say which way the part lies: a star has two such sides by chance.
const SIDES: f64 = 0.4;

/// And this share of the area of all that isn't square to the direction they stand on: a few facets where
/// a loft's side is upright are square to each other by chance. Asked only where the first direction is
/// exactly a world axis: a mesh whose points are a little off has none.
const PAIR: f64 = 0.01;

/// Two walls that mirror each other have the same area, but for this share.
const ALIKE: f64 = 0.02;

/// How near to parallel a tapered arm's two walls are at least: about 25 degrees.
const TAPER: f64 = 0.906;

/// A part is round about its box's middle where no point is further out than the box, by this share.
const ROUND: f64 = 1e-4;

/// Triangles that meet at less than this lie in one flat face.
const FLAT_DEG: f64 = 0.05;

/// Two flat pieces that meet at less than this can be facets of one round face.
const FACET_DEG: f64 = 35.0;

/// The facets of a cylinder's side lean along its axis by less than this (the cosine): a mesh whose
/// points lie all over the side has triangles between three heights.
const LEANS: f64 = 0.02;

/// Facets all within 2 degrees of one another (the cosine) are a flat wall's.
const TURNS: f64 = 0.999_390_8;

const AXES: [V3; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    pub origin: V3,
    /// Its x, y and z, in the world.
    pub axes: [V3; 3],
}

impl Frame {
    /// The frame `mesh` is read in, or `None` where that is the world's.
    pub fn of(mesh: &Mesh) -> Option<Frame> {
        let axes = own_axes(mesh);
        let turned = axes.is_some();
        let axes = axes.unwrap_or(AXES);
        let at = |k: usize| mesh.vertices.iter().map(move |p| geom::dot(*p, axes[k]));
        let span = [0, 1, 2].map(|k| at(k).fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| (lo.min(v), hi.max(v))));
        let middle = span.map(|(lo, hi)| 0.5 * (lo + hi));
        let size = span.map(|(lo, hi)| hi - lo);
        if !size.iter().all(|s| s.is_finite()) {
            return None;
        }
        // A round part's axis goes through the origin: its diameters are then what its sketch measures.
        // So does that of a part with a large cylinder, such as a nut with a round neck.
        let round = (0..3).find(|&k| {
            let (i, j) = ((k + 1) % 3, (k + 2) % 3);
            let r = 0.5 * size[i].max(size[j]);
            (size[i] - size[j]).abs() <= 2.0 * ROUND * r && mesh.vertices.iter().all(|p| (geom::dot(*p, axes[i]) - middle[i]).hypot(geom::dot(*p, axes[j]) - middle[j]) <= r * (1.0 + ROUND))
        });
        // The middle of the box is off by what the facets leave out, the axis of a wall isn't.
        let about = match (round, main_axis(mesh, &axes, MAIN)) {
            (Some(k), Some(main)) if main.k == k && (0..3).all(|i| i == k || (main.at[i] - middle[i]).abs() <= 1e-3 * size[i]) => Some(main),
            (Some(k), _) => Some(MainAxis { k, at: middle, crossed: false }),
            (None, found) => found,
        };
        let whole = size.iter().fold(0.0, |a: f64, b| a.max(*b));
        let chosen = |v: f64| v.abs() <= NEAR * whole && (v / PLACE - (v / PLACE).round()).abs() <= 1e-3;
        let level = |v: f64| v.abs() <= ROUND * whole || chosen(v);
        // Along a direction the part is where a designer put it when one of its ends or its middle is on
        // a round number. A part with two directions that have none of them was put down by a program.
        let put = [0, 1, 2].map(|i| [span[i].0, middle[i], span[i].1].into_iter().any(level));
        let keeps = |i: usize| !turned && (put[i] || put.iter().filter(|p| **p).count() == 2);
        let from = match about {
            // The axis is where a designer put it already, but for the STL's own digits.
            Some(MainAxis { k, at, crossed }) => {
                let level = !turned && (0..3).all(|i| i == k && !crossed || level(at[i]));
                [0, 1, 2].map(|i| match i == k && !crossed {
                    true if keeps(i) => 0.0,
                    true => span[i].0,
                    false if level => 0.0,
                    false => at[i],
                })
            }
            None => [0, 1, 2].map(|i| if keeps(i) { 0.0 } else if i == 2 { span[i].0 } else { middle[i] }),
        };
        if !turned && from == [0.0; 3] {
            return None;
        }
        let from = from.map(|v| (v * 1e5).round() / 1e5);
        let origin = (0..3).fold([0.0; 3], |o, k| geom::add(o, geom::scale(axes[k], from[k])));
        Some(Frame { origin, axes })
    }

    /// The frame that undoes this one.
    pub fn back(&self) -> Frame {
        let axes = [0, 1, 2].map(|i| self.axes.map(|a| a[i]));
        let there = Frame { origin: [0.0; 3], axes };
        Frame { origin: there.dir(geom::scale(self.origin, -1.0)), axes }
    }

    /// A direction in the frame, in the world.
    pub fn dir(&self, d: V3) -> V3 {
        (0..3).fold([0.0; 3], |o, k| geom::add(o, geom::scale(self.axes[k], d[k]))).map(|v| v + 0.0)
    }

    /// A point in the frame, in the world.
    pub fn point(&self, p: V3) -> V3 {
        geom::add(self.origin, self.dir(p))
    }

    /// `mesh`, which lies in the world, as it lies in the frame.
    pub fn read(&self, mesh: &Mesh) -> Mesh {
        let back = self.back();
        mesh.moved(mesh.vertices.iter().map(|p| back.point(*p)).collect())
    }
}

/// The centre of the circle that `points` of a cylinder's side lie on. A cut through a facet leaves
/// points on its chord, a little inside the circle: they are left out.
fn centre(points: &[[f64; 2]], largest: f64) -> Option<[f64; 2]> {
    let mut on = points.to_vec();
    for _ in 0..12 {
        let (c, r) = crate::fit::circle_fit(&on).filter(|(_, r)| on.len() >= 12 && *r <= largest)?;
        let out = |p: &[f64; 2]| (p[0] - c[0]).hypot(p[1] - c[1]) / r - 1.0;
        if on.iter().all(|p| out(p).abs() <= ROUND) {
            let chord = 1.0 - (0.5 * FACET_DEG).to_radians().cos();
            return points.iter().all(|p| (-chord..=ROUND).contains(&out(p))).then_some(c);
        }
        // The outer half of the spread stays.
        let (lo, hi) = on.iter().map(out).fold((0.0, 0.0), |(lo, hi): (f64, f64), v| (lo.min(v), hi.max(v)));
        on.retain(|p| out(p) >= 0.5 * (lo + hi));
    }
    None
}

/// The axis that the most cylinder is about.
struct MainAxis {
    /// The direction it runs along.
    k: usize,
    /// A point on it: where another one crosses it, if one does.
    at: V3,
    crossed: bool,
}

/// The axis along one of `axes` that the most cylinder is about, where that is `share` of the surface
/// or more. An elbow's or a tee's two axes cross at the point a designer starts from.
fn main_axis(mesh: &Mesh, axes: &[V3; 3], share: f64) -> Option<MainAxis> {
    let own: Vec<Option<(V3, f64)>> = (0..mesh.triangles.len()).map(|t| mesh.normal_area(t)).collect();
    let near = mesh.neighbours();
    let total: f64 = own.iter().flatten().map(|n| n.1).sum();
    let size = geom::bounds(mesh.vertices.iter().copied()).map_or(0.0, |(lo, hi)| geom::norm(geom::sub(hi, lo)));
    let cos = FACET_DEG.to_radians().cos();
    let mut found: Vec<(usize, V3, f64)> = Vec::new();
    for (k, axis) in axes.iter().enumerate() {
        let (x, y) = (axes[(k + 1) % 3], axes[(k + 2) % 3]);
        let side: Vec<Option<(V3, f64)>> = own.iter().map(|n| n.filter(|n| geom::dot(n.0, *axis).abs() < LEANS)).collect();
        let mut seen = vec![false; own.len()];
        for first in 0..own.len() {
            if seen[first] || side[first].is_none() {
                continue;
            }
            seen[first] = true;
            let (mut stack, mut piece) = (vec![first], Vec::new());
            while let Some(t) = stack.pop() {
                piece.push(t);
                for u in near[t].iter().flatten().map(|u| *u as usize) {
                    if !seen[u] && side[t].zip(side[u]).is_some_and(|(a, b)| geom::dot(a.0, b.0) > cos) {
                        seen[u] = true;
                        stack.push(u);
                    }
                }
            }
            // The ends of a flat wall lie on a circle too, but its facets don't turn.
            if piece.iter().filter_map(|t| side[*t]).all(|n| side[first].is_some_and(|f| geom::dot(n.0, f.0) > TURNS)) {
                continue;
            }
            let area: f64 = piece.iter().filter_map(|t| side[*t]).map(|n| n.1).sum();
            let mut points: Vec<u32> = piece.iter().flat_map(|t| mesh.triangles[*t]).collect();
            points.sort_unstable();
            points.dedup();
            let flat: Vec<[f64; 2]> = points.iter().map(|p| mesh.vertices[*p as usize]).map(|p| [geom::dot(p, x), geom::dot(p, y)]).collect();
            // A flat side fits a circle far larger than the part.
            let Some(c) = centre(&flat, 0.5 * size) else { continue };
            let mut at = [0.0; 3];
            (at[(k + 1) % 3], at[(k + 2) % 3]) = (c[0], c[1]);
            match found.iter_mut().find(|f| f.0 == k && geom::norm(geom::sub(f.1, at)) < 1e-3) {
                Some(f) => {
                    // The mean by area: a short arc says less than a whole turn.
                    f.1 = geom::add(geom::scale(f.1, f.2 / (f.2 + area)), geom::scale(at, area / (f.2 + area)));
                    f.2 += area;
                }
                None => found.push((k, at, area)),
            }
        }
    }
    // The first of equals, whichever way round the triangles come.
    found.sort_by(|a, b| b.2.total_cmp(&a.2));
    let &(k, mut at, area) = found.first()?;
    let other = found.iter().filter(|f| f.0 != k && f.2 >= CROSSING * area).find(|f| (f.1[3 - k - f.0] - at[3 - k - f.0]).abs() < 1e-2);
    if let Some(f) = other {
        at[k] = f.1[k];
    }
    (area + other.map_or(0.0, |f| f.2) >= share * total).then_some(MainAxis { k, at, crossed: other.is_some() })
}

/// The three square directions with the most area square to them, each named by the world's axis it
/// is nearest to; `None` where the world's own are as good.
fn own_axes(mesh: &Mesh) -> Option<[V3; 3]> {
    let found = directions(mesh);
    let area = |d: V3| found.iter().filter(|(n, _)| geom::dot(*n, d).abs() > 1.0 - 1e-9).map(|f| f.1).sum::<f64>();
    let of = |a: &[V3; 3]| a.iter().map(|d| area(*d)).sum::<f64>();
    let own: Vec<(V3, f64)> = (0..mesh.triangles.len()).filter_map(|t| mesh.normal_area(t)).collect();
    let sides = |a: V3| own.iter().filter(|(n, _)| geom::dot(*n, a).abs() < 0.999).map(|f| f.1).sum::<f64>();
    let mut best: Option<([V3; 3], f64)> = None;
    for (i, &(a, own)) in found.iter().enumerate() {
        // The second direction: square to the first, with the most area with the third that it makes.
        let mut any = false;
        let exact = AXES.iter().any(|w| geom::dot(a, *w).abs() > 1.0 - 1e-12);
        for &(b, _) in found[i + 1..].iter().filter(|(b, _)| geom::dot(a, *b).abs() <= SQUARE) {
            let Some(c) = geom::unit(geom::cross(a, b)) else { continue };
            let three = [a, geom::cross(c, a), c];
            let pair = three[1..].iter().map(|d| found.iter().filter(|(n, _)| geom::dot(*n, *d).abs() > 1.0 - SQUARE * SQUARE).map(|f| f.1).sum::<f64>()).sum::<f64>();
            if exact && pair < PAIR * sides(a) || pair < SIDES * found.iter().filter(|(n, _)| geom::dot(*n, a).abs() < SQUARE).map(|f| f.1).sum::<f64>() {
                continue;
            }
            let total = own + pair;
            any = true;
            if best.as_ref().is_none_or(|b| total > b.1 * (1.0 + 1e-6)) {
                best = Some((three, total));
            }
        }
        // One direction only: the others as near to the world's as they can be.
        if !any && best.as_ref().is_none_or(|b| own > b.1 * (1.0 + 1e-6)) {
            let side = AXES.into_iter().min_by(|p, q| geom::dot(*p, a).abs().total_cmp(&geom::dot(*q, a).abs()))?;
            let c = geom::unit(geom::cross(a, side))?;
            best = Some(([a, geom::cross(c, a), c], own));
        }
    }
    let (three, total) = best?;
    if of(&AXES) >= WORLD * total {
        return None;
    }
    // A part that stands flat between two ends square to a world axis is drawn along that, though its
    // leaning walls are larger (decision 441-p2.1).
    if AXES.iter().any(|w| three.iter().all(|a| geom::dot(*a, *w).abs() < 1.0 - 1e-9) && flat_ends(mesh, *w)) {
        return None;
    }
    if mirrored(&found, &three) {
        return None;
    }
    let three = between(&found, three);
    // Each the way round that turns the part least.
    let mut out = (f64::NEG_INFINITY, AXES);
    for p in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
        for signs in 0..8 {
            let axes = [0, 1, 2].map(|k| geom::scale(three[p[k]], if signs >> k & 1 == 0 { 1.0 } else { -1.0 }));
            let near = (0..3).map(|k| axes[k][k]).sum::<f64>();
            if geom::dot(geom::cross(axes[0], axes[1]), axes[2]) > 0.0 && near > out.0 + 1e-9 {
                out = (near, axes);
            }
        }
    }
    Some(out.1)
}

/// Whether the walls that `three` stands on are one of two that lean the same way to either side of
/// a world axis, as a tapered arm's do: the part is then drawn about that axis (decision 443-p5.1).
fn mirrored(found: &[(V3, f64)], three: &[V3; 3]) -> bool {
    let area = |d: V3| found.iter().filter(|(n, _)| geom::dot(*n, d).abs() > 1.0 - 1e-9).map(|f| f.1).sum::<f64>();
    let Some(up) = AXES.iter().position(|w| three.iter().any(|a| geom::dot(*a, *w).abs() > 1.0 - 1e-9)) else { return false };
    // Of the two others, the one with the larger walls.
    let Some(wall) = three.iter().filter(|a| a[up].abs() < SQUARE).max_by(|a, b| area(**a).total_cmp(&area(**b))) else { return false };
    let mut other = *wall;
    other[(up + 1) % 3] *= -1.0;
    // A square on its corner is its own mirror image: its two walls are square to each other.
    if three.iter().any(|a| geom::dot(*a, other).abs() > 1.0 - 1e-6) {
        return false;
    }
    let (own, across) = (area(*wall), found.iter().filter(|(n, _)| geom::dot(*n, other).abs() > 1.0 - 1e-8).map(|f| f.1).sum::<f64>());
    (own - across).abs() <= ALIKE * own
}

/// `three`, turned to lie midway between the wall they stand on and one as large that leans the
/// other way, as a tapered arm's two walls do, where nothing is square to that wall: a part drawn
/// about its middle and then turned (decision 556-p7.4).
fn between(found: &[(V3, f64)], three: [V3; 3]) -> [V3; 3] {
    let area = |d: V3| found.iter().filter(|(n, _)| geom::dot(*n, d).abs() > 1.0 - 1e-8).map(|f| f.1).sum::<f64>();
    for (up, wall, side) in [(0, 1, 2), (0, 2, 1), (1, 0, 2), (1, 2, 0), (2, 0, 1), (2, 1, 0)].map(|(i, j, k)| (three[i], three[j], three[k])) {
        let own = area(wall);
        if own <= 0.0 || area(up) <= 0.0 || area(side) > ALIKE * own {
            continue;
        }
        let other = found.iter().map(|f| f.0).find(|n| {
            let lean = geom::dot(*n, wall).abs();
            geom::dot(*n, up).abs() < SQUARE && lean > TAPER && lean < 1.0 - 1e-6 && (own - area(*n)).abs() <= ALIKE * own
        });
        let Some(other) = other else { continue };
        let other = geom::scale(other, geom::dot(other, wall).signum());
        if let Some(middle) = geom::unit(geom::add(wall, other)) {
            return [up, middle, geom::cross(up, middle)];
        }
    }
    three
}

/// Whether the part ends in a flat face at both ends along `d`.
fn flat_ends(mesh: &Mesh, d: V3) -> bool {
    const LEAST: f64 = 1e-3;
    let (lo, hi) = mesh.vertices.iter().map(|p| geom::dot(*p, d)).fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), v| (l.min(v), h.max(v)));
    let mut at = [0.0; 2];
    for t in 0..mesh.triangles.len() {
        if let (Some((n, area)), Some(c)) = (mesh.normal_area(t), mesh.corners(t))
            && geom::dot(n, d).abs() > 1.0 - 1e-6
        {
            for (end, level) in at.iter_mut().zip([lo, hi]) {
                if (geom::dot(c[0], d) - level).abs() <= 1e-4 * (hi - lo) {
                    *end += area;
                }
            }
        }
    }
    at.iter().all(|a| *a >= LEAST * mesh.stats().area)
}

/// The normal and area of each flat face. The facets of a round one are left out: a cylinder's lie
/// every way round, and two of them are square to each other by chance.
fn flats(mesh: &Mesh) -> Vec<(V3, f64)> {
    let patches = crate::segment::patches(mesh, FLAT_DEG);
    let mut faces = vec![([0.0; 3], 0.0); patches.count];
    let own: Vec<Option<(V3, f64)>> = (0..mesh.triangles.len()).map(|t| mesh.normal_area(t)).collect();
    for (p, (n, area)) in patches.of.iter().zip(&own).filter_map(|(p, n)| Some((*p as usize, (*n)?))) {
        faces[p] = (geom::add(faces[p].0, geom::scale(n, area)), faces[p].1 + area);
    }
    let mut facet = vec![false; patches.count];
    for (t, others) in mesh.neighbours().iter().enumerate() {
        for u in others.iter().flatten().map(|u| *u as usize) {
            let (p, q) = (patches.of[t] as usize, patches.of[u] as usize);
            let (Some(a), Some(b)) = (own[t], own[u]) else { continue };
            // As large as this one and nearly level with it: both are pieces of one round face.
            if p != q && geom::dot(a.0, b.0) > FACET_DEG.to_radians().cos() && faces[q].1 >= 0.5 * faces[p].1 {
                facet[p] = true;
            }
        }
    }
    faces.into_iter().zip(facet).filter(|(_, facet)| !facet).filter_map(|((n, a), _)| Some((geom::unit(n)?, a))).collect()
}

/// The directions with the most area square to them, either way, the largest first.
fn directions(mesh: &Mesh) -> Vec<(V3, f64)> {
    let mut near: HashMap<[i32; 3], (V3, f64)> = HashMap::new();
    for (n, area) in flats(mesh) {
        // One of the two ways along the line.
        let up = n.iter().rev().find(|v| v.abs() > 1e-3).is_some_and(|v| *v > 0.0);
        let n = if up { n } else { geom::scale(n, -1.0) };
        let e = near.entry(n.map(|v| (v * 1e3).round() as i32)).or_insert(([0.0; 3], 0.0));
        *e = (geom::add(e.0, geom::scale(n, area)), e.1 + area);
    }
    let mut all: Vec<(V3, f64)> = near.into_values().filter_map(|(n, a)| Some((geom::unit(n)?, a))).collect();
    all.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0[0].total_cmp(&b.0[0])).then_with(|| a.0[1].total_cmp(&b.0[1])));
    // A direction on the border of two cells is in both.
    let mut out: Vec<(V3, f64)> = Vec::new();
    for (n, a) in all {
        match out.iter().position(|(m, _)| geom::dot(*m, n).abs() > 1.0 - 1e-8).map(|i| &mut out[i]) {
            Some(m) => {
                let sum = geom::add(geom::scale(m.0, m.1), geom::scale(n, if geom::dot(m.0, n) < 0.0 { -a } else { a }));
                *m = (geom::unit(sum).unwrap_or(m.0), m.1 + a);
            }
            None => out.push((n, a)),
        }
        if out.len() == DIRECTIONS {
            break;
        }
    }
    out.sort_by(|a, b| b.1.total_cmp(&a.1));
    out
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A turn of `deg` about Z and then of 20 degrees about X, and a move.
    pub fn askew(deg: f64) -> Frame {
        let ((s, c), (t, d)) = (deg.to_radians().sin_cos(), 20f64.to_radians().sin_cos());
        let tip = |p: V3| [p[0], d * p[1] - t * p[2], t * p[1] + d * p[2]];
        Frame { origin: [31.7, -12.3, 5.1], axes: [tip([c, s, 0.0]), tip([-s, c, 0.0]), tip([0.0, 0.0, 1.0])] }
    }

    /// A stepped block from the origin.
    pub fn step() -> Mesh {
        crate::mesh::tests::cells([&[0.0, 30.0, 50.0], &[0.0, 24.0], &[0.0, 8.0, 14.0]], &|c| c != [1, 0, 1], &|p| p)
    }

    /// As an STL has it: in 32-bit numbers.
    pub fn placed(mesh: &Mesh, frame: &Frame) -> Mesh {
        mesh.moved(mesh.vertices.iter().map(|p| frame.point(*p).map(|v| f64::from(v as f32))).collect())
    }

    #[test]
    fn a_part_square_to_the_axes_keeps_the_worlds_frame() {
        assert_eq!(Frame::of(&step()), None);
        let moved = Frame { origin: [13.37, -7.91, 3.33], axes: AXES };
        // Put down where no designer would: its directions are the world's, its origin is its own, the
        // middle of its footprint.
        let there = placed(&step(), &moved);
        let frame = Frame::of(&there).expect("off the origin");
        assert!(frame.axes == AXES && geom::norm(geom::sub(frame.origin, [38.37, 4.09, 3.33])) < 1e-4, "{frame:?}");
        // On a round number in X, that direction keeps the world's zero. Off in one direction only, all
        // of them do.
        let at = |origin: V3| Frame::of(&placed(&step(), &Frame { origin, axes: AXES }));
        let level = at([12.5, -7.91, 3.33]).expect("off in two directions");
        assert!(geom::norm(geom::sub(level.origin, [0.0, 4.09, 3.33])) < 1e-4, "{level:?}");
        assert_eq!(at([12.5, -7.91, 0.0]), None);
    }

    #[test]
    fn a_part_that_lies_askew_is_read_square() {
        for deg in [0.0, 30.0, -40.0] {
            let there = placed(&step(), &askew(deg));
            let frame = Frame::of(&there).expect("a frame of its own");
            let read = frame.read(&there);
            let s = read.stats();
            let size = [0, 1, 2].map(|k| s.bbox_max[k] - s.bbox_min[k]);
            assert!((0..3).all(|k| (size[k] - [50.0, 24.0, 14.0][k]).abs() < 1e-4), "{deg}: {size:?}");
            // The middle of its footprint, on its lowest face.
            assert!((s.bbox_min[0] + 25.0).abs() < 1e-4 && (s.bbox_min[1] + 12.0).abs() < 1e-4 && s.bbox_min[2].abs() < 1e-4, "{:?}", s.bbox_min);
            // And back where it was.
            assert!(read.vertices.iter().zip(&there.vertices).all(|(a, b)| geom::norm(geom::sub(frame.point(*a), *b)) < 1e-9));
        }
    }

    #[test]
    fn a_round_part_has_its_axis_through_the_origin() {
        let ring = |r: f64, z: f64| (0..48).map(move |k| { let (s, c) = (f64::from(k) * std::f64::consts::TAU / 48.0).sin_cos(); [r * c, r * s, z] });
        let vertices: Vec<V3> = ring(10.0, 0.0).chain(ring(10.0, 30.0)).chain([[0.0; 3], [0.0, 0.0, 30.0]]).collect();
        let triangles = (0..48u32).flat_map(|a| { let b = (a + 1) % 48; [[a, b, b + 48], [a, b + 48, a + 48], [b, a, 96], [a + 48, b + 48, 97]] }).collect();
        let rod = Mesh::default().moved(vertices).with(triangles);
        assert!(rod.stats().closed());
        assert_eq!(Frame::of(&rod), None);
        let frame = Frame::of(&placed(&rod, &Frame { origin: [13.37, -7.91, 3.33], axes: AXES })).expect("its axis is off the origin");
        assert!(frame.axes == AXES && geom::norm(geom::sub(frame.origin, [13.37, -7.91, 3.33])) < 1e-4, "{frame:?}");
        let frame = Frame::of(&placed(&rod, &askew(30.0))).expect("askew");
        assert!(geom::dot(frame.axes[2], askew(30.0).axes[2]) > 1.0 - 1e-12 && geom::norm(geom::sub(frame.origin, askew(30.0).origin)) < 1e-4, "{frame:?}");
    }

    #[test]
    fn the_axis_of_a_neck_with_a_slot_is_the_origin() {
        // A cylinder's points, and those of a slot's walls on the chords between them.
        let on = |k: f64| { let (s, c) = (k * std::f64::consts::TAU / 48.0).sin_cos(); [3.0 + 10.0 * c, 4.0 + 10.0 * s] };
        let mut points: Vec<[f64; 2]> = (0..48).map(|k| on(f64::from(k))).collect();
        let half = |a: [f64; 2], b: [f64; 2]| [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])];
        points.extend([5.0, 9.0].map(|k| half(on(k), on(k + 1.0))));
        let c = centre(&points, 100.0).expect("a circle");
        assert!((c[0] - 3.0).abs() < 1e-9 && (c[1] - 4.0).abs() < 1e-9, "{c:?}");
        // A flat side with the STL's digits is no circle.
        let flat: Vec<[f64; 2]> = (0..20).map(|k| [f64::from(k), if k % 2 == 0 { 1e-6 } else { 0.0 }]).collect();
        assert_eq!(centre(&flat, 100.0), None);
    }

    #[test]
    fn a_place_a_designer_chose_stays_the_origin() {
        let ring = |r: f64, z: f64| (0..48).map(move |k| { let (s, c) = (f64::from(k) * std::f64::consts::TAU / 48.0).sin_cos(); [r * c, r * s, z] });
        let vertices: Vec<V3> = ring(10.0, 0.0).chain(ring(10.0, 30.0)).chain([[0.0; 3], [0.0, 0.0, 30.0]]).collect();
        let triangles = (0..48u32).flat_map(|a| { let b = (a + 1) % 48; [[a, b, b + 48], [a, b + 48, a + 48], [b, a, 96], [a + 48, b + 48, 97]] }).collect();
        let rod = Mesh::default().moved(vertices).with(triangles);
        let at = |x: f64, y: f64| Frame::of(&placed(&rod, &Frame { origin: [x, y, 0.0], axes: AXES }));
        assert_eq!(at(40.0, 12.5), None);
        // 4 m away is where an exporter put it.
        assert!(at(13.37, 12.5).is_some() && at(4000.0, 2500.0).is_some());
    }

    #[test]
    fn a_flat_wall_of_many_points_is_no_cylinder() {
        // Its points are over two places only, and a circle goes through those.
        let rows: Vec<(f64, f64, f64)> = (0..12).map(|k| (30.0, 20.0, 5.0 * f64::from(k))).collect();
        assert!(main_axis(&crate::recognise::loft::tests::stacked(&rows), &AXES, 0.0).is_none());
    }

    #[test]
    fn a_tapered_arm_is_drawn_about_its_middle() {
        // Its two long walls lean 1.4 degrees to either side of X, and nothing is square to X.
        let arm = |to: &dyn Fn([f64; 2]) -> [f64; 2]| {
            let ring: Vec<[f64; 2]> = [[-2.0, 0.0], [0.0, -9.0], [80.0, -7.0], [82.0, 0.0], [80.0, 7.0], [0.0, 9.0]].into_iter().map(to).collect();
            let at = |i: usize, z: f64| [ring[i % 6][0], ring[i % 6][1], z];
            let mut soup = crate::stl::Soup::default();
            for i in 0..6 {
                soup.triangles.extend([[at(i, 0.0), at(i + 1, 0.0), at(i + 1, 80.0)], [at(i, 0.0), at(i + 1, 80.0), at(i, 80.0)]]);
                if (1..5).contains(&i) {
                    soup.triangles.extend([[at(0, 0.0), at(i + 1, 0.0), at(i, 0.0)], [at(0, 80.0), at(i, 80.0), at(i + 1, 80.0)]]);
                }
            }
            own_axes(&Mesh::weld(&soup, 1e-9))
        };
        assert_eq!(arm(&|p| p), None);
        // Lying askew it is still turned straight.
        let (s, c) = 25f64.to_radians().sin_cos();
        let axes = arm(&|p| [c * p[0] - s * p[1], s * p[0] + c * p[1]]).unwrap();
        assert!(geom::dot(axes[0], [c, s, 0.0]) > 1.0 - 1e-9, "{axes:?}");
    }

    #[test]
    fn a_part_with_flat_ends_and_leaning_walls_keeps_the_worlds_axes() {
        // Two walls lean the same way, and are larger than the ends.
        let ring = |x: f64, z: f64| [[x - 5.0, -30.0, z], [x + 5.0, -30.0, z], [x + 5.0, 30.0, z], [x - 5.0, 30.0, z]];
        let (low, high) = (ring(0.0, 0.0), ring(40.0, 60.0));
        let mut soup = crate::stl::Soup::default();
        soup.triangles.extend([[low[0], low[2], low[1]], [low[0], low[3], low[2]], [high[0], high[1], high[2]], [high[0], high[2], high[3]]]);
        for i in 0..4 {
            let j = (i + 1) % 4;
            soup.triangles.extend([[low[i], low[j], high[j]], [low[i], high[j], high[i]]]);
        }
        assert_eq!(own_axes(&Mesh::weld(&soup, 1e-9)), None);
    }
}
