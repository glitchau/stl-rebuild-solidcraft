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
/// The plugin's own time after which the face model ends, and after which no more trees are
/// looked for, in seconds (decision 315-p2.1). The rest is for building and checking.
const FACES_S: u64 = 240;
const SEARCH_S: u64 = 360;
const _: () = assert!(FACES_S < SEARCH_S && SEARCH_S < JOB_S);

/// The plugin's own time, by SolidCraft's clock.
#[derive(Clone, Copy)]
struct Own {
    /// The whole seconds before `since`.
    spent: u64,
    /// When the plugin's code last went on.
    since: u64,
    /// Whether a stage was ended early.
    cut: bool,
}

impl Own {
    const fn new(now: u64) -> Own {
        Own { spent: 0, since: now, cut: false }
    }
    fn at(self, now: u64) -> u64 {
        self.spent + now.saturating_sub(self.since)
    }
    /// A command that began at `from` ended at `to`: that time isn't the plugin's.
    fn without(self, from: u64, to: u64) -> Own {
        Own { spent: self.at(from), since: to, ..self }
    }
}

/// Whether a stage must end when the plugin's own code has run for `own` seconds.
fn over(stage: Stage, own: u64) -> bool {
    own >= match stage {
        Stage::Faces => FACES_S,
        Stage::Search => SEARCH_S,
    }
}

thread_local! {
    static OWN: std::cell::Cell<Own> = const { std::cell::Cell::new(Own::new(0)) };
}

/// Starts the time of a job. Without the clock permission the clock stands still, and time is
/// never up.
pub fn start_job() {
    OWN.with(|o| o.set(Own::new(clock::now())));
    stlr_core::time_up::ask_with(Some(is_late));
}

/// Whether `stage` must end now, or not begin.
pub fn is_late(stage: Stage) -> bool {
    OWN.with(|o| {
        let own = o.get();
        let late = over(stage, own.at(clock::now()));
        o.set(Own { cut: own.cut || late, ..own });
        late
    })
}

/// Why the design may be less than it could be, once a stage was ended early.
pub fn cut_short() -> Option<String> {
    OWN.with(std::cell::Cell::get).cut.then(|| {
        format!("reading the STL was cut short: SolidCraft stops a plugin after {JOB_S} s of its own work, and this computer needed more than {FACES_S} s. This is the best design found by then, and its gaps say what is missing")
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

pub fn progress(fraction: f32, message: &str) {
    control::progress(fraction, message);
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
        let late = |s| (over(Stage::Faces, s), over(Stage::Search, s));
        assert_eq!([late(0), late(FACES_S), late(SEARCH_S)], [(false, false), (true, false), (true, true)]);
    }
}
