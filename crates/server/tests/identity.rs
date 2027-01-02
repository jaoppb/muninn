//! Register, sign in and sign out through the API, on SQLite and real argon2id.

use std::error::Error;

use axum::http::{StatusCode, header};
use muninn_shared::config::Registration;
use serde_json::{Value, json};

#[cfg(test)]
pub mod support;

use support::http::Answer;
use support::server::{
    ANA, HER, HIM, PASSWORD, Person, Server, ana, refused, server, server_in, with_ana,
};

type Outcome<T> = Result<T, Box<dyn Error>>;

fn header_of(answer: &Answer, name: header::HeaderName) -> Option<&str> {
    answer
        .headers
        .get(name)
        .and_then(|value| value.to_str().ok())
}

fn assert_registered(answer: &Answer) {
    assert_eq!(answer.status, StatusCode::CREATED);
    assert_eq!(answer.body, ana());
    assert_eq!(header_of(answer, header::ETAG), Some("\"1\""));
    assert_eq!(header_of(answer, header::SET_COOKIE), None);
    let location = format!("/api/v1/users/{}", HER.user_id);
    assert_eq!(header_of(answer, header::LOCATION), Some(location.as_str()));
}

/// What signing out answers, and then asking who is signed in.
fn signed_out(server: &Server, cookie: &str) -> Outcome<(Answer, Answer)> {
    let out = server.with_cookie("DELETE /sessions/current", cookie)?;
    let after = server.with_cookie("GET /sessions/current", cookie)?;
    Ok((out, after))
}

/// Until chosen, the language is the registration's and the theme the system's.
fn assert_defaults(signed: &Answer) {
    let effective = |path| signed.body.pointer(path).and_then(|value| value.as_str());
    assert_eq!(effective("/preferences/locale/effective"), Some("pt-BR"));
    assert_eq!(effective("/preferences/theme/effective"), Some("system"));
}

/// Asking who is signed in names the same person, with the token under a new mask.
fn assert_current(server: &Server, signed: &Answer) {
    let current = server.with_cookie("GET /sessions/current", &signed.cookie());
    let current = current.map_or_default(|answer| answer.body);
    assert_eq!(current.get("user"), Some(&ana()));
    assert_ne!(current.get("csrfToken"), signed.body.get("csrfToken"));
}

#[test]
fn a_person_registers_signs_in_reads_who_they_are_and_signs_out() {
    let server = server(Registration::Closed).unwrap();
    let spaced = Person {
        email: " Ana@Example.org ",
        ..HER
    };
    assert_registered(&server.register(spaced).unwrap());
    let signed = server.sign_in(ANA, PASSWORD).unwrap();
    assert_eq!(signed.status, StatusCode::CREATED);
    let location = header_of(&signed, header::LOCATION);
    assert_eq!(location, Some("/api/v1/sessions/current"));
    let token = signed.body["csrfToken"].as_str().unwrap_or_default();
    assert_eq!(token.len(), 128);
    assert_eq!(signed.body["user"], ana());
    assert_defaults(&signed);
    assert_current(&server, &signed);
    let (out, after) = signed_out(&server, &signed.cookie()).unwrap();
    assert_eq!(out.status, StatusCode::OK);
    assert_eq!(out.cookie(), "__Host-muninn_session=");
    refused(&after, StatusCode::UNAUTHORIZED, "unauthenticated");
}

#[test]
fn the_cookie_is_host_only_secure_and_hidden_from_scripts() {
    let (server, first) = with_ana().unwrap();
    let signed = server.sign_in(ANA, PASSWORD).unwrap();
    let cookie = header_of(&signed, header::SET_COOKIE).unwrap();
    let (pair, attributes) = cookie.split_once("; ").unwrap();
    assert_eq!(
        attributes,
        "HttpOnly; Secure; SameSite=Lax; Path=/; Max-Age=7776000"
    );
    let (name, token) = pair.split_once('=').unwrap();
    assert_eq!((name, token.len()), ("__Host-muninn_session", 64));
    assert_ne!(pair, first);
}

