//! The drain limit: a shutdown never waits forever for a request.

use std::io;
use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::extract::State;
use axum::routing::get;
use muninn::serve::{Shutdown, serve};
use tokio::io::AsyncWriteExt as _;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Notify;

async fn hang(entered: State<Arc<Notify>>) {
    entered.notify_one();
    std::future::pending::<()>().await;
}

async fn notified(stop: Arc<Notify>) {
    stop.notified().await;
}

/// Shuts down while a request hangs and waits for the server to return.
async fn shut_down_mid_request() -> io::Result<()> {
    let entered = Arc::new(Notify::new());
    let app = Router::new()
        .route("/hang", get(hang))
        .with_state(Arc::clone(&entered));
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let stop = Arc::new(Notify::new());
    let limit = Duration::from_millis(50);
    let shutdown = Shutdown::new(notified(Arc::clone(&stop)), limit);
    let server = tokio::spawn(serve(listener, app, shutdown));

    let mut client = TcpStream::connect(address).await?;
    client
        .write_all(b"GET /hang HTTP/1.1\r\nHost: test\r\n\r\n")
        .await?;
    entered.notified().await;
    stop.notify_one();
    tokio::time::timeout(Duration::from_secs(5), server).await??
}

#[test]
fn a_request_that_never_finishes_is_dropped_after_the_drain_limit() {
    // `#[tokio::test]` expands to lint exceptions the workspace forbids.
    let runtime = tokio::runtime::Runtime::new().unwrap();
    assert!(runtime.block_on(shut_down_mid_request()).is_ok());
}
