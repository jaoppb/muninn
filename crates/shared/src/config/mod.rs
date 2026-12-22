//! Configuration read from `MUNINN_*` environment variables and validated as a whole, so one start
//! reports every problem at once.

mod error;
mod identity;
mod proxies;
mod server;
mod source;
mod telemetry;

use std::ffi::OsString;

pub use error::{ConfigError, ConfigErrors, InvalidValue};
pub use identity::{IdentityConfig, Registration};
pub use proxies::TrustedProxies;
pub use server::{DatabasePath, PublicUrl, ServerConfig};
pub use telemetry::{LogFilter, LogFormat, RequestIdPolicy, TelemetryConfig};

use source::Source;

/// What the variables say, before the filesystem is asked.
struct Read {
    config: Option<Config>,
    database: Option<DatabasePath>,
    errors: Vec<ConfigError>,
}

impl Read {
    fn new(lookup: &dyn Fn(&str) -> Option<OsString>) -> Self {
        let mut source = Source::new(lookup);
        let database = source.required("MUNINN_DATABASE_PATH", DatabasePath::parse);
        let server = ServerConfig::read(&mut source, database.clone());
        let telemetry = TelemetryConfig::read(&mut source);
        let identity = IdentityConfig::read(&mut source);
        let proxies = TrustedProxies::read(&mut source);
        let parts = server.zip(telemetry).zip(identity).zip(proxies);
        let config = parts.map(|(((server, telemetry), identity), proxies)| Config {
            server,
            telemetry,
            identity,
            proxies,
        });
        Self {
            config,
            database,
            errors: source.into_errors(),
        }
    }

    async fn checked(mut self) -> Result<Config, ConfigErrors> {
        let refusal = match &self.database {
            Some(database) => database.refusal().await,
            None => None,
        };
        self.errors
            .extend(refusal.map(|reason| ConfigError::Invalid {
                variable: "MUNINN_DATABASE_PATH",
                reason,
            }));
        let config = self.config.filter(|_| self.errors.is_empty());
        config.ok_or_else(|| ConfigErrors::new(self.errors))
    }
}

/// The whole, validated configuration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    server: ServerConfig,
    telemetry: TelemetryConfig,
    identity: IdentityConfig,
    proxies: TrustedProxies,
}

impl Config {
    /// Reads the configuration from the process environment.
    ///
    /// # Errors
    ///
    /// Returns every missing or invalid variable.
    pub fn from_env() -> impl Future<Output = Result<Self, ConfigErrors>> + Send {
        Self::from_lookup(|name| std::env::var_os(name))
    }

    /// Reads the configuration through `lookup`, which answers a variable name with its value.
    /// The variables are read at once; the future then checks the database path on disk.
    ///
    /// # Errors
    ///
    /// Returns every missing or invalid variable.
    pub fn from_lookup(
        lookup: impl Fn(&str) -> Option<OsString>,
    ) -> impl Future<Output = Result<Self, ConfigErrors>> + Send {
        Read::new(&lookup).checked()
    }

    /// Settings of the HTTP server and its data.
    #[must_use]
    pub const fn server(&self) -> &ServerConfig {
        &self.server
    }

    /// Settings of users and sign-in.
    #[must_use]
    pub const fn identity(&self) -> &IdentityConfig {
        &self.identity
    }

    /// The reverse proxies to believe.
    #[must_use]
    pub const fn proxies(&self) -> &TrustedProxies {
        &self.proxies
    }

    /// Settings of logging and request identification.
    #[must_use]
    pub const fn telemetry(&self) -> &TelemetryConfig {
        &self.telemetry
    }
}
