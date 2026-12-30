//! A design read in the part's own frame, placed where the STL is (decision 433-p2.1): its planes,
//! axes, picks and points move, and the numbers in its sketches stay as they were read.

use super::Frame;
use crate::assemble::{Gap, Tree};
use crate::faces::{EdgeCurve, FaceModel};
use crate::geom::{self, V3};
use crate::program::{Axis, EdgeRef, Hole, Op, Pattern, Plane, Program, Sketch};
use crate::surface::Surface;

impl Frame {
    fn plane(&self, plane: &mut Plane) {
        *plane = match plane {
            Plane::World { world, offset } => {
                let (_, x, y) = world.axes();
                let (origin, x_dir, y_dir) = (self.origin, self.dir(x), self.dir(y));
                Plane::Moved { origin, x_dir, y_dir, offset: offset.clone() }
            }
            Plane::Moved { origin, x_dir, y_dir, offset } => Plane::Moved { origin: self.point(*origin), x_dir: self.dir(*x_dir), y_dir: self.dir(*y_dir), offset: offset.clone() },
            Plane::Frame { origin, x_dir, y_dir } => Plane::Frame { origin: self.point(*origin), x_dir: self.dir(*x_dir), y_dir: self.dir(*y_dir) },
        };
        // A level that is a number needs no size to follow: the plane goes through it.
        if let Plane::Moved { origin, x_dir, y_dir, offset: crate::program::Size::Number(v) } = plane {
            let n = geom::cross(*x_dir, *y_dir);
            *plane = Plane::Frame { origin: geom::add(*origin, geom::scale(n, *v)), x_dir: *x_dir, y_dir: *y_dir };
        }
    }

    fn sketch(&self, s: &mut Sketch) {
        self.plane(&mut s.plane);
        s.face.iter_mut().for_each(|p| *p = self.point(*p));
    }

    fn axis(&self, a: &mut Axis) {
        (a.origin, a.dir) = (self.point(a.origin), self.dir(a.dir));
    }

    fn pattern(&self, p: &mut Pattern) {
        match p {
            Pattern::Grid { dir1, dir2, .. } => {
                *dir1 = self.dir(*dir1);
                dir2.iter_mut().for_each(|d| *d = self.dir(*d));
            }
            Pattern::Circular { axis, .. } => self.axis(axis),
        }
    }

    fn hole(&self, h: &mut Hole) {
        // A hole without a direction goes down the world's Z.
        h.direction = Some(self.dir(h.direction.unwrap_or([0.0, 0.0, -1.0])));
        h.at.iter_mut().chain(h.face.iter_mut()).for_each(|p| *p = self.point(*p));
        h.pattern.iter_mut().for_each(|p| self.pattern(p));
        h.plane.iter_mut().for_each(|p| self.plane(p));
    }

    fn edges(&self, edges: &mut [EdgeRef]) {
        for e in edges {
            match e {
                EdgeRef::SharpEdge(ends) => *ends = ends.map(|p| self.point(p)),
                EdgeRef::Point(p) => *p = self.point(*p),
            }
        }
    }

    /// A Program of the part in the frame, placed in the world.
    pub fn program(&self, program: &mut Program) {
        let point = |p: &mut V3| *p = self.point(*p);
        let dir = |d: &mut V3| *d = self.dir(*d);
        for f in &mut program.features {
            match &mut f.op {
                Op::Extrude { sketch, extent, .. } => {
                    self.sketch(sketch);
                    extent.to.iter_mut().for_each(point);
                }
                Op::Revolve { sketch, axis, .. } => {
                    self.sketch(sketch);
                    self.axis(axis);
                }
                Op::Hole(h) => self.hole(h),
                Op::Fillet(f) => {
                    self.edges(&mut f.edges);
                    f.start.iter_mut().for_each(point);
                    f.setbacks.iter_mut().for_each(|s| point(&mut s.vertex));
                }
                Op::Chamfer(c) => self.edges(&mut c.edges),
                Op::Pattern(c) => self.pattern(&mut c.pattern),
                Op::Mirror(m) => self.plane(&mut m.plane),
                Op::Shell(s) => s.faces.iter_mut().for_each(point),
                Op::Draft(d) => {
                    d.faces.iter_mut().for_each(point);
                    point(&mut d.origin);
                    dir(&mut d.normal);
                }
                Op::Thread(t) => {
                    point(&mut t.face);
                    point(&mut t.from);
                    dir(&mut t.dir);
                    t.start.iter_mut().for_each(|s| dir(&mut s.out));
                    t.groove.iter_mut().for_each(|g| self.sketch(&mut g.sketch));
                }
                Op::Loft(l) => l.sections.iter_mut().for_each(|s| self.sketch(s)),
                Op::Sweep(s) => {
                    self.sketch(&mut s.sketch);
                    s.paths_mut().for_each(|p| self.plane(&mut p.plane));
                }
                Op::Coil(c) => self.sketch(&mut c.sketch),
                Op::Knurl(k) => {
                    point(&mut k.from);
                    dir(&mut k.dir);
                    point(&mut k.groove);
                    k.left_groove.iter_mut().for_each(point);
                }
            }
            f.explains.iter_mut().flat_map(|e| e.sharp_edges.iter_mut().flatten()).for_each(point);
        }
        program.leftovers.iter_mut().filter_map(|l| l.centre.as_mut()).for_each(point);
    }

