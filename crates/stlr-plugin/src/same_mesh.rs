//! Whether a mesh body of the design is the STL just read, for a body of more triangles than
//! SolidCraft hands a plugin (decision 518-p2.1): by its measures, then by rays at its triangles.

use serde_json::{Value, json};
use stlr_core::geom::{self, V3};
use stlr_core::mesh::Mesh;

use crate::host;

/// The STL's triangles looked for on the body. SolidCraft tries every triangle for each ray: 256
/// take half a second on a mesh of 24,000.
const RAYS: usize = 256;

/// How far two points that are the same may be apart, for a part of this size.
pub fn slack(mesh: &Mesh) -> f64 {
    1e-6 * geom::norm(geom::sub(mesh.stats().bbox_max, mesh.stats().bbox_min)).max(1.0)
}

/// Whether the mesh body `body` (as `document.inspect` measures it) is `mesh`, in the same place.
pub fn is_same(body: &Value, mesh: &Mesh) -> bool {
    let Some(name) = body["name"].as_str().filter(|_| measures_agree(body, mesh)) else { return false };
    let limit = slack(mesh);
    let rays = rays(mesh, 10.0 * limit);
    if rays.is_empty() {
        return false;
    }
    // Rays pass through a hidden body, and an earlier run hid the STL.
    let hidden = body["visible"] == false;
    let show = |visible: bool| host::run("browser.visibility", &json!({"visible": visible, "items": [name]})).is_ok();
    if hidden && !show(true) {
        return false;
    }
    let reply = host::run("view.pick", &json!({"rays": rays, "bodies": [name]}));
    let hidden_again = !hidden || show(false);
    hidden_again && reply.is_ok_and(|r| all_on(&r["hits"], rays.len(), 10.0 * limit, limit))
}

/// Whether the body's area, volume and centre of mass are the mesh's.
fn measures_agree(body: &Value, mesh: &Mesh) -> bool {
    let stats = mesh.stats();
    let near = |v: &Value, to: f64| v.as_f64().is_some_and(|v| (v.abs() - to.abs()).abs() <= 1e-6 * to.abs());
    let Some(centre) = centre(mesh) else { return false };
    near(&body["area_mm2"], stats.area)
        && near(&body["volume_mm3"], stats.volume)
        && serde_json::from_value::<V3>(body["center_of_mass"].clone()).is_ok_and(|c| geom::norm(geom::sub(c, centre)) <= 10.0 * slack(mesh))
}

/// The centre of mass of a closed mesh.
fn centre(mesh: &Mesh) -> Option<V3> {
    // About a corner of the box, so that a part far from the origin loses no digits.
    let from = mesh.stats().bbox_min;
    let (mut volume, mut sum) = (0.0, [0.0; 3]);
    for [a, b, c] in (0..mesh.triangles.len()).filter_map(|t| mesh.corners(t)) {
        let [a, b, c] = [a, b, c].map(|p| geom::sub(p, from));
        let v = geom::dot(a, geom::cross(b, c));
        volume += v;
        sum = geom::add(sum, geom::scale(geom::add(a, geom::add(b, c)), v / 4.0));
    }
    (volume != 0.0).then(|| geom::add(from, geom::scale(sum, 1.0 / volume)))
}

/// Rays from `off` above the middles of triangles spread over the whole list, straight down. A
/// triangle too narrow for that is passed over: the ray could meet its neighbour first.
fn rays(mesh: &Mesh, off: f64) -> Vec<Value> {
    let wide: Vec<(V3, V3)> = (0..mesh.triangles.len())
        .filter_map(|t| {
            let ([a, b, c], (n, area)) = (mesh.corners(t)?, mesh.normal_area(t)?);
            let longest = [(a, b), (b, c), (c, a)].map(|(p, q)| geom::norm(geom::sub(p, q))).into_iter().fold(0.0, f64::max);
            (2.0 * area > 20.0 * off * longest).then(|| (geom::scale(geom::add(a, geom::add(b, c)), 1.0 / 3.0), n))
        })
        .collect();
    let count = wide.len().min(RAYS);
    (0..count)
        .map(|k| wide[k * wide.len() / count])
        .map(|(middle, n)| json!({"origin": geom::add(middle, geom::scale(n, off)), "dir": geom::scale(n, -1.0)}))
        .collect()
}

/// Whether every one of `count` rays met the body `off` from where it began.
fn all_on(hits: &Value, count: usize, off: f64, limit: f64) -> bool {
    hits.as_array().is_some_and(|h| h.len() == count && h.iter().all(|h| h["depth"].as_f64().is_some_and(|d| (d - off).abs() <= limit)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A block of 20 x 10 x 5 mm, from x = 10.
    fn block() -> Mesh {
        let p = |k: usize| [if k & 1 == 0 { 10.0 } else { 30.0 }, if k & 2 == 0 { 0.0 } else { 10.0 }, if k & 4 == 0 { 0.0 } else { 5.0 }];
        let sides = [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]];
        let triangles = sides.iter().flat_map(|&[a, b, c, d]| [[p(a), p(b), p(c)], [p(a), p(c), p(d)]]).collect();
        Mesh::weld(&stlr_core::stl::Soup { triangles, ascii: false }, 1e-9)
    }

    #[test]
    fn a_body_with_another_centre_or_volume_is_another_part() {
        let body = |volume: f64, x: f64| json!({"area_mm2": 700.0, "volume_mm3": volume, "center_of_mass": [x, 5.0, 2.5]});
        assert!(measures_agree(&body(1000.0, 20.0), &block()));
        assert!(!measures_agree(&body(1000.1, 20.0), &block()));
        assert!(!measures_agree(&body(1000.0, 20.1), &block()));
        // An open mesh has no volume.
        assert!(!measures_agree(&json!({"area_mm2": 700.0}), &block()));
    }

    #[test]
    fn each_ray_starts_just_above_its_triangle_and_must_meet_it() {
        let rays = rays(&block(), 0.001);
        assert_eq!(rays.len(), 12);
        for r in &rays {
            let (o, d): (V3, V3) = (serde_json::from_value(r["origin"].clone()).unwrap(), serde_json::from_value(r["dir"].clone()).unwrap());
            assert!(!block().contains(o) && block().contains(geom::add(o, geom::scale(d, 0.002))), "{r}");
        }
        let on = json!([{"depth": 0.001}, {"depth": 0.001}]);
        assert!(all_on(&on, 2, 0.001, 1e-4));
        assert!(!all_on(&on, 3, 0.001, 1e-4));
        assert!(!all_on(&json!([{"depth": 0.001}, null]), 2, 0.001, 1e-4));
        assert!(!all_on(&json!([{"depth": 0.001}, {"depth": 2.7}]), 2, 0.001, 1e-4));
    }
}
