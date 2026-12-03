#![allow(clippy::expect_used)]
//! The candidate directions of an STL and how each scores, with and without rounded cap edges:
//! `cargo run --example dirs -- FILE.stl`.
use stlr_core::{mesh::Mesh, prism, stl};

fn main() {
    let path = std::env::args().nth(1).expect("an STL path");
    let soup = stl::parse(&std::fs::read(&path).expect("read")).expect("parse");
    let mesh = Mesh::weld(&soup, 1e-9);
    for d in prism::directions(&mesh) {
        let p = prism::slabs(&mesh, d.clone(), 1e-5);
        let turned = stlr_core::revolve::axis(&mesh, d.d).map(|a| format!("turned {:.4} about {:?}", a.fit, a.origin)).unwrap_or_default();
        println!("{:?} fit {:.4} caps {:.1} | with rounds {:.4} ({} levels) | {turned}", d.d, d.fit, d.cap_area, prism::fit_with_rounds(&mesh, &p), p.levels.len());
    }
    let (dirs, share) = prism::cover(&mesh, 3);
    println!("cover {:.4}: {:?}", share, dirs.iter().map(|d| d.d).collect::<Vec<_>>());
}
