//! Prints the helical shapes found in STL files.
use stlr_core::{helix, mesh::Mesh, stl};

fn main() {
    for file in std::env::args().skip(1) {
        let Some(soup) = std::fs::read(&file).ok().and_then(|b| stl::parse(&b).ok()) else {
            println!("{file}: no STL");
            continue;
        };
        let mesh = Mesh::weld(&soup, 1e-9);
        let mut took = Vec::new();
        let mut start = std::time::Instant::now();
        let mut lap = || took.push((std::mem::replace(&mut start, std::time::Instant::now()).elapsed().as_secs_f64() * 1e3).round());
        let spring = helix::spring(&mesh, 0.05);
        lap();
        let tracks = helix::tracks(&mesh, 0.05);
        lap();
        let twist = helix::twist(&mesh, 0.05);
        lap();
        println!("{file}: {} triangles, spring {}, {} tracks, twist {twist:?}, ms {took:?}", mesh.triangles.len(), spring.is_some(), tracks.len());
    }
}
