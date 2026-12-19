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

#[test]
#[ignore]
fn inspect_axis() {
    let path = std::env::var("STLR_FILE").expect("set STLR_FILE");
    let mesh = Mesh::weld(&stl::parse(&std::fs::read(&path).unwrap()).unwrap(), 1e-9);
    let d = prism::directions(&mesh)[0].d;
    println!("axis {:?}", stlr_core::revolve::axis(&mesh, d));
}

#[test]
#[ignore]
fn spool_profile_refit() {
    use stlr_core::fit::{self, Projected};
    use stlr_core::profile::{Loop, Seg};
    let mesh = load("spool");
    let pts: Vec<[f64; 3]> = mesh.vertices.iter().map(|v| [(v[0] * v[0] + v[2] * v[2]).sqrt(), v[1], 0.0]).collect();
    let near10 = pts.iter().filter(|p| (p[0] - 10.0).abs() < 0.5).count();
    let exact10 = pts.iter().filter(|p| (p[0] - 10.0).abs() < 1e-4).count();
    println!("points near r=10: {near10}, exactly 10: {exact10}");
    let cloud = Projected::from_points(pts);
    let p = |a: [f64; 2], b: [f64; 2]| Seg::Line { a, b };
    let lp = Loop {
        segs: vec![
            p([9.936921, 0.0], [9.939337, 30.0]),
            p([9.939337, 30.0], [15.95187, 30.0]),
            p([15.95187, 30.0], [16.104053, 8.272501]),
            p([16.104053, 8.272501], [17.236562, 6.555872]),
            p([17.236562, 6.555872], [19.39908, 6.0]),
            p([19.39908, 6.0], [39.907104, 6.0]),
            p([39.907104, 6.0], [39.948011, 0.0]),
            p([39.948011, 0.0], [9.936921, 0.0]),
        ],
    };
    let wide = 0.2;
    let band = 0.025;
    let s1 = fit::refine_lines(&lp, &cloud, 0.0, 0.0, wide);
    println!("S1 lines wide: {s1:?}");
    let s2 = fit::arcs_from_runs(&s1, &cloud, 0.0, 0.0, wide);
    println!("S2 arcs: {s2:?}");
    let s3 = fit::refine(&s2, &cloud, 0.0, 0.0, wide);
    println!("S3 circles wide: {s3:?}");
    let s4 = fit::refine_lines(&s3, &cloud, 0.0, 0.0, wide);
    println!("S4 lines wide: {s4:?}");
    let s5 = fit::refine(&s4, &cloud, 0.0, 0.0, band);
    println!("S5 circles narrow: {s5:?}");
    let s6 = fit::refine_lines(&s5, &cloud, 0.0, 0.0, band);
    println!("S6 lines narrow: {s6:?}");
    assert_eq!(s6, fit::refit_profile(&lp, &cloud, band));
}

