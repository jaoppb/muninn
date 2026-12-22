//! The `muninn` binary.

use std::error::Error;
use std::io::{self, Write as _};
use std::process::ExitCode;

use muninn::router::router;
use muninn::serve::{DRAIN_LIMIT, Shutdown, serve, termination};
use muninn_shared::config::{Config, ConfigErrors, ServerConfig};
use muninn_shared::store::{OpenError, Sources, Store, StoreSettings};
use muninn_shared::telemetry;
use tokio::net::TcpListener;
use tokio::runtime::Runtime;

#[derive(Debug, thiserror::Error)]
enum StartError {
    #[error("{0}")]
    Config(#[from] ConfigErrors),
    #[error("cannot start logging: {0}")]
    Telemetry(String),
    #[error("cannot open the event store")]
    Store(#[from] OpenError),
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
    let causes = std::iter::successors(Error::source(error), |cause| (*cause).source());
    let message = causes.fold(error.to_string(), |message, cause| {
        format!("{message}: {cause}")
    });
    let reported = writeln!(io::stderr(), "{message}");
    drop(reported);
    ExitCode::FAILURE
}

/// Opens the database before the server listens, and says what is wrong with its files.
async fn open_store(server: &ServerConfig) -> Result<Store, OpenError> {
    let settings = StoreSettings::new(server.database().as_path(), server.master_key());
    let opened = Store::open(settings, Sources::default()).await?;
    for warning in opened.warnings() {
        tracing::warn!("{warning}");
    }
    Ok(opened.store().clone())
}

async fn run() -> Result<(), StartError> {
    let config = Config::from_env().await?;
    telemetry::init(config.telemetry())
        .map_err(|error| StartError::Telemetry(error.to_string()))?;
    let store = open_store(config.server()).await?;
    let listener = TcpListener::bind(config.server().listen())
        .await
        .map_err(StartError::Listen)?;
    let shutdown = termination()?;
    tracing::info!(address = %listener.local_addr()?, "listening");
    let router = router(config.telemetry().request_ids(), store);
    serve(listener, router, Shutdown::new(shutdown, DRAIN_LIMIT)).await?;
    tracing::info!("stopped");
    Ok(())
}
