//! How an action states the version it saw (ADR 0011).

use axum::http::header::IF_MATCH;
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::IntoResponse as _;
use muninn_shared::http::{Failure, Precondition, etag};

type Outcome<T> = Result<T, Box<dyn std::error::Error>>;

fn headers(values: &[&str]) -> Outcome<HeaderMap> {
    let mut headers = HeaderMap::new();
    for value in values {
        headers.append(IF_MATCH, HeaderValue::from_str(value)?);
    }
    Ok(headers)
}

fn status(failure: Failure) -> StatusCode {
    failure.into_response().status()
}

/// The status of a precondition that cannot be read, `OK` when it can.
fn refused(body: Option<u64>, values: &[&str]) -> Outcome<StatusCode> {
    let stated = Precondition::stated(body, &headers(values)?);
    Ok(stated.err().map_or(StatusCode::OK, status))
}

/// The version seen, and the status once the record has moved on.
fn stale(body: Option<u64>, values: &[&str]) -> Outcome<(u64, StatusCode)> {
    let seen = Precondition::stated(body, &headers(values)?);
    let seen = seen.map_err(|_| "not readable")?;
    Ok((seen.version().get().get(), status(seen.stale())))
}

#[test]
fn a_stale_body_version_is_a_conflict_and_a_stale_if_match_a_failed_precondition() {
    assert_eq!(stale(Some(3), &[]).unwrap(), (3, StatusCode::CONFLICT));
    let failed = StatusCode::PRECONDITION_FAILED;
    assert_eq!(stale(None, &["\"3\""]).unwrap(), (3, failed));
    assert_eq!(stale(Some(3), &["\"3\""]).unwrap(), (3, failed));
}

#[test]
fn an_action_must_state_one_readable_version() {
    let missing = refused(None, &[]).unwrap();
    assert_eq!(missing, StatusCode::PRECONDITION_REQUIRED);
    let bad = StatusCode::BAD_REQUEST;
    assert_eq!(refused(Some(0), &[]).unwrap(), bad);
    assert_eq!(refused(Some(2), &["\"3\""]).unwrap(), bad);
    for unreadable in ["3", "W/\"3\"", "*", "\"0\"", "\"x\""] {
        assert_eq!(refused(None, &[unreadable]).unwrap(), bad, "{unreadable}");
    }
    assert_eq!(refused(None, &["\"3\"", "\"3\""]).unwrap(), bad);
}

#[test]
fn an_etag_is_the_quoted_version() {
    let seen = Precondition::stated(Some(7), &HeaderMap::new());
    let version = seen.ok().map(|seen| etag(seen.version()));
    assert_eq!(version.as_deref(), Some("\"7\""));
}
