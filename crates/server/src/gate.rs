//! Deny by default: what a request passes before its handler. A route is public only by being
//! listed here.

use std::sync::Arc;

use axum::extract::{MatchedPath, Request, State};
use axum::http::{HeaderMap, Method, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use muninn_identity::adapters::http::{Service, admit_registration, authenticate, clearing_cookie};
use muninn_identity::application::Live;
use muninn_preferences::adapters::http::RegisteredLocale;
use muninn_shared::http::{API_BASE, Actor, ClientAddress, ErrorCode, Failure};

use crate::edge::Edge;

/// The routes anyone may call, relative to [`API_BASE`]. State-changing ones still pass the origin
/// and content type checks.
pub const PUBLIC: &[(Method, &str)] = &[
    (Method::GET, "/health/live"),
    (Method::GET, "/health/ready"),
    (Method::GET, "/registration"),
    (Method::POST, "/users"),
    (Method::POST, "/sessions"),
];

const REGISTRATION: &str = "/users";
const SESSION: &str = "/sessions/current";
const CSRF_HEADER: &str = "x-csrf-token";

/// What the gate checks against.
#[derive(Debug, Clone)]
pub(super) struct Gate {
    identity: Arc<Service>,
    edge: Edge,
}

impl Gate {
    pub(super) const fn new(identity: Arc<Service>, edge: Edge) -> Self {
        Self { identity, edge }
    }
}

/// `GET`, `HEAD` and `OPTIONS` change nothing; every other method may.
const fn changes_state(method: &Method) -> bool {
    !matches!(*method, Method::GET | Method::HEAD | Method::OPTIONS)
}

fn is_public(method: &Method, route: &str) -> bool {
    let method = if method == Method::HEAD {
        &Method::GET
    } else {
        method
    };
    PUBLIC
        .iter()
        .any(|(allowed, path)| allowed == method && *path == route)
}

/// The only value of a header, when there is exactly one and it is text.
fn single<'request>(headers: &'request HeaderMap, name: &str) -> Option<&'request str> {
    let mut values = headers.get_all(name).iter();
    let first = values.next()?;
    values.next().map_or_else(|| first.to_str().ok(), |_| None)
}

fn same_origin(edge: &Edge, headers: &HeaderMap) -> bool {
    if headers.contains_key(header::ORIGIN) {
        return single(headers, header::ORIGIN.as_str()) == Some(edge.origin());
    }
    single(headers, "sec-fetch-site") == Some("same-origin")
}

fn is_json(headers: &HeaderMap) -> bool {
    let declared = single(headers, header::CONTENT_TYPE.as_str()).unwrap_or_default();
    let essence = declared.split(';').next().unwrap_or_default();
    essence.trim().eq_ignore_ascii_case("application/json")
}

/// The matched route relative to [`API_BASE`]. A route outside it has none, so it is never public.
fn relative(matched: Option<&MatchedPath>) -> Option<&str> {
    matched.and_then(|path| path.as_str().strip_prefix(API_BASE))
}

/// The request being judged.
struct Asked {
    route: String,
    method: Method,
    client: ClientAddress,
}

fn asked(request: &Request) -> Asked {
    let route = relative(request.extensions().get::<MatchedPath>());
    let client = request.extensions().get::<ClientAddress>();
    Asked {
        route: route.unwrap_or_default().to_owned(),
        method: request.method().clone(),
        // The client layer is outside the gate, so an address is always there.
        client: client
            .copied()
            .unwrap_or_else(|| ClientAddress::new([0, 0, 0, 0].into())),
    }
}

/// Refuses a state-changing request that another site could have made.
fn from_the_app(gate: &Gate, asked: &Asked, headers: &HeaderMap) -> Result<(), Failure> {
    if !same_origin(&gate.edge, headers) {
        tracing::warn!(client_ip = %asked.client.address(), "origin refused");
        return Err(ErrorCode::OriginRefused.into());
    }
    if asked.route == REGISTRATION {
        admit_registration(&gate.identity, asked.client)?;
    }
    is_json(headers)
        .then_some(())
        .ok_or_else(|| ErrorCode::UnsupportedMediaType.into())
}

/// The session of a request to a route that is not public, with its CSRF token when it changes
/// state.
async fn signed_in(gate: &Gate, asked: &Asked, headers: &HeaderMap) -> Result<Live, Failure> {
    let live = authenticate(&gate.identity, headers).await?;
    let user = tracing::field::display(live.user().user_id());
    tracing::Span::current().record("user_id", user);
    let presented = single(headers, CSRF_HEADER).unwrap_or_default();
    if changes_state(&asked.method) && !gate.identity.csrf_matches(&live, presented) {
        tracing::warn!(client_ip = %asked.client.address(), "csrf token refused");
        return Err(ErrorCode::InvalidCsrfToken.into());
    }
    Ok(live)
}

/// Lets the request through, saying who it acts for.
async fn admit(gate: &Gate, request: &mut Request) -> Result<(), Failure> {
    let asked = asked(request);
    let headers = request.headers().clone();
    if changes_state(&asked.method) {
        from_the_app(gate, &asked, &headers)?;
    }
    if is_public(&asked.method, &asked.route) {
        return Ok(());
    }
    let live = signed_in(gate, &asked, &headers).await?;
    let actor = Actor::new(live.user().user_id());
    let registered = RegisteredLocale::new(live.user().registered().locale());
    request.extensions_mut().insert(actor);
    request.extensions_mut().insert(registered);
    request.extensions_mut().insert(live);
    Ok(())
}

/// A refused sign-out still makes the browser drop a session that is no longer live.
fn refusal(request: &Request, failure: Failure) -> Response {
    let route = relative(request.extensions().get::<MatchedPath>());
    let signing_out = request.method() == Method::DELETE && route == Some(SESSION);
    let mut response = failure.into_response();
    let dead = response.status() == axum::http::StatusCode::UNAUTHORIZED;
    if let Some(cookie) = clearing_cookie().filter(|_| dead && signing_out) {
        response.headers_mut().insert(header::SET_COOKIE, cookie);
    }
    response
}

/// The middleware every matched route runs behind.
pub(super) async fn check(State(gate): State<Gate>, mut request: Request, next: Next) -> Response {
    let admitted = admit(&gate, &mut request).await;
    match admitted {
        Ok(()) => next.run(request).await,
        Err(failure) => refusal(&request, failure),
    }
}
