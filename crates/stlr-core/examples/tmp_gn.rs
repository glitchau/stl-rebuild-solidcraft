use stlr_core::{faces, mesh::Mesh, stl, thread};
fn main() {
    let p = std::env::args().nth(1).unwrap();
    let raw = Mesh::weld(&stl::parse(&std::fs::read(p).unwrap()).unwrap(), 1e-9);
    let th = thread::threads(&raw, 0.05);
    let mesh = thread::nominal(&raw, &th, 0.05);
    let m = faces::faces(&mesh);
    let s = mesh.stats();
    println!("closed {} tris {} raw {}; thread {:?}", s.closed(), mesh.triangles.len(), raw.triangles.len(), th.iter().map(|t| (t.major, t.minor, t.start, t.end, t.triangles.len())).collect::<Vec<_>>());
    let q = |v: [f64; 3]| ((v[0].hypot(v[2]) * 1e4).round() / 1e4, (v[1] * 1e4).round() / 1e4, (v[2].atan2(v[0]).to_degrees() * 100.0).round() / 100.0);
    for f in m.faces.iter().filter(|f| f.triangles.len() < 3 && f.area < 1.0) {
        for &t in &f.triangles {
            println!("{:?}", mesh.triangles[t as usize].map(|v| (v, q(mesh.vertices[v as usize]))));
            let c = mesh.triangles[t as usize];
            for r in raw.triangles.iter().filter(|r| r.iter().filter(|v| c.contains(v)).count() >= 2) {
                println!("    raw {:?}", r.map(|v| (v, q(raw.vertices[v as usize]))));
            }
        }
    }
}
