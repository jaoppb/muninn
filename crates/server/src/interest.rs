//! The tag carried interest counts in is made before a person's tags or months are read, as the
//! known banks are before theirs.

use std::sync::Arc;

use axum::extract::{MatchedPath, Request, State};
use axum::http::Method;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use muninn_core::ids::CorrelationId;
use muninn_entries::adapters::sqlite::{SqliteInterest, SqliteTags};
use muninn_entries::application::{InterestAsking, InterestBook, InterestRefusal};
use muninn_entries::domain::Name;
use muninn_identity::application::Live;
use muninn_identity::domain::Locale;
use muninn_shared::http::{API_BASE, ErrorCode};

/// The use case over the store.
pub type InterestService = InterestBook<SqliteInterest, SqliteTags>;

/// The reads that show the tag, relative to [`API_BASE`].
const SHOWING: &[&str] = &["/tags", "/months/{month}"];

const fn tag_name(locale: Locale) -> &'static str {
    match locale {
        Locale::PtBr => "Juros",
        Locale::English => "Interest",
    }
}

fn shows_it(request: &Request) -> bool {
    let route = request.extensions().get::<MatchedPath>();
    let route = route.and_then(|path| path.as_str().strip_prefix(API_BASE));
    request.method() == Method::GET && route.is_some_and(|route| SHOWING.contains(&route))
}

/// Who asks, when the request shows the tag and has a session.
fn asking(request: &Request) -> Option<InterestAsking> {
    if !shows_it(request) {
        return None;
    }
    let live = request.extensions().get::<Live>()?;
    let correlation = *request.extensions().get::<CorrelationId>()?;
    let name = Name::parse(tag_name(live.user().registered().locale())).ok()?;
    Some(InterestAsking::new(
        live.user().user_id(),
        name,
        correlation,
    ))
}

fn refused(error: &InterestRefusal) -> Response {
    tracing::error!(error = %error, "the interest tag could not be chosen");
    ErrorCode::Unavailable.into_response()
}

/// Chooses the person's tag, once, before the request that would show it.
pub async fn ensure(
    State(interest): State<Arc<InterestService>>,
    request: Request,
    next: Next,
) -> Response {
    if let Some(asking) = asking(&request)
        && let Err(error) = interest.ensure(asking).await
    {
        return refused(&error);
    }
    next.run(request).await
}
