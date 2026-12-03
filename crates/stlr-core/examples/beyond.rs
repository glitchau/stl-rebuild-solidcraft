#![allow(clippy::expect_used, clippy::unwrap_used)]
//! Where B is farther than a tolerance from A, binned about the Y axis (angle 10°, radius and
//! height 1 mm): `beyond A.stl B.stl [tolerance]`. A debugging aid for turned parts.
use std::collections::BTreeMap;
use stlr_core::deviation::{self, Tree};
use stlr_core::stl;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let read = |p: &str| stl::parse(&std::fs::read(p).expect("read")).expect("parse").triangles;
    let (sa, sb) = (read(&a[1]), read(&a[2]));
    let tol: f64 = a.get(3).and_then(|t| t.parse().ok()).unwrap_or(0.05);
    let ta = Tree::new(sa);
    let mut bins: BTreeMap<(i64, i64, i64), (usize, f64)> = BTreeMap::new();
    for p in deviation::samples(&sb) {
        let (d, _) = ta.nearest(p).unwrap();
        if d > tol {
            let ang = p[2].atan2(p[0]).to_degrees().rem_euclid(360.0);
            let r = p[0].hypot(p[2]);
            let e = bins.entry(((ang / 10.0) as i64 * 10, r.floor() as i64, p[1].floor() as i64)).or_default();
            e.0 += 1;
            e.1 = e.1.max(d);
        }
    }
    for ((ang, r, h), (n, d)) in bins {
        println!("angle {ang:3} r {r:3} h {h:3}: {n:5} points, worst {d:.3}");
    }
}
