//! Knurls (T6 part 12, decision 9-p12.1): the rough grip rolled into a turned part's outside, read
//! from the mesh by how it repeats round the axis.
//!
//! A knurl is a texture, not a shape a designer sketches: hundreds of facets that no feature
//! explains, and that hide the round outside they are cut into. So it is pressed to a plain
//! cylinder before the faces are read, as a thread is. Where the grooves are V's of one lead that
//! meet in sharp teeth (decision 9-p20.13), that is the cylinder they are cut into, and the knurl
//! follows as one feature. Any other is pressed to its root diameter, where the solid holds nothing
//! the STL lacks, and reported as a gap.

use crate::deviation;
use crate::fit::circle_fit;
use crate::geom::{self, V3};
use crate::mesh::Mesh;
use crate::profile;
use crate::program::Hand;

/// A knurl found in a mesh.
#[derive(Debug, Clone, PartialEq)]
pub struct Knurl {
    /// A point on the axis, and the axis's unit direction.
    pub origin: V3,
    pub dir: V3,
    /// How many teeth go round it.
    pub teeth: usize,
    /// The diameters its teeth stand on and reach (mm).
    pub root: f64,
    pub crest: f64,
    /// Its area (mm²), and the box round it.
    pub area: f64,
    pub min: V3,
    pub max: V3,
    /// How its grooves run, where they are read.
    pub grooves: Option<Grooves>,
    /// Its vertices.
    vertices: Vec<u32>,
}

/// A knurl's grooves.
#[derive(Debug, Clone, PartialEq)]
pub struct Grooves {
    /// Its two ends: the first where `dir` starts, the second where it ends, seen the other way.
    pub ends: [End; 2],
    /// From one end to the other.
    pub length: f64,
    /// How far along the axis a groove goes in one turn (mm).
    pub lead: f64,
    pub hand: Hand,
}

/// Where a knurl's grooves start at one of its ends.
#[derive(Debug, Clone, PartialEq)]
pub struct End {
    /// The point of the axis at that end, and the way from there to the bottom of one groove.
    pub from: V3,
    pub at: V3,
    /// Of crossed grooves, the same for one that winds to the left, where the two don't meet.
    pub left: Option<V3>,
}

/// Fewest and most teeth. Fewer are lobes or a gear's teeth, which a designer draws and patterns.
const TEETH: std::ops::RangeInclusive<usize> = 24..=150;
/// The deepest teeth, as a share of the crest's radius.
const DEEPEST: f64 = 0.1;
/// Points tried on the surface for each turn and slide.
const SAMPLES: usize = 200;
/// The share of them on the surface where it repeats, and at most where it does not.
const REPEATS: f64 = 0.95;
const DIFFERS: f64 = 0.8;
/// The share of a knurl's points its grooves must hold.
const GROOVED: f64 = 0.995;
/// Candidate directions tried, as for threads.
const DIRECTIONS: usize = 8;

/// The knurl round the outside of `mesh`, if it has one.
pub fn knurl(mesh: &Mesh, tol: f64) -> Option<Knurl> {
    crate::prism::candidates(mesh, DIRECTIONS).into_iter().find_map(|d| about(mesh, d, tol))
}

