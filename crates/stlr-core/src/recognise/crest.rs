//! A wall's fully rounded top that rises in an arc to a flat above it (decision 9-p16b.1).
//!
//! The wall's top is half a cylinder, and it bends up over an arc until it meets a post's top. The
//! arc is part of a torus. A designer turns the wall's own section, its round top included, part of
//! a turn about the arc's centre: one partial revolve that joins the wall to the post.

use crate::geom::{self, V3};
use crate::profile::{self, Loop, Seg};
use crate::program::Plane;
use crate::surface::Surface;

use super::revolve::RevolveShape;
use super::{Candidate, HoleShape, Kind, Part, Shape};

/// How much of the turned section has to lie in the part, by a grid of points over it.
const MOST: f64 = 0.95;

/// A rounded top's arc.
struct Rise {
    /// The arc's centre, on the wall's middle, and the axis it turns about.
    centre: V3,
    axis: V3,
    /// From the centre to where the wall's level top ends, and the way that top runs in to the post.
    down: V3,
    along: V3,
    /// The radius the wall's flat sides end at, and half the wall's thickness.
    major: f64,
    minor: f64,
    /// How far it turns, radians, and the end of its highest line.
    turn: f64,
    end: V3,
}

/// The rises of the part: each with its torus and the level round top it goes on from.
fn rises(part: &Part) -> Vec<(u32, u32, Rise)> {
    let tol = part.tol.max(1e-3);
    let world = |d: V3| (0..3).find(|&k| d[k].abs() > 1.0 - 1e-6).map_or(d, |k| {
        let mut w = [0.0; 3];
        w[k] = d[k].signum();
        w
    });
    let faces = 0..part.model.faces.len() as u32;
    let mut out = Vec::new();
    for f in faces.clone().filter(|&f| part.sharp.blend_of.get(f as usize).is_some_and(Option::is_none)) {
        let Some(Surface::Torus { centre, axis, major, minor }) = part.surface(f) else { continue };
        let (axis, major, minor) = (world(*axis), profile::snap(*major, tol), profile::snap(*minor, tol));
        if minor < 4.0 * tol || major <= minor + tol {
            continue;
        }
        let rise = faces.clone().filter(|&g| part.sharp.kept(g)).find_map(|g| {
            // The level top: as round as the torus, square to its axis, and touching its ring.
            let Some(Surface::Cylinder { origin, axis: t, radius }) = part.surface(g) else { return None };
            if (radius - minor).abs() > tol || geom::dot(*t, axis).abs() > super::WALL_SIN {
                return None;
            }
            let t = world(*t);
            let to_line = geom::sub(*origin, *centre);
            let across = geom::sub(to_line, geom::scale(t, geom::dot(to_line, t)));
            let down = world(geom::unit(across)?);
            if (geom::norm(across) - major).abs() > tol || geom::dot(down, axis).abs() > super::WALL_SIN {
                return None;
            }
            // The torus lies to one side of where the two meet.
            let turned = |p: &V3, along: V3| {
                let w = geom::sub(*p, *centre);
                geom::dot(w, along).atan2(geom::dot(w, down))
            };
            let (lo, hi) = part.verts[f as usize].iter().map(|p| turned(p, t)).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), x| (a.min(x), b.max(x)));
            let slack = 2.0 * tol / major;
            let (along, seen) = if lo >= -slack && hi > slack {
                (t, hi)
            } else if hi <= slack && lo < -slack {
                (geom::scale(t, -1.0), -lo)
            } else {
                return None;
            };
            let middle = geom::sub(geom::add(*centre, across), geom::scale(down, major));
            // The flat it rises to, facing up, right past the end of its highest line.
            let crest = major - minor;
            let (turn, end) = faces
                .clone()
                .filter(|&c| part.sharp.kept(c) && part.cap_side(c, down).is_some() && geom::dot(part.outward[c as usize], down) < 0.0)
                .filter_map(|c| {
                    let level = geom::dot(middle, down) - part.level(c, down);
                    let cos = -level / crest;
                    if !(1e-6..1.0 - 1e-6).contains(&cos) {
                        return None;
                    }
                    let turn = cos.acos();
                    let end = geom::add(middle, geom::add(geom::scale(down, crest * cos), geom::scale(along, crest * turn.sin())));
                    let near = part.verts[c as usize].iter().any(|p| geom::norm(geom::sub(*p, end)) <= 2.0 * minor);
                    (near && turn > seen - slack && (turn - seen) * crest <= minor).then_some((turn, end))
                })
                .min_by(|a, b| a.0.total_cmp(&b.0))?;
            Some((g, Rise { centre: middle, axis, down, along, major, minor, turn, end }))
        });
        if let Some((g, r)) = rise {
            out.push((f, g, r));
        }
    }
    out
}

