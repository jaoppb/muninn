//! Requests to the router, in process.

use std::error::Error;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{HeaderMap, Request, StatusCode, header};
use serde_json::Value;
use tower::ServiceExt as _;

/// What the server answered.
#[derive(Debug)]
pub struct Answer {
    /// The status.
    pub status: StatusCode,
    /// The headers.
    pub headers: HeaderMap,
    /// The JSON body.
    pub body: Value,
}

impl Answer {
    /// The `name=value` of the cookie the answer sets.
    #[must_use]
    pub fn cookie(&self) -> String {
        let set = self.headers.get(header::SET_COOKIE);
        let set = set
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default();
        set.split(';').next().unwrap_or_default().to_owned()
    }

    async fn read(response: axum::response::Response) -> Result<Self, Box<dyn Error>> {
        let status = response.status();
        let headers = response.headers().clone();
        let bytes = to_bytes(response.into_body(), 65_536).await?;
        Ok(Self {
            status,
            headers,
            body: serde_json::from_slice(&bytes)?,
        })
    }
}

/// The public URL of the test servers, as a browser sends it.
pub const ORIGIN: &str = "http://localhost";

/// A request with a JSON body, or none for `Value::Null`.
#[derive(Debug)]
pub struct Sent {
    /// `METHOD /path`, under `/api/v1`.
    pub line: &'static str,
    /// The body.
    pub body: Value,
    /// The `Cookie` header, empty for none.
    pub cookie: String,
    /// The `X-CSRF-Token` header, empty for none.
    pub csrf: String,
}

/// Sends `sent` on this thread, so a captured subscriber sees it.
///
/// # Errors
///
/// When the request cannot be built or the answer is not JSON.
pub fn send(app: &Router, sent: Sent) -> Result<Answer, Box<dyn Error>> {
    send_if_match(app, sent, None)
}

/// [`send`], naming in `If-Match` the version that was seen.
///
/// # Errors
///
/// As [`send`].
pub fn send_if_match(
    app: &Router,
    sent: Sent,
    seen: Option<u64>,
) -> Result<Answer, Box<dyn Error>> {
    let request = request(sent, seen)?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    runtime.block_on(async {
        let response = app.clone().oneshot(request).await?;
        Answer::read(response).await
    })
}

fn request(sent: Sent, seen: Option<u64>) -> Result<Request<Body>, Box<dyn Error>> {
    let (method, path) = sent.line.split_once(' ').ok_or("no method")?;
    let mut request = Request::builder()
        .method(method)
        .uri(format!("/api/v1{path}"))
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::ORIGIN, ORIGIN);
    if !sent.csrf.is_empty() {
        request = request.header("x-csrf-token", sent.csrf);
    }
    if let Some(version) = seen {
        request = request.header(header::IF_MATCH, format!("\"{version}\""));
    }
    if !sent.cookie.is_empty() {
        request = request.header(header::COOKIE, sent.cookie);
    }
    let body = match sent.body {
        Value::Null => Body::empty(),
        Value::String(raw) => Body::from(raw),
        other => Body::from(other.to_string()),
    };
    Ok(request.body(body)?)
}
