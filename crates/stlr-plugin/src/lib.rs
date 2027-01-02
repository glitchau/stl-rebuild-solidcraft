//! The STL Rebuild plugin component: SolidCraft calls `execute` with an entry name and its
//! parameters; the analysis lives in `stlr-core`, this crate only talks to the host.

wit_bindgen::generate!({ path: "wit", world: "stl-rebuild" });

mod amounts;
mod blend_build;
mod builder;
mod choices;
mod compare;
mod designer;
mod dimensions;
mod edge_sets;
mod entries;
mod features;
mod flex;
mod form;
mod group;
mod heap;
mod host;
mod intent;
mod marks;
mod mended;
mod multi;
mod other_unit;
mod others;
mod reading;
mod rebuild;
mod recheck;
mod round_sets;
mod rounds;
mod same_mesh;
mod sides;
mod tries;
mod turned;

use craft::plugin::types::PluginError;
use exports::craft::plugin::dialog_provider::Guest as Dialog;
use exports::craft::plugin::entry::Guest;

struct Plugin;

impl Dialog for Plugin {
    fn update_fields(_entry: String, values: String) -> Result<String, PluginError> {
        let values: serde_json::Value = serde_json::from_str(&values).map_err(|e| host::invalid("values", e))?;
        Ok(form::fields(&values)?.to_string())
    }
}

impl Guest for Plugin {
    fn execute(entry: String, params: String) -> Result<String, PluginError> {
        let params: serde_json::Value =
            serde_json::from_str(&params).map_err(|e| host::invalid("params", e))?;
        // `analyse` and `help` are no jobs: they have SolidCraft's short limit, and build nothing.
        if !matches!(entry.as_str(), "help" | "analyse") {
            host::start_job(match entry.as_str() {
                "read" => host::Job::Read,
                "build" | "check" => host::Job::Build,
                _ => host::Job::Rebuild,
            });
        }
        form::needs_folder(&params)?;
        let mut reply = match entry.as_str() {
            "help" => entries::help(),
            "analyse" => entries::analyse(&params)?,
            "rebuild" => rebuild::rebuild(&params)?,
            "read" => reading::read(&params)?,
            "rebuild-mesh" => rebuild::rebuild_mesh(&params)?,
            "choose" => choices::choose(&params)?,
            "units" => other_unit::read_again(&params)?,
            "build" => rebuild::build(&params)?,
            "check" => recheck::check(&params)?,
            _ => return Err(host::invalid("entry", format!("no entry `{entry}`"))),
        };
        mended::tell(&mut reply);
        form::remember(&params)?;
        Ok(reply.to_string())
    }
}

export!(Plugin);
