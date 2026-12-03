#![allow(clippy::expect_used)]
//! A turned STL's half profile from its faces (WP2.3): `cargo run --release --example turnprof -- FILE.stl`.
use stlr_core::{faces, mesh::Mesh, prism, revolve, stl, turn_faces};

fn main() {
    let path = std::env::args().nth(1).expect("an STL path");
    let soup = stl::parse(&std::fs::read(&path).expect("read")).expect("parse");
    let mesh = Mesh::weld(&soup, 1e-9);
    let budget = std::env::var("STLR_WORK").ok().and_then(|w| w.parse().ok()).unwrap_or(16_000_000);
    let axis = prism::directions(&mesh).into_iter().filter_map(|d| revolve::axis(&mesh, d.d)).max_by(|a, b| a.fit.total_cmp(&b.fit)).expect("an axis");
    println!("axis {:?} through {:?}, turned {:.3}", axis.d, axis.origin, axis.fit);
    let model = faces::faces_within(&mesh, budget);
    println!("{} faces, complete {}", model.faces.len(), model.complete);
    match turn_faces::half_profile(&mesh, &model, axis.origin, axis.d, 0.01) {
        Ok(loops) => {
            for lp in loops {
                println!("loop, area {:.4}", lp.area());
                let o = stlr_core::recipe::Options::for_tolerance(0.05, true);
                let (sharp, found) = stlr_core::profile::remove_fillets(&lp);
                println!("  snapped: {:?}; fillets {}", stlr_core::profile::snap_loop(&sharp, o.snap, o.moves, true).map(|l| l.segs), found.len());
                for s in lp.segs {
                    println!("  {s:?}");
                }
            }
        }
        Err(e) => {
            println!("no profile: {e}");
            for l in turn_faces::explain(&mesh, &model, axis.origin, axis.d, 0.01) {
                println!("  {l}");
            }
        }
    }
}
