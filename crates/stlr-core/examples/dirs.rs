#![allow(clippy::expect_used)]
//! The candidate directions of an STL and how each scores: `cargo run --example dirs -- FILE.stl`.
use stlr_core::{mesh::Mesh, prism, stl};

fn main() {
    let path = std::env::args().nth(1).expect("an STL path");
    let soup = stl::parse(&std::fs::read(&path).expect("read")).expect("parse");
    let mesh = Mesh::weld(&soup, 1e-9);
    for d in prism::directions(&mesh) {
        println!("{:?} fit {:.4} caps {:.1}", d.d, d.fit, d.cap_area);
    }
    let (dirs, share) = prism::cover(&mesh, 3);
    println!("cover {:.4}: {:?}", share, dirs.iter().map(|d| d.d).collect::<Vec<_>>());
}
