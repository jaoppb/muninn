//! Throttling, client addresses, security headers and request limits.

use std::error::Error;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::http::{Method, StatusCode};
use axum::middleware::from_fn_with_state;
use axum::routing::get;
use muninn::layers::{BODY_LIMIT, time_limit};
use muninn::router::router;
use muninn_core::calendar::Instant;
use muninn_shared::clock::ManualClock;
use muninn_shared::config::{Registration, RequestIdPolicy};
use serde_json::json;

#[cfg(test)]
pub mod support;

use support::http::ORIGIN;
use support::raw::{Answer, Raw, answer, raw};
use support::server::{ANA, HER, PASSWORD, server, server_at};

type Outcome<T> = Result<T, Box<dyn Error>>;

const SIGN_IN: &str = "/api/v1/sessions";
const CURRENT: &str = "/api/v1/sessions/current";
const JSON: (&str, &str) = ("content-type", "application/json");
const FROM_APP: (&str, &str) = ("origin", ORIGIN);

fn wrong_sign_in(peer: &'static str, email: &str, forwarded: &str) -> Raw {
    let headers = [FROM_APP, JSON, ("x-forwarded-for", forwarded)];
    let mut sent = raw(Method::POST, SIGN_IN, &headers);
    sent.body = json!({"email": email, "password": "not the password"}).to_string();
    sent.peer = peer;
    sent
}

/// Fails ten times from `peer`, each with another email and forwarded address, and says how an
/// eleventh attempt, forwarded for yet another, is answered.
fn after_ten_failures(app: &Router, peer: &'static str) -> Outcome<Answer> {
    for number in 0..10 {
        let email = format!("{number}@example.org");
        let forwarded = format!("203.0.113.{number}");
        answer(app, wrong_sign_in(peer, &email, &forwarded))?;
    }
    answer(
        app,
        wrong_sign_in(peer, "eleventh@example.org", "198.51.100.1"),
    )
}

#[test]
fn a_forwarded_address_from_an_untrusted_peer_changes_nothing() {
    let server = server(Registration::Closed).unwrap();
    let answered = after_ten_failures(&server.app, "192.0.2.7:5000").unwrap();
    assert_eq!(answered.status, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(answered.code(), "too_many_requests");
    let wait: u64 = answered.header("retry-after").parse().unwrap();
    assert!((1..=900).contains(&wait), "{wait}");
}

#[test]
fn a_trusted_proxy_says_who_the_client_is() {
    let directory = support::directory().unwrap();
    let state = support::app_in(&directory, Registration::Closed).unwrap();
    let proxies = [("MUNINN_TRUSTED_PROXIES", "192.0.2.0/24")];
    let edge = support::edge(ORIGIN, &proxies).unwrap();
    let app = router(RequestIdPolicy::Generate, edge, state);
    let answered = after_ten_failures(&app, "192.0.2.7:5000").unwrap();
    assert_eq!(answered.status, StatusCode::UNAUTHORIZED);
}

#[test]
fn a_throttled_email_is_refused_with_the_right_password() {
    let clock = ManualClock::default();
    let server = server_at(Arc::new(clock.clone())).unwrap();
    server.register(HER).unwrap();
    for _ in 0..5 {
        server.sign_in(ANA, "not her password").unwrap();
    }
    for (millis, wait) in [(0, "60"), (1_000, "59")] {
        clock.set(Instant::from_unix_millis(millis));
        let answered = server.sign_in(ANA, PASSWORD).unwrap();
        assert_eq!(answered.status, StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(answered.headers.get("retry-after").unwrap(), wait);
    }
}

#[test]
fn the_sixth_registration_from_an_address_is_throttled() {
    let clock = ManualClock::default();
    let server = server_at(Arc::new(clock.clone())).unwrap();
    for _ in 0..5 {
        let answered = server.post("POST /users", json!({})).unwrap();
        assert_eq!(answered.status, StatusCode::BAD_REQUEST);
    }
    for (millis, wait) in [(0, "3600"), (1_000, "3599")] {
        clock.set(Instant::from_unix_millis(millis));
        let answered = server.register(HER).unwrap();
        assert_eq!(answered.status, StatusCode::TOO_MANY_REQUESTS);
        assert_eq!(answered.headers.get("retry-after").unwrap(), wait);
    }
}

const POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self'; font-src 'self'; \
    img-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'self'; \
    frame-ancestors 'none'";

fn assert_secured(answered: &Answer) {
    assert_eq!(answered.header("x-content-type-options"), "nosniff");
    assert_eq!(answered.header("content-security-policy"), POLICY);
    assert_eq!(answered.header("referrer-policy"), "no-referrer");
    assert_eq!(answered.header("cache-control"), "no-store");
}

#[test]
fn every_api_answer_carries_the_security_headers() {
    let server = server(Registration::Closed).unwrap();
    for path in ["/api/v1/health/live", CURRENT, "/api/v1/nope"] {
        let answered = answer(&server.app, raw(Method::GET, path, &[])).unwrap();
        assert_secured(&answered);
        assert_eq!(answered.header("strict-transport-security"), "");
    }
}

#[test]
fn an_https_public_url_sends_strict_transport_security() {
    let directory = support::directory().unwrap();
    let state = support::app_in(&directory, Registration::Closed).unwrap();
    let edge = support::edge("https://muninn.example.org", &[]).unwrap();
    let app = router(RequestIdPolicy::Generate, edge, state);
    let answered = answer(&app, raw(Method::GET, "/api/v1/health/live", &[])).unwrap();
    assert_eq!(
        answered.header("strict-transport-security"),
        "max-age=31536000"
    );
    let origin = ("origin", "https://muninn.example.org");
    let sent = raw(Method::POST, SIGN_IN, &[origin, JSON]);
    assert_eq!(answer(&app, sent).unwrap().code(), "invalid_request");
}

#[test]
fn a_body_over_the_limit_is_refused() {
    let server = server(Registration::Closed).unwrap();
    for (size, code) in [
        (BODY_LIMIT, "invalid_request"),
        (BODY_LIMIT + 1, "payload_too_large"),
    ] {
        let mut sent = raw(Method::POST, SIGN_IN, &[FROM_APP, JSON]);
        sent.body = "x".repeat(size);
        assert_eq!(answer(&server.app, sent).unwrap().code(), code, "{size}");
    }
}

async fn slow() {
    tokio::time::sleep(Duration::from_secs(5)).await;
}

#[test]
fn a_request_that_takes_too_long_answers_unavailable() {
    let limit = from_fn_with_state(Duration::from_millis(10), time_limit);
    let app = Router::new().route("/slow", get(slow)).layer(limit);
    let answered = answer(&app, raw(Method::GET, "/slow", &[])).unwrap();
    assert_eq!(answered.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(answered.code(), "unavailable");
}
