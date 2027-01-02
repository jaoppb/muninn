//! Configuration errors. They name the variable and never echo its value, which may hold a secret.

use std::fmt;

/// Why a value was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum InvalidValue {
    /// The variable is set to nothing.
    #[error("must not be empty")]
    Empty,
    /// The value is not valid UTF-8.
    #[error("must be valid UTF-8")]
    NotUnicode,
    /// Not a socket address.
    #[error("must be an IP address and port, such as 127.0.0.1:8080")]
    ListenAddress,
    /// The path names a directory.
    #[error("must name a file, not a directory")]
    DatabaseIsDirectory,
    /// The directory that would hold the database does not exist.
    #[error("must be inside an existing directory, or one whose parent exists")]
    DatabaseParentMissing,
    /// Not an origin.
    #[error("must be an origin such as https://muninn.example.org, without path or credentials")]
    PublicUrl,
    /// Plain `http` to a host other than this machine.
    #[error("must use https unless the host is localhost or a loopback address")]
    InsecurePublicUrl,
    /// Unknown log format.
    #[error("must be `human` or `json`")]
    LogFormat,
    /// Not a tracing filter directive.
    #[error("must be a filter such as `info` or `info,muninn=debug`")]
    LogFilter,
    /// Unknown registration mode.
    #[error("must be `closed` or `open`")]
    Registration,
    /// Not a name of the IANA time zone database.
    #[error("must be a time zone of the IANA database, such as `America/Sao_Paulo`")]
    TimeZone,
    /// Not a list of addresses.
    #[error("must be a comma-separated list of IP addresses or CIDR ranges")]
    TrustedProxies,
    /// Unknown request id policy.
    #[error("must be `generate` or `accept`")]
    RequestIdPolicy,
}

/// One variable that stops the server from starting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ConfigError {
    /// A required variable is not set.
    #[error("{variable} is required")]
    Missing {
        /// The variable's name.
        variable: &'static str,
    },
    /// A variable is set to a value that cannot be used.
    #[error("{variable} {reason}")]
    Invalid {
        /// The variable's name.
        variable: &'static str,
        /// What is wrong with the value.
        reason: InvalidValue,
    },
}

/// Every configuration error found in one start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigErrors(Vec<ConfigError>);

impl ConfigErrors {
    pub(super) const fn new(errors: Vec<ConfigError>) -> Self {
        Self(errors)
    }

    /// The errors, in the order the variables are read.
    #[must_use]
    pub fn errors(&self) -> &[ConfigError] {
        &self.0
    }
}

impl fmt::Display for ConfigErrors {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0
            .iter()
            .try_for_each(|error| writeln!(formatter, "invalid configuration: {error}"))
    }
}

impl std::error::Error for ConfigErrors {}
