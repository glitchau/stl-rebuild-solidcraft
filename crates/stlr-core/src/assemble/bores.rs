//! A bore that a later join fills is cut again after it (issue #160, decision 160-p4i.1). A turned
//! tube is one revolve, its bore in the profile. A branch drawn from the tube's axis then stands in
//! the bore, and the STL shows it open there: a designer cuts the bore after the branches.

use std::collections::HashMap;

use super::{add_param, follow, plane, profile, turned_frame};
use crate::evaluate::{Tri, expected};
use crate::geom::{self, V3};
use crate::program::{Curve, Dimension, DimensionKind, Explains, Extent, ExtentDirection, Feature, Op, Operation, Program, Size, Sketch, Unit};
use crate::recognise::Part;
use crate::sample::{Band, Point};
use crate::surface::Surface;

/// How far out the test points stand in a bore, in shares of its radius, with how many levels and
/// how many places round it: most of them near the wall, where a small port shows first.
const RINGS: [(f64, usize, usize); 2] = [(0.5, 8, 8), (0.97, 16, 24)];

/// The least of a bore's test points that a join must fill for the bore to be cut again.
const LEAST: usize = 3;

/// Whether the STL has material at a point, asked once for each point.
pub(super) type Asked = HashMap<[u64; 3], bool>;

/// A straight round bore of a turned profile: its radius, and its ends along the axis.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Bore {
    r: f64,
    lo: f64,
    hi: f64,
}

/// The bores in a turned profile (x the radius, y along the axis): its lines along the axis with
/// nothing of the profile between them and the axis.
fn bores(lp: &[Curve]) -> Vec<Bore> {
    let ends: Vec<([f64; 2], [f64; 2])> = lp.iter().map(|c| (c.start(), c.end())).collect();
    let mut out = Vec::new();
    for (i, c) in lp.iter().enumerate() {
        let Curve::Line([a, b]) = c else { continue };
        if (a[0] - b[0]).abs() > 1e-6 || a[0] <= 1e-6 || (a[1] - b[1]).abs() < 1e-3 {
            continue;
        }
        let y = 0.5 * (a[1] + b[1]);
        let nearer = ends.iter().enumerate().any(|(k, (p, q))| k != i && (p[1] - y) * (q[1] - y) <= 0.0 && (p[1] - q[1]).abs() > 1e-9 && p[0] + (y - p[1]) / (q[1] - p[1]) * (q[0] - p[0]) < a[0]);
        if !nearer {
            out.push(Bore { r: a[0], lo: a[1].min(b[1]), hi: a[1].max(b[1]) });
        }
    }
    out
}

