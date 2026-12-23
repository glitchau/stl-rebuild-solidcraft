//! The axis finder (DESIGN.md §4.4, T3 part 3): the axes and directions a whole part is built
//! about, gathered from every face.
//!
//! - **Axes** are lines that faces turn about: a cylinder's or cone's axis, a torus's axis. Lines
//!   that coincide within a tolerance are one axis, whatever face kind gave them, so a turned
//!   body's cylinders, cones and corner tori share one axis, and a branch or port standing off it
//!   has its own.
//! - **Directions** are the ways faces face or run: plane normals and the axes' directions.
//!   Parallel ones, either way round, are one direction.
//!
//! Each comes with the faces that gave it and their area, largest first: the recognisers try them
//! in that order. A torus's axis also gives a bend: a ring revolved about it (an elbow), which its
//! `torus_area` tells apart from a turned body's corner rounds.

use crate::faces::FaceModel;
use crate::geom::{self, V3};
use crate::surface::Surface;

/// A line faces turn about.
#[derive(Clone, Debug, PartialEq)]
pub struct Axis {
    /// The point of the line nearest the world origin.
    pub origin: V3,
    /// Unit length, its largest component positive.
    pub dir: V3,
    /// The faces that turn about it.
    pub faces: Vec<u32>,
    /// Their area (mm²), and of it the tori's.
    pub area: f64,
    pub torus_area: f64,
}

/// A way faces face or run.
#[derive(Clone, Debug, PartialEq)]
pub struct Direction {
    /// Unit length, its largest component positive.
    pub dir: V3,
    pub faces: Vec<u32>,
    pub area: f64,
}

/// Directions within this angle are one (radians): the fits leave an axis a few hundredths of a
/// degree off.
const PARALLEL: f64 = 0.5 * std::f64::consts::PI / 180.0;

/// `d` with its largest component positive, and exactly a world axis when within a hair of one.
fn canonical(d: V3) -> Option<V3> {
    let d = geom::unit(d)?;
    let k = (0..3).max_by(|&a, &b| d[a].abs().total_cmp(&d[b].abs())).unwrap_or(0);
    let mut d = if d[k] < 0.0 { geom::scale(d, -1.0) } else { d };
    if d[k] > 1.0 - 1e-6 {
        d = [0.0; 3];
        d[k] = 1.0;
    }
    Some(d)
}

/// The point of the line through `p` along unit `d` nearest the world origin.
fn foot(p: V3, d: V3) -> V3 {
    geom::sub(p, geom::scale(d, geom::dot(p, d)))
}

/// The point nearest the world origin of the line through `p` along `own`, moved onto the direction
/// `d` that `own` was snapped to. The line's own direction finds it first: a wall read as a cone
/// that is nearly a cylinder has its apex a kilometre away, and from there the snapped direction
/// passes the part millimetres off the axis (decision 9-p17.1).
pub(crate) fn foot_near(p: V3, own: V3, d: V3) -> V3 {
    foot(geom::unit(own).map_or(p, |own| foot(p, own)), d)
}

/// The line a turning surface turns about, and whether it is a torus.
fn turning_line(s: &Surface) -> Option<(V3, V3, bool)> {
    match *s {
        Surface::Cylinder { origin, axis, .. } => Some((origin, axis, false)),
        Surface::Cone { apex, axis, .. } => Some((apex, axis, false)),
        Surface::Torus { centre, axis, .. } => Some((centre, axis, true)),
        _ => None,
    }
}

