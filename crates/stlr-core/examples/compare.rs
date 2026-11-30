#![allow(clippy::expect_used)]
//! How far apart two STL surfaces are, both ways, as JSON:
//! `cargo run --release --example compare -- A.stl B.stl [tolerance_mm]`.
//! Used by golden/run.py to compare a rebuilt part with the original solid, independently of the
//! plugin's own check.
use stlr_core::deviation::{self, OneWay, Tree};
use stlr_core::stl;

fn read(path: &str) -> Vec<[[f64; 3]; 3]> {
    let bytes = std::fs::read(path).expect("read the STL");
    stl::parse(&bytes).expect("parse the STL").triangles
}

fn json(o: &OneWay) -> String {
    format!(
        "{{\"max_mm\": {:.6}, \"mean_mm\": {:.6}, \"at\": [{:.3}, {:.3}, {:.3}], \"beyond\": {}, \"samples\": {}}}",
        o.max, o.mean, o.at[0], o.at[1], o.at[2], o.beyond, o.samples
    )
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (a, b) = (read(&args[1]), read(&args[2]));
    let tol: f64 = args.get(3).and_then(|t| t.parse().ok()).unwrap_or(0.05);
    let (ta, tb) = (Tree::new(a.clone()), Tree::new(b.clone()));
    let ab = deviation::one_way(&deviation::samples(&a), &tb, tol);
    let ba = deviation::one_way(&deviation::samples(&b), &ta, tol);
    println!("{{\"a_to_b\": {}, \"b_to_a\": {}}}", json(&ab), json(&ba));
}
