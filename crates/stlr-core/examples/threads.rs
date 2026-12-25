#![allow(clippy::expect_used)]
//! The threads in an STL (T6 part 5): `cargo run --release --example threads -- FILE.stl [tol]`.
//! Prints each thread's size, pitch, hand, side, diameters, extent and how well the helix fits.
use std::time::Instant;
use stlr_core::{mesh::Mesh, stl, thread};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let path = args.get(1).expect("an STL path");
    let tol: f64 = args.get(2).and_then(|t| t.parse().ok()).unwrap_or(0.05);
    let soup = stl::parse(&std::fs::read(path).expect("read")).expect("parse");
    let mesh = Mesh::weld(&soup, 1e-9);
    let t = Instant::now();
    let found = thread::threads(&mesh, tol);
    println!("{} threads in {:.1} ms", found.len(), t.elapsed().as_secs_f64() * 1e3);
    for th in &found {
        println!(
            "  {} pitch {:.4} {} {}: major {:.3} minor {:.3}, {:.3}..{:.3} along {:?} from {:?}; residual {:.4}, {} flank triangles",
            th.designation.as_deref().unwrap_or("(no ISO size)"),
            th.pitch,
            if th.right_hand { "right" } else { "left" },
            if th.internal { "internal" } else { "external" },
            th.major,
            th.minor,
            th.start,
            th.end,
            th.dir,
            th.origin,
            th.residual,
            th.triangles.len()
        );
        if let Some(g) = &th.groove {
            println!("    its own groove: {g:?}");
        }
    }
}
