//! Thin wrappers over the host interfaces, so entries read as plain Rust.
#![allow(dead_code)] // Some are used only from the rebuild entry on.

use serde_json::Value;

use crate::craft::plugin::types::{FieldFailure, PluginError};
use crate::craft::plugin::{clock, commands, control, files, folders, log};
use stlr_core::time_up::Stage;

/// The install-time folder grant the STL files are read from.
pub const STL_GRANT: &str = "stl";

pub fn invalid(field: &str, reason: impl ToString) -> PluginError {
    PluginError::InvalidInput(FieldFailure { field: field.into(), reason: reason.to_string() })
}

/// How long SolidCraft lets a job's own code run, in seconds. Its commands' time doesn't count.
const JOB_S: u64 = 600;
/// The plugin's own time after which the face model ends, after which no more trees are looked
/// for, and after which the nearest is no longer added to, in seconds (decision 315-p2.1). The
/// rest is for building and checking. A test build with a small `JOB_S` acts like a slow computer.
const FACES_S: u64 = JOB_S * 2 / 5;
const SEARCH_S: u64 = JOB_S * 3 / 5;
const FINISH_S: u64 = JOB_S * 7 / 10;
/// The same for a job that only reads: it has nothing to build or check (decision 383-p4.1). The
/// face model ends when a rebuild's does, so that `build` finds the same faces.
const READ_SEARCH_S: u64 = JOB_S * 17 / 20;
const READ_FINISH_S: u64 = JOB_S * 19 / 20;

/// What a job is for.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Job {
    /// It only reads the STL.
    Read,
    /// It reads the STL and builds what it found.
    Rebuild,
    /// It builds what it was given.
    Build,
}

/// The plugin's own time, by SolidCraft's clock.
#[derive(Clone, Copy)]
struct Own {
    /// The whole seconds before `since`.
    spent: u64,
    /// When the plugin's code last went on.
    since: u64,
    /// Whether a stage was ended early.
    cut: bool,
    /// Whether one was because of the memory ([`crate::heap`]).
    full: bool,
    /// When the body being read began, and how many are still to read, it among them.
    body: (u64, u64),
    job: Job,
}

impl Own {
    const fn new(now: u64) -> Own {
        Own { spent: 0, since: now, cut: false, full: false, body: (0, 1), job: Job::Rebuild }
    }
    fn at(self, now: u64) -> u64 {
        self.spent + now.saturating_sub(self.since)
    }
    /// A command that began at `from` ended at `to`: that time isn't the plugin's.
    fn without(self, from: u64, to: u64) -> Own {
        Own { spent: self.at(from), since: to, ..self }
    }
}

/// Whether a stage must end when the plugin's own code has run for `own` seconds. Of several
/// bodies, each has an equal share of the time left when it begins.
fn over(stage: Stage, own: u64, body: (u64, u64), reads: bool) -> bool {
    own >= until(stage, body, reads)
}

/// The plugin's own time at which a stage must end, for a body that began at `from` with `left`
/// still to read.
fn until(stage: Stage, (from, left): (u64, u64), reads: bool) -> u64 {
    let limit = match stage {
        Stage::Faces => FACES_S,
        Stage::Search if reads => READ_SEARCH_S,
        Stage::Finish if reads => READ_FINISH_S,
        Stage::Search => SEARCH_S,
        Stage::Finish => FINISH_S,
    };
    from.min(limit) + limit.saturating_sub(from) / left.max(1)
}

/// The next of several bodies begins, with `left` still to read, it among them.
pub fn next_body(left: usize) {
    OWN.with(|o| {
        let own = o.get();
        o.set(Own { body: (own.at(clock::now()), left as u64), ..own });
    });
}

thread_local! {
    static OWN: std::cell::Cell<Own> = const { std::cell::Cell::new(Own::new(0)) };
    /// The reading's stage and second told last.
    static TOLD: std::cell::Cell<Option<(Stage, u64)>> = const { std::cell::Cell::new(None) };
    /// How far the bar is, and the body of several being made (its place from 0, and how many).
    static BAR: std::cell::Cell<(f32, usize, usize)> = const { std::cell::Cell::new((0.0, 0, 1)) };
}

/// Starts the time of a job. Without the clock permission the clock stands still, and time is
/// never up.
pub fn start_job(job: Job) {
    OWN.with(|o| o.set(Own { job, ..Own::new(clock::now()) }));
    stlr_core::time_up::ask_with(Some(late_and_told));
    stlr_core::time_up::tell_with(Some(|stage, _| tell(stage, clock::now())));
}

/// SolidCraft's clock, in whole seconds; it stands still without the clock permission.
pub fn now() -> u64 {
    clock::now()
}

