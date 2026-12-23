//! The fields a body holds that the API does not know. `deny_unknown_fields` does not work with
//! `flatten`, so they are collected and refused.

use muninn_shared::http::{ErrorCode, Failure};
use serde::Deserialize;
use serde_json::{Map, Value};

/// What was left of a body.
#[derive(Default, Deserialize)]
pub(super) struct Unknown(Map<String, Value>);

impl Unknown {
    /// Refuses the body when something was left, naming the first of it.
    pub(super) fn refuse(&self) -> Result<(), Failure> {
        let first = self.0.keys().next();
        first.map_or(Ok(()), |name| Err(ErrorCode::InvalidRequest.naming(name)))
    }
}
