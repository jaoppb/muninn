//! The `muninn` binary.

use std::error::Error;
use std::io::{self, Write as _};
use std::process::ExitCode;

use muninn::cli::{self, Invocation};
use muninn::read_models::registry;
use muninn::router::router;
use muninn::serve::{DRAIN_LIMIT, Shutdown, serve, termination};
use muninn::startup::{StartupError, rebuild, store_to_serve};
use muninn_shared::config::{Config, ConfigErrors};
use muninn_shared::store::read_models::Selection;
use muninn_shared::telemetry;
use tokio::net::TcpListener;
use tokio::runtime::Runtime;

#[derive(Debug, thiserror::Error)]
enum StartError {
    #[error("{0}")]
    Config(#[from] ConfigErrors),
    #[error("cannot start logging: {0}")]
    Telemetry(String),
    #[error(transparent)]
    Store(#[from] StartupError),
    #[error("cannot listen on MUNINN_LISTEN_ADDR: {0}")]
    Listen(io::Error),
    #[error("server failed: {0}")]
    Serve(#[from] io::Error),
}

// `#[tokio::main]` expands to lint exceptions the workspace forbids, so the runtime is built here.
fn main() -> ExitCode {
    match cli::parse(std::env::args_os()) {
        Ok(invocation) => start(invocation),
        Err(usage) => refuse(&usage),
    }
}

/// Help or a usage mistake, printed where each belongs.
fn refuse(usage: &clap::Error) -> ExitCode {
    let printed = usage.print();
    drop(printed);
    u8::try_from(usage.exit_code()).map_or(ExitCode::FAILURE, ExitCode::from)
}

fn start(invocation: Invocation) -> ExitCode {
    let ended = Runtime::new()
        .map_err(StartError::Serve)
        .and_then(|runtime| runtime.block_on(run(invocation)));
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

async fn run(invocation: Invocation) -> Result<(), StartError> {
    let config = Config::from_env().await?;
    telemetry::init(config.telemetry())
        .map_err(|error| StartError::Telemetry(error.to_string()))?;
    match invocation {
        Invocation::Serve => listen(&config).await,
        Invocation::Rebuild(selection) => replay(&config, &selection).await,
    }
}

async fn replay(config: &Config, selection: &Selection) -> Result<(), StartError> {
    let rebuilt = rebuild(config.server(), registry(), selection).await?;
    let names = rebuilt.names().join(", ");
    tracing::info!(read_models = %names, events = rebuilt.replayed(), "rebuilt");
    Ok(())
}

async fn listen(config: &Config) -> Result<(), StartError> {
    let store = store_to_serve(config.server(), registry()).await?;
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
