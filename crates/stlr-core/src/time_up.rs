//! Whether the caller's time is up. SolidCraft stops a plugin that runs too long, and a stopped
//! run leaves nothing, so the longest stages end early as they do when their work budget is spent
//! (decision 315-p2.1). Nothing here reads a clock: the caller says when. Without one, time is
//! never up and every tree is the same on every computer.

/// A stage that can end early.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Fitting the face model.
    Faces,
    /// Looking for the nearest tree.
    Search,
    /// Adding to the nearest tree found, and cleaning it up.
    Finish,
}

/// Answers whether a stage must end now.
pub type Ask = fn(Stage) -> bool;
/// Hears which step of a stage begins, by a name for people who time the reading.
pub type Tell = fn(Stage, &'static str);

thread_local! {
    static ASK: std::cell::Cell<Option<Ask>> = const { std::cell::Cell::new(None) };
    static TELL: std::cell::Cell<Option<Tell>> = const { std::cell::Cell::new(None) };
}

/// Tells `tell` from now on, on this thread, of each step ([`at`]); `None`: nobody.
pub fn tell_with(tell: Option<Tell>) {
    TELL.with(|t| t.set(tell));
}

/// Says that `step` of `stage` begins, or goes on. Nothing is asked, so it never ends anything
/// early: a step that can't end early can still say that it's at work (decision 445-p6.1).
pub fn at(stage: Stage, step: &'static str) {
    if let Some(tell) = TELL.with(std::cell::Cell::get) {
        tell(stage, step);
    }
}

/// Asks `ask` from now on, on this thread; `None`: time is never up.
pub fn ask_with(ask: Option<Ask>) {
    ASK.with(|a| a.set(ask));
}

/// Whether `stage` must end now.
pub fn is_up(stage: Stage) -> bool {
    ASK.with(std::cell::Cell::get).is_some_and(|ask| ask(stage))
}

#[cfg(test)]
mod tests {
    use super::*;

    thread_local! {
        static HEARD: std::cell::RefCell<Vec<(Stage, &'static str)>> = const { std::cell::RefCell::new(Vec::new()) };
    }

    #[test]
    fn a_reading_says_its_steps_and_asks_nothing_by_it() {
        tell_with(Some(|stage, step| HEARD.with(|h| h.borrow_mut().push((stage, step)))));
        ask_with(None);
        let mut soup = crate::stl::Soup::default();
        // A 10 mm cube: each side two triangles.
        for (o, u, v) in [([0, 0, 0], [0, 1, 0], [1, 0, 0]), ([0, 0, 1], [1, 0, 0], [0, 1, 0]), ([0, 0, 0], [1, 0, 0], [0, 0, 1]), ([0, 1, 0], [0, 0, 1], [1, 0, 0]), ([0, 0, 0], [0, 0, 1], [0, 1, 0]), ([1, 0, 0], [0, 1, 0], [0, 0, 1])] {
            let at = |a: i32, b: i32| std::array::from_fn::<f64, 3, _>(|k| 10.0 * f64::from(o[k] + a * u[k] + b * v[k]));
            soup.triangles.push([at(0, 0), at(1, 0), at(1, 1)]);
            soup.triangles.push([at(0, 0), at(1, 1), at(0, 1)]);
        }
        let mesh = crate::mesh::Mesh::weld(&soup, 1e-9);
        let read = crate::assemble::Reading::new(&mesh, 0.05, u64::MAX);
        let (tree, _) = read.tree(Some(crate::assemble::search::WORK), "Body1", &[]);
        tell_with(None);
        assert_eq!(tree.program.features.len(), 1);
        let heard = HEARD.with(|h| std::mem::take(&mut *h.borrow_mut()));
        // Every stage says something, and the recognisers one by one.
        for stage in [Stage::Faces, Stage::Search, Stage::Finish] {
            assert!(heard.iter().any(|h| h.0 == stage), "{stage:?}");
        }
        assert!(heard.contains(&(Stage::Search, "holes")) && heard.contains(&(Stage::Search, "growing covers")));
        // Nobody listens any more.
        at(Stage::Faces, "faces");
        assert!(HEARD.with(|h| h.borrow().is_empty()));
    }
}