/// Whether `stage` must end now, or not begin.
pub fn is_late(stage: Stage) -> bool {
    late_at(stage, clock::now())
}

/// The same, for the reading: it asks all the time, so it also says how far it is.
fn late_and_told(stage: Stage) -> bool {
    let now = clock::now();
    tell(stage, now);
    late_at(stage, now)
}

/// Moves the bar to where the reading is at `now`, in `stage`.
fn tell(stage: Stage, now: u64) {
    let own = OWN.with(std::cell::Cell::get);
    let (fraction, message) = reading_bar(stage, own.at(now).saturating_sub(own.body.0));
    // Once a second is enough, and a new stage at once.
    if TOLD.with(|t| t.replace(Some((stage, now)))) != Some((stage, now)) {
        progress(fraction, message);
    }
}

/// Where the bar stands in a stage of the reading, `secs` into the body's reading, and what it
/// says. Nobody knows beforehand how long it takes, so the bar slows down as it goes: it is half
/// way through a stage's share after `HALF_WAY_S` (decision 445-p4.1).
fn reading_bar(stage: Stage, secs: u64) -> (f32, &'static str) {
    let (from, to, message) = match stage {
        Stage::Faces => (0.02, 0.2, "Finding the faces"),
        Stage::Search => (0.2, 0.45, "Finding the features"),
        Stage::Finish => (0.45, BUILD, "Finishing the design"),
    };
    (from + (to - from) * secs as f32 / (secs as f32 + HALF_WAY_S), message)
}

/// The reading of an ordinary part is over in about this many seconds.
const HALF_WAY_S: f32 = 15.0;

/// Where the reading ends and the building begins on the bar.
pub const BUILD: f32 = 0.5;

fn late_at(stage: Stage, now: u64) -> bool {
    let full = crate::heap::is_full();
    OWN.with(|o| {
        let own = o.get();
        let late = full || over(stage, own.at(now), own.body, own.job == Job::Read);
        o.set(Own { cut: own.cut || late, full: own.full || full, ..own });
        late
    })
}

/// Whether a rebuild's reading ended early, so that a job of its own could find more: it has more
/// time, but no more memory.
pub fn wants_a_reading() -> bool {
    let own = OWN.with(std::cell::Cell::get);
    own.cut && !own.full && own.job == Job::Rebuild
}

/// Why, when it was the memory.
const MEMORY_SHORT: &str = "reading the STL was cut short: it took most of the memory this plugin asks SolidCraft for (512 MiB). This is the best design found by then, and its gaps say what is missing. The same part exported from CAD with a coarser tolerance has fewer triangles, and needs less";

/// Why the design may be less than it could be, once a stage was ended early.
pub fn cut_short() -> Option<String> {
    let own = OWN.with(std::cell::Cell::get);
    if own.full {
        return Some(MEMORY_SHORT.to_string());
    }
    let next = if wants_a_reading() {
        ". To read it for longer, run Read STL only (`read`), a job that only reads, and then `build` with the `reading` it gives: that takes this design out and builds the one it found"
    } else {
        ""
    };
    own.cut.then(|| {
        format!("reading the STL was cut short: SolidCraft stops a plugin after {JOB_S} s of its own work, and this STL needs more than that on this computer. This is the best design found in time, and its gaps say what is missing{next}")
    })
}

/// Run a SolidCraft command and parse its JSON reply.
pub fn run(command: &str, args: &Value) -> Result<Value, PluginError> {
    let from = clock::now();
    let reply = commands::run(command, &args.to_string());
    OWN.with(|o| o.set(o.get().without(from, clock::now())));
    let reply = reply?;
    serde_json::from_str(&reply).map_err(|e| {
        PluginError::CommandFailed(crate::craft::plugin::types::CommandFailure {
            command: command.into(),
            reason: format!("its reply is not JSON: {e}"),
        })
    })
}

/// The dialog field that names the STL folder for one run.
pub const FOLDER_FIELD: &str = "folder";
/// The most a binary or ASCII STL may be: about 2 million triangles.
const MAX_STL_BYTES: u64 = 256 * 1024 * 1024;
/// SolidCraft reads at most 1 MiB per call.
const CHUNK: u32 = 1024 * 1024;