/// The knurl whose axis runs along `d`.
fn about(mesh: &Mesh, d: V3, tol: f64) -> Option<Knurl> {
    let d = geom::unit(d)?;
    let (x, y) = geom::frame(d);
    // The axis: the centre of the circle the outermost vertices fill a ring about.
    let flat: Vec<[f64; 2]> = mesh.vertices.iter().map(|p| [geom::dot(*p, x), geom::dot(*p, y)]).collect();
    let (lo, hi) = flat.iter().fold(([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]), |(l, h), q| ([l[0].min(q[0]), l[1].min(q[1])], [h[0].max(q[0]), h[1].max(q[1])]));
    let middle = [0.5 * (lo[0] + hi[0]), 0.5 * (lo[1] + hi[1])];
    let reach = |c: [f64; 2]| flat.iter().map(|q| (q[0] - c[0]).hypot(q[1] - c[1])).fold(0.0, f64::max);
    let far = reach(middle);
    let ring: Vec<[f64; 2]> = flat.iter().filter(|q| (q[0] - middle[0]).hypot(q[1] - middle[1]) > (1.0 - DEEPEST) * far).copied().collect();
    let centre = circle_fit(&ring)?.0.map(|v| profile::snap(v, (0.2 * tol).min(0.01)));
    let crest = reach(centre);
    let origin = geom::add(geom::scale(x, centre[0]), geom::scale(y, centre[1]));
    // (height, distance from the axis) and the direction out from it.
    let polar = |p: V3| {
        let w = geom::sub(p, origin);
        let z = geom::dot(w, d);
        let out = geom::sub(w, geom::scale(d, z));
        (z, geom::norm(out), out)
    };

    // Its teeth: the outward facing triangles near the crest, as the connected piece that reaches it.
    let outside: Vec<u32> = (0..mesh.triangles.len())
        .filter(|&t| {
            let (Some((n, _)), Some(c)) = (mesh.normal_area(t), mesh.corners(t)) else { return false };
            let (_, _, out) = polar(geom::scale(geom::add(geom::add(c[0], c[1]), c[2]), 1.0 / 3.0));
            geom::unit(out).is_some_and(|u| geom::dot(n, u) > 0.2) && c.iter().all(|p| polar(*p).1 >= (1.0 - DEEPEST) * crest)
        })
        .map(|t| t as u32)
        .collect();
    let radius = |v: &u32| mesh.vertices.get(*v as usize).map_or(0.0, |p| polar(*p).1);
    let (triangles, vertices) = crate::thread::pieces(mesh, &outside).into_iter().find(|(_, vs)| vs.iter().any(|v| radius(v) >= crest - tol))?;
    let points: Vec<V3> = vertices.iter().filter_map(|&v| mesh.vertices.get(v as usize)).copied().collect();
    let root = points.iter().map(|p| polar(*p).1).fold(f64::INFINITY, f64::min);
    let depth = crest - root;
    if points.len() < 4 * TEETH.start() || depth < 2.0 * tol || depth > DEEPEST * crest {
        return None;
    }
    // Teeth from end to end: a plain rim or a chamfer beyond them would be pressed too.
    let (from, to) = points.iter().map(|p| polar(*p).0).fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), z| (l.min(z), h.max(z)));
    let rough = |end: f64| {
        let (l, h) = points.iter().map(|p| polar(*p)).filter(|q| (q.0 - end).abs() <= 0.1 * tol).fold((f64::INFINITY, 0f64), |(l, h), q| (l.min(q.1), h.max(q.1)));
        h - l >= 0.25 * depth
    };
    if !rough(from) || !rough(to) {
        return None;
    }

    // It repeats by a whole tooth round the axis, not by half of one, and not along the axis: a
    // surface that slides along it is a spline or a gear, which is an extrude.
    let surface = deviation::Tree::new(triangles.iter().filter_map(|&t| mesh.corners(t as usize)).collect());
    let step = points.len().div_ceil(SAMPLES);
    let tried: Vec<V3> = points.iter().step_by(step).copied().collect();
    // The share of points on the surface, and how far off it they are on average.
    let fit = |moved: &[V3]| {
        let off: Vec<f64> = moved.iter().filter_map(|p| surface.nearest(*p)).map(|n| n.0).collect();
        let n = off.len().max(1) as f64;
        (off.iter().filter(|o| **o <= tol).count() as f64 / n, off.iter().sum::<f64>() / n)
    };
    let turned = |teeth: f64| {
        let (sin, cos) = (std::f64::consts::TAU / teeth).sin_cos();
        let about = |p: &V3| {
            let (z, _, out) = polar(*p);
            geom::add(geom::add(origin, geom::scale(d, z)), geom::add(geom::scale(out, cos), geom::scale(geom::cross(d, out), sin)))
        };
        fit(&tried.iter().map(about).collect::<Vec<_>>())
    };
    let slides = |k: usize| {
        let by = (to - from) * k as f64 / 7.0;
        let moved: Vec<V3> = tried.iter().filter(|p| polar(**p).0 + by <= to).map(|p| geom::add(*p, geom::scale(d, by))).collect();
        fit(&moved).0 >= DIFFERS
    };
    if (1..=3).all(slides) {
        return None;
    }
    // The count that fits best, or the most of its multiples that fits as well: a tooth more or
    // fewer moves the surface so little that it can pass within the tolerance.
    let fits: Vec<(usize, (f64, f64))> = TEETH.map(|n| (n, turned(n as f64))).collect();
    let &(best, (_, least)) = fits.iter().min_by(|a, b| a.1.1.total_cmp(&b.1.1))?;
    let &(teeth, _) = fits.iter().rev().find(|(n, f)| n % best == 0 && f.0 >= REPEATS && f.1 <= 2.0 * least + 0.02 * tol)?;
    if turned(2.0 * teeth as f64).0 >= DIFFERS {
        return None;
    }
    let area = triangles.iter().filter_map(|&t| mesh.normal_area(t as usize)).map(|n| n.1).sum();
    let (min, max) = geom::bounds(points.iter().copied())?;
    // On the surface: its corners, and the middles of its triangles.
    let middles = triangles.iter().filter_map(|&t| mesh.corners(t as usize)).map(|c| geom::scale(geom::add(geom::add(c[0], c[1]), c[2]), 1.0 / 3.0));
    let on: Vec<Polar> = points.iter().copied().chain(middles).map(|p| { let (up, out, w) = polar(p); Polar { turn: geom::dot(w, y).atan2(geom::dot(w, x)), up, out } }).collect();
    let grooves = grooves(&on, teeth, root, crest, to - from, tol).map(|(hand, lead, right, left)| {
        let (rate, tooth) = (std::f64::consts::TAU / lead, std::f64::consts::TAU / teeth as f64);
        let end = |up: f64| {
            // The groove of each hand nearest to an angle, on it where it is as good as there.
            let near = |turn: f64, to: f64| {
                let off = (turn - to + 0.5 * tooth).rem_euclid(tooth) - 0.5 * tooth;
                if off.abs() * crest <= 0.1 * tol { to } else { to + off }
            };
            let (r, l) = (right + rate * up, left - rate * up);
            let first = near(if hand == Hand::Left { l } else { r }, 0.0);
            let other = near(l, first);
            let way = |turn: f64| geom::add(geom::scale(x, turn.cos()), geom::scale(y, turn.sin()));
            End { from: geom::add(origin, geom::scale(d, up)), at: way(first), left: (hand == Hand::Both && other != first).then(|| way(other)) }
        };
        Grooves { ends: [end(from), end(to)], length: to - from, lead, hand }
    });
    Some(Knurl { origin, dir: d, teeth, root: 2.0 * root, crest: 2.0 * crest, area, min, max, grooves, vertices })
}

