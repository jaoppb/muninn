//! The command line of `muninn`.

use std::ffi::OsString;

use muninn::cli::{Invocation, UserCommand, parse};
use muninn_identity::domain::Locale;
use muninn_shared::store::read_models::Selection;

fn parsed(arguments: &[&str]) -> Result<Invocation, clap::Error> {
    let program = std::iter::once("muninn");
    parse(program.chain(arguments.iter().copied()).map(OsString::from))
}

#[test]
fn no_argument_serves() {
    assert_eq!(parsed(&[]).unwrap(), Invocation::Serve);
}

#[test]
fn rebuild_takes_a_name_or_all() {
    let named = Invocation::Rebuild(Selection::Named("accounts.balances".into()));
    let command = ["read-models", "rebuild", "accounts.balances"];
    assert_eq!(parsed(&command).unwrap(), named);
    let all = parsed(&["read-models", "rebuild", "--all"]).unwrap();
    assert_eq!(all, Invocation::Rebuild(Selection::All));
}

#[test]
fn users_are_created_and_reset_by_email_and_never_given_a_password() {
    let created = |locale| {
        let email = "ana@example.org".to_owned();
        Invocation::User(UserCommand::Create { email, locale })
    };
    let create = ["users", "create", "ana@example.org"];
    assert_eq!(parsed(&create).unwrap(), created(Locale::English));
    let portuguese = ["users", "create", "ana@example.org", "--locale", "pt-BR"];
    assert_eq!(parsed(&portuguese).unwrap(), created(Locale::PtBr));
    let reset = parsed(&["users", "reset-password", "ana@example.org"]).unwrap();
    let email = "ana@example.org".to_owned();
    assert_eq!(
        reset,
        Invocation::User(UserCommand::ResetPassword { email })
    );
}

#[test]
fn anything_else_is_a_usage_error() {
    for arguments in [
        &["serve"][..],
        &["read-models"],
        &["read-models", "rebuild"],
        &["read-models", "rebuild", "a", "--all"],
        &["users"],
        &["users", "create"],
        &["users", "create", "a@b", "--locale", "fr"],
        &["users", "create", "a@b", "--password", "x"],
    ] {
        let refused = parsed(arguments).unwrap_err();
        assert_eq!(refused.exit_code(), 2, "{arguments:?}");
    }
}