/// The check's exact distance at one STL vertex of HYDRO_5, against a saved mesh and face list
/// of the rebuilt body (`out/proto/hydro_mesh.json`, `hydro_faces.json`).
#[test]
#[ignore]
fn hydro_check_point() {
    use stlr_core::deviation::Tree;
    use stlr_core::surface::{self, Surface};
    let root = format!("{}/../../out/proto", env!("CARGO_MANIFEST_DIR"));
    let mesh: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(format!("{root}/hydro_mesh.json")).unwrap()).unwrap();
    let faces: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(format!("{root}/hydro_faces.json")).unwrap()).unwrap();
    let v3 = |v: &serde_json::Value| -> Option<[f64; 3]> { Some([v[0].as_f64()?, v[1].as_f64()?, v[2].as_f64()?]) };
    let pos: Vec<[f64; 3]> = mesh["positions"].as_array().unwrap().iter().filter_map(v3).collect();
    let tris: Vec<[[f64; 3]; 3]> = mesh["triangles"].as_array().unwrap().iter().map(|t| [0, 1, 2].map(|k| pos[t[k].as_u64().unwrap() as usize])).collect();
    let tree = Tree::new(tris);
    let mut surfaces = Vec::new();
    for f in faces["faces"].as_array().unwrap() {
        if let (Some(n), Some(p)) = (v3(&f["plane_normal"]), v3(&f["point"])) {
            surfaces.push(Surface::Plane { point: p, normal: n });
        } else if let (Some(o), Some(a)) = (v3(&f["cylinder"]["origin"]), v3(&f["cylinder"]["axis"])) {
            surfaces.push(Surface::Cylinder { origin: o, axis: a, radius: f["cylinder"]["radius"].as_f64().unwrap() });
        }
    }
    let p = [-19.35095, 30.68404, 32.26223];
    let chord = 0.0575;
    let (mesh_d, q) = tree.nearest(p).unwrap();
    println!("mesh_d {mesh_d} q {q:?}");
    for (i, s) in surfaces.iter().enumerate() {
        let near = s.distance(q);
        if near <= 2.0 * chord + 1e-6 {
            let proj = tree.nearest(s.project(p)).unwrap().0;
            println!("face {i} {s:?}: at q {near:.4}, at p {:.4}, projection off mesh {proj:.4}", s.distance(p));
        }
    }
    println!("distance {:?}", surface::distance(p, &tree, &surfaces, chord));
}

#[test]
#[ignore]
fn hydro_lug_profile_refit() {
    use stlr_core::fit::{self, Projected};
    use stlr_core::profile::{Loop, Seg};
    let path = std::env::var("STLR_FILE").expect("set STLR_FILE to HYDRO_5.stl");
    let mesh = Mesh::weld(&stl::parse(&std::fs::read(&path).unwrap()).unwrap(), 1e-9);
    let pts: Vec<[f64; 3]> = mesh.vertices.iter().map(|v| [(v[0] * v[0] + v[2] * v[2]).sqrt(), v[1], 0.0]).collect();
    let cloud = Projected::from_points(pts);
    let l = |a: [f64; 2], b: [f64; 2]| Seg::Line { a, b };
    let lp = Loop {
        segs: vec![
            l([57.495393, 39.0], [57.495393, 32.0]),
            l([57.495393, 32.0], [39.499496, 31.999649]),
            Seg::Arc { c: [39.499535, 30.000315], r: 1.999334, a: [39.499496, 31.999649], b: [37.5002, 30.000637], ccw: true },
            l([37.5002, 30.000637], [37.495368, 0.0]),
            l([37.495368, 0.0], [35.000004, 0.0]),
            l([35.000004, 0.0], [34.999998, 30.3]),
            Seg::Arc { c: [36.2, 33.9], r: 3.795, a: [34.999998, 30.3], b: [32.599999, 35.099998], ccw: false },
            l([32.599999, 35.099998], [37.495368, 40.0]),
            l([37.495368, 40.0], [56.491675, 40.0]),
            l([56.491675, 40.0], [57.495393, 39.0]),
        ],
    };
    let (wide, band) = (0.2, 0.025);
    let show = |name: &str, lp: &Loop| println!("{name}: {:?}", lp.segs.iter().map(|s| match s { Seg::Arc { c, r, .. } => format!("A{c:?} r{r:.3}"), Seg::Line { a, b } => format!("L{a:?}{b:?}"), Seg::Circle { .. } => "C".into() }).collect::<Vec<_>>());
    let s1 = fit::refine_lines(&lp, &cloud, 0.0, 0.0, wide);
    show("S1", &s1);
    let s2 = fit::arcs_from_runs(&s1, &cloud, 0.0, 0.0, wide);
    show("S2", &s2);
    let s3 = fit::refine(&s2, &cloud, 0.0, 0.0, wide);
    show("S3", &s3);
    let s4 = fit::refine_lines(&s3, &cloud, 0.0, 0.0, wide);
    show("S4", &s4);
    show("final", &fit::refit_profile(&lp, &cloud, band));
}

