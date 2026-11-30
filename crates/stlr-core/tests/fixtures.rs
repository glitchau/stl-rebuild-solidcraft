#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! The analysis on the plugin's fixture STLs, which SolidCraft exported from known designs
//! (`tools/fixtures/*.json`).

use stlr_core::{mesh::Mesh, prism, stl};

fn load(name: &str) -> Mesh {
    let path = format!("{}/../../stl-rebuild/tests/stl/{name}.stl", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    Mesh::weld(&stl::parse(&bytes).unwrap(), 1e-9)
}

fn check(name: &str, d: [f64; 3], levels: &[f64], volume: f64) {
    let mesh = load(name);
    let stats = mesh.stats();
    assert!(stats.closed(), "{name}: {stats:?}");
    // The STL's facets cut into curved faces, so its volume is close to the exact one, not equal.
    assert!((stats.volume - volume).abs() / volume < 2e-3, "{name}: volume {} vs {volume}", stats.volume);
    let prism = prism::best(&mesh, 1e-4, 0.9999).unwrap_or_else(|| panic!("{name}: not 2.5D"));
    assert_eq!(prism.direction.d, d, "{name}");
    let got: Vec<f64> = prism.levels.iter().map(|h| (h * 1e4).round() / 1e4).collect();
    assert_eq!(got, levels, "{name}");
}

#[test]
fn plate_with_holes() {
    check("plate-holes", [0.0, 0.0, 1.0], &[0.0, 10.0], 38560.0);
}

#[test]
fn plate_with_boss() {
    check("plate-boss", [0.0, 0.0, 1.0], &[0.0, 10.0, 25.0], 43958.4067);
}

#[test]
fn block_with_pocket_is_cut_from_the_top() {
    check("block-pocket", [0.0, 0.0, 1.0], &[0.0, 12.0, 20.0], 43200.0);
}

#[test]
fn angle_is_extruded_along_x() {
    check("side-profile", [1.0, 0.0, 0.0], &[0.0, 40.0], 12400.0);
}

#[test]
fn a_turned_part_finds_its_turned_axis() {
    let mesh = load("plate-boss-turned");
    let prism = prism::best(&mesh, 1e-4, 0.9999).expect("2.5D");
    let want = [0.5178821741480368, -0.21588204999996882, 0.8277638517038017];
    let dot: f64 = (0..3).map(|k| prism.direction.d[k] * want[k]).sum();
    assert!(dot > 1.0 - 1e-9, "{:?}", prism.direction);
    assert_eq!(prism.slabs.len(), 2);
    let thick: Vec<f64> = prism.slabs.iter().map(|s| (s.thickness() * 1e4).round() / 1e4).collect();
    assert_eq!(thick, [10.0, 15.0]);
}

#[test]
fn a_drafted_extrude_is_not_2_5d() {
    let mesh = load("tapered");
    assert!(prism::best(&mesh, 1e-4, 0.9999).is_none());
}

/// `STLR_FILE=path cargo test -p stlr-core --test fixtures inspect_file -- --ignored --nocapture`
#[test]
#[ignore]
fn inspect_file() {
    let path = std::env::var("STLR_FILE").expect("set STLR_FILE");
    let soup = stl::parse(&std::fs::read(&path).unwrap()).unwrap();
    for tol in [1e-9, 1e-7, 1e-6] {
        let mesh = Mesh::weld(&soup, tol);
        println!("weld {tol}: {:?} dropped {}", mesh.stats(), mesh.dropped_degenerate);
    }
    let mesh = Mesh::weld(&soup, 1e-9);
    for d in prism::directions(&mesh).iter().take(3) {
        println!("{:?} fit {} caps {}", d.d, d.fit, d.cap_area);
    }
}
