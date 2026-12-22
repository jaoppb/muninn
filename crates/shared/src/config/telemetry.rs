//! How the server logs and how it identifies requests.

use tracing_subscriber::EnvFilter;

use super::error::InvalidValue;
use super::source::Source;

/// Settings of logging and request identification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TelemetryConfig {
    format: LogFormat,
    filter: LogFilter,
    request_ids: RequestIdPolicy,
}

impl TelemetryConfig {
    pub(super) fn read(source: &mut Source<'_>) -> Option<Self> {
        let format = source.optional("MUNINN_LOG_FORMAT", LogFormat::parse);
        let filter = source.optional("MUNINN_LOG", LogFilter::parse);
        let request_ids = source.optional("MUNINN_REQUEST_ID", RequestIdPolicy::parse);
        Some(Self {
            format: format?,
            filter: filter?,
            request_ids: request_ids?,
        })
    }

    /// The shape of a log line.
    #[must_use]
    pub const fn format(&self) -> LogFormat {
        self.format
    }

    /// Which events are logged.
    #[must_use]
    pub const fn filter(&self) -> &LogFilter {
        &self.filter
    }

    /// Where a request's id comes from.
    #[must_use]
    pub const fn request_ids(&self) -> RequestIdPolicy {
        self.request_ids
    }
}

/// The shape of a log line.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LogFormat {
    /// Readable text.
    #[default]
    Human,
    /// One JSON object per line.
    Json,
}

impl LogFormat {
    fn parse(value: &str) -> Result<Self, InvalidValue> {
        match value {
            "human" => Ok(Self::Human),
            "json" => Ok(Self::Json),
            _ => Err(InvalidValue::LogFormat),
        }
    }
}

/// A validated `tracing` filter directive, `info` by default.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogFilter(String);

impl LogFilter {
    fn parse(value: &str) -> Result<Self, InvalidValue> {
        EnvFilter::try_new(value)
            .map(|_| Self(value.to_owned()))
            .map_err(|_| InvalidValue::LogFilter)
    }

    /// The directive as configured.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Default for LogFilter {
    fn default() -> Self {
        Self("info".to_owned())
    }
}

/// Where a request's id comes from.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum RequestIdPolicy {
    /// The server makes a new id and ignores what the client sent.
    #[default]
    Generate,
    /// A UUID sent in `x-request-id` is reused; anything else is replaced.
    Accept,
}

impl RequestIdPolicy {
    fn parse(value: &str) -> Result<Self, InvalidValue> {
        match value {
            "generate" => Ok(Self::Generate),
            "accept" => Ok(Self::Accept),
            _ => Err(InvalidValue::RequestIdPolicy),
        }
    }
}