#[test]
#[ignore]
fn print_cover() {
    for path in std::env::var("STLR_FILES").expect("set STLR_FILES (;-separated)").split(';') {
        let mesh = Mesh::weld(&stl::parse(&std::fs::read(path).unwrap()).unwrap(), 1e-9);
        let (dirs, share) = prism::cover(&mesh, 3);
        println!("{path}: {share:.4} {:?}", dirs.iter().map(|d| (d.d, (d.fit * 1000.0).round() / 1000.0)).collect::<Vec<_>>());
    }
}

#[test]
#[ignore]
fn print_fits() {
    for name in ["plate-holes", "plate-boss", "plate-boss-turned"] {
        let mesh = load(name);
        let p = stlr_core::segment::patches(&mesh, stlr_core::segment::SHARP_DEG);
        println!("{name}: {} patches; {:?}", p.count, prism::directions(&mesh).iter().take(2).map(|d| (d.d, d.fit)).collect::<Vec<_>>());
        // The patches that are neither wall nor cap along the best direction.
        let d = prism::directions(&mesh)[0].d;
        for (i, m) in p.members().iter().enumerate() {
            let (mut a, mut nd, mut nd2) = (0.0, 0.0, 0.0);
            for &t in m {
                let (n, ar) = mesh.normal_area(t as usize).unwrap();
                let c = n[0] * d[0] + n[1] * d[1] + n[2] * d[2];
                a += ar;
                nd += ar * c;
                nd2 += ar * c * c;
            }
            if (nd / a).abs() > 2e-3 && (nd / a).abs() < 0.999 || nd2 / a > 1e-2 && (nd / a).abs() < 0.999 {
                println!("  patch {i}: {} tris, area {a:.3}, mean {:.4}, sq {:.4}", m.len(), nd / a, nd2 / a);
            }
        }
    }
}

#[test]
fn a_plate_with_rounded_top_and_bottom_edges_is_2_5d_with_rounds() {
    let mesh = load("rounded-plate");
    assert!(prism::best(&mesh, 1e-4, 0.9999).is_none(), "not without rounds");
    let (prism, rounds) = prism::best_with_rounds(&mesh, 1e-4, 0.9999).expect("with rounds");
    assert!(rounds);
    assert_eq!(prism.direction.d, [0.0, 0.0, 1.0]);
    assert_eq!(prism.levels.iter().map(|h| (h * 1e4).round() / 1e4).collect::<Vec<_>>(), vec![0.0, 8.0]);
}

#[test]
#[ignore]
fn print_rounds() {
    let mesh = load("rounded-plate");
    for d in prism::directions(&mesh).into_iter().take(3) {
        let p = prism::slabs(&mesh, d.clone(), 1e-4);
        println!("{:?} fit {} levels {:?} with rounds {}", d.d, d.fit, p.levels, prism::fit_with_rounds(&mesh, &p));
    }
    let patches = stlr_core::segment::patches(&mesh, stlr_core::segment::SHARP_DEG);
    for (i, m) in patches.members().iter().enumerate() {
        let hs: Vec<f64> = m.iter().filter_map(|&t| mesh.corners(t as usize)).flatten().map(|v| v[2]).collect();
        let (lo, hi) = hs.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), h| (a.min(*h), b.max(*h)));
        let area: f64 = m.iter().filter_map(|&t| mesh.normal_area(t as usize)).map(|(_, a)| a).sum();
        let nz: f64 = m.iter().filter_map(|&t| mesh.normal_area(t as usize)).map(|(n, a)| n[2] * a).sum::<f64>() / area;
        println!("patch {i}: {} tris area {area:.2} h {lo:.3}..{hi:.3} mean nz {nz:.3}", m.len());
    }
}

#[test]
#[ignore]
fn inspect_rounds_file() {
    let path = std::env::var("STLR_FILE").expect("set STLR_FILE");
    let mesh = Mesh::weld(&stl::parse(&std::fs::read(&path).unwrap()).unwrap(), 1e-9);
    for d in prism::directions(&mesh).into_iter().take(3) {
        let p = prism::slabs(&mesh, d.clone(), 1e-4);
        println!("{path} {:?} fit {:.3} with rounds {:.3} levels {}", d.d, d.fit, prism::fit_with_rounds(&mesh, &p), p.levels.len());
    }
}

