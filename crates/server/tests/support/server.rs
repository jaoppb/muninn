//! A wired server on its own database, and the people who use it.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;

use axum::Router;
use axum::http::StatusCode;
use muninn::app::AppState;
use muninn::router::router;
use muninn_core::calendar::Clock;
use muninn_shared::config::{Registration, RequestIdPolicy};
use serde_json::{Value, json};

use super::http::{Answer, ORIGIN, Sent, send};

pub use super::frozen::{WHEN, frozen};

type Outcome<T> = Result<T, Box<dyn Error>>;

/// Her password.
pub const PASSWORD: &str = "correct horse battery";
/// Her email.
pub const ANA: &str = "ana@example.org";
/// Her id.
pub const ANA_ID: &str = "0198c0de-0000-7000-8000-000000000001";
/// His id.
pub const BIA_ID: &str = "0198c0de-0000-7000-8000-000000000002";

/// The id of the Inter that Ana gets from the known banks, derived from her id.
pub const HER_INTER: &str = "00339a78-612b-5cfe-8a58-4956d87d9e96";

/// What one registration sends.
#[derive(Debug, Clone, Copy)]
pub struct Person {
    /// The id.
    pub user_id: &'static str,
    /// The email.
    pub email: &'static str,
    /// The password.
    pub password: &'static str,
}

/// Ana.
pub const HER: Person = Person {
    user_id: ANA_ID,
    email: ANA,
    password: PASSWORD,
};

/// Another person.
pub const HIM: Person = Person {
    user_id: BIA_ID,
    email: "bia@example.org",
    password: PASSWORD,
};

/// The registration body.
#[must_use]
pub fn body_of(person: Person, token: Option<&String>) -> Value {
    let mut body = json!({
        "id": person.user_id,
        "email": person.email,
        "password": person.password,
        "locale": "pt-BR",
    });
    let token = token.map(|token| ("setupToken".to_owned(), json!(token)));
    if let Some(fields) = body.as_object_mut() {
        fields.extend(token);
    }
    body
}

/// A request without a body that holds a cookie.
fn holding(line: &'static str, cookie: &str) -> Sent {
    Sent {
        line,
        body: Value::Null,
        cookie: cookie.to_owned(),
        csrf: String::new(),
    }
}

/// A router over its own database.
#[derive(Debug)]
pub struct Server {
    /// Where the database is.
    pub directory: PathBuf,
    /// The router.
    pub app: Router,
    /// The setup token, while no user exists.
    pub setup: Option<String>,
}

/// A server on the database in `directory`, with the setup token it would print.
///
/// # Errors
///
/// When it cannot be wired.
pub fn server_in(directory: PathBuf, registration: Registration) -> Outcome<Server> {
    let state = super::app_in(&directory, registration)?;
    serving(directory, state)
}

/// A fresh server, closed to registration, that reads the time from `clock`.
///
/// # Errors
///
/// When the server cannot be built or asked.
pub fn server_at(clock: Arc<dyn Clock>) -> Outcome<Server> {
    server_timed(Registration::Closed, clock)
}

/// [`server_at`] with `registration`.
///
/// # Errors
///
/// When the server cannot be built or asked.
pub fn server_timed(registration: Registration, clock: Arc<dyn Clock>) -> Outcome<Server> {
    let directory = super::directory()?;
    let state = super::app_at(&directory, registration, clock)?;
    serving(directory, state)
}

fn serving(directory: PathBuf, state: AppState) -> Outcome<Server> {
    let runtime = tokio::runtime::Runtime::new()?;
    let setup = runtime.block_on(state.identity().issue_setup_token())?;
    Ok(Server {
        directory,
        app: router(RequestIdPolicy::Generate, super::edge(ORIGIN, &[])?, state),
        setup: setup.map(|token| token.expose().to_owned()),
    })
}

/// A fresh server.
///
/// # Errors
///
/// When the server cannot be built or asked.
pub fn server(registration: Registration) -> Outcome<Server> {
    server_in(super::directory()?, registration)
}

