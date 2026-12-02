#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
//! Hostile input (M6): random and mutated STL files, degenerate and broken meshes, and random
//! section outlines, through every stage the plugin runs before it asks SolidCraft anything. None
//! may panic (a panic in the plugin is a trap: the run ends with no explanation) or hang.
//!
//! Deterministic: a fixed-seed generator, so a failure names its case and repeats.
//! `STLR_FUZZ_CASES=n` runs more cases than the default.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::{Duration, Instant};

use stlr_core::deviation::{self, Tree};
use stlr_core::geom::V3;
use stlr_core::mesh::Mesh;
use stlr_core::profile::{self, Loop, Seg};
use stlr_core::recipe::{self, Options, SlabSection};
use stlr_core::{prism, revolve, segment, stl};

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        // xorshift64*
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }
}

fn cases() -> usize {
    std::env::var("STLR_FUZZ_CASES").ok().and_then(|v| v.parse().ok()).unwrap_or(300)
}

fn binary(tris: &[[V3; 3]]) -> Vec<u8> {
    let mut out = vec![0u8; 80];
    out.extend_from_slice(&(tris.len() as u32).to_le_bytes());
    for t in tris {
        out.extend_from_slice(&[0u8; 12]);
        for p in t {
            for v in p {
                out.extend_from_slice(&(*v as f32).to_le_bytes());
            }
        }
        out.extend_from_slice(&[0u8; 2]);
    }
    out
}

fn ascii(tris: &[[V3; 3]]) -> Vec<u8> {
    let mut s = String::from("solid fuzz\n");
    for t in tris {
        s.push_str("facet normal 0 0 0\nouter loop\n");
        for p in t {
            s.push_str(&format!("vertex {} {} {}\n", p[0], p[1], p[2]));
        }
        s.push_str("endloop\nendfacet\n");
    }
    s.push_str("endsolid fuzz\n");
    s.into_bytes()
}

/// A closed box from `lo` to `hi`, outward facing.
fn cuboid(lo: V3, hi: V3) -> Vec<[V3; 3]> {
    let p = |i: usize| -> V3 { [if i & 1 == 0 { lo[0] } else { hi[0] }, if i & 2 == 0 { lo[1] } else { hi[1] }, if i & 4 == 0 { lo[2] } else { hi[2] }] };
    let quads = [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]];
    quads.iter().flat_map(|q| [[p(q[0]), p(q[1]), p(q[2])], [p(q[0]), p(q[2]), p(q[3])]]).collect()
}

/// A closed cylinder about Z, `n` sides.
fn cylinder(r: f64, h: f64, n: usize) -> Vec<[V3; 3]> {
    let mut t = Vec::new();
    for i in 0..n {
        let a = std::f64::consts::TAU * i as f64 / n as f64;
        let b = std::f64::consts::TAU * (i + 1) as f64 / n as f64;
        let (p, q) = ([r * a.cos(), r * a.sin()], [r * b.cos(), r * b.sin()]);
        t.push([[0.0, 0.0, 0.0], [q[0], q[1], 0.0], [p[0], p[1], 0.0]]);
        t.push([[0.0, 0.0, h], [p[0], p[1], h], [q[0], q[1], h]]);
        t.push([[p[0], p[1], 0.0], [q[0], q[1], 0.0], [q[0], q[1], h]]);
        t.push([[p[0], p[1], 0.0], [q[0], q[1], h], [p[0], p[1], h]]);
    }
    t
}

/// Every mesh stage `analyse` and `rebuild` run before the first host call.
fn analyse(mesh: &Mesh) {
    let stats = mesh.stats();
    let _ = stats.closed();
    let _ = segment::patches(mesh, segment::SHARP_DEG);
    let model = stlr_core::faces::faces(mesh);
    let _ = stlr_core::blends::blends(mesh, &model);
    let dirs = prism::directions(mesh);
    for d in dirs.iter().take(4) {
        let p = prism::slabs(mesh, d.clone(), 1e-4);
        let _ = prism::fit_with_rounds(mesh, &p);
        for level in p.levels.iter().take(3) {
            let _ = prism::cap_point(mesh, d.d, *level, true, 1e-3);
        }
        let _ = prism::sketch_frame(d.d);
    }
    for d in dirs.iter().take(3) {
        if let Some(a) = revolve::axis(mesh, d.d) {
            let _ = revolve::turned_share(mesh, a.origin, a.d);
        }
    }
    let _ = prism::best_with_rounds(mesh, 1e-4, 0.9999);
    let _ = prism::cover(mesh, 3);
    let tris: Vec<[V3; 3]> = (0..mesh.triangles.len()).filter_map(|t| mesh.corners(t)).collect();
    if !tris.is_empty() {
        let tree = Tree::new(tris.clone());
        let pts = deviation::samples(&tris);
        let _ = deviation::one_way(&pts, &tree, 0.05);
    }
}

