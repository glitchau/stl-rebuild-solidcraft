#![allow(clippy::expect_used)]
//! An STL's blends (WP3.1) as JSON: `cargo run --release --example blends -- FILE.stl`.
use stlr_core::blends::{self, BlendKind};
use stlr_core::{faces, mesh::Mesh, stl};

fn main() {
    let path = std::env::args().nth(1).expect("an STL path");
    let soup = stl::parse(&std::fs::read(&path).expect("read")).expect("parse");
    let mesh = Mesh::weld(&soup, 1e-9);
    let model = faces::faces(&mesh);
    let found = blends::blends(&mesh, &model);
    let list: Vec<String> = found
        .blends
        .iter()
        .map(|b| {
            let (kind, size) = match b.kind {
                BlendKind::Fillet { r } => ("fillet", format!("[{r}]")),
                BlendKind::Chamfer { d1, d2 } => ("chamfer", format!("[{d1}, {d2}]")),
                BlendKind::VariableFillet { r1, r2 } => ("variable fillet", format!("[{r1}, {r2}]")),
            };
            let pts: Vec<String> = b.sharp_edge.iter().map(|p| format!("[{}, {}, {}]", p[0], p[1], p[2])).collect();
            format!(
                "{{\"face\": {}, \"kind\": \"{kind}\", \"size\": {size}, \"convex\": {}, \"supports\": [{}, {}], \"sharp_edge\": [{}]}}",
                b.face, b.convex, b.supports[0], b.supports[1], pts.join(", ")
            )
        })
        .collect();
    let setbacks: Vec<String> = found
        .setbacks
        .iter()
        .map(|s| format!("{{\"vertex\": [{}, {}, {}], \"distance\": {}, \"fillets\": {}}}", s.vertex[0], s.vertex[1], s.vertex[2], s.distance, s.blends.len()))
        .collect();
    println!(
        "{{\"blends\": [{}], \"chains\": {}, \"corners\": {}, \"setbacks\": [{}]}}",
        list.join(", "),
        found.chains.len(),
        found.corners.len(),
        setbacks.join(", ")
    );
}
