//! The version an action saw, stated in the body, as `If-Match`, or both (ADR 0011).

use axum::http::HeaderMap;
use axum::http::header::IF_MATCH;
use muninn_core::event_store::StreamVersion;

use super::{ErrorCode, Failure};

/// The version the caller saw, and how to answer when the record has moved on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Precondition {
    version: StreamVersion,
    stale: ErrorCode,
}

fn version(number: u64) -> Option<StreamVersion> {
    number.try_into().ok().map(StreamVersion::new)
}

/// The version of the one `If-Match: "<version>"` header, `None` without the header.
fn if_match(headers: &HeaderMap) -> Result<Option<StreamVersion>, Failure> {
    let mut values = headers.get_all(IF_MATCH).iter();
    let Some(first) = values.next() else {
        return Ok(None);
    };
    let alone = values.next().is_none().then_some(first);
    let quoted = alone.and_then(|value| value.to_str().ok());
    let number = quoted.and_then(|text| text.strip_prefix('"')?.strip_suffix('"'));
    number
        .and_then(|text| text.parse().ok())
        .and_then(version)
        .map(Some)
        .ok_or_else(|| ErrorCode::InvalidRequest.naming("If-Match"))
}

impl Precondition {
    /// Reads the body field `version` and the `If-Match` header.
    ///
    /// # Errors
    ///
    /// `precondition_required` without either, and `invalid_request` when one cannot be read or
    /// they disagree.
    pub fn stated(body: Option<u64>, headers: &HeaderMap) -> Result<Self, Failure> {
        let invalid = || ErrorCode::InvalidRequest.naming("version");
        let body = body.map(|number| version(number).ok_or_else(invalid));
        match (body.transpose()?, if_match(headers)?) {
            (None, None) => Err(ErrorCode::PreconditionRequired.into()),
            (Some(seen), None) => Ok(Self {
                version: seen,
                stale: ErrorCode::VersionConflict,
            }),
            (body, Some(seen)) if body.is_none_or(|body| body == seen) => Ok(Self {
                version: seen,
                stale: ErrorCode::PreconditionFailed,
            }),
            _ => Err(invalid()),
        }
    }

    /// Reads the `If-Match` header, the one way a change names the version it saw.
    ///
    /// # Errors
    ///
    /// `precondition_required` without it, and `invalid_request` when it cannot be read.
    pub fn required(headers: &HeaderMap) -> Result<Self, Failure> {
        let version = if_match(headers)?.ok_or(ErrorCode::PreconditionRequired)?;
        Ok(Self {
            version,
            stale: ErrorCode::PreconditionFailed,
        })
    }

    /// The version the caller saw.
    #[must_use]
    pub const fn version(&self) -> StreamVersion {
        self.version
    }

    /// The answer when the record is no longer at that version: 412 for `If-Match`, else 409.
    #[must_use]
    pub fn stale(&self) -> Failure {
        self.stale.into()
    }
}

/// The `ETag` of a resource at `version`.
#[must_use]
pub fn etag(version: StreamVersion) -> String {
    format!("\"{}\"", version.get())
}
