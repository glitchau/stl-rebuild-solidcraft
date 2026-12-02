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
    let model = faces::faces(&mesh);
    let ms = t.elapsed().as_secs_f64() * 1e3;
    if args.iter().any(|a| a == "--json") {
        let counts: Vec<String> = model.counts().iter().map(|(k, n)| format!("\"{k}\": {n}")).collect();
        println!("{{\"faces\": {{{}}}, \"ms\": {ms:.1}, \"triangles\": {}}}", counts.join(", "), mesh.triangles.len());
        return;
    }
    println!("{} triangles, {} faces in {ms:.1} ms, eps {:.2e} mm", mesh.triangles.len(), model.faces.len(), faces::eps(&mesh));
    for (k, n) in model.counts() {
        println!("  {k}: {n}");
    }
    for (i, f) in model.faces.iter().enumerate() {
        println!("{i:4} {:9} {:6} tris {:10.3} mm2  {:?}", f.kind(), f.triangles.len(), f.area, f.surface);
    }
}
