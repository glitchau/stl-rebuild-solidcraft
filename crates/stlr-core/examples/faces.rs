#![allow(clippy::expect_used)]
//! An STL's face model (WP1.1): `cargo run --release --example faces -- FILE.stl [--json]`.
//! Prints each face's kind, triangle count, area and surface, or with --json the counts by kind.
use std::time::Instant;
use stlr_core::{faces, mesh::Mesh, stl};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let path = args.get(1).expect("an STL path");
    let soup = stl::parse(&std::fs::read(path).expect("read")).expect("parse");
    let mesh = Mesh::weld(&soup, 1e-9);
    let t = Instant::now();
    // STLR_WORK: a work budget, as the plugin uses (55000000).
    let model = match std::env::var("STLR_WORK").ok().and_then(|w| w.parse().ok()) {
        Some(budget) => faces::faces_within(&mesh, budget),
        None => faces::faces(&mesh),
    };
    let ms = t.elapsed().as_secs_f64() * 1e3;
    eprintln!("work {}", stlr_core::fit3d::work());
    if args.iter().any(|a| a == "--json") {
        let counts: Vec<String> = model.counts().iter().map(|(k, n)| format!("\"{k}\": {n}")).collect();
        let kind = |k: faces::EdgeKind| model.edges.iter().filter(|e| e.kind == k).count();
        println!(
            "{{\"faces\": {{{}}}, \"edges\": {{\"tangent\": {}, \"convex\": {}, \"concave\": {}}}, \"corners\": {}, \"ms\": {ms:.1}, \"triangles\": {}}}",
            counts.join(", "),
            kind(faces::EdgeKind::Tangent),
            kind(faces::EdgeKind::Convex),
            kind(faces::EdgeKind::Concave),
            model.corners.len(),
            mesh.triangles.len()
        );
        return;
    }
    println!("{} triangles, {} faces in {ms:.1} ms, eps {:.2e} mm", mesh.triangles.len(), model.faces.len(), faces::eps(&mesh));
    for (k, n) in model.counts() {
        println!("  {k}: {n}");
    }
    println!("  {} edges, {} corners", model.edges.len(), model.corners.len());
    for (i, f) in model.faces.iter().enumerate() {
        println!("{i:4} {:9} {:6} tris {:10.3} mm2  {:?}", f.kind(), f.triangles.len(), f.area, f.surface);
    }
}