/// The axes of `faces` (each face's index, surface and area), merged where their lines lie within
/// `tol` (mm) of each other and point the same way, largest area first.
pub fn axes_of<'a>(faces: impl IntoIterator<Item = (u32, &'a Surface, f64)>, tol: f64) -> Vec<Axis> {
    let near = tol.max(1e-3);
    let cos = PARALLEL.cos();
    let mut out: Vec<Axis> = Vec::new();
    for (f, s, area) in faces {
        let Some((p, d, torus)) = turning_line(s) else { continue };
        let own = d;
        let Some(d) = canonical(own) else { continue };
        let o = foot_near(p, own, d);
        // The same line: parallel, and this line's foot within `near` of the other line.
        let same = out.iter_mut().find(|a| geom::dot(a.dir, d).abs() >= cos && geom::norm(foot(geom::sub(o, a.origin), a.dir)) <= near);
        match same {
            Some(a) => {
                // The origin and direction stay the larger share's: an area-weighted mean would let
                // a small face fitted a little off move a large one's exact axis.
                if area > a.area {
                    a.origin = o;
                    a.dir = d;
                }
                a.faces.push(f);
                a.area += area;
                if torus {
                    a.torus_area += area;
                }
            }
            None => out.push(Axis { origin: o, dir: d, faces: vec![f], area, torus_area: if torus { area } else { 0.0 } }),
        }
    }
    out.sort_by(|a, b| b.area.total_cmp(&a.area));
    out
}

/// The directions of `faces`: plane normals and turning axes, parallel ones merged, largest area
/// first.
pub fn directions_of<'a>(faces: impl IntoIterator<Item = (u32, &'a Surface, f64)>) -> Vec<Direction> {
    let cos = PARALLEL.cos();
    let mut out: Vec<Direction> = Vec::new();
    for (f, s, area) in faces {
        let d = match *s {
            Surface::Plane { normal, .. } => normal,
            _ => match turning_line(s) {
                Some((_, d, _)) => d,
                None => continue,
            },
        };
        let Some(d) = canonical(d) else { continue };
        match out.iter_mut().find(|x| geom::dot(x.dir, d).abs() >= cos) {
            Some(x) => {
                x.faces.push(f);
                x.area += area;
            }
            None => out.push(Direction { dir: d, faces: vec![f], area }),
        }
    }
    out.sort_by(|a, b| b.area.total_cmp(&a.area));
    out
}

fn surfaces(model: &FaceModel) -> impl Iterator<Item = (u32, &Surface, f64)> {
    model.faces.iter().enumerate().filter_map(|(f, face)| face.surface.as_ref().map(|s| (f as u32, s, face.area)))
}

/// The axes of a part's face model.
pub fn axes(model: &FaceModel, tol: f64) -> Vec<Axis> {
    axes_of(surfaces(model), tol)
}