/// The STL's bytes, by its path relative to its folder: from the `folder` field when it is set
/// (read in 1 MiB parts, so any size works), else from the install-time `stl` grant (SolidCraft
/// reads at most 1 MiB that way).
pub fn read_stl(path: &str, folder: Option<&str>) -> Result<Vec<u8>, PluginError> {
    let path = path.trim().trim_start_matches(['/', '\\']);
    if path.is_empty() {
        return Err(invalid("file", "name the STL file, as a path inside the STL folder"));
    }
    if folder.is_none() {
        return files::read_file(STL_GRANT, path);
    }
    let size = folders::size(FOLDER_FIELD, path)?.ok_or_else(|| invalid("file", "no such file in the STL folder"))?;
    if size > MAX_STL_BYTES {
        return Err(invalid("file", format!("the file is {size} bytes; this plugin reads at most {MAX_STL_BYTES}")));
    }
    let mut bytes = Vec::with_capacity(usize::try_from(size).unwrap_or(0));
    while (bytes.len() as u64) < size {
        let part = folders::read(FOLDER_FIELD, path, bytes.len() as u64, CHUNK)?;
        if part.is_empty() {
            break;
        }
        bytes.extend_from_slice(&part);
    }
    Ok(bytes)
}

/// Says how far the run is: `fraction` of the whole, or of the body being made ([`of_bodies`]).
/// The bar never goes back, though a part may be read or built a second time.
pub fn progress(fraction: f32, message: &str) {
    let (told, k, count) = BAR.with(std::cell::Cell::get);
    let at = bar(told, fraction, k, count);
    BAR.with(|b| b.set((at, k, count)));
    if count > 1 {
        control::progress(at, &format!("Body {} of {count}: {message}", k + 1));
    } else {
        control::progress(at, message);
    }
}

fn bar(told: f32, fraction: f32, k: usize, count: usize) -> f32 {
    ((k as f32 + fraction.clamp(0.0, 1.0)) / count.max(1) as f32).max(told)
}

/// From now on the progress is that of body `k` (from 0) of `count`.
pub fn of_bodies(k: usize, count: usize) {
    BAR.with(|b| b.set((b.get().0, k, count)));
}

pub fn cancelled() -> bool {
    control::cancelled()
}

pub fn info(message: &str) {
    log::log(log::Level::Info, message);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_commands_time_is_not_the_plugins() {
        // 30 s of its own, a command of 500 s, and 10 s more.
        let own = Own::new(1000).without(1030, 1530);
        assert_eq!(own.at(1540), 40);
        // A clock that stands still.
        assert_eq!(Own::new(0).without(0, 0).at(0), 0);
    }

    #[test]
    fn the_face_model_ends_before_the_search() {
        let late = |s| [Stage::Faces, Stage::Search, Stage::Finish].map(|stage| over(stage, s, (0, 1), false));
        assert_eq!([late(0), late(FACES_S), late(SEARCH_S), late(FINISH_S)], [[false; 3], [true, false, false], [true, true, false], [true; 3]]);
    }

    #[test]
    fn a_job_that_only_reads_searches_longer() {
        let late = |s| [Stage::Faces, Stage::Search, Stage::Finish].map(|stage| over(stage, s, (0, 1), true));
        assert_eq!([late(FACES_S), late(FINISH_S), late(READ_SEARCH_S), late(READ_FINISH_S)], [[true, false, false], [true, false, false], [true, true, false], [true; 3]]);
    }

    #[test]
    fn the_bar_goes_on_through_the_reading() {
        let at = |stage, secs| reading_bar(stage, secs).0;
        assert!(at(Stage::Faces, 0) >= 0.02 && at(Stage::Faces, FACES_S) <= at(Stage::Search, 0));
        assert!(at(Stage::Search, SEARCH_S) <= at(Stage::Finish, 0) && at(Stage::Finish, 10 * FINISH_S) <= BUILD);
        // It can be seen to move, though the stage may take minutes.
        assert!(at(Stage::Faces, 10) - at(Stage::Faces, 0) >= 0.05);
    }

    #[test]
    fn the_bar_never_goes_back() {
        assert_eq!([bar(0.0, 0.5, 0, 1), bar(0.8, 0.5, 0, 1), bar(0.0, 0.5, 1, 2)], [0.5, 0.8, 0.75]);
        assert_eq!(bar(0.5, 0.1, 1, 2), 0.55, "the second body goes on where the first ended");
    }

    #[test]
    fn each_body_has_its_share_of_the_time() {
        // Two bodies: the first may take half, the second what is left.
        assert!(!over(Stage::Search, SEARCH_S / 2 - 1, (0, 2), false) && over(Stage::Search, SEARCH_S / 2, (0, 2), false));
        assert!(!over(Stage::Search, SEARCH_S - 1, (SEARCH_S / 2, 1), false) && over(Stage::Search, SEARCH_S, (SEARCH_S / 2, 1), false));
        // One that begins past a stage's time has none for it.
        assert!(over(Stage::Faces, FACES_S + 10, (FACES_S + 10, 1), false));
    }
}
