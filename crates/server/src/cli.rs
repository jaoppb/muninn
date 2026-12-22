//! The command line: no arguments serves; `read-models rebuild` rebuilds; `users` manages users.

use std::ffi::OsString;

use clap::{Arg, ArgAction, ArgGroup, ArgMatches, Command};
use muninn_identity::domain::Locale;
use muninn_shared::store::read_models::Selection;

/// What the person asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Invocation {
    /// Run the HTTP server.
    Serve,
    /// Rebuild read models, with the server stopped.
    Rebuild(Selection),
    /// Create a user or reset a password.
    User(UserCommand),
}

/// What the operator does to a user. Passwords are generated, never given as arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UserCommand {
    /// Create a user.
    Create {
        /// Their sign-in name.
        email: String,
        /// Their language.
        locale: Locale,
    },
    /// Give a user a new password and end their sessions.
    ResetPassword {
        /// Their sign-in name.
        email: String,
    },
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

fn email() -> Arg {
    Arg::new("email").required(true).help("Their sign-in name")
}

fn users_command() -> Command {
    let locale = Arg::new("locale")
        .long("locale")
        .value_parser([Locale::English.tag(), Locale::PtBr.tag()])
        .default_value(Locale::English.tag())
        .help("Their language");
    let create = Command::new("create")
        .about("Create a user and print their password once")
        .arg(email())
        .arg(locale);
    let reset = Command::new("reset-password")
        .about("Print a new password once and end every session of the user")
        .arg(email());
    Command::new("users")
        .about("The people who can sign in")
        .subcommand_required(true)
        .subcommand(create)
        .subcommand(reset)
}

fn command() -> Command {
    let read_models = Command::new("read-models")
        .about("Tables derived from the events")
        .subcommand_required(true)
        .subcommand(rebuild_command());
    Command::new("muninn")
        .about("The Muninn server; with no command it serves")
        .subcommand(read_models)
        .subcommand(users_command())
}

fn selection(matches: &ArgMatches) -> Selection {
    let name = matches.get_one::<String>("name");
    name.map_or(Selection::All, |name| Selection::Named(name.clone()))
}

fn text(matches: &ArgMatches, name: &str) -> String {
    let value = matches.get_one::<String>(name);
    value.cloned().unwrap_or_default()
}

fn create(matches: &ArgMatches) -> UserCommand {
    let locale = Locale::from_tag(&text(matches, "locale"));
    UserCommand::Create {
        email: text(matches, "email"),
        locale: locale.unwrap_or(Locale::English),
    }
}

fn reset_password(matches: &ArgMatches) -> UserCommand {
    UserCommand::ResetPassword {
        email: text(matches, "email"),
    }
}

fn user_command(matches: &ArgMatches) -> Option<UserCommand> {
    let users = matches.subcommand_matches("users")?;
    let created = users.subcommand_matches("create").map(create);
    created.or_else(|| {
        users
            .subcommand_matches("reset-password")
            .map(reset_password)
    })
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
    let rebuild = rebuild.map(|found| Invocation::Rebuild(selection(found)));
    let user = user_command(&matches).map(Invocation::User);
    Ok(rebuild.or(user).unwrap_or(Invocation::Serve))
}