impl Rise {
    /// The point of the turned section at `turn`, `r` from the axis and `off` from the wall's middle.
    fn at(&self, turn: f64, r: f64, off: f64) -> V3 {
        let out = geom::add(geom::scale(self.down, turn.cos()), geom::scale(self.along, turn.sin()));
        geom::add(self.centre, geom::add(geom::scale(out, r), geom::scale(self.axis, off)))
    }

    /// Whether the part is solid where the section sweeps, out to the radius `foot`, and open above.
    /// A hole through it is drilled after.
    fn solid(&self, part: &Part, foot: f64, holes: &[HoleShape]) -> bool {
        let inset = 2.0 * part.tol;
        let (mut held, mut all) = (0, 0);
        for i in 0..=8 {
            let turn = self.turn * f64::from(i) / 8.0;
            for j in -2..=2 {
                let off = f64::from(j) / 2.0 * (self.minor - inset);
                let top = self.major - (self.minor * self.minor - off * off).max(0.0).sqrt() + inset;
                for k in 0..=6 {
                    all += 1;
                    let p = self.at(turn, top + (foot - inset - top) * f64::from(k) / 6.0, off);
                    held += usize::from(part.mesh.contains(p) || holes.iter().any(|h| drilled(h, p)));
                }
            }
        }
        let above = self.at(0.5 * self.turn, self.major - self.minor - inset, 0.0);
        let beside = [-1.0, 1.0].map(|s| self.at(0.1 * self.turn, self.major + inset, s * (self.minor + inset)));
        held as f64 >= MOST * f64::from(all) && !part.mesh.contains(above) && !beside.iter().any(|q| part.mesh.contains(*q))
    }
}

/// Whether `p` lies in the hole `h`.
fn drilled(h: &HoleShape, p: V3) -> bool {
    let w = geom::sub(p, h.at);
    let deep = geom::dot(w, h.into);
    let out = geom::norm(geom::sub(w, geom::scale(h.into, deep)));
    let bore = h.counterbore.filter(|b| deep <= b.1).map_or(0.0, |b| b.0);
    let sink = h.countersink.map_or(0.0, |(d, angle)| d - 2.0 * deep * (0.5 * angle).to_radians().tan());
    deep >= 0.0 && h.depth.is_none_or(|d| deep <= d) && 2.0 * out <= h.diameter.max(bore).max(sink)
}

/// Whether `c` is a rise ([`crests`]): the only turned branch that is part of a turn.
pub fn is_crest(c: &Candidate) -> bool {
    matches!(&c.shape, Shape::Revolve(r) if r.branch && r.angle.is_some())
}

