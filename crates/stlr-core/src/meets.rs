//! Whether two cuts share a wall. Drawn a hair apart, they leave a film of material between them,
//! so neither's sketch may move from where the Program puts it (decision 9-p2f.2).

use crate::evaluate::rotate;
use crate::geom::{self, V3};
use crate::program::{Curve, Feature, Op, Operation, Pattern, Plane, Sketch};

/// How far apart two walls drawn as one may be: more than the rounding of their coordinates.
const SAME: f64 = 1e-4;

/// The straight lines of `sketch`'s loops in the world, and its normal. A plane's offset is left
/// out: a wall is compared across the normal only.
fn lines(sketch: &Sketch) -> (Vec<(V3, V3)>, V3) {
    let (o, x, y) = match &sketch.plane {
        Plane::World { world, .. } => {
            let (_, x, y) = world.axes();
            ([0.0; 3], x, y)
        }
        Plane::Frame { origin, x_dir, y_dir } | Plane::Moved { origin, x_dir, y_dir, .. } => (*origin, *x_dir, *y_dir),
    };
    let at = |q: [f64; 2]| geom::add(o, geom::add(geom::scale(x, q[0]), geom::scale(y, q[1])));
    (sketch.loops.iter().flatten().filter_map(|c| if let Curve::Line([a, b]) = c { Some((at(*a), at(*b))) } else { None }).collect(), geom::cross(x, y))
}

/// Whether the extruded cut `features[k]` shares a straight wall with another one, or either with
/// a copy a circular pattern makes of the other.
pub fn another_cut(features: &[Feature], k: usize) -> bool {
    let cut = |f: &Feature| matches!(&f.op, Op::Extrude { operation: Operation::Cut, .. });
    let Some(own) = features.get(k).filter(|f| cut(f)) else { return false };
    features.iter().enumerate().any(|(j, other)| j != k && cut(other) && (beside(features, own, other) || beside(features, other, own)))
}

/// Whether a straight wall of the cut `f` lies along one of the cut `g` or of a copy of `g`.
fn beside(features: &[Feature], f: &Feature, g: &Feature) -> bool {
    let (Op::Extrude { sketch, .. }, Op::Extrude { sketch: cut, .. }) = (&f.op, &g.op) else { return false };
    let (own, n) = lines(sketch);
    let across = |v: V3| geom::sub(v, geom::scale(n, geom::dot(v, n)));
    let shared = |(a, b): (V3, V3)| {
        let along = across(geom::sub(b, a));
        let (Some(d), length) = (geom::unit(along), geom::norm(along)) else { return false };
        own.iter().any(|&(p, q)| {
            // Both ends of the one on the line of the other, and the two overlapping along it.
            let place = |w: V3| {
                let r = across(geom::sub(w, a));
                let t = geom::dot(r, d);
                (t, geom::norm(geom::sub(r, geom::scale(d, t))))
            };
            let ((s, off_s), (t, off_t)) = (place(p), place(q));
            off_s <= SAME && off_t <= SAME && s.max(t).min(length) - s.min(t).max(0.0) > SAME
        })
    };
    let (walls, m) = lines(cut);
    if geom::dot(m, n).abs() < 1.0 - 1e-6 {
        return false;
    }
    // The cut itself, then its copies round an axis along the normal both are drawn square to.
    walls.iter().any(|w| shared(*w))
        || features.iter().any(|p| {
            let Op::Pattern(c) = &p.op else { return false };
            let Pattern::Circular { axis, count, angle: None, .. } = &c.pattern else { return false };
            c.features.contains(&g.id)
                && geom::dot(axis.dir, n).abs() > 1.0 - 1e-6
                && (1..*count).any(|k| {
                    let angle = std::f64::consts::TAU * f64::from(k) / f64::from(*count);
                    let turn = |p: V3| rotate(p, axis.origin, axis.dir, angle);
                    walls.iter().any(|&(a, b)| shared((turn(a), turn(b))))
                })
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program::{Axis, Copies, Extent, WorldPlane};

    fn cut(points: &[[f64; 2]]) -> Feature {
        let loops = vec![(0..points.len()).map(|i| Curve::Line([points[i], points[(i + 1) % points.len()]])).collect()];
        let sketch = Sketch::new(Plane::World { world: WorldPlane::XY, offset: 3.0.into() }, loops);
        Feature { id: "Slot".into(), name: None, after: Vec::new(), op: Op::Extrude { sketch, extent: Extent::default(), operation: Operation::Cut }, explains: None, confidence: 1.0 }
    }

    #[test]
    fn two_cuts_side_by_side_share_a_wall() {
        let slot = cut(&[[10.0, -2.0], [14.0, -2.0], [14.0, 2.0], [10.0, 2.0]]);
        let both = |b: &Feature| [another_cut(&[slot.clone(), b.clone()], 0), another_cut(&[slot.clone(), b.clone()], 1)];
        // Along part of its side; 0.01 apart from it; and only touching its corner.
        assert_eq!(both(&cut(&[[11.0, 2.0], [12.0, 2.0], [12.0, 5.0], [11.0, 5.0]])), [true; 2]);
        assert_eq!(both(&cut(&[[11.0, 2.01], [12.0, 2.01], [12.0, 5.0], [11.0, 5.0]])), [false; 2]);
        assert_eq!(both(&cut(&[[14.0, 2.0], [16.0, 2.0], [16.0, 5.0], [14.0, 5.0]])), [false; 2]);
        // A join leaves no film, and one cut has none to share with.
        let mut boss = cut(&[[11.0, 2.0], [12.0, 2.0], [12.0, 5.0], [11.0, 5.0]]);
        let Op::Extrude { operation, .. } = &mut boss.op else { panic!("an extrude") };
        *operation = Operation::Join;
        assert_eq!(both(&boss), [false; 2]);
        assert!(!another_cut(std::slice::from_ref(&slot), 0));
        // Beside the copy half a turn round the origin, only where a pattern makes it.
        let mut far = cut(&[[-11.0, -2.0], [-12.0, -2.0], [-12.0, -5.0], [-11.0, -5.0]]);
        far.id = "Groove".into();
        let pattern = Copies { features: vec!["Slot".into()], pattern: Pattern::Circular { axis: Axis { origin: [0.0; 3], dir: [0.0, 0.0, 1.0] }, count: 2, angle: None, counted: None } };
        let ring = Feature { id: "Slots".into(), op: Op::Pattern(pattern), ..slot.clone() };
        assert_eq!(both(&far), [false; 2]);
        let all = [slot.clone(), ring, far];
        assert_eq!([0, 1, 2].map(|k| another_cut(&all, k)), [true, false, true]);
    }
}
