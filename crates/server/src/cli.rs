//! The command line: no arguments serves; `read-models rebuild` rebuilds.

use std::ffi::OsString;

use clap::{Arg, ArgAction, ArgGroup, ArgMatches, Command};
use muninn_shared::store::read_models::Selection;

/// What the person asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Invocation {
    /// Run the HTTP server.
    Serve,
    /// Rebuild read models, with the server stopped.
    Rebuild(Selection),
}

fn rebuild_command() -> Command {
    Command::new("rebuild")
        .about("Reset read models and replay every event; stop the server first")
        .arg(Arg::new("name").help("The read model to rebuild"))
        .arg(
            Arg::new("all")
                .long("all")
                .action(ArgAction::SetTrue)
                .help("Rebuild every read model"),
        )
        .group(ArgGroup::new("which").args(["name", "all"]).required(true))
}

fn command() -> Command {
    let read_models = Command::new("read-models")
        .about("Tables derived from the events")
        .subcommand_required(true)
        .subcommand(rebuild_command());
    Command::new("muninn")
        .about("The Muninn server; with no command it serves")
        .subcommand(read_models)
}

fn selection(matches: &ArgMatches) -> Selection {
    let name = matches.get_one::<String>("name");
    name.map_or(Selection::All, |name| Selection::Named(name.clone()))
}

/// Reads `arguments`, the program name first.
///
/// # Errors
///
/// For a usage mistake or a request for help, which the error prints.
pub fn parse(arguments: impl IntoIterator<Item = OsString>) -> Result<Invocation, clap::Error> {
    let matches = command().try_get_matches_from(arguments)?;
    let rebuild = matches
        .subcommand_matches("read-models")
        .and_then(|read_models| read_models.subcommand_matches("rebuild"));
    Ok(rebuild.map_or(Invocation::Serve, |found| {
        Invocation::Rebuild(selection(found))
    }))
}