/// The rises, each as the wall's section turned part of a turn.
pub fn crests(part: &Part, all: &mut [Candidate]) -> Vec<Candidate> {
    let holes: Vec<HoleShape> = all.iter().filter_map(|c| if let Shape::Hole(h) = &c.shape { Some(h.clone()) } else { None }).collect();
    let mut out = Vec::new();
    for (f, level_top, rise) in rises(part) {
        // A post drawn with its slope has the rise already, and cuts that round it (decision 9-p22.13).
        if all.iter().any(|c| super::slope_round::rounded(c).any(|g| g == f)) {
            continue;
        }
        // Under the arc, down to the level the wall's sides end at and in to the post: that corner is
        // the farthest from the axis. A little further where the part has room, so that it overlaps.
        let corner = rise.major.hypot((rise.major - rise.minor) * rise.turn.sin());
        let Some(foot) = [rise.minor, 0.25 * rise.minor, 0.0].iter().map(|more| ((corner + more) * 100.0 - 1e-6).ceil() / 100.0).find(|r| rise.solid(part, *r, &holes)) else { continue };
        let (r, t) = (rise.major, rise.minor);
        let p = [[r, -t], [foot, -t], [foot, t], [r, t]];
        let line = |i: usize, j: usize| Seg::Line { a: p[i], b: p[j] };
        let section = Loop { segs: vec![line(0, 1), line(1, 2), line(2, 3), Seg::Arc { c: [r, 0.0], r: t, a: p[3], b: p[0], ccw: true }] };
        let mid = geom::sub(rise.at(0.5 * rise.turn, 1.0, 0.0), rise.centre);
        posts_to(part, all, &rise);
        out.push(Candidate {
            kind: Kind::Revolve,
            shape: Shape::Revolve(RevolveShape {
                plane: Plane::Frame { origin: rise.centre, x_dir: mid, y_dir: rise.axis },
                x: mid,
                y: rise.axis,
                loops: vec![section],
                origin: rise.centre,
                dir: rise.axis,
                up: true,
                angle: Some(profile::snap(rise.turn.to_degrees(), 0.01)),
                adds: true,
                radial: mid,
                branch: true,
                opening: None,
            }),
            faces: vec![f],
            walls: Vec::new(),
            needs: vec![level_top],
            short: Vec::new(),
            confidence: 0.9,
        });
    }
    out
}

