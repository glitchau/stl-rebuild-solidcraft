//! Pieces turned about an axis of their own (decision 9-p16h.1): a wall's round top that rises to a
//! post, or the cut that rounds such a rise. The prisms beside them are typed to two decimal
//! places, so their axis and the direction of their sketch are typed too: left as read, they miss
//! the walls they run along by a few micrometres, which is a sliver instead of a shared face.

use crate::geom::{self, V3};
use crate::profile::{self, Loop, Seg};
use crate::program::Plane;
use crate::recognise::revolve::RevolveShape;

/// The step a sketch's direction round the axis is typed in, degrees: half of the finest step of an
/// angle ([`profile::TYPED`]), as the sketch lies in the middle of the turn.
const HALF_STEP: f64 = 0.005;

/// `rv` with its axis and its sketch's direction as a person types them, where it is part of a turn
/// about a line along a world axis, sketched from a point on that line; otherwise as it is.
pub(super) fn typed(rv: &RevolveShape, tol: f64) -> RevolveShape {
    let mut out = rv.clone();
    let (Some(_), Plane::Frame { origin, x_dir, y_dir }) = (rv.angle, &rv.plane) else { return out };
    let Some(k) = (0..3).find(|&k| rv.dir[k].abs() > 1.0 - 1e-9) else { return out };
    let from_axis = geom::norm(geom::sub(*origin, rv.origin)) < 1e-9 && geom::norm(geom::sub(*y_dir, rv.dir)) < 1e-9;
    if !from_axis || geom::norm(geom::sub(*x_dir, rv.x)) > 1e-9 {
        return out;
    }
    let at: V3 = rv.origin.map(|v| profile::typed(v, tol));
    let (i, j) = ((k + 1) % 3, (k + 2) % 3);
    let turn = x_dir[j].atan2(x_dir[i]).to_degrees();
    let round = (turn / HALF_STEP).round() * HALF_STEP;
    let mut x = *x_dir;
    // Far from the axis even such a small turn moves the piece: it then stays.
    if (round - turn).to_radians().abs() * reach(&rv.loops) <= 0.5 * profile::TYPED {
        let t = round.to_radians();
        x = [0.0; 3];
        (x[i], x[j]) = (neat(t.cos()), neat(t.sin()));
    }
    let along = |v: V3| if geom::norm(geom::sub(v, *x_dir)) < 1e-9 { x } else { v };
    (out.origin, out.x, out.radial) = (at, x, along(rv.radial));
    out.plane = Plane::Frame { origin: at, x_dir: x, y_dir: *y_dir };
    out
}

/// `rv` sketched from a point on its axis, where it lies on a world plane whose origin the axis
/// misses: a profile's diameters are measured from the sketch's origin (decision 433-p5.1). The point
/// is level with the world's origin along the axis.
pub(super) fn on_its_axis(mut rv: RevolveShape) -> RevolveShape {
    let at = [geom::dot(rv.origin, rv.x), geom::dot(rv.origin, rv.y)];
    let dir = [geom::dot(rv.dir, rv.x), geom::dot(rv.dir, rv.y)];
    let along = at[0] * dir[0] + at[1] * dir[1];
    let foot = [at[0] - along * dir[0], at[1] - along * dir[1]];
    if !matches!(rv.plane, Plane::World { .. }) || foot[0].hypot(foot[1]) <= 1e-6 {
        return rv;
    }
    let origin = geom::sub(rv.origin, geom::scale(rv.dir, geom::dot(rv.origin, rv.dir))).map(super::round6);
    rv.plane = Plane::Frame { origin, x_dir: rv.x, y_dir: rv.y };
    rv.loops = rv.loops.iter().map(|l| super::shifted(l, [-foot[0], -foot[1]])).collect();
    rv
}