/// Parse, weld and analyse, catching a panic and timing it. Returns why it failed.
fn run(bytes: &[u8]) -> Result<(), String> {
    let start = Instant::now();
    let out = catch_unwind(AssertUnwindSafe(|| {
        if let Ok(soup) = stl::parse(bytes) {
            for rel in [1e-9, 1e-3] {
                analyse(&Mesh::weld(&soup, rel));
            }
        }
    }));
    let took = start.elapsed();
    match out {
        Err(e) => Err(e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()),
        Ok(()) if took > Duration::from_secs(10) => Err(format!("took {took:?}")),
        Ok(()) => Ok(()),
    }
}

fn check(case: &str, bytes: &[u8]) {
    if let Err(why) = run(bytes) {
        let path = std::env::temp_dir().join(format!("stlr-fuzz-{}.stl", case.replace([' ', '/'], "_")));
        let _ = std::fs::write(&path, bytes);
        panic!("{case}: {why} (input saved to {})", path.display());
    }
}

#[test]
fn random_bytes() {
    let mut rng = Rng(0x5EED_0001);
    for i in 0..cases() {
        let n = rng.below(600);
        let mut bytes: Vec<u8> = (0..n).map(|_| rng.next() as u8).collect();
        if i % 3 == 0 && bytes.len() >= 5 {
            bytes[..5].copy_from_slice(b"solid");
        }
        check(&format!("random bytes {i}"), &bytes);
    }
}

#[test]
fn mutated_files() {
    let mut rng = Rng(0x5EED_0002);
    let shapes = [cuboid([0.0; 3], [10.0, 20.0, 5.0]), cylinder(5.0, 8.0, 24), {
        let mut t = cuboid([0.0; 3], [10.0, 10.0, 2.0]);
        t.extend(cuboid([2.0, 2.0, 2.0], [8.0, 8.0, 6.0]));
        t
    }];
    for i in 0..cases() {
        let shape = &shapes[i % shapes.len()];
        let mut bytes = if i % 2 == 0 { binary(shape) } else { ascii(shape) };
        for _ in 0..1 + rng.below(8) {
            match rng.below(5) {
                0 if !bytes.is_empty() => {
                    let at = rng.below(bytes.len());
                    bytes[at] = rng.next() as u8;
                }
                1 => {
                    let keep = rng.below(bytes.len() + 1);
                    bytes.truncate(keep);
                }
                2 if bytes.len() >= 84 => {
                    // A header that lies about the count.
                    let n = [0u32, 1, 2, u32::MAX, rng.next() as u32][rng.below(5)];
                    bytes[80..84].copy_from_slice(&n.to_le_bytes());
                }
                3 => {
                    let at = rng.below(bytes.len() + 1);
                    let junk: Vec<u8> = (0..rng.below(40)).map(|_| rng.next() as u8).collect();
                    bytes.splice(at..at, junk);
                }
                _ if !bytes.is_empty() => {
                    let at = rng.below(bytes.len());
                    let to = (at + rng.below(60)).min(bytes.len());
                    bytes.drain(at..to);
                }
                _ => {}
            }
        }
        check(&format!("mutated {i}"), &bytes);
    }
}

