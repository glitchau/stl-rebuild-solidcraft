#![allow(clippy::expect_used, clippy::unwrap_used, clippy::indexing_slicing)]
//! Native sections of an STL along its best direction, put on its walls (WP2.1, decision 163):
//! which pieces move and by how much.
//!     cargo run --release -p stlr-core --example walls -- FILE.stl [dir index]
use stlr_core::{faces, mesh::Mesh, prism, profile::Seg, slice, stl, walls};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let soup = stl::parse(&std::fs::read(&args[1]).expect("read")).expect("parse");
    let k: usize = args.get(2).and_then(|b| b.parse().ok()).unwrap_or(0);
    let mesh = Mesh::weld(&soup, 1e-9);
    let dirs = prism::directions(&mesh);
    let p = prism::slabs(&mesh, dirs[k].clone(), 0.005);
    let model = faces::faces_within(&mesh, 16_000_000);
    let w = walls::walls(&mesh, &model, p.direction.d, p.x_dir, p.y_dir);
    println!("direction {:?}, {} slabs, {} walls (model complete {})", p.direction.d, p.slabs.len(), w.len(), model.complete);
    for (i, s) in p.slabs.iter().enumerate().take(40) {
        let h = s.mid();
        let Some(loops) = slice::section(&mesh, p.direction.d, p.x_dir, p.y_dir, h, 0.025) else {
            println!("slab {i} {:.3}..{:.3}: open", s.from, s.to);
            continue;
        };
        for lp in &loops {
            let out = walls::onto_walls(lp, &w, s.from, s.to, 0.4);
            let moved: Vec<String> = lp
                .segs
                .iter()
                .zip(&out.segs)
                .enumerate()
                .filter(|(_, (a, b))| a != b)
                .map(|(j, (a, b))| {
                    let d = |x: [f64; 2], y: [f64; 2]| ((x[0] - y[0]).powi(2) + (x[1] - y[1]).powi(2)).sqrt();
                    let kind = if matches!(a, Seg::Line { .. }) { "L" } else { "A" };
                    format!("{j}{kind} {:.4}/{:.4}", d(a.start(), b.start()), d(a.end(), b.end()))
                })
                .collect();
            if std::env::var("SHOW").is_ok_and(|v| v == i.to_string()) {
                for (a, b) in lp.segs.iter().zip(&out.segs) {
                    println!("   {a:?}
-> {b:?}");
                }
                for x in &w {
                    if let walls::Trace::Circle { c, r } = x.trace {
                        println!("   wall circle {c:?} r {r} h {:.3}..{:.3}", x.lo, x.hi);
                    }
                }
            }
            if std::env::var("SHOW").is_ok_and(|v| v == i.to_string()) {
                for (a, b) in lp.segs.iter().zip(&out.segs) {
                    println!("   {a:?}
-> {b:?}");
                }
                for x in &w {
                    if let walls::Trace::Circle { c, r } = x.trace {
                        println!("   wall circle {c:?} r {r} h {:.3}..{:.3}", x.lo, x.hi);
                    }
                }
            }
            println!("slab {i} {:.3}..{:.3}: {:.3} -> {:.3} mm2; {} of {} moved: {}", s.from, s.to, lp.signed_area(), out.signed_area(), moved.len(), lp.segs.len(), moved.join(", "));
        }
    }
}
