//! What every request passes before a handler: the session, CSRF and origin checks, throttling,
//! headers and limits.

use std::error::Error;

use axum::http::{Method, StatusCode};
use muninn::gate::PUBLIC;
use muninn::openapi::document;
use muninn_identity::domain::{CsrfMask, CsrfToken};
use muninn_shared::config::Registration;
use muninn_shared::http::API_BASE;
use serde_json::Value;

#[cfg(test)]
pub mod support;

use support::http::ORIGIN;
use support::raw::{Raw, answer, raw};
use support::server::{ANA, PASSWORD, Server, server, with_ana};

type Outcome<T> = Result<T, Box<dyn Error>>;

const SIGN_IN: &str = "/api/v1/sessions";
const SIGN_OUT: &str = "/api/v1/sessions/current";
const JSON: (&str, &str) = ("content-type", "application/json");
const FROM_APP: (&str, &str) = ("origin", ORIGIN);

/// Every operation of the `OpenAPI` document, which every `routes!` registration is in.
fn documented() -> Outcome<Vec<(Method, String)>> {
    let document: Value = serde_json::from_str(&document()?)?;
    let paths = document.get("paths").and_then(Value::as_object);
    let paths = paths.ok_or("no paths")?;
    let base = document.pointer("/servers/0/url").and_then(Value::as_str);
    let base = base.ok_or("no server")?;
    let operations = paths.iter().flat_map(|(path, methods)| {
        let methods = methods.as_object().into_iter().flatten();
        methods.map(move |(method, _)| operation(method, &format!("{base}{path}")))
    });
    operations.collect()
}

fn operation(method: &str, path: &str) -> Outcome<(Method, String)> {
    let method = Method::from_bytes(method.to_uppercase().as_bytes())?;
    Ok((method, path.to_owned()))
}

fn is_public(method: &Method, path: &str) -> bool {
    let route = path.strip_prefix(API_BASE);
    let mut listed = PUBLIC.iter();
    listed.any(|(allowed, public)| allowed == method && Some(*public) == route)
}

#[test]
fn every_route_that_is_not_listed_as_public_needs_a_session() {
    let server = server(Registration::Open).unwrap();
    for (method, path) in documented().unwrap() {
        let path: &'static str = path.leak();
        let public = is_public(&method, path);
        let sent = raw(method.clone(), path, &[FROM_APP, JSON]);
        let answered = answer(&server.app, sent).unwrap();
        let refused = answered.code() == "unauthenticated";
        assert_eq!(refused, !public, "{method} {path}: {:?}", answered.body);
        let unauthorized = answered.status == StatusCode::UNAUTHORIZED;
        assert_eq!(unauthorized, !public, "{method} {path}");
    }
}

#[test]
fn the_public_routes_are_these_and_no_others() {
    let public: Vec<_> = PUBLIC
        .iter()
        .map(|(method, path)| format!("{method} {path}"))
        .collect();
    let expected = [
        "GET /health/live",
        "GET /health/ready",
        "GET /registration",
        "POST /users",
        "POST /sessions",
    ];
    assert_eq!(public, expected);
}

#[test]
fn every_public_route_is_served_under_the_api_base() {
    let server = server(Registration::Open).unwrap();
    for (method, route) in PUBLIC {
        let path: &'static str = format!("{API_BASE}{route}").leak();
        let sent = raw(method.clone(), path, &[FROM_APP, JSON]);
        let answered = answer(&server.app, sent).unwrap();
        assert_ne!(answered.code(), "not_found", "{method} {path}");
        assert_ne!(
            answered.status,
            StatusCode::METHOD_NOT_ALLOWED,
            "{method} {path}"
        );
    }
}

/// Ana's session: her cookie and CSRF token.
fn session() -> Outcome<(Server, String, String)> {
    let (server, cookie) = with_ana()?;
    let csrf = server.csrf(&cookie)?;
    Ok((server, cookie, csrf))
}

fn sign_out(cookie: &str, csrf: &str) -> Raw {
    let headers = [FROM_APP, JSON, ("cookie", cookie), ("x-csrf-token", csrf)];
    raw(Method::DELETE, SIGN_OUT, &headers)
}