/// The directions of a part's face model.
pub fn directions(model: &FaceModel) -> Vec<Direction> {
    directions_of(surfaces(model))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cyl(origin: V3, axis: V3, radius: f64) -> Surface {
        Surface::Cylinder { origin, axis, radius }
    }

    #[test]
    fn a_turned_body_and_a_side_port_give_two_axes() {
        // A tube along Y (two cylinders, a cone and a corner torus) and a port along X at height 20.
        let faces = [
            cyl([0.0, 5.0, 0.0], [0.0, 1.0, 0.0], 30.0),
            cyl([1e-4, -3.0, 0.0], [0.0, -1.0, 0.0], 27.5),
            Surface::Cone { apex: [0.0, 60.0, 0.0], axis: [0.0, 1.0, 0.0], half_angle: 0.5 },
            Surface::Torus { centre: [0.0, 40.0, 0.0], axis: [0.0, 1.0, 0.0], major: 28.0, minor: 2.0 },
            cyl([31.0, 20.0, 0.0], [1.0, 0.0, 0.0], 8.0),
            cyl([50.0, 20.0, 0.0], [-1.0, 0.0, 0.0], 6.0),
        ];
        let areas = [5000.0, 4000.0, 300.0, 200.0, 800.0, 500.0];
        let found = axes_of(faces.iter().zip(areas).enumerate().map(|(i, (s, a))| (i as u32, s, a)), 0.05);
        assert_eq!(found.len(), 2, "{found:?}");
        assert_eq!(found[0].dir, [0.0, 1.0, 0.0]);
        assert_eq!(found[0].faces, vec![0, 1, 2, 3]);
        assert!((found[0].area - 9500.0).abs() < 1e-9 && (found[0].torus_area - 200.0).abs() < 1e-9);
        assert_eq!(found[1].dir, [1.0, 0.0, 0.0]);
        assert!((found[1].origin[1] - 20.0).abs() < 1e-9 && found[1].origin[0].abs() < 1e-9);
        assert_eq!(found[1].faces, vec![4, 5]);
    }

    #[test]
    fn a_wall_read_as_a_cone_a_kilometre_tall_keeps_its_axis() {
        // A wall of radius 57.5 about Z, read as a cone leaning a millionth of a radian off it.
        let own = geom::unit([0.0, 1e-6, 1.0]).expect("a direction");
        let wall = Surface::Cone { apex: geom::scale(own, -1.6e6), axis: own, half_angle: 3.6e-5 };
        let faces = [wall, cyl([0.0, 0.0, 5.0], [0.0, 0.0, 1.0], 47.6)];
        let found = axes_of(faces.iter().enumerate().map(|(i, s)| (i as u32, s, 1000.0 - i as f64)), 0.05);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].dir == [0.0, 0.0, 1.0] && geom::norm(found[0].origin) < 1e-6, "{found:?}");
    }

    #[test]
    fn parallel_axes_apart_stay_apart() {
        // Two holes along Z, 20 mm apart, and a slightly tilted fit of the first.
        let faces = [cyl([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 3.0), cyl([20.0, 0.0, 0.0], [0.0, 0.0, 1.0], 3.0), cyl([0.01, 0.0, 5.0], [0.0001, 0.0, 1.0], 3.0)];
        let found = axes_of(faces.iter().enumerate().map(|(i, s)| (i as u32, s, 10.0)), 0.05);
        assert_eq!(found.len(), 2, "{found:?}");
        assert_eq!(found[0].faces, vec![0, 2]);
    }

    #[test]
    fn a_bend_is_a_torus_axis_of_its_own() {
        // An elbow: a ring revolved a quarter turn about Z through (40, 0, 0), joining two tubes.
        let faces = [
            Surface::Torus { centre: [40.0, 0.0, 0.0], axis: [0.0, 0.0, 1.0], major: 40.0, minor: 30.0 },
            cyl([0.0, -10.0, 0.0], [0.0, 1.0, 0.0], 30.0),
            cyl([50.0, 40.0, 0.0], [1.0, 0.0, 0.0], 30.0),
        ];
        let found = axes_of(faces.iter().enumerate().map(|(i, s)| (i as u32, s, 1000.0)), 0.05);
        let bend = found.iter().find(|a| a.torus_area > 0.0).expect("the bend's axis");
        assert_eq!(bend.dir, [0.0, 0.0, 1.0]);
        assert!((bend.origin[0] - 40.0).abs() < 1e-9 && bend.origin[1].abs() < 1e-9);
        assert_eq!(found.len(), 3);
    }

    #[test]
    fn directions_merge_either_way_round() {
        let faces = [
            Surface::Plane { point: [0.0; 3], normal: [0.0, 0.0, 1.0] },
            Surface::Plane { point: [0.0, 0.0, 5.0], normal: [0.0, 0.0, -1.0] },
            Surface::Plane { point: [0.0; 3], normal: [1.0, 0.0, 0.0] },
            cyl([0.0; 3], [0.0, 0.0, 1.0], 2.0),
            Surface::Sphere { centre: [0.0; 3], radius: 1.0 },
        ];
        let found = directions_of(faces.iter().zip([100.0, 100.0, 30.0, 10.0, 5.0]).enumerate().map(|(i, (s, a))| (i as u32, s, a)));
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].dir, [0.0, 0.0, 1.0]);
        assert_eq!(found[0].faces, vec![0, 1, 3]);
        assert_eq!(found[1].dir, [1.0, 0.0, 0.0]);
    }
}
