#![allow(clippy::expect_used)]
//! An STL's face model (WP1.1): `cargo run --release --example faces -- FILE.stl [--json]`.
//! Prints each face's kind, triangle count, area and surface, or with --json the counts by kind,
//! or with --sag how far each face's facets lie from its surface.
use std::time::Instant;
use stlr_core::{faces, mesh::Mesh, stl};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let path = args.get(1).expect("an STL path");
    let soup = stl::parse(&std::fs::read(path).expect("read")).expect("parse");
    let mesh = Mesh::weld(&soup, 1e-9);
    let t = Instant::now();
    // STLR_WORK: a work budget, as the plugin uses (55000000).
    let model = match std::env::var("STLR_WORK").ok().and_then(|w| w.parse().ok()) {
        Some(budget) => faces::faces_within(&mesh, budget),
        None => faces::faces(&mesh),
    };
    let ms = t.elapsed().as_secs_f64() * 1e3;
    eprintln!("work {}", stlr_core::fit3d::work());
    // --slivers TOL: the faces narrower than TOL (twice their area over their boundary's length),
    // as the face model breaks other exporters' meshes into (DESIGN.md §4.1, T3 part 9).
    if let Some(tol) = args.iter().position(|a| a == "--slivers").and_then(|i| args.get(i + 1)).and_then(|t| t.parse::<f64>().ok()) {
        let mut face_of = vec![u32::MAX; mesh.triangles.len()];
        for (i, f) in model.faces.iter().enumerate() {
            for &t in &f.triangles {
                face_of[t as usize] = i as u32;
            }
        }
        let nb = mesh.neighbours();
        let mut rim = vec![0.0; model.faces.len()];
        for (t, ids) in mesh.triangles.iter().enumerate() {
            let f = face_of[t];
            if f == u32::MAX {
                continue;
            }
            for k in 0..3 {
                if nb[t][k].is_none_or(|o| face_of[o as usize] != f) {
                    let (a, b) = (mesh.vertices[ids[k] as usize], mesh.vertices[ids[(k + 1) % 3] as usize]);
                    rim[f as usize] += ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
                }
            }
        }
        let slivers: Vec<(usize, f64, f64)> = model.faces.iter().enumerate().filter_map(|(i, f)| {
            let w = 2.0 * f.area / rim[i].max(1e-12);
            (w < tol).then_some((i, w, f.area))
        }).collect();
        let area: f64 = slivers.iter().map(|s| s.2).sum();
        println!("{} faces, {} slivers under {tol} mm wide, {area:.1} mm2 of {:.1}", model.faces.len(), slivers.len(), model.faces.iter().map(|f| f.area).sum::<f64>());
        // What the recognisers read: the sharp model, whose loops leave out slivers. A run of a loop
        // that ends more than TOL from where the next one starts has a hole a sliver left.
        let blends = stlr_core::blends::blends(&mesh, &model);
        let sharp = stlr_core::sharp::sharp(&model, &blends, tol);
        let long = |p: &[[f64; 3]]| p.windows(2).map(|w| (0..3).map(|k| (w[1][k] - w[0][k]).powi(2)).sum::<f64>().sqrt()).sum::<f64>();
        let (mut along, mut broken) = (0, 0);
        for (f, ls) in model.loops.iter().enumerate().filter(|(f, _)| sharp.kept(*f as u32)) {
            for l in ls {
                let n = l.edges.len();
                for (k, e) in l.edges.iter().enumerate().filter(|(_, e)| sharp.sliver.get(e.other as usize) == Some(&true) && long(&e.points) > tol) {
                    along += 1;
                    let (before, after) = (&l.edges[(k + n - 1) % n], &l.edges[(k + 1) % n]);
                    let kept = sharp.loops[f].iter().flat_map(|l| &l.edges).any(|x| x.points.contains(&e.points[0]) && x.points.contains(&e.points[1]));
                    if !kept {
                        broken += 1;
                        let runs: Vec<String> = model.loops[e.other as usize].iter().flat_map(|l| &l.edges).map(|x| format!("{} {:.3} {:?}", x.other, long(&x.points), x.kind)).collect();
                        println!("  face {f} {} {:.1} mm2: {:.3} mm {:?} along sliver {} between {} {:?} and {} {:?}; it runs along {}", model.faces[f].kind(), model.faces[f].area, long(&e.points), e.kind, e.other, before.other, before.kind, after.other, after.kind, runs.join(", "));
                    }
                }
            }
        }
        let still: usize = sharp.loops.iter().flatten().flat_map(|l| &l.edges).filter(|e| slivers.iter().any(|s| s.0 == e.other as usize)).count();
        println!("sharp model: {still} runs along a sliver; {along} left out longer than {tol} mm, {broken} of them leave a hole in a loop");
        for (i, w, a) in slivers.iter().take(if args.iter().any(|a| a == "--all") { usize::MAX } else { 12 }) {
            println!("{i:5} {:9} {:5} tris {a:9.3} mm2 width {w:.4}", model.faces[*i].kind(), model.faces[*i].triangles.len());
        }
        return;
    }
    // --sag: how far each face's flat facets lie from its surface at their edges' middles, at most,
    // and the most degrees of the surface one edge spans as a chord. A surface through every corner
    // can still be far from the facets between them (#121).
    if args.iter().any(|a| a == "--sag") {
        for (i, f) in model.faces.iter().enumerate() {
            let Some(s) = &f.surface else { continue };
            let (mut far, mut turn) = (0.0f64, 0.0f64);
            for &t in &f.triangles {
                let c = mesh.corners(t as usize).expect("a triangle");
                for k in 0..3 {
                    let (a, b) = (c[k], c[(k + 1) % 3]);
                    let d = s.distance(std::array::from_fn(|k| 0.5 * (a[k] + b[k])));
                    let long = ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt();
                    (far, turn) = (far.max(d), turn.max(4.0 * (2.0 * d / long.max(1e-12)).atan().to_degrees()));
                }
            }
            println!("{i:4} {:9} {:6} tris {:10.3} mm2 sag {far:.4} mm over {turn:.1} deg  {:?}", f.kind(), f.triangles.len(), f.area, f.surface);
        }
        return;
    }
    if args.iter().any(|a| a == "--json") {
        let counts: Vec<String> = model.counts().iter().map(|(k, n)| format!("\"{k}\": {n}")).collect();
        let kind = |k: faces::EdgeKind| model.edges.iter().filter(|e| e.kind == k).count();
        println!(
            "{{\"faces\": {{{}}}, \"edges\": {{\"tangent\": {}, \"convex\": {}, \"concave\": {}}}, \"corners\": {}, \"ms\": {ms:.1}, \"triangles\": {}}}",
            counts.join(", "),
            kind(faces::EdgeKind::Tangent),
            kind(faces::EdgeKind::Convex),
            kind(faces::EdgeKind::Concave),
            model.corners.len(),
            mesh.triangles.len()
        );
        return;
    }
    println!("{} triangles, {} faces in {ms:.1} ms, eps {:.2e} mm", mesh.triangles.len(), model.faces.len(), faces::eps(&mesh));
    for (k, n) in model.counts() {
        println!("  {k}: {n}");
    }
    println!("  {} edges, {} corners", model.edges.len(), model.corners.len());
    for (i, f) in model.faces.iter().enumerate() {
        println!("{i:4} {:9} {:6} tris {:10.3} mm2  {:?}", f.kind(), f.triangles.len(), f.area, f.surface);
    }
}