    pub fn gaps(&self, gaps: &mut [Gap]) {
        for g in gaps {
            let corners = (0..8).map(|c| [0, 1, 2].map(|k| if c >> k & 1 == 0 { g.min[k] } else { g.max[k] }));
            // The box round the turned box: a little larger than the gap.
            if let Some((lo, hi)) = geom::bounds(corners.map(|p| self.point(p))) {
                (g.min, g.max) = (lo, hi);
            }
            g.centre = self.point(g.centre);
        }
    }

    pub fn tree(&self, tree: &mut Tree) {
        self.program(&mut tree.program);
        self.gaps(&mut tree.gaps);
    }

    pub fn model(&self, model: &mut FaceModel) {
        let point = |p: &mut V3| *p = self.point(*p);
        model.faces.iter_mut().filter_map(|f| f.surface.as_mut()).for_each(|s| *s = self.surface(s));
        model.edges.iter_mut().flat_map(|e| &mut e.polyline).for_each(point);
        model.corners.iter_mut().for_each(|c| point(&mut c.point));
        for e in model.loops.iter_mut().flatten().flat_map(|l| &mut l.edges) {
            e.points.iter_mut().for_each(point);
            match &mut e.curve {
                EdgeCurve::Line { a, b } => [a, b].into_iter().for_each(point),
                EdgeCurve::Circle { centre, axis, .. } => {
                    point(centre);
                    *axis = self.dir(*axis);
                }
                EdgeCurve::Fitted => (),
            }
        }
    }

    fn surface(&self, s: &Surface) -> Surface {
        let (p, d) = (|v: V3| self.point(v), |v: V3| self.dir(v));
        match *s {
            Surface::Plane { point, normal } => Surface::Plane { point: p(point), normal: d(normal) },
            Surface::Cylinder { origin, axis, radius } => Surface::Cylinder { origin: p(origin), axis: d(axis), radius },
            Surface::Cone { apex, axis, half_angle } => Surface::Cone { apex: p(apex), axis: d(axis), half_angle },
            Surface::Sphere { centre, radius } => Surface::Sphere { centre: p(centre), radius },
            Surface::Torus { centre, axis, major, minor } => Surface::Torus { centre: p(centre), axis: d(axis), major, minor },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{askew, placed, step};
    use super::*;

    #[test]
    fn a_placed_tree_is_on_the_stl() {
        let there = placed(&step(), &askew(30.0));
        let read = crate::assemble::Reading::new(&there, 0.05, u64::MAX);
        let (tree, _) = read.tree(Some(crate::assemble::search::WORK), "Step", &[]);
        let (score, _) = crate::evaluate::score(&tree.program, &there, 0.05).expect("a solid");
        assert!(score.surface_share < 1e-6 && score.volume_share < 1e-6, "{score:?}");
        assert!(read.off(&tree, &[]) < 1e-6);
        let (plain, _) = crate::assemble::Reading::new(&step(), 0.05, u64::MAX).tree(Some(crate::assemble::search::WORK), "Step", &[]);
        let told = |t: &Tree| (t.program.features.iter().map(|f| f.id.clone()).collect::<Vec<_>>(), t.program.parameters.iter().map(|p| (p.name.clone(), (p.value * 100.0).round())).collect::<Vec<_>>());
        assert_eq!(told(&tree), told(&plain));
    }
}