#[test]
fn a_state_changing_request_needs_the_sessions_csrf_token() {
    let (server, cookie, csrf) = session().unwrap();
    let other = server.sign_in(ANA, PASSWORD).unwrap();
    let theirs = other.body.get("csrfToken").and_then(Value::as_str).unwrap();
    for wrong in ["", "guess", theirs] {
        let answered = answer(&server.app, sign_out(&cookie, wrong)).unwrap();
        assert_eq!(answered.status, StatusCode::FORBIDDEN, "{wrong}");
        assert_eq!(answered.code(), "invalid_csrf_token");
    }
    let accepted = answer(&server.app, sign_out(&cookie, &csrf)).unwrap();
    assert_eq!(accepted.status, StatusCode::OK);
}

#[test]
fn every_csrf_token_answered_for_a_session_is_masked_anew_and_accepted() {
    let (server, cookie, first) = session().unwrap();
    let second = server.csrf(&cookie).unwrap();
    assert_ne!(first, second);
    let unmasked = CsrfToken::unmasked(&first).unwrap();
    assert_eq!(CsrfToken::unmasked(&second), Some(unmasked));
    let bare = unmasked.masked(CsrfMask::new([0; 32]));
    let (_, token) = bare.split_at(64);
    let refused = answer(&server.app, sign_out(&cookie, token)).unwrap();
    assert_eq!(refused.code(), "invalid_csrf_token");
    let accepted = answer(&server.app, sign_out(&cookie, &first)).unwrap();
    assert_eq!(accepted.status, StatusCode::OK);
}

#[test]
fn signing_out_of_a_dead_session_still_clears_the_cookie() {
    let (server, cookie, csrf) = session().unwrap();
    answer(&server.app, sign_out(&cookie, &csrf)).unwrap();
    let again = answer(&server.app, sign_out(&cookie, &csrf)).unwrap();
    assert_eq!(again.status, StatusCode::UNAUTHORIZED);
    assert!(again.header("set-cookie").contains("Max-Age=0"));
}

#[test]
fn a_state_changing_request_from_elsewhere_is_refused_sign_in_included() {
    let (server, _) = with_ana().unwrap();
    let elsewhere: [&[(&str, &str)]; 5] = [
        &[JSON],
        &[JSON, ("origin", "https://evil.example")],
        &[JSON, ("origin", "http://localhost.evil.example")],
        &[JSON, ("sec-fetch-site", "same-site")],
        &[JSON, ("origin", "null"), ("sec-fetch-site", "same-origin")],
    ];
    for headers in elsewhere {
        let sent = raw(Method::POST, SIGN_IN, headers);
        let answered = answer(&server.app, sent).unwrap();
        assert_eq!(answered.code(), "origin_refused", "{headers:?}");
        assert_eq!(answered.status, StatusCode::FORBIDDEN);
    }
    let fetched = raw(
        Method::POST,
        SIGN_IN,
        &[JSON, ("sec-fetch-site", "same-origin")],
    );
    let answered = answer(&server.app, fetched).unwrap();
    assert_eq!(answered.code(), "invalid_request");
}

#[test]
fn a_state_changing_request_must_be_json() {
    let (server, cookie, csrf) = session().unwrap();
    let form = ("content-type", "application/x-www-form-urlencoded");
    let cases: [&[(&str, &str)]; 2] = [&[FROM_APP], &[FROM_APP, form]];
    for headers in cases {
        let answered = answer(&server.app, raw(Method::POST, SIGN_IN, headers)).unwrap();
        assert_eq!(answered.status, StatusCode::UNSUPPORTED_MEDIA_TYPE);
        assert_eq!(answered.code(), "unsupported_media_type");
    }
    let mut bodyless = sign_out(&cookie, &csrf);
    bodyless.headers.retain(|(name, _)| *name != "content-type");
    let answered = answer(&server.app, bodyless).unwrap();
    assert_eq!(answered.code(), "unsupported_media_type");
}

#[test]
fn no_answer_carries_cors_headers() {
    let server = server(Registration::Closed).unwrap();
    let origin = ("origin", "https://evil.example");
    let asked = ("access-control-request-method", "POST");
    let preflight = raw(Method::OPTIONS, SIGN_IN, &[origin, asked]);
    let answered = answer(&server.app, preflight).unwrap();
    let mut names = answered.headers.keys();
    assert!(!names.any(|name| name.as_str().starts_with("access-control-")));
}
