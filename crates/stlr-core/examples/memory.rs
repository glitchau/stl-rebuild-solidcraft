#![allow(clippy::expect_used, clippy::unwrap_used)]
//! Peak heap per analysis stage: `cargo run --release --example memory -- FILE.stl`.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use stlr_core::{mesh::Mesh, prism, stl};

struct Count;
static NOW: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let n = NOW.fetch_add(l.size(), Relaxed) + l.size();
        PEAK.fetch_max(n, Relaxed);
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        NOW.fetch_sub(l.size(), Relaxed);
        unsafe { System.dealloc(p, l) }
    }
}
#[global_allocator]
static A: Count = Count;

fn mb(n: usize) -> String {
    format!("{:.1} MB", n as f64 / 1048576.0)
}
fn stage(name: &str) {
    println!("{name:<16} now {:>9}  peak {:>9}", mb(NOW.load(Relaxed)), mb(PEAK.load(Relaxed)));
}

fn main() {
    let path = std::env::args().nth(1).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    stage("read");
    let soup = stl::parse(&bytes).unwrap();
    stage("parse");
    drop(bytes);
    let mesh = Mesh::weld(&soup, 1e-9);
    stage("weld");
    drop(soup);
    stage("soup dropped");
    let _ = mesh.stats();
    stage("stats");
    let dirs = prism::directions(&mesh);
    stage("directions");
    let _ = prism::best_with_rounds(&mesh, 1e-4, 0.9999);
    stage("best_with_rounds");
    let _ = prism::cover(&mesh, 3);
    let p = prism::slabs(&mesh, dirs[0].clone(), 1e-4);
    let _ = prism::fit_with_rounds(&mesh, &p);
    stage("cover/slabs/fit");
}
