//! The configuration a start accepts and refuses.

use std::collections::HashMap;
use std::ffi::OsString;
use std::io;
use std::os::unix::ffi::OsStringExt as _;

use muninn_shared::config::{
    Config, ConfigError, ConfigErrors, InvalidValue, LogFormat, Registration, RequestIdPolicy,
};

type Loaded = io::Result<Result<Config, ConfigErrors>>;

/// `#[tokio::test]` expands to lint exceptions the workspace forbids.
fn load_from(lookup: impl Fn(&str) -> Option<OsString>) -> Loaded {
    let runtime = tokio::runtime::Runtime::new()?;
    Ok(runtime.block_on(Config::from_lookup(lookup)))
}

fn load(extra: &[(&str, &str)]) -> Loaded {
    let mut variables = HashMap::from([
        ("MUNINN_DATABASE_PATH", "muninn.db"),
        ("MUNINN_PUBLIC_URL", "https://muninn.example.org"),
        ("MUNINN_MASTER_KEY_FILE", "master.key"),
    ]);
    variables.extend(extra.iter().copied());
    load_from(|name| variables.get(name).map(OsString::from))
}

fn refusal(variable: &'static str, value: &str) -> Vec<ConfigError> {
    let loaded = load(&[(variable, value)]).ok().and_then(Result::err);
    loaded.map_or_else(Vec::new, |errors| errors.errors().to_vec())
}

fn invalid(variable: &'static str, reason: InvalidValue) -> Vec<ConfigError> {
    vec![ConfigError::Invalid { variable, reason }]
}

#[test]
fn only_the_paths_and_public_url_are_required() {
    let config = load(&[]).unwrap().unwrap();
    assert_eq!(config.server().listen().to_string(), "127.0.0.1:8080");
    assert_eq!(config.telemetry().format(), LogFormat::Human);
    assert_eq!(config.telemetry().filter().as_str(), "info");
    assert_eq!(config.telemetry().request_ids(), RequestIdPolicy::Generate);
}

#[test]
fn every_missing_variable_is_reported_at_once_by_name() {
    let errors = load_from(|_| None).unwrap().unwrap_err();
    let message = errors.to_string();
    assert!(message.contains("MUNINN_DATABASE_PATH is required"));
    assert!(message.contains("MUNINN_PUBLIC_URL is required"));
    assert!(message.contains("MUNINN_MASTER_KEY_FILE is required"));
}

#[test]
fn set_values_replace_the_defaults() {
    let config = load(&[
        ("MUNINN_LISTEN_ADDR", "[::1]:9000"),
        ("MUNINN_LOG_FORMAT", "json"),
        ("MUNINN_LOG", "warn,muninn=debug"),
        ("MUNINN_REQUEST_ID", "accept"),
    ])
    .unwrap()
    .unwrap();
    assert_eq!(config.server().listen().to_string(), "[::1]:9000");
    assert_eq!(config.telemetry().format(), LogFormat::Json);
    assert_eq!(config.telemetry().request_ids(), RequestIdPolicy::Accept);
}

#[test]
fn an_invalid_value_is_refused_naming_its_variable() {
    let cases = [
        (
            "MUNINN_LISTEN_ADDR",
            "localhost",
            InvalidValue::ListenAddress,
        ),
        ("MUNINN_LOG_FORMAT", "xml", InvalidValue::LogFormat),
        ("MUNINN_LOG", "muninn=loud", InvalidValue::LogFilter),
        ("MUNINN_REQUEST_ID", "trust", InvalidValue::RequestIdPolicy),
        ("MUNINN_REQUEST_ID", "", InvalidValue::Empty),
    ];
    for (variable, value, reason) in cases {
        assert_eq!(refusal(variable, value), invalid(variable, reason));
    }
}

#[test]
fn a_database_path_must_be_a_file_in_an_existing_directory() {
    let cases = [
        (".", InvalidValue::DatabaseIsDirectory),
        ("new-directory/", InvalidValue::DatabaseIsDirectory),
        (
            "/nonexistent/below/muninn.db",
            InvalidValue::DatabaseParentMissing,
        ),
        ("Cargo.toml/muninn.db", InvalidValue::DatabaseParentMissing),
    ];
    for (value, reason) in cases {
        let expected = invalid("MUNINN_DATABASE_PATH", reason);
        assert_eq!(refusal("MUNINN_DATABASE_PATH", value), expected);
    }
}

