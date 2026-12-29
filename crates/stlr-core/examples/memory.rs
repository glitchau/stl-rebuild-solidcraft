#![allow(clippy::expect_used)]
//! The most memory each step of a reading holds, largest first:
//! `cargo run --release -p stlr-core --example memory -- FILE.stl [TOLERANCE] [--all]`.
//!
//! The steps are those the reading tells of (`time_up::at`): the face model, the blends, the sharp
//! model, the search and the clean-up. A step's peak is the most that was held at once from its
//! start to the next step's, with everything earlier steps still keep. "Kept" is what is held when
//! it ends. `--all` prints every step in place of the three largest peaks.
//!
//! These are 64-bit numbers of the heap alone. In SolidCraft the plugin has 32-bit indices, and
//! memory that was once taken is never given back, so `usage.memory_peak_bytes` in a reply differs.
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use stlr_core::{assemble, mesh::Mesh, stl, time_up};

struct Count;
static NOW: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);
// SAFETY: every call goes on to the system's allocator with what it was given.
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

/// One step: its name, how often it came, the most held during it and what was left at its end.
struct Step {
    name: String,
    times: usize,
    peak: usize,
    kept: usize,
}

/// The steps so far, and the name of the one at work.
static STEPS: Mutex<(Vec<Step>, String)> = Mutex::new((Vec::new(), String::new()));

/// Ends the step at work, and begins `next`.
fn begin(next: &str) {
    let (peak, kept) = (PEAK.load(Relaxed), NOW.load(Relaxed));
    if let Ok(mut steps) = STEPS.lock() {
        let name = std::mem::replace(&mut steps.1, next.to_string());
        if let Some(s) = steps.0.iter_mut().find(|s| s.name == name) {
            s.times += 1;
            s.peak = s.peak.max(peak);
            s.kept = kept;
        } else if !name.is_empty() {
            steps.0.push(Step { name, times: 1, peak, kept });
        }
    }
    PEAK.store(NOW.load(Relaxed), Relaxed);
}

fn mib(n: usize) -> f64 {
    n as f64 / 1_048_576.0
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let all = args.iter().any(|a| a == "--all");
    let mut plain = args.iter().filter(|a| !a.starts_with("--"));
    let path = plain.next().expect("an STL path");
    let tol: f64 = plain.next().and_then(|t| t.parse().ok()).unwrap_or(0.05);

    begin("reading the file");
    let bytes = std::fs::read(path).expect("read");
    let soup = stl::parse(&bytes).expect("parse");
    drop(bytes);
    begin("welding");
    let mesh = Mesh::weld(&soup, 1e-9);
    let count = soup.triangles.len();
    drop(soup);
    time_up::tell_with(Some(|stage, step| begin(&format!("{stage:?}: {step}"))));
    begin("before the faces");
    let read = assemble::Reading::new(&mesh, tol, u64::MAX);
    let _ = read.tree(Some(assemble::search::WORK), "Part", &[]);
    time_up::tell_with(None);
    begin("");

    let mut steps = STEPS.lock().expect("no step panicked");
    println!("{count} triangles");
    if !all {
        steps.0.sort_by_key(|s| std::cmp::Reverse(s.peak));
        steps.0.truncate(3);
    }
    for s in &steps.0 {
        println!("{:<34} x{:<5} peak {:>7.1} MiB  kept {:>7.1} MiB", s.name, s.times, mib(s.peak), mib(s.kept));
    }
}
