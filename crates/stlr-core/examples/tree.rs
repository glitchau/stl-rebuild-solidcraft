#![allow(clippy::expect_used)]
//! The designer tree the plugin would propose for an STL (M1a), without SolidCraft:
//! `cargo run --release --example tree -- FILE.stl [TOLERANCE] [--json]`.
//! Prints each feature with what it explains, and the gaps; with --json, one JSON line with the
//! feature kinds, counts and the Program.
use stlr_core::{assemble, mesh::Mesh, stl};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let path = args.get(1).expect("an STL path");
    let tol: f64 = args.get(2).and_then(|t| t.parse().ok()).unwrap_or(0.05);
    let soup = stl::parse(&std::fs::read(path).expect("read")).expect("parse");
    let mesh = Mesh::weld(&soup, 1e-9);
    // STLR_RING=r,h: which way round the Y axis the part has material at radius r, height h.
    if let Ok(v) = std::env::var("STLR_RING") {
        let n: Vec<f64> = v.split(',').filter_map(|x| x.parse().ok()).collect();
        let line: String = (0..72).map(|k| {
            let t = (5.0 * k as f64).to_radians();
            if mesh.contains([n[0] * t.cos(), n[1], n[0] * t.sin()]) { '#' } else { '.' }
        }).collect();
        println!("ring r {} h {}: {line}", n[0], n[1]);
    }
    // STLR_TURN=1: the face groups turning about the Y axis through the origin.
    let explain_turn = std::env::var("STLR_TURN").is_ok();
    // STLR_AXES=1: the axes and directions the axis finder gathers (T3 part 3).
    if std::env::var("STLR_AXES").is_ok() {
        let model = stlr_core::faces::faces_within(&mesh, u64::MAX);
        for a in stlr_core::axes::axes(&model, tol).iter().take(8) {
            println!("axis {:?} through {:?}: {} faces, {:.0} mm2 ({:.0} of tori)", a.dir, a.origin.map(|v| (v * 1e3).round() / 1e3), a.faces.len(), a.area, a.torus_area);
        }
        for d in stlr_core::axes::directions(&model).iter().take(6) {
            println!("direction {:?}: {} faces, {:.0} mm2", d.dir.map(|v| (v * 1e4).round() / 1e4), d.faces.len(), d.area);
        }
    }
    let budget = std::env::var("STLR_WORK").ok().and_then(|w| w.parse().ok()).unwrap_or(u64::MAX);
    let t0 = std::time::Instant::now();
    // STLR_SEARCH: the beam search's tree (T4 part 1) in place of `assemble`'s.
    let (tree, model, ncand) = if std::env::var("STLR_SEARCH").is_ok() {
        // STLR_SEARCH_WORK: the search's work budget (default `search::WORK`; 0: none).
        let work = std::env::var("STLR_SEARCH_WORK").ok().and_then(|w| w.parse().ok()).map_or(assemble::search::WORK, |w: u64| if w == 0 { u64::MAX } else { w });
        let (tree, model, cands, searched) = assemble::chosen_tree(&mesh, tol, budget, Some(work), "Part");
        let (off, used) = searched.unwrap_or((f64::INFINITY, 0));
        eprintln!("search: {off:.4} off by its own points, {used} work");
        // STLR_TIES: the design that ties with this one, if a run would ask which (issue #8).
        if std::env::var("STLR_TIES").is_ok() {
            let read = assemble::Reading::new(&mesh, tol, budget);
            let kinds = |t: &assemble::Tree| t.kinds.iter().map(|k| k.1).collect::<Vec<_>>().join(", ");
            eprintln!("near-tie: {}", read.near_tie(&tree, "Part").map_or("none".to_string(), |t| format!("{} | {}", kinds(&tree), kinds(&t))));
        }
        // STLR_REFUSE=id,id: the tree read again as when SolidCraft refuses those features;
        // STLR_REFUSE=each: every feature refused on its own.
        if let Ok(ids) = std::env::var("STLR_REFUSE") {
            let read = assemble::Reading::new(&mesh, tol, budget);
            let refusals: Vec<Vec<String>> = if ids == "each" { tree.program.features.iter().map(|f| vec![f.id.clone()]).collect() } else { vec![ids.split(',').map(str::to_string).collect()] };
            for refused in refusals {
                let mut without = Vec::new();
                let next = read.again(&tree, &refused, work, "Part", &mut without).map(|(t, _)| t);
                let off = next.as_ref().and_then(|t| stlr_core::evaluate::score(&t.program, &mesh, tol).ok()).map(|(c, _)| c.surface_share);
                println!("refused {refused:?}: candidates {without:?}, a nearer tree {off:.4?}: {:?}", next.map(|t| t.program.features.into_iter().map(|f| f.id).collect::<Vec<_>>()));
            }
        }
        (tree, model, cands.len())
    } else {
        assemble::tree(&mesh, tol, budget, "Part")
    };
    if explain_turn {
        for l in stlr_core::turn_faces::explain(&mesh, &model, [0.0; 3], [0.0, 1.0, 0.0], tol) {
            println!("{l}");
        }
    }
    if std::env::var("STLR_DEBUG").is_ok() {
        // The mesh the tree is read from: a thread's is pressed plain, and its faces are that mesh's.
        let mesh = assemble::Reading::new(&mesh, tol, budget).mesh;
        let blends = stlr_core::blends::blends(&mesh, &model);
        let sharp = stlr_core::sharp::sharp(&model, &blends, tol);
        let part = stlr_core::recognise::Part::new(&mesh, &model, &sharp, &blends, tol);
        println!("directions {:?}", stlr_core::recognise::directions(&part));
        for (i, f) in model.faces.iter().enumerate() {
            let loops: Vec<String> = sharp.loops[i].iter().map(|l| format!("{}[{}]", if l.outer { "o" } else { "i" }, l.edges.iter().map(|e| format!("{}{}{}", e.other, match e.kind { stlr_core::faces::EdgeKind::Convex => "+", stlr_core::faces::EdgeKind::Concave => "-", _ => "~" }, if e.restored { "r" } else { "" })).collect::<Vec<_>>().join(" "))).collect();
            println!("face {i} {} area {:.1} blend {:?} {:?} {}", f.kind(), f.area, sharp.blend_of[i].map(|b| &blends.blends[b].kind), f.surface.as_ref().map(|s| format!("{s:?}").chars().take(400).collect::<String>()), loops.join(" "));
        }
        for c in stlr_core::recognise::candidates(&part, 6) {
            let sh = match &c.shape { stlr_core::recognise::Shape::Prism(p) => format!("n {:?} sketch {:.3} to {:?} segs {} islands {} adds {}", p.frame.normal, p.sketch, p.to, p.outer.segs.len(), p.islands.len(), p.adds), stlr_core::recognise::Shape::Hole(h) => format!("{h:?}"), stlr_core::recognise::Shape::Shell(s) => format!("t {:.3} rims {:?} outer {:?} inner blends {:?}", s.thickness, s.rims, s.outer, s.inner_blends), stlr_core::recognise::Shape::Revolve(r) => format!("axis {:?} {:?} loops {:?}", r.origin, r.dir, r.loops.iter().map(|l| l.segs.len()).collect::<Vec<_>>()), stlr_core::recognise::Shape::Loft(l) => format!("n {:?} levels {:?} segs {:?} adds {}", l.frame.normal, l.levels, l.loops.iter().map(|l| l.segs.len()).collect::<Vec<_>>(), l.adds), stlr_core::recognise::Shape::Sweep(s) => format!("from {:?} along {:?} radii {:?} path {:?}", s.start, s.dir, s.radii, s.path) };
            println!("cand {:?} faces {:?} walls {:?} needs {:?} short {:?} {sh}", c.kind, c.faces, c.walls.iter().map(|w| (w.face, (w.lo * 100.0).round() / 100.0, (w.hi * 100.0).round() / 100.0)).collect::<Vec<_>>(), c.needs, c.short);
        }
    }
    let ms = t0.elapsed().as_secs_f64() * 1e3;
    let mut kinds = std::collections::BTreeMap::<&str, usize>::new();
    for (_, k) in &tree.kinds {
        *kinds.entry(k).or_default() += 1;
    }
    if args.iter().any(|a| a == "--json") {
        let gaps: Vec<serde_json::Value> = tree.gaps.iter().map(|g| serde_json::json!({"area": g.area, "kinds": g.kinds, "faces": g.faces.len(), "centre": g.centre})).collect();
        // The tree's fit both ways, by the tester (T3's offline measure).
        let score = match stlr_core::evaluate::score(&tree.program, &mesh, tol) {
            Ok((c, unknown)) => serde_json::json!({"surface_off": c.surface_share, "volume_off": c.volume_share, "missing_mm2": c.surface_missing, "extra_mm2": c.surface_extra, "missing_mm3": c.volume_missing, "extra_mm3": c.volume_extra, "unknown": unknown}),
            Err(e) => serde_json::json!({"error": e}),
        };
        println!("{}", serde_json::json!({"kinds": kinds, "features": tree.program.features.len(), "explained": tree.explained, "gaps": gaps, "candidates": ncand, "faces": model.faces.len(), "ms": ms, "score": score, "program": serde_json::from_str::<serde_json::Value>(&tree.program.to_json()).ok(), "check": tree.program.check().err()}));
        return;
    }
    println!("{} faces, {} candidates, {:.1} ms; explained {:.1}%", model.faces.len(), ncand, ms, 100.0 * tree.explained);
    if let Ok((c, unknown)) = stlr_core::evaluate::score(&tree.program, &mesh, tol) {
        println!("fit both ways: {:.2}% of the surface off ({:.0} mm2 missing, {:.0} extra), {:.2}% of the volume; {:.1}% of points unknown", 100.0 * c.surface_share, c.surface_missing, c.surface_extra, 100.0 * c.volume_share, 100.0 * unknown);
    }
    for f in &tree.program.features {
        let ex = f.explains.as_ref().map(|e| format!("{} faces, {:.1} mm2", e.faces.len(), e.area_mm2)).unwrap_or_default();
        let what = match &f.op {
            stlr_core::program::Op::Extrude { extent, operation, sketch } => format!("extrude {operation:?} {:?} {:?} on {:?} face {:?} loops {}", extent.distance, extent.direction, sketch.plane, sketch.face, sketch.loops.iter().map(|l| l.len().to_string()).collect::<Vec<_>>().join("+")),
            stlr_core::program::Op::Hole(h) => format!("hole x{} d {:?} depth {:?} cb {} cs {} tip {:?} pattern {}", h.at.len(), h.diameter, h.depth, h.counterbore.is_some(), h.countersink.is_some(), h.tip_angle, h.pattern.is_some()),
            stlr_core::program::Op::Fillet(fl) => format!("fillet {} edges r {:?}", fl.edges.len(), fl.radius),
            stlr_core::program::Op::Chamfer(c) => format!("chamfer {} edges d {:?}", c.edges.len(), c.distance),
            other => format!("{other:?}"),
        };
        println!("  {:12} {what}  [{ex}]", f.id);
    }
    for p in &tree.program.parameters {
        println!("  param {} = {}", p.name, p.value);
    }
    for g in &tree.gaps {
        println!("  gap {:.1} mm2, {} faces, {:?} at {:?}", g.area, g.faces.len(), g.kinds, g.centre.map(|v| (v * 100.0).round() / 100.0));
    }
    if let Err(e) = tree.program.check() {
        println!("  PROGRAM CHECK: {e:?}");
    }
}
