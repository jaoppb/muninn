//! How a change states the version it saw (ADR 0017).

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
fn refused(values: &[&str]) -> Outcome<StatusCode> {
    let stated = Precondition::required(&headers(values)?);
    Ok(stated.err().map_or(StatusCode::OK, status))
}

#[test]
fn a_stale_if_match_is_a_failed_precondition() {
    let seen = Precondition::required(&headers(&["\"3\""]).unwrap()).unwrap();
    assert_eq!(seen.version().get().get(), 3);
    assert_eq!(status(seen.stale()), StatusCode::PRECONDITION_FAILED);
}

#[test]
fn a_change_must_state_one_readable_version() {
    let missing = refused(&[]).unwrap();
    assert_eq!(missing, StatusCode::PRECONDITION_REQUIRED);
    let bad = StatusCode::BAD_REQUEST;
    for unreadable in ["3", "W/\"3\"", "*", "\"0\"", "\"x\""] {
        assert_eq!(refused(&[unreadable]).unwrap(), bad, "{unreadable}");
    }
    assert_eq!(refused(&["\"3\"", "\"3\""]).unwrap(), bad);
}

#[test]
fn an_etag_is_the_quoted_version() {
    let seen = Precondition::required(&headers(&["\"7\""]).unwrap());
    let version = seen.ok().map(|seen| etag(seen.version()));
    assert_eq!(version.as_deref(), Some("\"7\""));
}

#[test]
fn version_zero_says_nothing_was_there_yet() {
    let never = Precondition::since_unchanged(&headers(&["\"0\""]).unwrap());
    assert_eq!(never.ok(), Some(None));
    let seen = Precondition::since_unchanged(&headers(&["\"2\""]).unwrap());
    let seen = seen.ok().flatten().map(|version| version.get().get());
    assert_eq!(seen, Some(2));
    let missing = Precondition::since_unchanged(&headers(&[]).unwrap());
    let refused = missing.err().map(status);
    assert_eq!(refused, Some(StatusCode::PRECONDITION_REQUIRED));
}
