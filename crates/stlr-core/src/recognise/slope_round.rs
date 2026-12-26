//! The rounds along a slope that a wall with a full round for its top climbs to a post (decision
//! 9-p22.13). The post is drawn from its side with the slope in its outline, so the slope is square
//! at both edges. Each edge's corner is turned off: the corner of the wall's section, cut about the
//! slope's axis as far as the wall stays as thin as its round.

use crate::geom::{self, V3};
use crate::profile::{self, Loop, Seg};
use crate::program::Plane;
use crate::surface::Surface;

use super::extrude::past;
use super::revolve::RevolveShape;
use super::{Candidate, Kind, Part, Shape, WallSpan};

/// The step in which a corner's turn is looked for, degrees.
const STEP: f64 = 0.1;

/// The slope whose edges are rounded: an arc about `axis` through `centre`, from `down` towards `along`.
pub struct Edge {
    /// On the slope's axis, in the middle of the wall.
    pub centre: V3,
    pub axis: V3,
    pub down: V3,
    pub along: V3,
    /// The crest's radius, and the round's.
    pub crest: f64,
    pub round: f64,
    /// How far the slope turns, degrees.
    pub turn: f64,
    /// The post's top: the post comes before the cuts.
    pub cap: u32,
}

impl Edge {
    fn at(&self, turn: f64, r: f64, off: f64) -> V3 {
        let t = turn.to_radians();
        let out = geom::add(geom::scale(self.down, t.cos()), geom::scale(self.along, t.sin()));
        geom::add(self.centre, geom::add(geom::scale(out, r), geom::scale(self.axis, off)))
    }

    /// Whether nothing of the part lies in the corner on the side `side` at `turn`.
    fn open(&self, part: &Part, side: f64, turn: f64, gap: f64) -> bool {
        let sides = self.crest + self.round;
        let clear = self.round + part.tol;
        (0..=6).all(|i| {
            let off = (self.round + gap) * f64::from(i) / 6.0;
            (0..=6).all(|k| {
                let r = sides - part.tol - (self.round + gap - part.tol) * f64::from(k) / 6.0;
                (sides - r).hypot(off) <= clear || !part.mesh.contains(self.at(turn, r, side * off))
            })
        })
    }

    /// The turn at which the wall's side `side` bends off along a round wall, degrees: from there on
    /// the slope's edge is a fillet (decision 9-p22.17). `f` is the torus that runs up the slope.
    fn bend(&self, part: &Part, f: u32, side: f64) -> Option<f64> {
        let rims = part.blends.blends.iter().filter(|b| b.supports[1] == f);
        rims.filter_map(|b| {
            let Some(Surface::Cylinder { origin, .. }) = part.surface(b.supports[0]) else { return None };
            let mid = b.sharp_edge.get(b.sharp_edge.len() / 2)?;
            let along = geom::dot(geom::sub(*origin, self.centre), self.along) / self.crest;
            (geom::dot(geom::sub(*mid, self.centre), self.axis) * side > 0.0 && (0.0..1.0).contains(&along)).then(|| along.asin().to_degrees())
        })
        .min_by(f64::total_cmp)
    }

    /// How far the corner on the side `side` is open, degrees.
    fn reach(&self, part: &Part, f: u32, side: f64, gap: f64) -> f64 {
        let end = self.bend(part, f, side).unwrap_or(f64::INFINITY).min(self.clear());
        let steps = (end / STEP).floor() as u32;
        let open = (0..=steps).map(|k| f64::from(k) * STEP).take_while(|&t| self.open(part, side, t, gap)).count();
        if open as u32 > steps { end } else { STEP * (open.max(1) - 1) as f64 }
    }

    /// The turn at which the whole corner is out over the post's top, degrees: it lies further from
    /// the axis than the crest does, so it leaves the post later (decision 9-p22.15).
    fn clear(&self) -> f64 {
        let over = self.crest * self.turn.to_radians().cos() / (self.crest + self.round);
        if over <= 0.0 { self.turn } else { over.acos().to_degrees() + STEP }
    }