#[test]
fn awkward_meshes() {
    let cube = cuboid([0.0; 3], [10.0; 3]);
    let mut cases: Vec<(&str, Vec<[V3; 3]>)> = vec![
        ("one triangle", vec![[[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]]]),
        ("all degenerate", vec![[[1.0; 3], [1.0; 3], [1.0; 3]]; 20]),
        ("collinear", vec![[[0.0; 3], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0]]; 5]),
        ("open box", cube[..10].to_vec()),
        ("inverted", cube.iter().map(|t| [t[0], t[2], t[1]]).collect()),
        ("duplicated", cube.iter().chain(cube.iter()).copied().collect()),
        ("flat plate", vec![[[0.0; 3], [10.0, 0.0, 0.0], [10.0, 10.0, 0.0]], [[0.0; 3], [10.0, 10.0, 0.0], [0.0, 10.0, 0.0]]]),
        ("huge", cuboid([-3e37; 3], [3e37; 3])),
        ("tiny", cuboid([0.0; 3], [1e-30; 3])),
        ("far away", cuboid([1e9; 3], [1e9 + 1.0; 3])),
        ("thin", cuboid([0.0; 3], [100.0, 100.0, 1e-6])),
        ("two touching cubes", cube.iter().copied().chain(cuboid([10.0, 10.0, 0.0], [20.0, 20.0, 10.0])).collect()),
        ("tilted", cube.iter().map(|t| t.map(|p| [p[0] + 0.3 * p[2], p[1] - 0.2 * p[0], p[2] + 0.1 * p[1]])).collect()),
        ("fine cylinder", cylinder(5.0, 5.0, 2000)),
        ("needles", (0..200).map(|i| [[0.0, 0.0, i as f64], [1e-9, 0.0, i as f64], [0.0, 1e3, i as f64 + 1e-9]]).collect()),
    ];
    // Many small separate cubes: lots of levels in every direction.
    cases.push(("scatter", (0..60).flat_map(|i| {
        let o = [(i % 7) as f64 * 3.1, (i % 5) as f64 * 2.7, (i % 11) as f64 * 1.3];
        cuboid(o, [o[0] + 1.0, o[1] + 1.0, o[2] + 1.0])
    }).collect()));
    for (name, tris) in cases {
        check(&format!("{name} (binary)"), &binary(&tris));
        check(&format!("{name} (ascii)"), &ascii(&tris));
    }
}

fn random_loop(rng: &mut Rng) -> Loop {
    let scale = [1e-6, 1.0, 50.0, 1e6][rng.below(4)];
    let n = 1 + rng.below(8);
    let pts: Vec<[f64; 2]> = (0..n).map(|_| [rng.range(-1.0, 1.0) * scale, rng.range(-1.0, 1.0) * scale]).collect();
    let mut segs = Vec::new();
    match rng.below(4) {
        0 => segs.push(Seg::Circle { c: pts[0], r: rng.range(0.0, 1.0) * scale }),
        _ => {
            for k in 0..n {
                let (a, b) = (pts[k], pts[(k + 1) % n]);
                if rng.below(4) == 0 {
                    let c = [(a[0] + b[0]) / 2.0 + rng.range(-0.1, 0.1) * scale, (a[1] + b[1]) / 2.0];
                    let r = ((a[0] - c[0]).powi(2) + (a[1] - c[1]).powi(2)).sqrt();
                    segs.push(Seg::Arc { c, r, a, b, ccw: rng.below(2) == 0 });
                } else {
                    segs.push(Seg::Line { a, b });
                }
            }
        }
    }
    Loop { segs }
}

#[test]
fn random_sections() {
    let mut rng = Rng(0x5EED_0003);
    for i in 0..cases() {
        let mut slabs = Vec::new();
        let mut h = 0.0;
        for _ in 0..1 + rng.below(4) {
            let t = [1e-6, 1.0, 10.0][rng.below(3)];
            let loops: Vec<Loop> = (0..1 + rng.below(3)).map(|_| random_loop(&mut rng)).collect();
            slabs.push(SlabSection { from: h, to: h + t, loops });
            h += t;
        }
        let o = Options::for_tolerance([1e-4, 0.05, 1.0][rng.below(3)], rng.below(2) == 0);
        let out = catch_unwind(AssertUnwindSafe(|| {
            let _ = recipe::build(&slabs, o);
            for s in &slabs {
                for lp in &s.loops {
                    let _ = profile::snap_loop(lp, o.snap, o.moves, o.positions);
                    let _ = profile::remove_fillets(lp);
                    let _ = profile::anchor_loop(lp, &[0.0, 1.0, 10.0], o.same, o.moves);
                    let _ = lp.interior_point();
                    let _ = lp.contains([0.0, 0.0]);
                }
            }
        }));
        assert!(out.is_ok(), "random sections {i}: {slabs:?}");
    }
}
