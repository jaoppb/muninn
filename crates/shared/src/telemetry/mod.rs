//! Logging: the subscriber, the panic hook and the per-request middleware. Log lines carry no
//! personal or financial data.

mod request;

use std::io;

use tracing::Subscriber;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::util::{SubscriberInitExt as _, TryInitError};

use crate::config::{LogFormat, TelemetryConfig};

pub use request::{REQUEST_ID_HEADER, trace_request};

/// A subscriber for `config` that writes its lines to `writer`.
pub fn subscriber<W>(config: &TelemetryConfig, writer: W) -> Box<dyn Subscriber + Send + Sync>
where
    W: for<'line> MakeWriter<'line> + Send + Sync + 'static,
{
    let builder = tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::new(config.filter().as_str()))
        .with_writer(writer);
    match config.format() {
        LogFormat::Human => Box::new(builder.finish()),
        LogFormat::Json => Box::new(builder.json().finish()),
    }
}

/// Logs to standard output for the rest of the process and keeps panic messages out of the log.
///
/// # Errors
///
/// Fails when a subscriber is already installed.
pub fn init(config: &TelemetryConfig) -> Result<(), TryInitError> {
    subscriber(config, io::stdout).try_init()?;
    log_panics_by_location();
    Ok(())
}

/// Replaces the panic hook for the whole process. A panic message may quote the data being
/// handled, so only its source location is logged.
pub fn log_panics_by_location() {
    std::panic::set_hook(Box::new(|panic| {
        let location = panic.location().map(ToString::to_string);
        tracing::error!(location, "panic");
    }));
}
