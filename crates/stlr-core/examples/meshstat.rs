#![allow(clippy::expect_used, clippy::unwrap_used, clippy::indexing_slicing)]
//! Mesh statistics after welding: `meshstat FILE.stl [rel_tol]`.
use stlr_core::{mesh::Mesh, stl};
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let soup = stl::parse(&std::fs::read(&args[1]).unwrap()).unwrap();
    let tol: f64 = args.get(2).and_then(|t| t.parse().ok()).unwrap_or(1e-9);
    let s = Mesh::weld(&soup, tol).stats();
    println!("tris {} verts {} closed {} open {} nonmanifold {} flipped {}", s.triangles, s.vertices, s.closed(), s.open_edges, s.nonmanifold_edges, s.misoriented_edges);
}
