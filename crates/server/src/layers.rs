//! What every request and response gets, whatever the route.

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::Duration;

use axum::body::{Body, to_bytes};
use axum::extract::{ConnectInfo, Request, State};
use axum::http::header::{
    CACHE_CONTROL, CONTENT_SECURITY_POLICY, REFERRER_POLICY, STRICT_TRANSPORT_SECURITY,
    X_CONTENT_TYPE_OPTIONS,
};
use axum::http::{HeaderMap, HeaderName, HeaderValue};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use muninn_shared::http::{API_ROOT, ErrorCode};

use crate::edge::Edge;

/// The largest body the server reads.
pub const BODY_LIMIT: usize = 64 * 1024;

/// How long a request may take.
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);

/// Only what the web app loads, all from its own origin (ADR 0014).
const POLICY: &str = "default-src 'none'; script-src 'self'; style-src 'self'; font-src 'self'; \
    img-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'self'; \
    frame-ancestors 'none'";

/// Sent with every response.
const ALWAYS: [(HeaderName, &str); 3] = [
    (X_CONTENT_TYPE_OPTIONS, "nosniff"),
    (CONTENT_SECURITY_POLICY, POLICY),
    (REFERRER_POLICY, "no-referrer"),
];

const HSTS: &str = "max-age=31536000";

fn secure(headers: &mut HeaderMap, edge: &Edge) {
    for (name, value) in ALWAYS {
        headers.insert(name, HeaderValue::from_static(value));
    }
    if edge.secure() {
        headers.insert(STRICT_TRANSPORT_SECURITY, HeaderValue::from_static(HSTS));
    }
}

/// Adds the security headers, and keeps API answers out of caches.
pub(super) async fn security_headers(
    State(edge): State<Edge>,
    request: Request,
    next: Next,
) -> Response {
    let below = request.uri().path().strip_prefix(API_ROOT);
    let api = below.is_some_and(|rest| rest.starts_with('/'));
    let mut response = next.run(request).await;
    let headers = response.headers_mut();
    secure(headers, &edge);
    if api {
        headers.insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }
    response
}

/// Says which address the request came from, after the trusted proxies.
pub(super) async fn client_address(
    State(edge): State<Edge>,
    mut request: Request,
    next: Next,
) -> Response {
    let peer = request.extensions().get::<ConnectInfo<SocketAddr>>();
    let peer = peer.map_or(IpAddr::V4(Ipv4Addr::UNSPECIFIED), |info| info.0.ip());
    let client = edge.proxies().client(peer, request.headers());
    request.extensions_mut().insert(client);
    next.run(request).await
}

/// Answers `unavailable` when the request outlives `limit`. A write already running may still
/// finish; its client retries with the same id.
pub async fn time_limit(State(limit): State<Duration>, request: Request, next: Next) -> Response {
    let answered = tokio::time::timeout(limit, next.run(request)).await;
    answered.unwrap_or_else(|_| ErrorCode::Unavailable.into_response())
}

/// Reads the body up to [`BODY_LIMIT`] before the handler sees it.
pub(super) async fn body_limit(request: Request, next: Next) -> Response {
    let (parts, body) = request.into_parts();
    let Ok(bytes) = to_bytes(body, BODY_LIMIT).await else {
        return ErrorCode::PayloadTooLarge.into_response();
    };
    next.run(Request::from_parts(parts, Body::from(bytes)))
        .await
}
