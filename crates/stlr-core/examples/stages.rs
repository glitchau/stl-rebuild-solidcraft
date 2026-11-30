#![allow(clippy::expect_used)]
//! Time each analysis stage on one STL: `cargo run --release --example stages -- FILE.stl`.
use std::time::Instant;
use stlr_core::{mesh::Mesh, prism, revolve, segment, stl};

fn main() {
    let path = std::env::args().nth(1).expect("an STL path");
    let t = Instant::now();
    let bytes = std::fs::read(&path).expect("read");
    let soup = stl::parse(&bytes).expect("parse");
    println!("parse {:?}", t.elapsed());
    let t = Instant::now();
    let mesh = Mesh::weld(&soup, 1e-9);
    println!("weld {:?} ({} triangles)", t.elapsed(), mesh.triangles.len());
    let t = Instant::now();
    let _ = mesh.stats();
    println!("stats {:?}", t.elapsed());
    let t = Instant::now();
    let _ = segment::patches(&mesh, segment::SHARP_DEG);
    println!("patches {:?}", t.elapsed());
    let t = Instant::now();
    let dirs = prism::directions(&mesh);
    println!("directions {:?}", t.elapsed());
    let t = Instant::now();
    let p = prism::slabs(&mesh, dirs[0].clone(), 1e-4);
    println!("slabs {:?}", t.elapsed());
    let t = Instant::now();
    let _ = prism::fit_with_rounds(&mesh, &p);
    println!("fit_with_rounds {:?}", t.elapsed());
    let t = Instant::now();
    let _ = prism::best_with_rounds(&mesh, 1e-4, 0.9999);
    println!("best_with_rounds {:?}", t.elapsed());
    let t = Instant::now();
    let _ = revolve::axis(&mesh, dirs[0].d);
    println!("revolve::axis {:?}", t.elapsed());
    let t = Instant::now();
    let _ = prism::cover(&mesh, 3);
    println!("cover {:?}", t.elapsed());
}
