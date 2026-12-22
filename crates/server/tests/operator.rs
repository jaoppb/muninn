//! What leaks, what a copied hash is worth, and the operator's commands.

use std::error::Error;
use std::io::{self, Write};
use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex, PoisonError};

use axum::http::StatusCode;
use muninn_shared::config::{Config, Registration};
use muninn_shared::store::events::StoredPayload;
use muninn_shared::telemetry::subscriber;

#[cfg(test)]
pub mod support;

use support::server::{ANA, PASSWORD, Server, refused, server, with_ana};

type Outcome<T> = Result<T, Box<dyn Error>>;

#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl Log {
    fn text(&self) -> Outcome<String> {
        let bytes = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let copy = bytes.clone();
        drop(bytes);
        Ok(String::from_utf8(copy)?)
    }
}

impl Write for Log {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let mut log = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        log.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn debug_logs() -> Outcome<Config> {
    let lookup = |name: &str| match name {
        "MUNINN_DATABASE_PATH" => Some("muninn.db".into()),
        "MUNINN_PUBLIC_URL" => Some("http://localhost".into()),
        "MUNINN_MASTER_KEY_FILE" => Some("master.key".into()),
        "MUNINN_LOG" => Some("trace".into()),
        _ => None,
    };
    let runtime = tokio::runtime::Runtime::new()?;
    Ok(runtime.block_on(Config::from_lookup(lookup))?)
}

/// Every event as stored, envelope and decrypted payload.
fn events_of(server: &Server) -> Outcome<String> {
    let store = support::store_in(&server.directory)?;
    let runtime = tokio::runtime::Runtime::new()?;
    let events = runtime.block_on(store.log().read_from(0, 100.try_into()?))?;
    let texts = events.iter().map(|event| match event.payload() {
        StoredPayload::Json(json) => {
            format!("{event:?} {}", String::from_utf8_lossy(json))
        }
        StoredPayload::KeyDestroyed => String::new(),
    });
    Ok(texts.collect())
}

/// Everything a person does, with all logging captured.
fn logged_session() -> Outcome<(Server, String, String)> {
    let log = Log::default();
    let writer = log.clone();
    let config = debug_logs()?;
    let guard =
        tracing::subscriber::set_default(subscriber(config.telemetry(), move || writer.clone()));
    let (server, cookie) = with_ana()?;
    server.sign_in(ANA, "not her password")?;
    server.with_cookie("GET /sessions/current", &cookie)?;
    server.with_cookie("POST /sessions/current/sign-out", &cookie)?;
    drop(guard);
    let logged = log.text()?;
    Ok((server, cookie, logged))
}

#[test]
fn no_event_or_log_line_holds_a_password_a_hash_or_a_token() {
    let (server, cookie, logged) = logged_session().unwrap();
    let written = format!("{logged}{}", events_of(&server).unwrap());
    assert!(written.contains("identity.UserRegistered"));
    let token = cookie.split_once('=').unwrap().1;
    let setup = server.setup.as_deref().unwrap();
    for secret in [PASSWORD, "not her password", "$argon2", token, setup] {
        assert!(!written.contains(secret), "{secret}");
    }
    assert!(!logged.contains(ANA));
}

#[test]
fn a_password_hash_does_not_verify_under_another_master_key() {
    let (first, _) = with_ana().unwrap();
    let (second, _) = with_ana().unwrap();
    let select = "SELECT hash FROM identity_credentials";
    let hash: String = first
        .database()
        .unwrap()
        .query_row(select, [], |row| row.get(0))
        .unwrap();
    let update = "UPDATE identity_credentials SET hash = ?1";
    second.database().unwrap().execute(update, [hash]).unwrap();
    let moved = second.sign_in(ANA, PASSWORD).unwrap();
    refused(&moved, StatusCode::UNAUTHORIZED, "invalid_credentials");
}

fn users(directory: &Path, arguments: &[&str]) -> io::Result<std::process::Output> {
    Command::new(env!("CARGO_BIN_EXE_muninn"))
        .env_clear()
        .arg("users")
        .args(arguments)
        .env("MUNINN_DATABASE_PATH", directory.join("muninn.db"))
        .env("MUNINN_MASTER_KEY_FILE", directory.join("master.key"))
        .env("MUNINN_PUBLIC_URL", "http://localhost")
        .output()
}

/// The password the command printed.
fn printed(directory: &Path, arguments: &[&str]) -> Outcome<String> {
    let output = users(directory, arguments)?;
    let text = String::from_utf8(output.stdout)?;
    let password = text
        .lines()
        .find_map(|line| line.strip_prefix("password: "));
    Ok(password
        .ok_or_else(|| format!("{:?}", output.stderr))?
        .to_owned())
}

#[test]
fn the_operator_creates_a_user_and_resets_their_password_while_the_server_runs() {
    let server = server(Registration::Closed).unwrap();
    let created = printed(&server.directory, &["create", ANA]).unwrap();
    let cookie = server.sign_in(ANA, &created).unwrap().cookie();
    let reset = printed(&server.directory, &["reset-password", ANA]).unwrap();
    let after = server
        .with_cookie("GET /sessions/current", &cookie)
        .unwrap();
    refused(&after, StatusCode::UNAUTHORIZED, "unauthenticated");
    let old = server.sign_in(ANA, &created).unwrap();
    refused(&old, StatusCode::UNAUTHORIZED, "invalid_credentials");
    let new = server.sign_in(ANA, &reset).unwrap();
    assert_eq!(new.body["user"]["version"], 2);
}

#[test]
fn an_operator_command_fails_plainly_and_never_creates_a_database() {
    let empty = support::directory().unwrap();
    let missing = users(&empty, &["create", ANA]).unwrap();
    assert!(!missing.status.success());
    assert!(!empty.join("muninn.db").exists());
    let (server, _) = with_ana().unwrap();
    for (arguments, message) in [
        (["create", ANA], "another user has this email"),
        (
            ["reset-password", "zed@example.org"],
            "no user has this email",
        ),
    ] {
        let output = users(&server.directory, &arguments).unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        assert!(
            !output.status.success() && stderr.contains(message),
            "{stderr}"
        );
    }
}
