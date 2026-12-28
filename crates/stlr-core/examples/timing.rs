#![allow(clippy::expect_used, clippy::cast_precision_loss)]
//! Where the reading of an STL spends its time, step by step (#424 part 3):
//! `cargo run --release --example timing -- FILE.stl …`. For each STL: the whole reading, then each
//! step that takes at least 1% of it, the longest first. A step's time runs until the next begins.
use std::cell::RefCell;
use std::time::{Duration, Instant};
use stlr_core::assemble::{Reading, search};
use stlr_core::time_up::{Stage, tell_with};

type Step = (Stage, &'static str);

/// The step at work and since when, each step's time and its longest wait between two calls.
struct Times {
    now: Option<(Step, Instant)>,
    steps: Vec<(Step, Duration, Duration)>,
}

thread_local! {
    static TIMES: RefCell<Times> = const { RefCell::new(Times { now: None, steps: Vec::new() }) };
}

fn told(stage: Stage, name: &'static str) {
    TIMES.with(|t| t.borrow_mut().go(Some((stage, name))));
}

impl Times {
    fn go(&mut self, to: Option<Step>) {
        let at = Instant::now();
        if let Some((step, from)) = self.now.take() {
            let took = at - from;
            match self.steps.iter_mut().find(|s| s.0 == step) {
                Some(s) => (s.1, s.2) = (s.1 + took, s.2.max(took)),
                None => self.steps.push((step, took, took)),
            }
        }
        self.now = to.map(|s| (s, at));
    }
}

fn main() {
    tell_with(Some(told));
    for path in std::env::args().skip(1) {
        let mesh = stlr_core::mesh::Mesh::weld(&stlr_core::stl::parse(&std::fs::read(&path).expect("read")).expect("parse"), 1e-9);
        let tol = 0.05;
        let from = Instant::now();
        let read = Reading::new(&mesh, tol, u64::MAX);
        let _ = read.tree(Some(search::WORK), "Body1", &[]);
        let all = from.elapsed();
        let steps = TIMES.with(|t| {
            let mut t = t.borrow_mut();
            t.go(None);
            std::mem::take(&mut t.steps)
        });
        let name = std::path::Path::new(&path).file_stem().unwrap_or_default().to_string_lossy();
        println!("{name}: {:.1} s, {} triangles, {} faces, {} candidates", all.as_secs_f64(), mesh.triangles.len(), read.model.faces.len(), read.candidates.len());
        let mut steps = steps;
        steps.sort_by_key(|s| std::cmp::Reverse(s.1));
        for ((stage, step), took, longest) in steps.into_iter().filter(|s| s.1.as_secs_f64() >= 0.01 * all.as_secs_f64()) {
            println!("  {:6.2} s  {:<8} {step} (at most {:.2} s without a word)", took.as_secs_f64(), format!("{stage:?}"), longest.as_secs_f64());
        }
    }
}