#[test]
fn an_unknown_email_and_a_wrong_password_get_the_same_answer() {
    let (server, _) = with_ana().unwrap();
    let wrong = server.sign_in(ANA, "not her password").unwrap();
    let unknown = server
        .sign_in("nobody@example.org", "not her password")
        .unwrap();
    refused(&wrong, StatusCode::UNAUTHORIZED, "invalid_credentials");
    assert_eq!((wrong.status, wrong.body), (unknown.status, unknown.body));
}

#[test]
fn the_first_registration_is_refused_without_the_setup_token() {
    let mut server = server(Registration::Open).unwrap();
    let token = server.setup.take();
    let missing = server.register(HER).unwrap();
    refused(&missing, StatusCode::FORBIDDEN, "invalid_setup_token");
    server.setup = token;
    let accepted = server.register(HER).unwrap();
    assert_eq!(accepted.status, StatusCode::CREATED);
}

/// What anyone, signed in or not, is told about signing up.
fn registration_status(server: &Server) -> Outcome<(StatusCode, Value)> {
    let answer = server.with_cookie("GET /registration", "")?;
    Ok((answer.status, answer.body))
}

#[test]
fn anyone_can_read_whether_to_set_up_sign_up_or_neither() {
    for (mode, later) in [
        (Registration::Closed, "closed"),
        (Registration::Open, "open"),
    ] {
        let server = server(mode).unwrap();
        let before = registration_status(&server).unwrap();
        assert_eq!(before, (StatusCode::OK, json!({"status": "setup"})));
        server.register(HER).unwrap();
        let after = registration_status(&server).unwrap();
        assert_eq!(after, (StatusCode::OK, json!({"status": later})));
    }
}

#[test]
fn closed_registration_refuses_once_a_user_exists() {
    let (server, _) = with_ana().unwrap();
    let second = server.register(HIM).unwrap();
    refused(&second, StatusCode::FORBIDDEN, "registration_closed");
}

/// Registrations an open server with Ana refuses, with the status and code of each.
fn refused_registrations() -> [(Person, u16, &'static str); 6] {
    let weak = |password| Person { password, ..HIM };
    let taken_email = Person { email: ANA, ..HIM };
    let no_address = Person {
        email: "bia",
        ..HIM
    };
    let not_v7 = Person {
        user_id: "0198c0de-0000-4000-8000-000000000002",
        ..HIM
    };
    [
        (HER, 409, "already_exists"),
        (taken_email, 409, "email_taken"),
        (no_address, 422, "invalid_email"),
        (weak("short"), 422, "password_too_short"),
        (weak("bia@example.org"), 422, "password_is_email"),
        (not_v7, 400, "invalid_request"),
    ]
}

#[test]
fn open_registration_names_what_is_taken_or_wrong() {
    let first = server(Registration::Open).unwrap();
    first.register(HER).unwrap();
    for (person, status, code) in refused_registrations() {
        // A restart each time: one address may only try to register five times an hour.
        let server = server_in(first.directory.clone(), Registration::Open).unwrap();
        let answer = server.register(person).unwrap();
        refused(&answer, StatusCode::from_u16(status).unwrap(), code);
    }
}

#[test]
fn a_body_that_cannot_be_read_is_an_invalid_request() {
    let server = server(Registration::Open).unwrap();
    for body in [
        json!("{"),
        json!({"email": ANA, "password": PASSWORD, "admin": true}),
    ] {
        let answer = server.post("POST /sessions", body).unwrap();
        refused(&answer, StatusCode::BAD_REQUEST, "invalid_request");
    }
}

const BEFORE_CSRF: &str =
    include_str!("../../features/identity/src/adapters/sqlite/0001_identity.sql");
const WITH_CSRF: &str =
    include_str!("../../features/identity/src/adapters/sqlite/0002_session_csrf.sql");

#[test]
fn sessions_opened_before_csrf_protection_end_at_the_upgrade() {
    let database = rusqlite::Connection::open_in_memory().unwrap();
    database.execute_batch(BEFORE_CSRF).unwrap();
    let old = "INSERT INTO identity_sessions VALUES (zeroblob(32), 'ana', 1, 1)";
    database.execute(old, []).unwrap();
    database.execute_batch(WITH_CSRF).unwrap();
    let count = "SELECT count(*) FROM identity_sessions";
    let left: i64 = database.query_row(count, [], |row| row.get(0)).unwrap();
    assert_eq!(left, 0);
}
