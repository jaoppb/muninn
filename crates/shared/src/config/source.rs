//! Reads variables one by one and collects what is wrong with them.

use std::ffi::{OsStr, OsString};
use std::fmt;

use super::error::{ConfigError, InvalidValue};

pub(super) struct Source<'lookup> {
    lookup: &'lookup dyn Fn(&str) -> Option<OsString>,
    errors: Vec<ConfigError>,
}

impl fmt::Debug for Source<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Source").finish_non_exhaustive()
    }
}

impl<'lookup> Source<'lookup> {
    pub(super) fn new(lookup: &'lookup dyn Fn(&str) -> Option<OsString>) -> Self {
        Self {
            lookup,
            errors: Vec::new(),
        }
    }

    pub(super) fn into_errors(self) -> Vec<ConfigError> {
        self.errors
    }

    /// Parses a variable that must be set.
    pub(super) fn required<T>(
        &mut self,
        variable: &'static str,
        parse: fn(&str) -> Result<T, InvalidValue>,
    ) -> Option<T> {
        let value = (self.lookup)(variable).ok_or(ConfigError::Missing { variable });
        let parsed = value.and_then(|value| parsed(variable, &value, parse));
        self.record(parsed)
    }

    /// Parses a variable that has a default.
    pub(super) fn optional<T: Default>(
        &mut self,
        variable: &'static str,
        parse: fn(&str) -> Result<T, InvalidValue>,
    ) -> Option<T> {
        let value = (self.lookup)(variable);
        let parsed =
            value.map_or_else(|| Ok(T::default()), |value| parsed(variable, &value, parse));
        self.record(parsed)
    }

    fn record<T>(&mut self, parsed: Result<T, ConfigError>) -> Option<T> {
        parsed.map_or_else(|error| self.reject(error), Some)
    }

    fn reject<T>(&mut self, error: ConfigError) -> Option<T> {
        self.errors.push(error);
        None
    }
}

fn parsed<T>(
    variable: &'static str,
    value: &OsStr,
    parse: fn(&str) -> Result<T, InvalidValue>,
) -> Result<T, ConfigError> {
    text_of(value)
        .and_then(parse)
        .map_err(|reason| ConfigError::Invalid { variable, reason })
}

fn text_of(value: &OsStr) -> Result<&str, InvalidValue> {
    let text = value.to_str().ok_or(InvalidValue::NotUnicode)?;
    let filled = (!text.is_empty()).then_some(text);
    filled.ok_or(InvalidValue::Empty)
}
