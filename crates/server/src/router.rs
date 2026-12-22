//! Mounts the routes under `/api/v1` and wraps them with the cross-cutting layers.

use axum::Router;
use axum::middleware::from_fn_with_state;
use muninn_shared::config::RequestIdPolicy;
use muninn_shared::store::Store;
use muninn_shared::telemetry::trace_request;
use tower_http::catch_panic::CatchPanicLayer;

use crate::{error, openapi};

/// The server's HTTP surface.
pub fn router(request_ids: RequestIdPolicy, store: Store) -> Router {
    let (routes, _document) = openapi::api().split_for_parts();
    let routes = routes.with_state(store);
    wrap(routes, request_ids)
}

/// Adds what every route gets: the error fallbacks, panic recovery and the request log. The log is
/// outermost, so it sees the answer a panic turned into.
pub fn wrap(routes: Router, request_ids: RequestIdPolicy) -> Router {
    routes
        .fallback(error::not_found)
        .method_not_allowed_fallback(error::method_not_allowed)
        .layer(CatchPanicLayer::custom(error::panicked))
        .layer(from_fn_with_state(request_ids, trace_request))
}
