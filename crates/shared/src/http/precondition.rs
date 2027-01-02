//! The version a change saw, stated in `If-Match` (ADR 0017).

use axum::http::HeaderMap;
use axum::http::header::IF_MATCH;
use muninn_core::event_store::StreamVersion;

use super::{ErrorCode, Failure};

/// The version the caller saw.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Precondition {
    version: StreamVersion,
}

fn version(number: u64) -> Option<StreamVersion> {
    number.try_into().ok().map(StreamVersion::new)
}

fn unreadable() -> Failure {
    ErrorCode::InvalidRequest.naming("If-Match")
}

/// The number of the one `If-Match: "<number>"` header, `None` without the header.
fn if_match(headers: &HeaderMap) -> Result<Option<u64>, Failure> {
    let mut values = headers.get_all(IF_MATCH).iter();
    let Some(first) = values.next() else {
        return Ok(None);
    };
    let alone = values.next().is_none().then_some(first);
    let quoted = alone.and_then(|value| value.to_str().ok());
    let number = quoted.and_then(|text| text.strip_prefix('"')?.strip_suffix('"'));
    number
        .and_then(|text| text.parse().ok())
        .map(Some)
        .ok_or_else(unreadable)
}

impl Precondition {
    /// Reads the `If-Match` header, the one way a change names the version it saw.
    ///
    /// # Errors
    ///
    /// `precondition_required` without it, and `invalid_request` when it cannot be read.
    pub fn required(headers: &HeaderMap) -> Result<Self, Failure> {
        let number = if_match(headers)?.ok_or(ErrorCode::PreconditionRequired)?;
        let version = version(number).ok_or_else(unreadable)?;
        Ok(Self { version })
    }

    /// Reads `If-Match` for a record that can be read before its first change, where `"0"` says
    /// it was never changed and gives `None`.
    ///
    /// # Errors
    ///
    /// As [`Precondition::required`].
    pub fn since_unchanged(headers: &HeaderMap) -> Result<Option<StreamVersion>, Failure> {
        let number = if_match(headers)?.ok_or(ErrorCode::PreconditionRequired)?;
        Ok(version(number))
    }

    /// The version the caller saw.
    #[must_use]
    pub const fn version(&self) -> StreamVersion {
        self.version
    }

    /// The answer when the record is no longer at that version.
    #[must_use]
    pub fn stale(self) -> Failure {
        ErrorCode::PreconditionFailed.into()
    }
}

/// The `ETag` of a resource at `version`.
#[must_use]
pub fn etag(version: StreamVersion) -> String {
    format!("\"{}\"", version.get())
}
