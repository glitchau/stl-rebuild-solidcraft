#![allow(clippy::expect_used, clippy::unwrap_used, clippy::indexing_slicing)]
//! Each level of an STL's best direction, and whether a plane face of the face model lies
//! there (a cap) or not (a level made by near-flat facets of a curved face: WP2.4).
//!     cargo run --release -p stlr-core --example levels -- FILE.stl [dir index]
use stlr_core::{faces, geom, mesh::Mesh, prism, stl, surface::Surface};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let soup = stl::parse(&std::fs::read(&args[1]).expect("read")).expect("parse");
    let k: usize = args.get(2).and_then(|b| b.parse().ok()).unwrap_or(0);
    let mesh = Mesh::weld(&soup, 1e-9);
    let dirs = prism::directions(&mesh);
    let p = prism::slabs(&mesh, dirs[k].clone(), 0.005);
    let model = faces::faces_within(&mesh, std::env::var("WORK").ok().and_then(|w| w.parse().ok()).unwrap_or(16_000_000));
    let d = p.direction.d;
    let caps: Vec<(f64, f64)> = model
        .faces
        .iter()
        .filter_map(|f| match f.surface {
            Some(Surface::Plane { point, normal }) if geom::dot(normal, d).abs() > 0.9999 => Some((geom::dot(point, d), f.area)),
            _ => None,
        })
        .collect();
    // The faces of the near-flat facets at each level.
    let mut at: Vec<Vec<u32>> = vec![Vec::new(); p.levels.len()];
    for t in 0..mesh.triangles.len() {
        let (Some((n, _)), Some(c)) = (mesh.normal_area(t), mesh.corners(t)) else { continue };
        if geom::dot(n, d).abs() > 1.0 - prism::ANGLE_TOL * prism::ANGLE_TOL {
            let h = geom::dot(c[0], d);
            if let Some(k) = p.levels.iter().position(|l| (l - h).abs() < 0.01) {
                at[k].push(model.of[t]);
            }
        }
    }
    let curved = |k: usize| !at[k].is_empty() && at[k].iter().all(|&f| matches!(model.faces[f as usize].surface, Some(ref s) if !matches!(s, Surface::Plane { .. })));
    let mut odd = 0;
    let mut bands = 0;
    for h in &p.levels {
        let area: f64 = caps.iter().filter(|c| (c.0 - h).abs() < 0.01).map(|c| c.1).sum();
        if area <= 0.0 {
            odd += 1;
        }
        let k = p.levels.iter().position(|l| l == h).unwrap();
        if curved(k) {
            bands += 1;
        }
        println!("  {h:10.4}  cap area {area:10.3}{}{}", if area <= 0.0 { "   <- no cap plane" } else { "" }, if curved(k) { "  CURVED ONLY" } else { "" });
    }
    println!("{} levels, {odd} without a cap plane, {bands} made only by curved faces (model complete {})", p.levels.len(), model.complete);
}
