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

thread_local! {
    static ASK: std::cell::Cell<Option<Ask>> = const { std::cell::Cell::new(None) };
}

/// Asks `ask` from now on, on this thread; `None`: time is never up.
pub fn ask_with(ask: Option<Ask>) {
    ASK.with(|a| a.set(ask));
}

/// Whether `stage` must end now.
pub fn is_up(stage: Stage) -> bool {
    ASK.with(std::cell::Cell::get).is_some_and(|ask| ask(stage))
}