/// A point by its angle round the axis, its height along it and its distance from it.
#[derive(Debug, Clone, Copy)]
struct Polar {
    turn: f64,
    up: f64,
    out: f64,
}

/// The steepest groove: how far round it goes for each mm along the axis, at the crest (60°).
const STEEPEST: f64 = 1.732;
/// Points compared for each lead tried.
const COMPARED: usize = 400;

/// How the V grooves of the knurl that `on` lies on run, `teeth` of each hand between the radii
/// `root` and `crest` over the length `long`: their hand, their lead, and the angles at which a right
/// and a left one have their bottoms at height 0. `None` where straight-sided V's that meet in sharp
/// teeth are not the surface.
fn grooves(on: &[Polar], teeth: usize, root: f64, crest: f64, long: f64, tol: f64) -> Option<(Hand, f64, f64, f64)> {
    let tau = std::f64::consts::TAU;
    let n = teeth as f64;
    let bottoms: Vec<Polar> = on.iter().filter(|p| p.out <= root + 0.1 * (crest - root)).copied().collect();
    // A groove's side, from its bottom to the tooth's edge half a tooth round.
    let (edge, half) = ([crest * (0.5 * tau / n).cos() - root, crest * (0.5 * tau / n).sin()], 0.5 * tau / n);
    let side = |turn: f64| {
        let u = (turn + half).rem_euclid(2.0 * half) - half;
        root * edge[1] / (u.abs().cos() * edge[1] - u.abs().sin() * edge[0])
    };
    // Where the grooves that turn by `rate` for each mm have their bottoms at height 0: the angle
    // most of the bottoms agree on, then the mean of those near it.
    let phase = |rate: f64| -> f64 {
        let mean = |about: Option<f64>| {
            let (s, c) = bottoms.iter().map(|p| n * (p.turn - rate * p.up)).filter(|a| about.is_none_or(|b| (a - b).cos() > 0.9)).fold((0.0, 0.0), |(s, c), a| (s + a.sin(), c + a.cos()));
            s.atan2(c)
        };
        mean(Some(mean(Some(mean(None))))) / n
    };
    let hands = |rate: f64| [(Hand::Both, phase(rate), phase(-rate)), (Hand::Right, phase(rate), 0.0), (Hand::Left, 0.0, phase(-rate))];
    let surface = |p: &Polar, rate: f64, (hand, right, left): (Hand, f64, f64)| {
        let (r, l) = (side(p.turn - rate * p.up - right), side(p.turn + rate * p.up - left));
        match hand {
            Hand::Both => r.min(l),
            Hand::Right => r,
            Hand::Left => l,
        }
    };
    let some: Vec<Polar> = on.iter().step_by(on.len().div_ceil(COMPARED).max(1)).copied().collect();
    let off = |rate: f64, h: (Hand, f64, f64)| some.iter().map(|p| (surface(p, rate, h) - p.out).abs()).sum::<f64>() / some.len().max(1) as f64;
    let best = |rates: &mut dyn Iterator<Item = f64>| rates.flat_map(|r| hands(r).map(|h| (off(r, h), r, h))).min_by(|a, b| a.0.total_cmp(&b.0));
    // Every rate, in steps that turn a groove by a small part of a tooth from end to end; then finer.
    let step = 0.05 * tau / (n * long);
    let (_, mut rate, _) = best(&mut (1..=(STEEPEST / crest / step).ceil() as usize).map(|k| k as f64 * step))?;
    let (_, finer, found) = best(&mut (-10..=10).map(|k| rate + 0.1 * step * f64::from(k)).filter(|r| *r > 0.0))?;
    rate = finer;
    // Then by the bottoms themselves: how those of each hand drift along the axis.
    let drift = |rate: f64, phase: f64| {
        let near: Vec<(f64, f64)> = bottoms.iter().map(|p| (p.up, (n * (p.turn - rate * p.up - phase)).sin_cos())).filter(|q| q.1.0.abs() < 0.4 && q.1.1 > 0.0).map(|q| (q.0, q.1.0)).collect();
        let k = near.len().max(1) as f64;
        let (u, a) = near.iter().fold((0.0, 0.0), |(u, a), q| (u + q.0 / k, a + q.1 / k));
        let (ua, uu) = near.iter().fold((0.0, 0.0), |(x, y), q| (x + (q.0 - u) * (q.1 - a), y + (q.0 - u) * (q.0 - u)));
        if uu > 1e-9 { ua / uu / n } else { 0.0 }
    };
    for _ in 0..5 {
        rate += match found.0 {
            Hand::Right => drift(rate, phase(rate)),
            Hand::Left => -drift(-rate, phase(-rate)),
            Hand::Both => 0.5 * (drift(rate, phase(rate)) - drift(-rate, phase(-rate))),
        };
    }
    if !(rate > 0.0 && rate <= 1.1 * STEEPEST / crest) {
        return None;
    }
    // The lead as it is typed, where that moves no groove by more than a little at the ends.
    let lead = tau / rate;
    let lead = profile::typed(profile::snap(lead, 0.2 * tol * lead / (crest * rate * long)), tol);
    let rate = tau / lead;
    let (_, _, found) = best(&mut std::iter::once(rate))?;
    if (on.iter().filter(|p| (surface(p, rate, found) - p.out).abs() <= tol).count() as f64) < GROOVED * on.len() as f64 {
        return None;
    }
    let (hand, right, left) = found;
    Some((hand, lead, right, left))
}

