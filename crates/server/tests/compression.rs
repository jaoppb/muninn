//! What is sent compressed to a client that takes it, and unchanged to one that does not.

use std::error::Error;
use std::io::Read as _;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{HeaderMap, Request, header};
use axum::routing::get;
use muninn::router::wrap;
use muninn::web::{Asset, WebApp, beside};
use muninn_shared::config::RequestIdPolicy;
use tower::ServiceExt as _;

#[cfg(test)]
pub mod support;

type Outcome<T> = Result<T, Box<dyn Error>>;

const FILES: &[Asset] = &[
    Asset::new("/app.js", b"plain script")
        .with_brotli(b"br script")
        .with_gzip(b"gzip script"),
    Asset::new(
        "/font.woff2",
        b"font bytes that are long enough to be compressed",
    ),
];
const LONG: &str = r#"{"name":"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}"#;

struct Answer {
    headers: HeaderMap,
    body: Vec<u8>,
}

impl Answer {
    fn header(&self, name: header::HeaderName) -> &str {
        let value = self.headers.get(name);
        value
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
    }
}

fn app() -> Outcome<Router> {
    let json = || async { ([(header::CONTENT_TYPE, "application/json")], LONG) };
    let routes = Router::new().route("/answer", get(json));
    let routes = beside(routes, WebApp::new(FILES));
    let edge = support::edge("http://localhost", &[])?;
    Ok(wrap(routes, RequestIdPolicy::Generate, edge))
}

fn ask(path: &str, accepted: &str) -> Outcome<Answer> {
    send(app()?, path, accepted)
}

fn send(app: Router, path: &str, accepted: &str) -> Outcome<Answer> {
    let mut request = Request::builder().uri(path);
    if !accepted.is_empty() {
        request = request.header(header::ACCEPT_ENCODING, accepted);
    }
    let request = request.body(Body::empty())?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()?;
    runtime.block_on(read(app, request))
}

async fn read(app: Router, request: Request<Body>) -> Outcome<Answer> {
    let (parts, body) = app.oneshot(request).await?.into_parts();
    let body = to_bytes(body, 1 << 20).await?.to_vec();
    Ok(Answer {
        headers: parts.headers,
        body,
    })
}

fn decoded(answer: &Answer) -> Outcome<String> {
    let bytes = answer.body.as_slice();
    let mut text = String::new();
    match answer.header(header::CONTENT_ENCODING) {
        "br" => brotli::Decompressor::new(bytes, 4096).read_to_string(&mut text)?,
        "gzip" => flate2::read::GzDecoder::new(bytes).read_to_string(&mut text)?,
        _ => return Ok(String::from_utf8(answer.body.clone())?),
    };
    Ok(text)
}

#[test]
fn a_file_is_sent_as_the_copy_the_client_takes_brotli_first() {
    let cases = [
        ("gzip, deflate, br", "br", "br script"),
        ("br", "br", "br script"),
        ("GZIP", "gzip", "gzip script"),
        ("br;q=0, gzip", "gzip", "gzip script"),
        ("br; q=0.000, *", "gzip", "gzip script"),
        ("*", "br", "br script"),
        ("", "", "plain script"),
        ("identity", "", "plain script"),
        ("br;q=0, gzip;q=0", "", "plain script"),
    ];
    for (accepted, coding, body) in cases {
        let answered = ask("/app.js", accepted).unwrap();
        assert_eq!(answered.body, body.as_bytes(), "{accepted}");
        assert_eq!(answered.header(header::CONTENT_ENCODING), coding);
        assert_eq!(answered.header(header::VARY), "accept-encoding");
        assert_eq!(answered.header(header::CACHE_CONTROL), "no-cache");
    }
}

#[test]
fn a_file_without_copies_is_sent_as_it_is() {
    let answered = ask("/font.woff2", "br, gzip").unwrap();
    assert_eq!(answered.header(header::CONTENT_ENCODING), "");
    assert_eq!(answered.header(header::VARY), "");
    assert!(answered.body.starts_with(b"font bytes"));
}

#[test]
fn an_answer_is_compressed_as_it_is_sent_for_a_client_that_takes_it() {
    for coding in ["br", "gzip"] {
        let answered = ask("/answer", coding).unwrap();
        assert_eq!(answered.header(header::CONTENT_ENCODING), coding);
        assert_eq!(answered.header(header::VARY), "accept-encoding");
        assert_eq!(decoded(&answered).unwrap(), LONG, "{coding}");
    }
}

#[test]
fn an_answer_is_unchanged_for_a_client_that_takes_no_coding() {
    let answered = ask("/answer", "").unwrap();
    assert_eq!(answered.header(header::CONTENT_ENCODING), "");
    assert_eq!(answered.body, LONG.as_bytes());
}

/// The copies `build.rs` made of the app `web/dist` held when it was compiled.
#[cfg(feature = "web")]
mod embedded {
    use super::*;

    fn page(accepted: &str) -> Outcome<Answer> {
        let edge = support::edge("http://localhost", &[])?;
        let routes = beside(Router::new(), WebApp::embedded());
        let app = wrap(routes, RequestIdPolicy::Generate, edge);
        send(app, "/", accepted)
    }

    fn assert_smaller_copy(answered: &Answer, coding: &str, plain: &[u8]) {
        assert_eq!(answered.header(header::CONTENT_ENCODING), coding);
        assert!(answered.body.len() < plain.len(), "{coding}");
        let decoded = decoded(answered).ok().map(String::into_bytes);
        assert_eq!(decoded.as_deref(), Some(plain), "{coding}");
    }

    #[test]
    fn the_built_page_decodes_from_both_copies_to_its_plain_bytes() {
        let plain = page("identity").unwrap().body;
        assert_smaller_copy(&page("br").unwrap(), "br", &plain);
        assert_smaller_copy(&page("gzip").unwrap(), "gzip", &plain);
    }
}
