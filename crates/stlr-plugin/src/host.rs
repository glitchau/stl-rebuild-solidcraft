//! Thin wrappers over the host interfaces, so entries read as plain Rust.
#![allow(dead_code)] // Some are used only from the rebuild entry on.

use serde_json::Value;

use crate::craft::plugin::types::{FieldFailure, PluginError};
use crate::craft::plugin::{commands, control, files, log};

/// The install-time folder grant the STL files are read from.
pub const STL_GRANT: &str = "stl";

pub fn invalid(field: &str, reason: impl ToString) -> PluginError {
    PluginError::InvalidInput(FieldFailure { field: field.into(), reason: reason.to_string() })
}

/// Run a SolidCraft command and parse its JSON reply.
pub fn run(command: &str, args: &Value) -> Result<Value, PluginError> {
    let reply = commands::run(command, &args.to_string())?;
    serde_json::from_str(&reply).map_err(|e| {
        PluginError::CommandFailed(crate::craft::plugin::types::CommandFailure {
            command: command.into(),
            reason: format!("its reply is not JSON: {e}"),
        })
    })
}

/// A file from the STL folder grant, by its path relative to that folder.
pub fn read_stl(path: &str) -> Result<Vec<u8>, PluginError> {
    let path = path.trim().trim_start_matches(['/', '\\']);
    if path.is_empty() {
        return Err(invalid("file", "name the STL file, as a path inside the STL folder"));
    }
    files::read_file(STL_GRANT, path)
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
