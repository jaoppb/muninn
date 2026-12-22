//! The built web app, embedded in the binary and served outside the API and its gate
//! (ADR 0014). Without the feature `web` there are no files, so every path is a 404.

use axum::Router;
use axum::extract::Request;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE};
use axum::http::{Method, StatusCode};
use axum::response::{IntoResponse, Response};
use muninn_shared::http::{API_ROOT, ErrorCode};

include!(concat!(env!("OUT_DIR"), "/web_files.rs"));

const INDEX: &str = "/index.html";
/// Vite names these after their content, so a changed file has a new name.
const HASHED: &str = "/assets/";
const FOREVER: &str = "public, max-age=31536000, immutable";
const REVALIDATE: &str = "no-cache";

/// One file of the built app.
#[derive(Debug, Clone, Copy)]
pub struct Asset {
    path: &'static str,
    bytes: &'static [u8],
}

impl Asset {
    /// The file served at `path`, which starts with `/`.
    #[must_use]
    pub const fn new(path: &'static str, bytes: &'static [u8]) -> Self {
        Self { path, bytes }
    }
}

/// The files of a built web app.
#[derive(Debug, Clone, Copy)]
pub struct WebApp(&'static [Asset]);

impl WebApp {
    /// An app made of `files`.
    #[must_use]
    pub const fn new(files: &'static [Asset]) -> Self {
        Self(files)
    }

    /// What this binary was built with.
    #[must_use]
    pub const fn embedded() -> Self {
        Self(FILES)
    }

    fn file(self, path: &str) -> Option<Asset> {
        self.0.iter().find(|asset| asset.path == path).copied()
    }

    /// The file at `path`, or else the page that routes it in the browser. The API and the hashed
    /// files have no such page.
    fn find(self, path: &str) -> Option<Asset> {
        let routed = !is_under(path, API_ROOT) && !is_under(path, "/assets");
        self.file(path)
            .or_else(|| routed.then(|| self.file(INDEX)).flatten())
    }

    fn answer(self, request: &Request) -> Response {
        let reads = matches!(*request.method(), Method::GET | Method::HEAD);
        let found = reads.then(|| self.find(request.uri().path())).flatten();
        found.map_or_else(|| ErrorCode::NotFound.into_response(), served)
    }
}

/// Whether `path` is `root` or below it.
fn is_under(path: &str, root: &str) -> bool {
    let rest = path.strip_prefix(root);
    rest.is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

fn content_type(path: &str) -> &'static str {
    match path.rsplit_once('.').map(|(_, extension)| extension) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json") => "application/json",
        Some("webmanifest") => "application/manifest+json",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("ico") => "image/x-icon",
        Some("woff2") => "font/woff2",
        Some("txt") => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

fn served(asset: Asset) -> Response {
    let cache = if asset.path.starts_with(HASHED) {
        FOREVER
    } else {
        REVALIDATE
    };
    let headers = [
        (CONTENT_TYPE, content_type(asset.path)),
        (CACHE_CONTROL, cache),
    ];
    (StatusCode::OK, headers, asset.bytes).into_response()
}

/// Answers from `app` whatever no route of `routes` matches.
pub fn beside(routes: Router, app: WebApp) -> Router {
    routes.fallback(move |request: Request| async move { app.answer(&request) })
}
