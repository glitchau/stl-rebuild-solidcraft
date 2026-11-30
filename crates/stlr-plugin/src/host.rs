//! Thin wrappers over the host interfaces, so entries read as plain Rust.
#![allow(dead_code)] // Some are used only from the rebuild entry on.

use serde_json::Value;

use crate::craft::plugin::types::{FieldFailure, PluginError};
use crate::craft::plugin::{commands, control, files, folders, log};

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
