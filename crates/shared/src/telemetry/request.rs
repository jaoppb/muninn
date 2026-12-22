//! Gives every request an id and writes one line about it. The line holds only what is listed here:
//! never the raw path, the query, a header or a body.

use std::net::SocketAddr;
use std::time::Instant;

use axum::extract::{ConnectInfo, MatchedPath, Request, State};
use axum::http::{HeaderMap, HeaderValue, Method};
use axum::middleware::Next;
use axum::response::Response;
use muninn_core::ids::CorrelationId;
use tracing::Instrument as _;
use uuid::Uuid;

use crate::config::RequestIdPolicy;

/// The header that carries a request's id, in and out.
pub const REQUEST_ID_HEADER: &str = "x-request-id";

/// Middleware that runs a request inside a span holding its id, logs the outcome and returns the id
/// in [`REQUEST_ID_HEADER`].
pub async fn trace_request(
    State(policy): State<RequestIdPolicy>,
    mut request: Request,
    next: Next,
) -> Response {
    let request_id = request_id(policy, request.headers());
    // Handlers record it as the correlation id of the events the request leads to.
    request
        .extensions_mut()
        .insert(CorrelationId::from(request_id));
    // An `error` span stays enabled at every level, so each line of a request keeps its id.
    let span =
        tracing::error_span!("request", request_id = %request_id, user_id = tracing::field::Empty);
    let mut response = run_logged(request, next).instrument(span).await;
    if let Ok(value) = HeaderValue::from_str(&request_id.to_string()) {
        response.headers_mut().insert(REQUEST_ID_HEADER, value);
    }
    response
}

fn request_id(policy: RequestIdPolicy, headers: &HeaderMap) -> Uuid {
    match (policy, sent_id(headers)) {
        (RequestIdPolicy::Accept, Some(sent)) => sent,
        _ => Uuid::now_v7(),
    }
}

/// The id the client sent, when it is a UUID.
fn sent_id(headers: &HeaderMap) -> Option<Uuid> {
    let value = headers.get(REQUEST_ID_HEADER)?;
    Uuid::try_parse_ascii(value.as_bytes()).into_iter().next()
}

async fn run_logged(request: Request, next: Next) -> Response {
    let method = method_name(request.method());
    let route = request.extensions().get::<MatchedPath>().cloned();
    let client = request.extensions().get::<ConnectInfo<SocketAddr>>();
    let client_ip = client.map(|ConnectInfo(address)| address.ip().to_string());
    let started = Instant::now();
    let response = next.run(request).await;
    tracing::info!(
        method,
        route = route.as_ref().map_or("unmatched", MatchedPath::as_str),
        status = response.status().as_u16(),
        latency_us = u64::try_from(started.elapsed().as_micros()).unwrap_or(u64::MAX),
        client_ip,
        "request"
    );
    response
}

/// A method is client input: only the registered ones are logged as sent.
const fn method_name(method: &Method) -> &'static str {
    match *method {
        Method::GET => "GET",
        Method::HEAD => "HEAD",
        Method::POST => "POST",
        Method::PUT => "PUT",
        Method::PATCH => "PATCH",
        Method::DELETE => "DELETE",
        Method::OPTIONS => "OPTIONS",
        _ => "OTHER",
    }
}
