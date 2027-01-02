//! Mounts the routes under the API's base path and wraps them with the cross-cutting layers.

use axum::Router;
use axum::middleware::{from_fn, from_fn_with_state};
use muninn_shared::config::RequestIdPolicy;
use muninn_shared::http::API_BASE;
use muninn_shared::telemetry::trace_request;
use tower_http::catch_panic::CatchPanicLayer;

use crate::app::AppState;
use crate::compression;
use crate::edge::Edge;
use crate::gate::{self, Gate};
use crate::interest::{self, Interest};
use crate::layers::{self, REQUEST_TIMEOUT};
use crate::web::{self, WebApp};
use crate::{error, openapi, preferences};

/// The server's HTTP surface: the API, and the web app beside it.
pub fn router(request_ids: RequestIdPolicy, edge: Edge, state: AppState) -> Router {
    let (routes, _document) = openapi::api().split_for_parts();
    let gate = Gate::new(state.shared_identity(), edge.clone());
    let interest = Interest::new(state.entries().interest(), state.shared_preferences());
    let preferences = state.shared_preferences();
    let api = Router::new().nest(API_BASE, routes.with_state(state));
    let api = api.route_layer(from_fn_with_state(interest, interest::ensure));
    let api = api.route_layer(from_fn_with_state(preferences, preferences::stamp));
    let routes = guard(api, gate);
    wrap(web::beside(routes, WebApp::embedded()), request_ids, edge)
}

/// Puts the body limit, then the gate, in front of every route. A request without a route stays
/// a 404.
fn guard(routes: Router, gate: Gate) -> Router {
    routes
        .route_layer(from_fn(layers::body_limit))
        .route_layer(from_fn_with_state(gate, gate::check))
}

/// Adds what every response gets.
///
/// That is the wrong-method answer, the time limit, panic recovery, compression, the security
/// headers and the request log. The log is outermost, so it sees the answer a panic turned into.
pub fn wrap(routes: Router, request_ids: RequestIdPolicy, edge: Edge) -> Router {
    routes
        .method_not_allowed_fallback(error::method_not_allowed)
        .layer(from_fn_with_state(edge.clone(), layers::client_address))
        .layer(from_fn_with_state(REQUEST_TIMEOUT, layers::time_limit))
        .layer(CatchPanicLayer::custom(error::panicked))
        .layer(compression::layer())
        .layer(from_fn_with_state(edge, layers::security_headers))
        .layer(from_fn_with_state(request_ids, trace_request))
}