impl Server {
    /// Posts a body.
    ///
    /// # Errors
    ///
    /// When the server cannot be built or asked.
    pub fn post(&self, line: &'static str, body: Value) -> Outcome<Answer> {
        let sent = Sent {
            line,
            body,
            cookie: String::new(),
            csrf: String::new(),
        };
        send(&self.app, sent)
    }

    /// The CSRF token of a session, empty when it is not live.
    ///
    /// # Errors
    ///
    /// When the server cannot be built or asked.
    pub fn csrf(&self, cookie: &str) -> Outcome<String> {
        let asked = holding("GET /sessions/current", cookie);
        let current = send(&self.app, asked)?;
        let token = current.body.get("csrfToken").and_then(Value::as_str);
        Ok(token.unwrap_or_default().to_owned())
    }

    /// Sends a request holding a cookie, with the session's CSRF token unless it is a `GET`.
    ///
    /// # Errors
    ///
    /// When the server cannot be built or asked.
    pub fn with_cookie(&self, line: &'static str, cookie: &str) -> Outcome<Answer> {
        let mut sent = holding(line, cookie);
        let token = (!line.starts_with("GET")).then(|| self.csrf(cookie));
        sent.csrf = token.transpose()?.unwrap_or_default();
        send(&self.app, sent)
    }

    /// Registers a person.
    ///
    /// # Errors
    ///
    /// When the server cannot be built or asked.
    pub fn register(&self, person: Person) -> Outcome<Answer> {
        self.post("POST /users", body_of(person, self.setup.as_ref()))
    }

    /// Signs in.
    ///
    /// # Errors
    ///
    /// When the server cannot be built or asked.
    pub fn sign_in(&self, email: &str, password: &str) -> Outcome<Answer> {
        self.post(
            "POST /sessions",
            json!({"email": email, "password": password}),
        )
    }

    /// A second connection to the database.
    ///
    /// # Errors
    ///
    /// When the server cannot be built or asked.
    pub fn database(&self) -> Outcome<rusqlite::Connection> {
        Ok(rusqlite::Connection::open(
            self.directory.join("muninn.db"),
        )?)
    }
}

/// A server where Ana has registered, and her session cookie.
///
/// # Errors
///
/// When the server cannot be built or asked.
pub fn with_ana() -> Outcome<(Server, String)> {
    let server = server(Registration::Closed)?;
    let registered = server.register(HER)?;
    let created = registered.status == StatusCode::CREATED;
    created
        .then_some(())
        .ok_or_else(|| format!("{registered:?}"))?;
    let cookie = server.sign_in(ANA, PASSWORD)?.cookie();
    Ok((server, cookie))
}

/// Asserts a refusal.
///
/// # Panics
///
/// When the answer differs.
pub fn refused(answer: &Answer, status: StatusCode, code: &str) {
    assert_eq!(answer.status, status, "{answer:?}");
    assert_eq!(answer.body.get("code"), Some(&json!(code)), "{answer:?}");
}

/// Ana as a resource.
#[must_use]
pub fn ana() -> Value {
    json!({"id": ANA_ID, "email": ANA, "locale": "pt-BR", "version": 1})
}

/// Runs `muninn read-models rebuild --all` on the database in `directory`.
pub fn rebuild(directory: &Path) -> Outcome<()> {
    let done = Command::new(env!("CARGO_BIN_EXE_muninn"))
        .args(["read-models", "rebuild", "--all"])
        .env_clear()
        .env("MUNINN_DATABASE_PATH", directory.join("muninn.db"))
        .env("MUNINN_MASTER_KEY_FILE", directory.join("master.key"))
        .env("MUNINN_PUBLIC_URL", "http://localhost")
        .output()?;
    let success = done.status.success();
    Ok(success.then_some(()).ok_or_else(|| format!("{done:?}"))?)
}
