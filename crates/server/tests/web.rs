//! The web app beside the API: which paths answer which file, and how long a browser may keep it.

use std::error::Error;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::http::{HeaderMap, Method, Request, StatusCode};
use muninn::router::wrap;
use muninn::web::{Asset, WebApp, beside};
use muninn_shared::config::RequestIdPolicy;
use tower::ServiceExt as _;

#[cfg(test)]
pub mod support;

type Outcome<T> = Result<T, Box<dyn Error>>;

const PAGE: &str = "<!doctype html><title>page</title>";
const FILES: &[Asset] = &[
    Asset::new("/index.html", PAGE.as_bytes()),
    Asset::new("/assets/app-1a2b.js", b"script"),
    Asset::new("/assets/font-3c4d.woff2", b"font"),
    Asset::new("/favicon.svg", b"<svg/>"),
];
const FOREVER: &str = "public, max-age=31536000, immutable";

struct Answer {
    status: StatusCode,
    headers: HeaderMap,
    body: String,
}

impl Answer {
    fn header(&self, name: &str) -> &str {
        let value = self.headers.get(name);
        value
            .and_then(|value| value.to_str().ok())
            .unwrap_or_default()
    }
}

fn app() -> Outcome<Router> {
    let routes = beside(Router::new(), WebApp::new(FILES));
    let edge = support::edge("http://localhost", &[])?;
    Ok(wrap(routes, RequestIdPolicy::Generate, edge))
}

fn ask(app: Router, method: Method, path: &str) -> Outcome<Answer> {
    let request = Request::builder().method(method).uri(path);
    let request = request.body(Body::empty())?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()?;
    runtime.block_on(async {
        let (parts, body) = app.oneshot(request).await?.into_parts();
        let bytes = to_bytes(body, 1 << 20).await?;
        Ok(Answer {
            status: parts.status,
            headers: parts.headers,
            body: String::from_utf8_lossy(&bytes).into_owned(),
        })
    })
}

fn get(path: &str) -> Outcome<Answer> {
    ask(app()?, Method::GET, path)
}

fn assert_page(answered: &Answer, path: &str) {
    assert_eq!(answered.status, StatusCode::OK, "{path}");
    assert_eq!(answered.body, PAGE, "{path}");
    assert_eq!(answered.header("content-type"), "text/html; charset=utf-8");
    assert_eq!(answered.header("cache-control"), "no-cache");
}

#[test]
fn the_root_and_every_deep_link_answer_the_page_to_be_revalidated() {
    let paths = ["/", "/index.html", "/months/2026-12", "/sign-in?next=%2F"];
    let lookalikes = ["/apiary", "/assetsfoo", "/a.b/c.d"];
    for path in paths.into_iter().chain(lookalikes) {
        assert_page(&get(path).unwrap(), path);
    }
}

#[test]
fn a_hashed_asset_is_served_with_its_type_and_kept_for_a_year() {
    let cases = [
        ("/assets/app-1a2b.js", "text/javascript; charset=utf-8"),
        ("/assets/font-3c4d.woff2", "font/woff2"),
    ];
    for (path, kind) in cases {
        let answered = get(path).unwrap();
        assert_eq!(answered.status, StatusCode::OK, "{path}");
        assert_eq!(answered.header("content-type"), kind);
        assert_eq!(answered.header("cache-control"), FOREVER);
        assert_eq!(answered.header("x-content-type-options"), "nosniff");
    }
}

#[test]
fn a_file_outside_the_hashed_directory_is_revalidated() {
    let answered = get("/favicon.svg").unwrap();
    assert_eq!(answered.header("content-type"), "image/svg+xml");
    assert_eq!(answered.header("cache-control"), "no-cache");
}

#[test]
fn a_missing_asset_and_an_unknown_api_path_are_not_the_page() {
    let paths = ["/assets/app-old.js", "/assets", "/api", "/api/v1/nope"];
    for path in paths {
        let answered = get(path).unwrap();
        assert_eq!(answered.status, StatusCode::NOT_FOUND, "{path}");
        assert_eq!(answered.body, r#"{"code":"not_found","params":{}}"#);
        assert_ne!(answered.header("cache-control"), FOREVER);
    }
}

#[test]
fn only_reads_answer_files() {
    let posted = ask(app().unwrap(), Method::POST, "/months").unwrap();
    assert_eq!(posted.status, StatusCode::NOT_FOUND);
    let head = ask(app().unwrap(), Method::HEAD, "/months").unwrap();
    assert_eq!(head.status, StatusCode::OK);
    assert_eq!(head.body, "");
}

#[test]
fn every_page_carries_the_content_security_policy() {
    let answered = get("/").unwrap();
    let policy = answered.header("content-security-policy");
    assert!(policy.starts_with("default-src 'none'; script-src 'self';"));
    assert!(policy.contains("frame-ancestors 'none'"));
    assert!(!policy.contains("unsafe"));
}

#[test]
fn a_binary_built_without_the_app_answers_not_found() {
    let routes = beside(Router::new(), WebApp::new(&[]));
    let answered = ask(routes, Method::GET, "/").unwrap();
    assert_eq!(answered.status, StatusCode::NOT_FOUND);
}

/// The router of the binary, over the app `web/dist` held when it was compiled.
#[cfg(feature = "web")]
mod embedded {
    use muninn::router::router;
    use muninn_shared::config::Registration;

    use super::*;

    fn served(path: &str) -> Outcome<Answer> {
        let state = support::app_in(&support::directory()?, Registration::Closed)?;
        let edge = support::edge("http://localhost", &[])?;
        ask(
            router(RequestIdPolicy::Generate, edge, state),
            Method::GET,
            path,
        )
    }

    /// The first `/assets/` address the page loads.
    fn linked_asset(page: &str) -> Outcome<String> {
        let start = page.find("/assets/").ok_or("the page loads no asset")?;
        let rest = page.get(start..).unwrap_or_default();
        let end = rest.find('"').ok_or("an unquoted address")?;
        Ok(rest.get(..end).unwrap_or_default().to_owned())
    }

    #[test]
    fn a_deep_link_answers_the_built_page_without_a_session() {
        let answered = served("/months/2026-12").unwrap();
        assert_eq!(answered.status, StatusCode::OK);
        assert!(answered.body.contains(r#"<div id="app">"#));
    }

    #[test]
    fn the_assets_the_built_page_loads_are_served() {
        let page = served("/").unwrap().body;
        let answered = served(&linked_asset(&page).unwrap()).unwrap();
        assert_eq!(answered.status, StatusCode::OK);
        assert_eq!(answered.header("cache-control"), FOREVER);
    }
}
