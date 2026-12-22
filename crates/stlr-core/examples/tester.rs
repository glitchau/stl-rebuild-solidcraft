#![allow(clippy::expect_used)]
//! The tester's answers at the STL's test points, to compare with SolidCraft's (milestone T2):
//! `cargo run --release --example tester -- FILE.stl PROGRAM.json [TOLERANCE]`.
//! Prints one JSON object: `points` ([x, y, z] each), `stl` (inside the STL) and `tester`
//! ("in", "out" or "unknown"), in the same order, and the time taken.
use stlr_core::evaluate::{Tester, Tri};
use stlr_core::{mesh::Mesh, program::Program, sample, stl};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let soup = stl::parse(&std::fs::read(&args[1]).expect("read the STL")).expect("parse the STL");
    let mesh = Mesh::weld(&soup, 1e-9);
    let program = Program::from_json(&std::fs::read_to_string(&args[2]).expect("read the Program")).expect("parse the Program");
    let tol: f64 = args.get(3).and_then(|t| t.parse().ok()).unwrap_or(0.05);
    let t0 = std::time::Instant::now();
    let tester = Tester::new(&program, 0.5 * tol).expect("a Program the tester takes").with_corners();
    let pts = sample::points(&mesh, tol, 1500, 1000, 1.5e8);
    let answers: Vec<&str> = pts
        .iter()
        .map(|p| match tester.classify(p.p) {
            Tri::In => "in",
            Tri::Out => "out",
            Tri::Unknown => "unknown",
        })
        .collect();
    let ms = t0.elapsed().as_secs_f64() * 1e3;
    println!(
        "{}",
        serde_json::json!({
            "points": pts.iter().map(|p| p.p).collect::<Vec<_>>(),
            "stl": pts.iter().map(|p| p.inside).collect::<Vec<_>>(),
            "tester": answers,
            "ms": ms,
        })
    );
}
