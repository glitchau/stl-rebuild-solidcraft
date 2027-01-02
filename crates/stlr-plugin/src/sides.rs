//! On which side of the model each of the check's test points lies, asking SolidCraft only about
//! those that nothing else tells (issue #431 part 5): 256 points near the faces of a large part
//! take it seconds.

use stlr_core::deviation::Tree;
use stlr_core::geom::V3;
use stlr_core::mesh::Mesh;
use stlr_core::sample::{Band, Held, Point};
use stlr_core::stl::Soup;

use crate::compare::Agreed;
use crate::craft::plugin::types::PluginError;
use crate::features;

/// SolidCraft's own mesh of the model, which lies up to `chord` off its faces.
pub struct Model<'a> {
    pub body: &'a str,
    pub mesh: &'a [[V3; 3]],
    pub chord: f64,
    /// As SolidCraft measured the body itself.
    pub volume: f64,
}

/// The side of each point: as it is in the model, `None` where SolidCraft can't say.
pub fn held(points: &[Point], model: &Model, tolerance: f64, agreed: Option<&Agreed>) -> Result<Vec<Option<Held>>, PluginError> {
    let mut held = known(points, model, tolerance, agreed);
    let open: Vec<usize> = (0..held.len()).filter(|i| held[*i].is_none()).collect();
    let at: Vec<V3> = open.iter().map(|i| points[*i].p).collect();
    for (i, class) in open.iter().zip(features::classify(model.body, &at).map_err(PluginError::Unsupported)?) {
        held[*i] = features::held(&class);
    }
    Ok(held)
}

/// The sides that are known without asking (decision 431-p5.1).
fn known(points: &[Point], model: &Model, tolerance: f64, agreed: Option<&Agreed>) -> Vec<Option<Held>> {
    let tree = Tree::new(model.mesh.to_vec());
    // The mesh and the check's other measures allow for three times its chord, as `check_with` does.
    let reach = 3.0 * model.chord;
    let closed = closed(model);
    let side = |inside: bool| Some(if inside { Held::Inside } else { Held::Outside });
    points.iter().map(|q| {
        let far = tree.nearest(q.p)?.0;
        if far > reach && let Some(mesh) = &closed {
            return side(mesh.contains(q.p));
        }
        // A point off the STL's surface, whose label is the STL's own side. It is nearer to the STL
        // than `by`, or something of the model that the STL lacks is nearer still: then a region is here.
        let by = far + reach + tolerance;
        (q.band == Band::Surface && agreed.is_some_and(|a| a.at(&[q.p], by))).then(|| side(q.inside))?
    }).collect()
}

/// The model's mesh where it has an inside: closed, all its triangles facing one way, and with the
/// model's volume but for what its chord can cut off.
fn closed(model: &Model) -> Option<Mesh> {
    let mesh = Mesh::weld(&Soup { triangles: model.mesh.to_vec(), ascii: false }, 1e-9);
    let s = mesh.stats();
    let whole = s.open_edges == 0 && s.nonmanifold_edges == 0 && s.misoriented_edges == 0;
    (whole && (s.volume - model.volume).abs() <= model.chord * s.area).then_some(mesh)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// A box from the origin, its triangles facing outwards.
    fn cuboid(s: V3) -> Vec<[V3; 3]> {
        let p = |i: usize| [0, 1, 2].map(|k| if i >> k & 1 == 1 { s[k] } else { 0.0 });
        [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]].iter().flat_map(|q| [[p(q[0]), p(q[1]), p(q[2])], [p(q[0]), p(q[2]), p(q[3])]]).collect()
    }

    fn sides(mesh: &[[V3; 3]], volume: f64, agreed: Option<&Agreed>) -> Vec<Option<Held>> {
        let point = |p: V3, inside: bool, band: Band| Point { p, inside, band, weight: 1.0 };
        // Of an STL 1 mm higher than the model: in the middle of both, in the STL alone, outside both,
        // near a side wall, and near the STL's top.
        let points = [point([5.0, 5.0, 5.0], true, Band::Volume), point([5.0, 5.0, 10.5], true, Band::Volume), point([5.0, 5.0, 14.0], false, Band::Volume), point([9.9, 5.0, 5.0], true, Band::Surface), point([5.0, 5.0, 10.9], true, Band::Surface)];
        known(&points, &Model { body: "part", mesh, chord: 0.1, volume }, 0.05, agreed)
    }

    #[test]
    fn a_point_clear_of_the_models_mesh_has_its_side_and_the_rest_are_asked() {
        use Held::{Inside, Outside};
        let mesh = cuboid([10.0; 3]);
        // The mesh says that the model lacks what the STL has, whatever the STL's own side is.
        assert_eq!(sides(&mesh, 1000.0, None), [Some(Inside), Some(Outside), Some(Outside), None, Some(Outside)]);
        // A mesh that isn't closed, or not of this volume, tells no side.
        assert_eq!(sides(&mesh[1..], 1000.0, None), [None; 5]);
        assert_eq!(sides(&mesh, 1100.0, None), [None; 5]);
    }

    #[test]
    fn near_the_surface_the_comparison_tells_only_away_from_its_regions() {
        let found = Ok(json!({"identical": false, "unlisted_regions": 0, "warnings": [], "sampling": {"spacing_mm": 0.5, "points_a": 900}, "regions": [{"bbox": {"min": [0.0, 0.0, 10.0], "max": [10.0, 10.0, 11.0]}}]}));
        let agreed = Agreed::of(&found).unwrap();
        // By the comparison alone: the side wall agrees, the top is asked about, and so are the points in the volume.
        assert_eq!(sides(&cuboid([10.0; 3])[1..], 1000.0, Some(&agreed)), [None, None, None, Some(Held::Inside), None]);
    }
}
