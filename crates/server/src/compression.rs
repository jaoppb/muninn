//! What is sent compressed. The embedded files are compressed when the binary is built and only
//! picked here; every other answer is compressed as it is sent.

use axum::body::HttpBody;
use axum::http::header::ACCEPT_ENCODING;
use axum::http::{HeaderMap, Response};
use tower_http::CompressionLevel;
use tower_http::compression::CompressionLayer;
use tower_http::compression::predicate::{DefaultPredicate, Predicate};

/// Fast enough for every request; the embedded files get the maximum level at build time.
const LEVEL: CompressionLevel = CompressionLevel::Precise(4);

/// Marks an answer whose encoding is already settled.
#[derive(Debug, Clone, Copy)]
pub struct Settled;

#[derive(Debug, Clone, Copy)]
struct Unsettled;

impl Predicate for Unsettled {
    fn should_compress<B: HttpBody>(&self, response: &Response<B>) -> bool {
        response.extensions().get::<Settled>().is_none()
    }
}

/// Brotli or gzip, as `Accept-Encoding` asks, for the answers worth compressing.
#[must_use]
pub fn layer() -> CompressionLayer<impl Predicate> {
    let wanted = DefaultPredicate::new().and(Unsettled);
    CompressionLayer::new().quality(LEVEL).compress_when(wanted)
}

/// Whether the request takes `coding`: named, or covered by `*`, and not with a weight of zero
/// (RFC 9110, 12.5.3).
#[must_use]
pub fn accepts(headers: &HeaderMap, coding: &str) -> bool {
    let values = headers.get_all(ACCEPT_ENCODING).into_iter();
    let listed: Vec<&str> = values
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .collect();
    let find = |wanted| listed.iter().find(|entry| named(entry, wanted));
    let entry = find(coding).or_else(|| find("*"));
    entry.is_some_and(|entry| !refused(entry))
}

fn named(entry: &str, coding: &str) -> bool {
    let name = entry.split(';').next().unwrap_or_default();
    name.trim().eq_ignore_ascii_case(coding)
}

/// Whether the entry carries `q=0`, however many decimals it is written with.
fn refused(entry: &str) -> bool {
    let parameters = entry.split(';').skip(1).map(str::trim);
    let mut weights = parameters.filter_map(|parameter| {
        let (name, value) = parameter.split_once('=')?;
        name.trim().eq_ignore_ascii_case("q").then(|| value.trim())
    });
    weights.any(|weight| weight.chars().all(|digit| matches!(digit, '0' | '.')))
}
