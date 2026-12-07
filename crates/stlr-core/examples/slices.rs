#![allow(clippy::expect_used, clippy::unwrap_used, clippy::indexing_slicing)]
//! Native sections of an STL along its best direction, at each slab's middle (WP2.1).
//!     cargo run --release -p stlr-core --example slices -- FILE.stl [band]
use stlr_core::{mesh::Mesh, prism, profile::Seg, slice, stl};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let soup = stl::parse(&std::fs::read(&args[1]).expect("read")).expect("parse");
    let band: f64 = args.get(2).and_then(|b| b.parse().ok()).unwrap_or(0.025);
    let mesh = Mesh::weld(&soup, 1e-9);
    let dirs = prism::directions(&mesh);
    let p = prism::slabs(&mesh, dirs[0].clone(), 0.005);
    println!("direction {:?}, {} slabs", p.direction.d, p.slabs.len());
    for (i, s) in p.slabs.iter().enumerate().take(40) {
        let h = s.mid();
        match slice::section(&mesh, p.direction.d, p.x_dir, p.y_dir, h, band) {
            None => println!("slab {i} at {h:.3}: open or empty"),
            Some(loops) => {
                let desc: Vec<String> = loops
                    .iter()
                    .map(|l| {
                        let (mut nl, mut na, mut nc) = (0, 0, 0);
                        for s in &l.segs {
                            match s {
                                Seg::Line { .. } => nl += 1,
                                Seg::Arc { .. } => na += 1,
                                Seg::Circle { .. } => nc += 1,
                            }
                        }
                        format!("{:.2}mm2 {nl}L{na}A{nc}C", l.signed_area())
                    })
                    .collect();
                println!("slab {i} at {h:.3}: {}", desc.join(", "));
            }
        }
    }
}