#[test]
#[ignore]
fn rounded_plate_corner_refit() {
    use stlr_core::fit::{self, Projected};
    use stlr_core::profile::{Loop, Seg};
    let mesh = load("rounded-plate");
    let cloud = Projected::new(&mesh, [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let l = |a: [f64; 2], b: [f64; 2]| Seg::Line { a, b };
    let lp = Loop {
        segs: vec![
            l([5.0164, 40.0033], [54.9877, 39.9999]),
            Seg::Arc { c: [54.9874, 34.984], r: 5.0159, a: [54.9877, 39.9999], b: [60.0033, 34.9834], ccw: false },
            l([60.0033, 34.9834], [59.9999, 5.0121]),
            Seg::Arc { c: [54.984, 5.0126], r: 5.0159, a: [59.9999, 5.0121], b: [54.9836, -0.0033], ccw: false },
            l([54.9836, -0.0033], [5.0123, 0.0001]),
            Seg::Arc { c: [5.0126, 5.016], r: 5.0159, a: [5.0123, 0.0001], b: [-0.0033, 5.0166], ccw: false },
            l([-0.0033, 5.0166], [0.0001, 34.9879]),
            Seg::Arc { c: [5.016, 34.9874], r: 5.0159, a: [0.0001, 34.9879], b: [5.0164, 40.0033], ccw: false },
        ],
    };
    let wide = fit::refine(&lp, &cloud, 0.0, 8.0, 0.2);
    println!("wide: {:?}", wide.segs.iter().filter_map(|s| if let Seg::Arc { c, r, .. } = s { Some((*c, *r)) } else { None }).collect::<Vec<_>>());
}

fn sections_from_dump(path: &str) -> Option<(stlr_core::recipe::Options, Vec<stlr_core::recipe::SlabSection>)> {
    use stlr_core::profile::{Loop, Seg};
    use stlr_core::recipe::{Options, SlabSection};
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()?;
    let o = &v["options"];
    let f = |k: &str| o[k].as_f64().unwrap();
    let b = |k: &str| o[k].as_bool().unwrap();
    let options = Options { snap: f("snap"), moves: f("moves"), same: f("same"), positions: b("positions"), windows: b("windows"), fillets: b("fillets"), keep_arcs: stlr_core::recipe::NO_ARCS };
    let p = |x: &serde_json::Value| [x[0].as_f64().unwrap(), x[1].as_f64().unwrap()];
    let sections = v["sections"]
        .as_array()?
        .iter()
        .map(|s| SlabSection {
            from: s["from"].as_f64().unwrap(),
            to: s["to"].as_f64().unwrap(),
            loops: s["loops"]
                .as_array()
                .unwrap()
                .iter()
                .map(|l| Loop {
                    segs: l["segs"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|g| match g["_t"].as_str().unwrap() {
                            "Line" => Seg::Line { a: p(&g["a"]), b: p(&g["b"]) },
                            "Arc" => Seg::Arc { c: p(&g["c"]), r: g["r"].as_f64().unwrap(), a: p(&g["a"]), b: p(&g["b"]), ccw: g["ccw"].as_bool().unwrap() },
                            _ => Seg::Circle { c: p(&g["c"]), r: g["r"].as_f64().unwrap() },
                        })
                        .collect(),
                })
                .collect(),
        })
        .collect();
    Some((options, sections))
}

/// The recipe of a dumped section set (a local debug dump, not committed): for each pair of
/// extrudes that touch, how many of the upper one's values are not exactly the lower one's
/// though within 0.01 mm of one.
#[test]
#[ignore]
fn dumped_sections_share_corners() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../out/repro2/sections.json");
    let Some((o, sections)) = sections_from_dump(path) else { return };
    let r = stlr_core::recipe::build(&sections, o);
    let values = |e: &stlr_core::recipe::Extrude| -> Vec<f64> { e.loops.iter().flat_map(stlr_core::profile::loop_values).collect() };
    for a in &r.extrudes {
        for b in &r.extrudes {
            if (a.to - b.from).abs() > 1e-9 {
                continue;
            }
            let va = values(a);
            let near: Vec<f64> = values(b)
                .into_iter()
                .filter(|x| !va.contains(x) && va.iter().any(|y| (x - y).abs() <= 0.01))
                .collect();
            println!("{:.3}-{:.3} under {:.3}-{:.3}: {} near-miss values", a.from, a.to, b.from, b.to, near.len());
        }
    }
}

#[test]
#[ignore]
fn dumped_sections_paths() {
    use stlr_core::profile;
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../out/repro2/sections.json");
    let Some((o, sections)) = sections_from_dump(path) else { return };
    for s in &sections {
        let mut out = Vec::new();
        for lp in &s.loops {
            if lp.circle().is_some() {
                out.push("circle".to_string());
                continue;
            }
            let a = profile::snap_loop(lp, o.snap, o.moves, o.positions).is_some();
            let b = profile::grid_loop(lp, 1e-4, o.moves).is_some();
            let c = profile::snap_loop(lp, 0.0, o.moves, o.positions).is_some();
            let d = profile::anchor_loop(lp, &[], o.same, o.moves).is_some();
            out.push(format!("{}seg snap{} grid{} zero{} identity{}", lp.segs.len(), a as u8, b as u8, c as u8, d as u8));
        }
        println!("{:.3}-{:.3}: {}", s.from, s.to, out.join(" | "));
    }
}

#[test]
fn a_cross_hole_through_one_wall_of_a_tube_stops_in_the_bore() {
    // A turned tube, bore 8, with a 3 mm hole through its +X wall (outside 16) and a 2 mm hole
    // through its -Z wall (outside 12), exported at a chord of 0.02 mm (under the plugin's 1 MiB
    // file limit). Each is drilled from outside to the axis, not through the far wall (decision
    // 9-p3a.1).
    use stlr_core::recognise::{Part, Shape, hole};
    let mesh = load("tube-cross-holes");
    let model = stlr_core::faces::faces(&mesh);
    let blends = stlr_core::blends::blends(&mesh, &model);
    let sharp = stlr_core::sharp::sharp(&model, &blends, 0.05);
    let part = Part::new(&mesh, &model, &sharp, &blends, 0.05);
    let mut got: Vec<(f64, Option<f64>, [i64; 3])> = hole::holes(&part)
        .iter()
        .filter_map(|c| match &c.shape {
            // The radial holes; the bore along Y is a hole too, through all.
            Shape::Hole(h) if h.into[1].abs() < 0.5 => Some(((h.diameter * 100.0).round() / 100.0, h.depth, h.into.map(|v| v.round() as i64))),
            _ => None,
        })
        .collect();
    got.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert_eq!(got, [(2.0, Some(6.0), [0, 0, 1]), (3.0, Some(8.0), [-1, 0, 0])]);
}

#[test]
fn a_turned_shaft_with_two_flats_is_a_revolve_and_one_cut() {
    // A stepped shaft turned about Y (20 across, then 12) with two flats 16 apart along most of
    // its wider part, exported at a chord of 0.02 mm. A designer turns it and mills the flats; the
    // extrude reading (a disc, a flatted boss and a round boss) has more features, and weighed
    // against no footprint the turned base lost the tie before (decision 9-p3b.1).
    let mesh = load("shaft-flats");
    let (tree, _, _) = stlr_core::assemble::tree(&mesh, 0.05, u64::MAX, "Part");
    let kinds: Vec<(&str, &str)> = tree.kinds.iter().map(|(n, k)| (n.as_str(), *k)).collect();
    assert_eq!(kinds, [("Base", "revolve"), ("Step 1", "cut")]);
    assert!(tree.gaps.is_empty());
}