impl Knurl {
    /// What it is, for the reply.
    pub fn describe(&self) -> String {
        format!("a knurl of {} teeth round the outside, from {:.2} mm to {:.2} mm across: the solid is plain there, at the smaller diameter", self.teeth, self.root, self.crest)
    }

    /// The triangles of `mesh` with a corner on the knurl.
    pub fn touching(&self, mesh: &Mesh) -> Vec<usize> {
        let mut ours = vec![false; mesh.vertices.len()];
        self.vertices.iter().for_each(|&v| if let Some(o) = ours.get_mut(v as usize) { *o = true });
        let on = |t: &[u32; 3]| t.iter().any(|&v| ours.get(v as usize) == Some(&true));
        mesh.triangles.iter().enumerate().filter(|(_, t)| on(t)).map(|x| x.0).collect()
    }

    /// The diameter of the plain cylinder in its place: the one its grooves are cut into, else the
    /// one its teeth stand on.
    pub fn plain(&self) -> f64 {
        if self.grooves.is_some() { self.crest } else { self.root }
    }

    /// `mesh` with the knurl's surface moved straight in or out to its plain cylinder.
    pub fn pressed(&self, mesh: &Mesh) -> Mesh {
        let mut vertices = mesh.vertices.clone();
        for &v in &self.vertices {
            let Some(p) = vertices.get_mut(v as usize) else { continue };
            let foot = geom::add(self.origin, geom::scale(self.dir, geom::dot(geom::sub(*p, self.origin), self.dir)));
            let out = geom::sub(*p, foot);
            *p = geom::add(foot, geom::scale(out, 0.5 * self.plain() / geom::norm(out).max(1e-9)));
        }
        mesh.moved(vertices)
    }