/// How far from the axis the loops reach, at most.
fn reach(loops: &[Loop]) -> f64 {
    let far = |s: &Seg| match s {
        Seg::Line { a, b } => a[0].abs().max(b[0].abs()),
        Seg::Arc { c, r, .. } | Seg::Circle { c, r } => c[0].abs() + r,
    };
    loops.iter().flat_map(|l| &l.segs).map(far).fold(0.0, f64::max)
}

/// A direction's part without the float's noise: 0 is 0, and 30 degrees' sine is a half.
fn neat(v: f64) -> f64 {
    (v * 1e12).round() / 1e12 + 0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turned_part_off_the_origin_is_sketched_from_its_axis() {
        let rect = |x: f64| Loop { segs: vec![Seg::Line { a: [x, 0.0], b: [x + 5.0, 0.0] }, Seg::Line { a: [x + 5.0, 0.0], b: [x + 5.0, 30.0] }, Seg::Line { a: [x + 5.0, 30.0], b: [x, 0.0] }] };
        let mut rv = cut([40.0, 7.0, 10.0], 0.0, 1.0);
        (rv.x, rv.y, rv.dir) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 1.0, 0.0]);
        rv.plane = Plane::World { world: crate::program::WorldPlane::XY, offset: crate::program::Size::Number(10.0) };
        rv.loops = vec![rect(40.0)];
        let on = on_its_axis(rv.clone());
        assert_eq!(on.plane, Plane::Frame { origin: [40.0, 0.0, 10.0], x_dir: rv.x, y_dir: rv.y });
        assert_eq!(on.loops, vec![rect(0.0)]);
        // One about the origin stays as it is.
        (rv.origin, rv.loops) = ([0.0, 7.0, 10.0], vec![rect(0.0)]);
        assert_eq!(on_its_axis(rv.clone()).plane, rv.plane);
    }

    fn cut(origin: V3, turn: f64, far: f64) -> RevolveShape {
        let t = turn.to_radians();
        let (x, y) = ([0.0, t.cos(), t.sin()], [1.0, 0.0, 0.0]);
        let q = [[far - 2.0, 0.0], [far, 0.0], [far, 2.0], [far - 2.0, 2.0]];
        let segs = (0..4).map(|k| Seg::Line { a: q[k], b: q[(k + 1) % 4] }).collect();
        RevolveShape { plane: Plane::Frame { origin, x_dir: x, y_dir: y }, x, y, loops: vec![Loop { segs }], origin, dir: y, up: true, angle: Some(60.0), adds: false, radial: x, branch: false, opening: None }
    }

    #[test]
    fn a_turned_cut_lies_where_the_typed_wall_does() {
        // Read 2.6 µm off the middle of a wall from 182.5 to 186.5, and 0.0002 degrees off 60.
        let c = typed(&cut([184.497409, 110.567549, 42.999788], -60.0002, 22.0), 0.01);
        assert_eq!(c.origin, [184.5, 110.57, 43.0]);
        assert_eq!(c.x, [0.0, 0.5, -0.866025403784]);
        assert!(c.radial == c.x && matches!(&c.plane, Plane::Frame { origin, x_dir, .. } if *origin == c.origin && *x_dir == c.x));
        // An angle of two decimal places has its middle at three.
        let c = typed(&cut([0.0; 3], 26.0251, 22.0), 0.01);
        assert!((c.x[2].atan2(c.x[1]).to_degrees() - 26.025).abs() < 1e-9, "{:?}", c.x);
    }

    #[test]
    fn what_typing_would_move_too_far_stays() {
        let far = cut([1.0, 2.0, 3.0], 30.002, 900.0);
        assert_eq!(typed(&far, 0.01).x, far.x);
        // About a slanted line, and a full turn: as read.
        let mut slanted = cut([1.003, 2.0, 3.0], 30.0, 20.0);
        slanted.dir = [0.8, 0.6, 0.0];
        assert_eq!(typed(&slanted, 0.01).origin, slanted.origin);
        let full = RevolveShape { angle: None, ..cut([1.003, 2.0, 3.0], 30.0, 20.0) };
        assert_eq!(typed(&full, 0.01).origin, full.origin);
    }
}
