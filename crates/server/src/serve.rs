//! Serves until a shutdown is requested, then drains what is in flight for a bounded time.

use std::io;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use tokio::net::TcpListener;
use tokio::signal::unix::{Signal, SignalKind, signal};
use tokio::sync::Notify;

/// How long requests in flight get to finish once a shutdown is requested.
pub const DRAIN_LIMIT: Duration = Duration::from_secs(10);

/// When to stop and how long to wait for what is in flight.
#[derive(Debug)]
pub struct Shutdown<F> {
    requested: F,
    limit: Duration,
}

impl<F> Shutdown<F> {
    /// Stops once `requested` resolves, dropping requests still running after `limit`.
    pub const fn new(requested: F, limit: Duration) -> Self {
        Self { requested, limit }
    }
}

/// Listens for SIGTERM and SIGINT from the moment it is called, and resolves on the first.
///
/// # Errors
///
/// Fails when a signal handler cannot be installed.
pub fn termination() -> io::Result<impl Future<Output = ()> + Send + 'static> {
    let terminate = signal(SignalKind::terminate())?;
    let interrupt = signal(SignalKind::interrupt())?;
    Ok(first_of(terminate, interrupt))
}

async fn first_of(mut terminate: Signal, mut interrupt: Signal) {
    tokio::select! {
        _ = terminate.recv() => {}
        _ = interrupt.recv() => {}
    }
}

/// Serves `router` until `shutdown` says to stop.
///
/// # Errors
///
/// Fails when the listener does.
pub async fn serve(
    listener: TcpListener,
    router: Router,
    shutdown: Shutdown<impl Future<Output = ()> + Send + 'static>,
) -> io::Result<()> {
    let Shutdown { requested, limit } = shutdown;
    let draining = Arc::new(Notify::new());
    let started = Arc::clone(&draining);
    let service = router.into_make_service_with_connect_info::<SocketAddr>();
    let server = axum::serve(listener, service).with_graceful_shutdown(async move {
        requested.await;
        tracing::info!("shutting down");
        started.notify_one();
    });
    tokio::select! {
        result = server => result,
        () = expired(draining, limit) => {
            tracing::warn!("requests still running after the drain limit were dropped");
            Ok(())
        }
    }
}

async fn expired(draining: Arc<Notify>, limit: Duration) {
    draining.notified().await;
    tokio::time::sleep(limit).await;
}