#[test]
fn a_missing_last_directory_is_accepted_and_the_key_path_is_kept() {
    let loaded = load(&[("MUNINN_DATABASE_PATH", "new-directory/muninn.db")]);
    let config = loaded.unwrap().unwrap();
    assert_eq!(
        config.server().master_key(),
        std::path::Path::new("master.key")
    );
    let expected = invalid("MUNINN_MASTER_KEY_FILE", InvalidValue::DatabaseIsDirectory);
    assert_eq!(refusal("MUNINN_MASTER_KEY_FILE", "keys/"), expected);
}

#[test]
fn every_problem_is_reported_together_with_the_filesystem_ones() {
    let loaded = load(&[
        ("MUNINN_DATABASE_PATH", "/nonexistent/below/muninn.db"),
        ("MUNINN_LOG_FORMAT", "xml"),
    ]);
    let message = loaded.unwrap().unwrap_err().to_string();
    assert!(message.contains("MUNINN_LOG_FORMAT"));
    assert!(message.contains("MUNINN_DATABASE_PATH"));
}

#[test]
fn plain_http_is_accepted_only_for_this_machine() {
    for value in [
        "http://localhost:8080",
        "http://127.0.0.1",
        "http://[::1]:1",
    ] {
        let loaded = load(&[("MUNINN_PUBLIC_URL", value)]).unwrap();
        assert!(loaded.is_ok(), "{value}");
    }
    let expected = invalid("MUNINN_PUBLIC_URL", InvalidValue::InsecurePublicUrl);
    for value in [
        "http://muninn.lan",
        "http://192.168.0.2",
        "http://localhost.evil.org",
    ] {
        assert_eq!(refusal("MUNINN_PUBLIC_URL", value), expected, "{value}");
    }
}

#[test]
fn a_public_url_must_be_an_origin() {
    let expected = invalid("MUNINN_PUBLIC_URL", InvalidValue::PublicUrl);
    for value in [
        "muninn.example.org",
        "ftp://muninn.example.org",
        "https://muninn.example.org/app",
        "https://muninn.example.org?q=1",
        "https://muninn.example.org#top",
        "https://user:secret@muninn.example.org",
    ] {
        assert_eq!(refusal("MUNINN_PUBLIC_URL", value), expected, "{value}");
    }
}

#[test]
fn a_refused_value_is_never_echoed() {
    let loaded = load(&[("MUNINN_PUBLIC_URL", "https://user:hunter2@host")]);
    let errors = loaded.unwrap().unwrap_err();
    assert!(!errors.to_string().contains("hunter2"));
}

#[test]
fn a_value_that_is_not_unicode_is_refused() {
    let loaded = load_from(|_| Some(OsString::from_vec(vec![0xff])));
    let errors = loaded.unwrap().unwrap_err();
    let first = ConfigError::Invalid {
        variable: "MUNINN_DATABASE_PATH",
        reason: InvalidValue::NotUnicode,
    };
    assert_eq!(errors.errors().first(), Some(&first));
}

#[test]
fn registration_is_closed_unless_set_to_open() {
    let closed = load(&[]).unwrap().unwrap();
    assert_eq!(closed.identity().registration(), Registration::Closed);
    let open = load(&[("MUNINN_REGISTRATION", "open")]).unwrap().unwrap();
    assert_eq!(open.identity().registration(), Registration::Open);
    assert_eq!(
        refusal("MUNINN_REGISTRATION", "yes"),
        invalid("MUNINN_REGISTRATION", InvalidValue::Registration)
    );
}

#[test]
fn the_default_time_zone_is_utc_unless_a_known_zone_is_named() {
    let unset = load(&[]).unwrap().unwrap();
    assert_eq!(unset.identity().time_zone().name(), "UTC");
    let named = load(&[("MUNINN_TIME_ZONE", "America/Sao_Paulo")]);
    let named = named.unwrap().unwrap();
    assert_eq!(named.identity().time_zone().name(), "America/Sao_Paulo");
    assert_eq!(
        refusal("MUNINN_TIME_ZONE", "Mars/Olympus"),
        invalid("MUNINN_TIME_ZONE", InvalidValue::TimeZone)
    );
}