    /// The corner on the side `side`: from the crest round to the wall's side, and out past both.
    fn corner(&self, side: f64, gap: f64) -> Loop {
        let (r, t) = (self.crest + self.round, self.round);
        let q = [[r, side * t], [r, side * (t + gap)], [self.crest - gap, side * (t + gap)], [self.crest - gap, 0.0], [self.crest, 0.0]];
        let mut segs = vec![Seg::Arc { c: [r, 0.0], r: t, a: q[4], b: q[0], ccw: side < 0.0 }];
        segs.extend(q.windows(2).map(|w| Seg::Line { a: w[0], b: w[1] }));
        let outer = Loop { segs };
        if outer.signed_area() < 0.0 { outer.reversed() } else { outer }
    }
}

/// The cuts that round the edges of the slope which the torus `f` runs up: one for both edges where
/// they turn as far, one for each where the wall widens to the post on one side first.
pub fn rounds(part: &Part, f: u32, edge: &Edge) -> Vec<Candidate> {
    let gap = past(part);
    let least = (edge.round / (edge.crest + edge.round)).to_degrees();
    let sides: Vec<(f64, f64)> = [-1.0, 1.0].map(|side| (side, edge.reach(part, f, side, gap))).into_iter().filter(|s| s.1 >= least).collect();
    let cut = |turn: f64, sides: &[f64]| {
        let mid = geom::sub(edge.at(0.5 * turn, 1.0, 0.0), edge.centre);
        let middle = geom::dot(edge.centre, edge.axis);
        Candidate {
            kind: Kind::Step,
            shape: Shape::Revolve(RevolveShape {
                plane: Plane::Frame { origin: edge.centre, x_dir: mid, y_dir: edge.axis },
                x: mid,
                y: edge.axis,
                loops: sides.iter().map(|&s| edge.corner(s, gap)).collect(),
                origin: edge.centre,
                dir: edge.axis,
                up: true,
                angle: Some(profile::snap(turn, 0.01)),
                adds: false,
                radial: mid,
                branch: false,
                opening: None,
            }),
            faces: Vec::new(),
            walls: sides.iter().map(|&s| WallSpan { face: f, dir: edge.axis, lo: middle + (s * edge.round).min(0.0), hi: middle + (s * edge.round).max(0.0) }).collect(),
            needs: vec![edge.cap],
            short: Vec::new(),
            confidence: 0.9,
        }
    };
    match sides[..] {
        [(a, s), (b, t)] if (s - t).abs() <= STEP => vec![cut(s.min(t), &[a, b])],
        _ => sides.iter().map(|&(side, turn)| cut(turn, &[side])).collect(),
    }
}

/// The faces whose edges the cut `c` rounds, if it is one of [`rounds`]: no other step is turned.
pub fn rounded(c: &Candidate) -> impl Iterator<Item = u32> + '_ {
    let turned = c.kind == Kind::Step && matches!(&c.shape, Shape::Revolve(r) if !r.adds && r.angle.is_some());
    c.walls.iter().filter(move |_| turned).map(|w| w.face)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Mesh;

    #[test]
    fn an_edge_is_rounded_as_far_as_the_wall_is_thin() {
        // The wall widens on one side at x 46: 6 from the axis, and its sides are 17 from it.
        let mesh = Mesh::weld(&crate::mesh::tests::box_soup([46.0, 2.0, 0.0], [70.0, 6.0, 18.0]), 1e-9);
        let model = crate::faces::faces_within(&mesh, u64::MAX);
        let blends = crate::blends::blends(&mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        let part = Part::new(&mesh, &model, &sharp, &blends, 0.05);
        let edge = Edge { centre: [40.0, 0.0, 25.0], axis: [0.0, 1.0, 0.0], down: [0.0, 0.0, -1.0], along: [1.0, 0.0, 0.0], crest: 15.0, round: 2.0, turn: 62.18, cap: 0 };
        let found: Vec<(f64, bool)> = rounds(&part, 0, &edge)
            .iter()
            .map(|c| {
                let Shape::Revolve(r) = &c.shape else { panic!("a turned cut") };
                (r.angle.unwrap(), r.loops[0].contains([15.1, 1.9]))
            })
            .collect();
        assert_eq!(found.len(), 2);
        // The other side runs on past the slope's own end, till the corner is out over the top.
        let over = (15.0 * 62.18_f64.to_radians().cos() / 17.0).acos().to_degrees();
        assert!((found[0].0 - over - STEP).abs() <= 0.01 && !found[0].1 && found[1].1 && (found[1].0 - (6.0_f64 / 16.95).asin().to_degrees()).abs() < 0.2, "{found:?}");
    }
}