/// Cuts each bore of `program`'s turned base again after the last join that fills it, where the STL
/// has it open. Not where that would take away material the STL has, such as a web across the bore,
/// and not a bore with a face among `shelled`, those a proposed shell makes. `part`'s faces of the
/// bore are what the cut explains, `tol` types its sizes.
pub(super) fn cut_again(part: &Part, program: &mut Program, kinds: &mut Vec<(String, &'static str)>, asked: &mut Asked, shelled: &[u32], tol: f64) {
    let joins = |f: &Feature| matches!(f.op, Op::Extrude { operation: Operation::Join, .. } | Op::Revolve { operation: Operation::Join, .. });
    if !program.features.iter().skip(1).any(joins) {
        return;
    }
    let Some(base) = program.features.first() else { return };
    let Op::Revolve { sketch, axis, angle: None, .. } = &base.op else { return };
    let ([lp], Some((o, x, y))) = (sketch.loops.as_slice(), turned_frame(&sketch.plane, axis)) else { return };
    if lp.iter().any(|c| c.start()[0] < -1e-6) {
        return;
    }
    let z = geom::cross(x, y);
    let values: HashMap<String, f64> = program.parameters.iter().map(|p| (p.name.clone(), p.value)).collect();
    let value = |e: &str| crate::evaluate::expression(e, &values.iter().map(|(n, v)| (n.as_str(), *v)).collect()).ok();
    let sizes = follow::turned_walls(base, &value);
    let faces = base.explains.as_ref().map(|e| e.faces.clone()).unwrap_or_default();
    for b in bores(lp) {
        // The bore's own faces, which the base explains too.
        let of: Vec<u32> = faces.iter().copied().filter(|&f| matches!(part.surface(f), Some(Surface::Cylinder { radius, .. }) if (radius - b.r).abs() <= part.tol)).collect();
        if of.iter().any(|f| shelled.contains(f)) {
            continue;
        }
        let mut points: Vec<V3> = Vec::new();
        for (share, levels, round) in RINGS {
            for l in 0..levels {
                let at = geom::add(o, geom::scale(y, b.lo + (l as f64 + 0.5) / levels as f64 * (b.hi - b.lo)));
                for k in 0..round {
                    // Each level half a step round from the one before.
                    let t = std::f64::consts::TAU * (k as f64 + 0.5 * (l % 2) as f64) / round as f64;
                    let out = geom::add(geom::scale(x, t.cos()), geom::scale(z, t.sin()));
                    points.push(geom::add(at, geom::scale(out, share * b.r)));
                }
            }
        }
        let tests: Vec<Point> = points.iter().map(|&p| Point { p, inside: false, band: Band::Volume, weight: 1.0 }).collect();
        let Ok(now) = expected(program, &tests, part.tol) else { return };
        // Where the tree has material in the bore: the feature that put it there, and whether the
        // STL has it too.
        let held: Vec<(usize, bool)> = now
            .iter()
            .zip(&points)
            .filter(|(n, _)| n.0 == Tri::In)
            .filter_map(|(n, p)| Some((n.1?, *asked.entry(p.map(f64::to_bits)).or_insert_with(|| part.mesh.contains(*p)))))
            .collect();
        let filled = held.iter().filter(|h| !h.1);
        let Some(last) = filled.clone().map(|h| h.0).max() else { continue };
        if filled.count() < LEAST || held.iter().any(|h| h.1 && h.0 <= last) {
            continue;
        }
        let k = 1 + kinds.iter().filter(|n| n.0.starts_with("Bore")).count();
        let label = if k == 1 { "Bore".to_string() } else { format!("Bore {k}") };
        let key = label.to_lowercase().replace(' ', "_");
        let mut sk = Sketch::new(plane(y, x, geom::scale(z, -1.0), geom::dot(o, y) + b.hi), Vec::new());
        // The axis in the sketch: a world plane's coordinates are the world's.
        let centre = match super::world_of(&sk.plane, [0.0; 2]).zip(super::world_of(&sk.plane, [1.0, 0.0])).zip(super::world_of(&sk.plane, [0.0, 1.0])) {
            Some(((c, u), v)) => [u, v].map(|q| geom::dot(geom::sub(o, c), geom::sub(q, c))).map(super::round6),
            None => continue,
        };
        sk.loops = vec![vec![Curve::Circle { center: centre, radius: super::round6(b.r) }]];
        sk.name = Some(format!("{label} sketch"));
        // As wide as the base's bore, by the size that gives it.
        let name = sizes.iter().find(|w| (w.2 - b.r).abs() <= 1e-4).map_or_else(
            || add_param(&mut program.parameters, format!("{key}_diameter"), profile::typed(2.0 * b.r, tol), "profile.diameter", Unit::Mm),
            |w| w.3.strip_suffix(" / 2").filter(|d| !d.contains(' ')).map_or_else(|| format!("2 * ({})", w.3), str::to_string),
        );
        sk.dimensions.push(Dimension { name, kind: DimensionKind::Diameter, curve: 0, to: None, along: None });
        // As long as the base has it, a number: longer, it would cut into what the bore ends at.
        let extent = Extent { distance: Some(Size::Number(profile::typed(b.hi - b.lo, tol))), direction: ExtentDirection::Negative, ..Default::default() };
        let area = of.iter().map(|&f| part.area(f)).sum::<f64>();
        let explains = Some(Explains { faces: of, area_mm2: (area * 100.0).round() / 100.0, sharp_edges: Vec::new() });
        kinds.push((label.clone(), "cut"));
        program.features.insert(last + 1, Feature { id: label.clone(), name: Some(label), after: Vec::new(), op: Op::Extrude { sketch: sk, extent, operation: Operation::Cut }, explains, confidence: 1.0 });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The profile `rh` (radius, height), closed, turned about Z in 120 steps.
    fn turned(rh: &[[f64; 2]]) -> crate::mesh::Mesh {
        let at = |k: usize, p: [f64; 2]| {
            let t = std::f64::consts::TAU * (k % 120) as f64 / 120.0;
            [p[0] * t.cos(), p[0] * t.sin(), p[1]]
        };
        let mut soup = crate::stl::Soup::default();
        for k in 0..120 {
            for (i, a) in rh.iter().enumerate() {
                let b = rh[(i + 1) % rh.len()];
                let (p, q, r, s) = (at(k, *a), at(k + 1, *a), at(k + 1, b), at(k, b));
                if a[0] > 0.0 {
                    soup.triangles.push([p, q, r]);
                }
                if b[0] > 0.0 {
                    soup.triangles.push([p, r, s]);
                }
            }
        }
        crate::mesh::Mesh::weld(&soup, 1e-9)
    }

    /// A tube, 10 to 12 and 40 high, with a branch from its axis out along X, and a rib after it.
    fn tube_with_a_branch() -> Program {
        Program::from_json(
            r#"{"schema":"stl-rebuild.program/1","units":"mm","body_name":"Tube","parameters":[{"name":"base_diameter","value":24},{"name":"base_wall","value":2}],"features":[
            {"id":"Base","kind":"revolve","operation":"new","axis":{"origin":[0,0,0],"dir":[0,0,1]},"sketch":{"plane":{"origin":[0,0,0],"x_dir":[1,0,0],"y_dir":[0,0,1]},
             "loops":[[{"line":[[10,0],[12,0]]},{"line":[[12,0],[12,40]]},{"line":[[12,40],[10,40]]},{"line":[[10,40],[10,0]]}]],
             "dimensions":[{"type":"distance","curve":1,"name":"base_diameter / 2"},{"type":"distance","curve":3,"to":1,"along":"x_axis","name":"base_wall"}]}},
            {"id":"Branch 1","kind":"extrude","operation":"join","extent":{"direction":"positive","distance":20},"sketch":{"plane":{"world":"YZ","offset":0},"loops":[[{"circle":{"center":[0,20],"radius":6}}]]}},
            {"id":"Rib 1","kind":"extrude","operation":"join","extent":{"direction":"positive","distance":3},"sketch":{"plane":{"world":"XY","offset":0},"loops":[[{"line":[[11,-1],[16,-1]]},{"line":[[16,-1],[16,1]]},{"line":[[16,1],[11,1]]},{"line":[[11,1],[11,-1]]}]]}}]}"#,
        )
        .expect("a Program")
    }

    /// The Program's features after the bores are cut again, for the STL `mesh`.
    fn cut(mesh: &crate::mesh::Mesh, program: Program) -> (Program, Vec<String>) {
        cut_beside_shell(mesh, program, &[])
    }

    /// The same, with a shell proposed that makes the faces `shelled`.
    fn cut_beside_shell(mesh: &crate::mesh::Mesh, mut program: Program, shelled: &[u32]) -> (Program, Vec<String>) {
        let model = crate::faces::faces_within(mesh, u64::MAX);
        let blends = crate::blends::blends(mesh, &model);
        let sharp = crate::sharp::sharp(&model, &blends, 0.05);
        cut_again(&Part::new(mesh, &model, &sharp, &blends, 0.05), &mut program, &mut Vec::new(), &mut Asked::new(), shelled, 0.01);
        let ids = program.features.iter().map(|f| f.id.clone()).collect();
        (program, ids)
    }

    #[test]
    fn a_bore_a_branch_fills_is_cut_again_after_the_branch() {
        let mesh = turned(&[[10.0, 0.0], [12.0, 0.0], [12.0, 40.0], [10.0, 40.0]]);
        let (program, ids) = cut(&mesh, tube_with_a_branch());
        assert_eq!(ids, ["Base", "Branch 1", "Bore", "Rib 1"]);
        let Op::Extrude { sketch, .. } = &program.features[2].op else { panic!("the bore is an extrude") };
        assert_eq!(sketch.dimensions[0].name, "2 * (base_diameter / 2 - base_wall)");
        let tester = crate::evaluate::Tester::new(&program, 0.01).expect("a tester");
        assert_eq!([[0.0, 0.0, 20.0], [9.9, 0.0, 20.0], [15.0, 0.0, 20.0], [11.0, 0.0, 30.0]].map(|p| tester.classify(p)), [Tri::Out, Tri::Out, Tri::In, Tri::In]);
        // It fills nothing now: it is not cut a second time.
        assert_eq!(cut(&mesh, program).1.len(), 4);
    }

    #[test]
    fn a_shell_keeps_only_its_own_bore_from_being_cut_again() {
        let mesh = turned(&[[10.0, 0.0], [12.0, 0.0], [12.0, 40.0], [10.0, 40.0]]);
        let model = crate::faces::faces_within(&mesh, u64::MAX);
        let (bore, others): (Vec<u32>, Vec<u32>) = (0..model.faces.len() as u32).partition(|&f| matches!(model.faces[f as usize].surface, Some(Surface::Cylinder { radius, .. }) if (radius - 10.0).abs() < 0.05));
        assert!(!bore.is_empty() && !others.is_empty());
        let mut program = tube_with_a_branch();
        program.features[0].explains = Some(Explains { faces: (0..model.faces.len() as u32).collect(), area_mm2: 1.0, sharp_edges: Vec::new() });
        // The shell of the branches alone (HYDRO_1), and one of the tube.
        assert_eq!(cut_beside_shell(&mesh, program.clone(), &others).1, ["Base", "Branch 1", "Bore", "Rib 1"]);
        assert_eq!(cut_beside_shell(&mesh, program, &bore).1, ["Base", "Branch 1", "Rib 1"]);
    }

    #[test]
    fn a_bore_the_stl_has_material_in_is_left() {
        // A solid rod, and a tube no branch reaches into.
        let rod = turned(&[[0.0, 0.0], [12.0, 0.0], [12.0, 40.0], [0.0, 40.0]]);
        assert_eq!(cut(&rod, tube_with_a_branch()).1, ["Base", "Branch 1", "Rib 1"]);
        let mut plain = tube_with_a_branch();
        plain.features.remove(1);
        let tube = turned(&[[10.0, 0.0], [12.0, 0.0], [12.0, 40.0], [10.0, 40.0]]);
        assert_eq!(cut(&tube, plain).1, ["Base", "Rib 1"]);
    }

    #[test]
    fn a_profiles_bores_are_its_lines_nearest_the_axis() {
        // A tube with a step outside and a counterbore: two bores, no outside wall.
        let pts = [[5.0, 0.0], [12.0, 0.0], [12.0, 10.0], [9.0, 10.0], [9.0, 30.0], [7.0, 30.0], [7.0, 20.0], [5.0, 20.0]];
        let lines: Vec<Curve> = (0..8).map(|i| Curve::Line([pts[i], pts[(i + 1) % 8]])).collect();
        assert_eq!(bores(&lines), [Bore { r: 7.0, lo: 20.0, hi: 30.0 }, Bore { r: 5.0, lo: 0.0, hi: 20.0 }]);
    }
}
