//! The command line of `muninn`.

use std::ffi::OsString;

use muninn::cli::{Invocation, parse};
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
fn anything_else_is_a_usage_error() {
    for arguments in [
        &["serve"][..],
        &["read-models"],
        &["read-models", "rebuild"],
        &["read-models", "rebuild", "a", "--all"],
    ] {
        let refused = parsed(arguments).unwrap_err();
        assert_eq!(refused.exit_code(), 2, "{arguments:?}");
    }
}
