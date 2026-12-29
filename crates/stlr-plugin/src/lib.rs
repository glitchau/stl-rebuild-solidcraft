//! The STL Rebuild plugin component: SolidCraft calls `execute` with an entry name and its
//! parameters; the analysis lives in `stlr-core`, this crate only talks to the host.

wit_bindgen::generate!({ path: "wit", world: "stl-rebuild" });

mod amounts;
mod blend_build;
mod builder;
mod choices;
mod designer;
mod dimensions;
mod edge_sets;
mod entries;
mod features;
mod flex;
mod group;
mod host;
mod intent;
mod marks;
mod mended;
mod multi;
mod reading;
mod rebuild;
mod round_sets;
mod rounds;
mod same_mesh;
mod tries;
mod turned;

use craft::plugin::types::PluginError;
use exports::craft::plugin::entry::Guest;

struct Plugin;

impl Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        let params: serde_json::Value =
            serde_json::from_str(&params).map_err(|e| host::invalid("params", e))?;
        // `analyse` and `help` are no jobs: they have SolidCraft's short limit, and build nothing.
        if !matches!(entry.as_str(), "help" | "analyse") {
            host::start_job(match entry.as_str() {
                "read" => host::Job::Read,
                "build" => host::Job::Build,
                _ => host::Job::Rebuild,
            });
        }
        let mut reply = match entry.as_str() {
            "help" => entries::help(),
            "analyse" => entries::analyse(&params)?,
            "rebuild" => rebuild::rebuild(&params)?,
            "read" => reading::read(&params)?,
            "rebuild-mesh" => rebuild::rebuild_mesh(&params)?,
            "choose" => choices::choose(&params)?,
            "build" => rebuild::build(&params)?,
            _ => return Err(host::invalid("entry", format!("no entry `{entry}`"))),
        };
        mended::tell(&mut reply);
        Ok(reply.to_string())
    }
}

export!(Plugin);
