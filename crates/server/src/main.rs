//! The `muninn` binary.

use std::io::{self, Write as _};
use std::process::ExitCode;

use muninn::router::router;
use muninn::serve::{DRAIN_LIMIT, Shutdown, serve, termination};
use muninn_shared::config::{Config, ConfigErrors};
use muninn_shared::telemetry;
use tokio::net::TcpListener;
use tokio::runtime::Runtime;

#[derive(Debug, thiserror::Error)]
enum StartError {
    #[error("{0}")]
    Config(#[from] ConfigErrors),
    #[error("cannot start logging: {0}")]
    Telemetry(String),
    #[error("cannot listen on MUNINN_LISTEN_ADDR: {0}")]
    Listen(io::Error),
    #[error("server failed: {0}")]
    Serve(#[from] io::Error),
}

// `#[tokio::main]` expands to lint exceptions the workspace forbids, so the runtime is built here.
fn main() -> ExitCode {
    let ended = Runtime::new()
        .map_err(StartError::Serve)
        .and_then(|runtime| runtime.block_on(run()));
    ended.map_or_else(|error| report(&error), |()| ExitCode::SUCCESS)
}

/// Logging may not be up, so a failed start is reported on standard error.
fn report(error: &StartError) -> ExitCode {
    let reported = writeln!(io::stderr(), "{error}");
    drop(reported);
    ExitCode::FAILURE
}

async fn run() -> Result<(), StartError> {
    let config = Config::from_env().await?;
    telemetry::init(config.telemetry())
        .map_err(|error| StartError::Telemetry(error.to_string()))?;
    let listener = TcpListener::bind(config.server().listen())
        .await
        .map_err(StartError::Listen)?;
    let shutdown = termination()?;
    tracing::info!(address = %listener.local_addr()?, "listening");
    let router = router(config.telemetry().request_ids());
    serve(listener, router, Shutdown::new(shutdown, DRAIN_LIMIT)).await?;
    tracing::info!("stopped");
    Ok(())
}
