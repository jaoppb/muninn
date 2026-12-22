//! Requests with exactly the headers a test names.

use std::error::Error;
use std::net::SocketAddr;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::ConnectInfo;
use axum::http::{HeaderMap, Method, Request, StatusCode};
use muninn::layers::BODY_LIMIT;
use serde_json::Value;
use tower::ServiceExt as _;

type Outcome<T> = Result<T, Box<dyn Error>>;

/// One request, header by header.
#[derive(Debug)]
pub struct Raw {
    /// Method and path.
    pub line: (Method, &'static str),
    /// Every header.
    pub headers: Vec<(&'static str, String)>,
    /// The body.
    pub body: String,
    /// Where it comes from.
    pub peer: &'static str,
}

/// What came back.
#[derive(Debug)]
pub struct Answer {
    /// The status.
    pub status: StatusCode,
    /// The headers.
    pub headers: HeaderMap,
    /// The JSON body, `null` when it is not JSON.
    pub body: Value,
}

impl Answer {
    /// The error code, empty when there is none.
    #[must_use]
    pub fn code(&self) -> &str {
        let code = self.body.get("code").and_then(Value::as_str);
        code.unwrap_or_default()
    }

    /// A header, empty when absent.
    #[must_use]
    pub fn header(&self, name: &str) -> &str {
        let value = self.headers.get(name);
        value
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
    }
}

/// A request from `192.0.2.7` with an empty body.
#[must_use]
pub fn raw(method: Method, path: &'static str, headers: &[(&'static str, &str)]) -> Raw {
    let headers = headers
        .iter()
        .map(|(name, value)| (*name, (*value).to_owned()));
    Raw {
        line: (method, path),
        headers: headers.collect(),
        body: String::new(),
        peer: "192.0.2.7:5000",
    }
}

fn built(raw: Raw) -> Outcome<Request<Body>> {
    let (method, path) = raw.line;
    let mut builder = Request::builder().method(method).uri(path);
    for (name, value) in raw.headers {
        builder = builder.header(name, value);
    }
    let mut request = builder.body(Body::from(raw.body))?;
    let peer: SocketAddr = raw.peer.parse()?;
    request.extensions_mut().insert(ConnectInfo(peer));
    Ok(request)
}

/// Sends `request` on this thread.
///
/// # Errors
///
/// When the request cannot be built or sent.
pub fn answer(app: &Router, request: Raw) -> Outcome<Answer> {
    let request = built(request)?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    runtime.block_on(async {
        let response = app.clone().oneshot(request).await?;
        let (parts, body) = response.into_parts();
        let bytes = to_bytes(body, BODY_LIMIT).await?;
        Ok(Answer {
            status: parts.status,
            headers: parts.headers,
            body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        })
    })
}