    /// A point of the knurl on `mesh`, the STL's or the pressed one: a corner halfway along it.
    pub fn at(&self, mesh: &Mesh) -> Option<V3> {
        let along = |p: &V3| geom::dot(*p, self.dir);
        let half = along(&geom::scale(geom::add(self.min, self.max), 0.5));
        self.vertices.iter().filter_map(|&v| mesh.vertices.get(v as usize)).copied().min_by(|a, b| (along(a) - half).abs().total_cmp(&(along(b) - half).abs()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stl::Soup;

    /// A ring 10 mm high with a 14 mm bore, its outside `r` of the turn (0 to 1) and height (0 to 1).
    fn ring(r: &dyn Fn(f64, f64) -> f64) -> Mesh {
        ring_in(8, 20, r)
    }

    /// [`ring`] in 30 times `per` facets round and `rows` up.
    fn ring_in(per: usize, rows: usize, r: &dyn Fn(f64, f64) -> f64) -> Mesh {
        let m = 30 * per;
        let at = |i: usize, z: f64, r: f64| -> V3 {
            let t = std::f64::consts::TAU * (i % m) as f64 / m as f64;
            [r * t.cos(), r * t.sin(), z]
        };
        let outer = |i: usize, j: usize| at(i, 10.0 * j as f64 / rows as f64, r((i % m) as f64 / m as f64, j as f64 / rows as f64));
        let mut soup = Soup::default();
        let mut quad = |a: V3, b: V3, c: V3, d: V3| soup.triangles.extend([[a, b, c], [a, c, d]]);
        for i in 0..m {
            for j in 0..rows {
                quad(outer(i, j), outer(i + 1, j), outer(i + 1, j + 1), outer(i, j + 1));
            }
            quad(at(i + 1, 0.0, 7.0), at(i, 0.0, 7.0), at(i, 10.0, 7.0), at(i + 1, 10.0, 7.0));
            quad(at(i, 0.0, 7.0), at(i + 1, 0.0, 7.0), outer(i + 1, 0), outer(i, 0));
            quad(outer(i, rows), outer(i + 1, rows), at(i + 1, 10.0, 7.0), at(i, 10.0, 7.0));
        }
        Mesh::weld(&soup, 1e-9)
    }

    /// A triangle wave: 0 to 1 and back over each whole number.
    fn wave(x: f64) -> f64 {
        1.0 - (2.0 * x.rem_euclid(1.0) - 1.0).abs()
    }

    /// Crossed grooves both ways round, 30 to the turn: a diamond knurl from 18.6 to 20 mm.
    fn diamond(turn: f64, up: f64) -> f64 {
        9.3 + 0.7 * wave(30.0 * turn + 2.5 * up).min(wave(30.0 * turn - 2.5 * up))
    }

    #[test]
    fn a_diamond_knurl_is_one_feature_on_the_round_outside_it_is_cut_into() {
        let mesh = ring_in(24, 60, &diamond);
        let k = knurl(&mesh, 0.05).expect("a knurl");
        let g = k.grooves.as_ref().expect("its grooves");
        // 30 grooves each way, 2.5 of them passed in 10 mm: a turn in 120 mm. They cross at the end.
        assert_eq!((k.teeth, g.hand, g.lead), (30, Hand::Both, 120.0), "{g:?}");
        // Each way they start over the x axis, and at the top halfway round from there: a tooth's side.
        let [low, high] = &g.ends;
        assert!(geom::norm(low.from) < 1e-3 && (g.length - 10.0).abs() < 1e-3 && (high.from[2] - 10.0).abs() < 1e-3, "{g:?}");
        assert_eq!((low.left, high.left), (None, None), "{g:?}");
        let (tree, off, _) = crate::assemble::search::search_tree(&mesh, 0.05, u64::MAX, crate::assemble::search::WORK, "Ring");
        assert_eq!(tree.kinds.iter().map(|k| k.1).collect::<Vec<_>>(), ["extrude", "hole", "knurl"], "{:?}", tree.program.features);
        assert!(off < 0.005 && tree.gaps.is_empty() && tree.explained > 0.99, "{off} {:?}", tree.gaps);
        let crate::program::Op::Knurl(n) = &tree.program.features[2].op else { panic!() };
        // It follows the outside's own diameter and height.
        assert_eq!([&n.diameter, &n.length], [&"base_diameter".into(), &"base_height".into()], "{n:?}");
        assert_eq!(tree.program.check(), Ok(()));
    }

    #[test]
    fn a_knurl_on_a_part_with_a_step_follows_its_own_round() {
        // tools/make_knurled_knob.py: a head 30 by 12 with 36 grooves each way, on a hub 18 by 8.
        let soup = crate::stl::parse(include_bytes!("../../../stl-rebuild/tests/stl/knurled-knob.stl")).expect("an STL");
        let mesh = Mesh::weld(&soup, 1e-9);
        let (tree, off, _) = crate::assemble::search::search_tree(&mesh, 0.05, u64::MAX, crate::assemble::search::WORK, "Knob");
        assert!(off < 0.005 && tree.gaps.is_empty(), "{off} {:?} {:?}", tree.program.features, tree.gaps);
        let Some(crate::program::Op::Knurl(n)) = tree.program.features.last().map(|f| &f.op) else { panic!("{:?}", tree.program.features) };
        let named = |s: &crate::program::Size, value: f64| matches!(s, crate::program::Size::Expr(e) if tree.program.parameters.iter().any(|p| p.name == *e && (p.value - value).abs() < 0.02));
        // The head is turned in one profile with its hub: the knurl has a length of its own.
        assert!(named(&n.diameter, 30.0) && n.length == 12.0.into() && named(&n.depth, 0.8), "{n:?} {:?}", tree.program.parameters);
        // What SolidCraft should have made is known in the hub, the core and outside, not among the teeth.
        let point = |p: V3| crate::sample::Point { p, inside: true, band: crate::sample::Band::Volume, weight: 1.0 };
        let known = crate::evaluate::expected(&tree.program, &[[8.0, 0.0, 6.0], [12.0, 0.0, 14.0], [14.6, 0.0, 14.0], [16.0, 0.0, 14.0]].map(point), 0.05).expect("a tester");
        use crate::evaluate::Tri::{In, Out, Unknown};
        assert_eq!(known.iter().map(|k| k.0).collect::<Vec<_>>(), [In, In, Unknown, Out]);
        assert_eq!(tree.program.check(), Ok(()));
    }

    #[test]
    fn a_knurls_hand_and_lead_are_read() {
        let one = |by: f64| move |t: f64, up: f64| 9.3 + 0.7 * wave(30.0 * t + by * up + 0.3);
        for (by, hand) in [(-2.0, Hand::Right), (2.0, Hand::Left)] {
            let k = knurl(&ring_in(24, 60, &one(by)), 0.05).expect("a knurl");
            let g = k.grooves.as_ref().expect("its grooves");
            assert_eq!((g.hand, g.lead), (hand, 150.0), "{g:?}");
            // A groove's bottom is where it says, at the end.
            for (end, up) in g.ends.iter().zip([0.0, 1.0]) {
                let turn = end.at[1].atan2(end.at[0]) / std::f64::consts::TAU;
                assert!((one(by)(turn.rem_euclid(1.0), up) - 9.3).abs() < 0.03, "{turn} {g:?}");
            }
        }
        // Crossed grooves that don't meet at the end start each at an angle of its own.
        let off = |t: f64, up: f64| 9.3 + 0.7 * wave(30.0 * t + 2.5 * up + 4.0 / 24.0).min(wave(30.0 * t - 2.5 * up));
        let g = knurl(&ring_in(24, 60, &off), 0.05).and_then(|k| k.grooves).expect("its grooves");
        assert_eq!(g.lead, 120.0, "{g:?}");
        let turn = |v: V3| 30.0 * v[1].atan2(v[0]) / std::f64::consts::TAU;
        let (right, left) = (turn(g.ends[0].at), turn(g.ends[0].left.expect("two angles")));
        let whole = |v: f64| (v - v.round()).abs() < 0.02;
        assert!(whole(right) && whole(left + 4.0 / 24.0), "{right} {left} {g:?}");
    }

    #[test]
    fn crossed_grooves_that_dont_meet_at_the_foot_are_read() {
        // tools/make_knurled_knob.py: a head 30 by 12 with 36 grooves each way, on a hub 18 by 8.
        let soup = crate::stl::parse(include_bytes!("../../../stl-rebuild/tests/stl/knurled-knob.stl")).expect("an STL");
        let g = knurl(&Mesh::weld(&soup, 1e-9), 0.05).and_then(|k| k.grooves).expect("its grooves");
        assert_eq!((g.hand, g.lead), (Hand::Both, 144.0), "{g:?}");
        assert!(g.ends[0].left.is_some() && g.ends[1].left.is_some(), "{g:?}");
    }

    #[test]
    fn a_knurled_ring_with_round_teeth_is_a_plain_ring_and_a_gap() {
        // Teeth as round as a wave: no straight-sided grooves.
        let round = |x: f64| 0.5 - 0.5 * (std::f64::consts::TAU * x).cos();
        let mesh = ring(&|t, up| 9.3 + 0.7 * round(30.0 * t + 2.5 * up).min(round(30.0 * t - 2.5 * up)));
        let k = knurl(&mesh, 0.05).expect("a knurl");
        assert_eq!(k.grooves, None);
        assert_eq!(k.teeth, 30);
        assert!((k.root - 18.6).abs() < 1e-6 && k.crest > 19.8, "{k:?}");
        // Its teeth, 240 round by 20 up, and the ends' triangles out to them: none of the bore's.
        assert_eq!(k.touching(&mesh).len(), 2 * 240 * 20 + 2 * 2 * 240);
        let (tree, off, _) = crate::assemble::search::search_tree(&mesh, 0.05, u64::MAX, crate::assemble::search::WORK, "Ring");
        assert_eq!(tree.kinds.iter().map(|k| k.1).collect::<Vec<_>>(), ["extrude", "hole"], "{:?}", tree.program.features);
        assert!(off < 0.005, "{off}");
        // Its place is on the model's round outside, halfway up, and not in the ring's empty middle.
        let pressed = k.pressed(&mesh);
        let at = k.at(&pressed).expect("a place");
        let half = geom::scale(geom::add(k.min, k.max), 0.5);
        let out = geom::sub(at, half);
        let up = geom::dot(out, k.dir);
        assert!((geom::norm(geom::sub(out, geom::scale(k.dir, up))) - 0.5 * k.root).abs() < 1e-3 && up.abs() < 0.5, "{at:?}");
        // The knurl is the one gap, in the tree and in its Program.
        assert_eq!(tree.gaps.iter().map(|g| g.kinds.join(" ")).collect::<Vec<_>>(), ["knurl"]);
        assert_eq!(tree.program.leftovers.len(), 1);
        assert!(tree.explained < 0.8, "{}", tree.explained);
    }

    #[test]
    fn straight_teeth_lobes_and_plain_rings_are_no_knurl() {
        // A spline, 12 waves, a polygon's flats and a round outside.
        assert_eq!(knurl(&ring(&|t, _| 9.3 + 0.7 * wave(30.0 * t)), 0.05), None);
        assert_eq!(knurl(&ring(&|t, up| 9.3 + 0.7 * wave(12.0 * t + up)), 0.05), None);
        assert_eq!(knurl(&ring(&|t, _| 9.3 / (std::f64::consts::TAU * (t * 8.0).rem_euclid(1.0) / 8.0 - std::f64::consts::PI / 8.0).cos()), 0.05), None);
        assert_eq!(knurl(&ring(&|_, _| 9.3), 0.05), None);
        // A plain rim beyond the teeth would be pressed with them.
        assert_eq!(knurl(&ring(&|t, up| if up < 0.12 { 9.5 } else { diamond(t, up) }), 0.05), None);
    }
}