/// A post a rise runs into, along the wall, has no face left at that end: it is taken off by the
/// rise, or by the rounds beside it. It ends where the rise's highest line does, not at the edge of
/// the rounds.
fn posts_to(part: &Part, all: &mut [Candidate], rise: &Rise) {
    for c in all.iter_mut() {
        let Shape::Prism(p) = &mut c.shape else { continue };
        let along = geom::dot(p.frame.normal, rise.along);
        let Some(to) = p.to.filter(|_| p.adds && along.abs() >= super::CAP_COS && p.taper == 0.0 && p.draft.is_none()) else { continue };
        let end = p.frame.level(rise.end);
        // The end on the rise's side.
        let sketched = (p.sketch - to) * along < 0.0;
        let now = if sketched { p.sketch } else { to };
        let gone = (now - end).abs();
        let below = p.frame.to2(geom::add(rise.end, geom::scale(rise.down, rise.minor)));
        if gone <= part.same_level() || gone > rise.minor || !p.outer.contains(below) {
            continue;
        }
        if sketched {
            p.sketch = end;
            p.face_point = None;
        } else {
            p.to = Some(end);
        }
        for w in &mut c.walls {
            for l in [&mut w.lo, &mut w.hi] {
                if (*l - now).abs() <= part.same_level() {
                    *l = end;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Mesh;
    use crate::stl::Soup;

    /// A wall 4 thick along y, its top a full round at 23, rising over 60 degrees of an arc of radius
    /// 20 to a post's flat top at 33 that ends at y = 7. `square`: its top is flat instead.
    fn rising_wall(square: bool) -> Mesh {
        const ROUND: usize = 16;
        const STEPS: usize = 8;
        let depth = 20.0 * 60f64.to_radians().sin();
        let (post, centre) = (7.0, [7.0 + depth, 43.0]);
        // The section's points from one side to the other: across, and up from where the sides end.
        let section: Vec<[f64; 2]> = (0..=ROUND)
            .map(|k| {
                let a = std::f64::consts::PI * k as f64 / ROUND as f64;
                let up = if square { if k == 0 || k == ROUND { 0.0 } else { 2.0 } } else { 2.0 * a.sin() };
                [-2.0 * a.cos(), up]
            })
            .collect();
        // Each point's place at step `s` from the post's face to the level top, then its far end.
        let at = |k: usize, s: usize| -> V3 {
            let [x, up] = section[k];
            if s > STEPS {
                return [x, 50.0, 21.0 + up];
            }
            let r = 22.0 - up;
            let turn = (depth / r).asin() * (1.0 - s as f64 / STEPS as f64);
            [x, centre[0] - r * turn.sin(), centre[1] - r * turn.cos()]
        };
        let mut soup = Soup::default();
        let mut face = |ps: &[V3]| (1..ps.len() - 1).for_each(|i| soup.triangles.push([ps[0], ps[i], ps[i + 1]]));
        let low = |p: V3| [p[0], p[1], 0.0];
        for s in 0..=STEPS {
            for k in 0..ROUND {
                face(&[at(k, s), at(k + 1, s), at(k + 1, s + 1), at(k, s + 1)]);
            }
            let (a, b) = (at(0, s), at(0, s + 1));
            face(&[low(a), a, b, low(b)]);
            let (a, b) = (at(ROUND, s), at(ROUND, s + 1));
            face(&[a, low(a), low(b), b]);
            face(&[low(at(0, s)), low(at(0, s + 1)), low(at(ROUND, s + 1)), low(at(ROUND, s))]);
        }
        // The far end, and the post: its face over the wall, sides, top, back and bottom.
        let far: Vec<V3> = [low(at(0, STEPS + 1))].into_iter().chain((0..=ROUND).map(|k| at(k, STEPS + 1))).chain([low(at(ROUND, STEPS + 1))]).collect();
        face(&far);
        let top = |x: f64, y: f64| [x, y, 33.0];
        let half = ROUND / 2;
        let left: Vec<V3> = [top(-2.0, post)].into_iter().chain((0..=half).rev().map(|k| at(k, 0))).collect();
        let right: Vec<V3> = [top(2.0, post)].into_iter().chain((half..=ROUND).rev().map(|k| at(k, 0))).collect();
        face(&left);
        face(&right);
        let (a, b) = (at(0, 0), at(ROUND, 0));
        let ground = |x: f64| [x, 0.0, 0.0];
        face(&[ground(-2.0), top(-2.0, 0.0), top(-2.0, post), a, low(a)]);
        face(&[ground(2.0), low(b), b, top(2.0, post), top(2.0, 0.0)]);
        face(&[ground(-2.0), ground(2.0), top(2.0, 0.0), top(-2.0, 0.0)]);
        face(&[ground(-2.0), low(a), low(b), ground(2.0)]);
        face(&[top(-2.0, 0.0), at(half, 0), top(-2.0, post)]);
        face(&[top(-2.0, 0.0), top(2.0, 0.0), at(half, 0)]);
        face(&[top(2.0, 0.0), top(2.0, post), at(half, 0)]);
        Mesh::weld(&soup, 1e-9)
    }

    fn found(mesh: &Mesh) -> (Vec<Candidate>, crate::assemble::Tree) {
        assert!(mesh.stats().closed(), "{:?}", mesh.stats());
        let (tree, _, all) = crate::assemble::tree_and_candidates(mesh, 0.05, u64::MAX, "Part");
        (all, tree)
    }

    fn turned(all: &[Candidate]) -> Vec<&RevolveShape> {
        all.iter().filter_map(|c| if let Shape::Revolve(r) = &c.shape { (r.branch && r.angle.is_some()).then_some(r) } else { None }).collect()
    }

    #[test]
    fn a_round_top_that_rises_to_a_post_is_the_walls_section_turned() {
        let mesh = rising_wall(false);
        let (mut all, tree) = found(&mesh);
        // The post is read with its slope and the cuts that round it, so the rise is not added too.
        assert!(turned(&all).is_empty() && all.iter().any(|c| super::super::slope_round::rounded(c).next().is_some()));
        // Without those cuts it is.
        all.retain(|c| super::super::slope_round::rounded(c).next().is_none());
        let model = crate::faces::faces_within(&mesh, u64::MAX);
        let blends = crate::blends::blends(&mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let rises = crests(&Part::new(&mesh, &model, &sharp, &blends, 0.05), &mut all);
        let rises = turned(&rises);
        let [r] = rises[..] else { panic!("{} rises", rises.len()) };
        assert!((r.angle.unwrap_or(0.0) - 60.0).abs() < 0.05, "{:?}", r.angle);
        assert!(geom::norm(geom::sub(r.origin, [0.0, 7.0 + 300f64.sqrt(), 43.0])) < 0.01, "{:?}", r.origin);
        let (off, _) = crate::evaluate::score(&tree.program, &mesh, 0.05).expect("a score");
        assert!(off.surface_share < 0.01 && off.volume_share < 0.01, "{off:?} {:?}", tree.kinds);
    }

    #[test]
    fn a_square_top_that_rises_is_no_turned_section() {
        assert!(turned(&found(&rising_wall(true)).0).is_empty());
    }
}
