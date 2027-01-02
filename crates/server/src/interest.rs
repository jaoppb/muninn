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
use muninn_preferences::adapters::http::PreferenceService;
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

/// What choosing the tag needs: the use case, and the language the person is shown.
#[derive(Debug, Clone)]
pub struct Interest {
    book: Arc<InterestService>,
    preferences: Arc<PreferenceService>,
}

impl Interest {
    /// Over both.
    #[must_use]
    pub const fn new(book: Arc<InterestService>, preferences: Arc<PreferenceService>) -> Self {
        Self { book, preferences }
    }
}

/// Who asks, and the request it is part of.
struct Asker {
    live: Live,
    correlation: CorrelationId,
}

/// Who asks, when the request shows the tag and has a session.
fn asker(request: &Request) -> Option<Asker> {
    if !shows_it(request) {
        return None;
    }
    let live = request.extensions().get::<Live>()?.clone();
    let correlation = *request.extensions().get::<CorrelationId>()?;
    Some(Asker { live, correlation })
}

/// The language they chose, or the one they registered with.
async fn language(preferences: &PreferenceService, live: &Live) -> Result<Locale, Response> {
    let display = preferences.display(live.user().user_id()).await;
    let display = display.map_err(|error| unavailable(&error))?;
    let chosen = display.locale().map(|pick| pick.value());
    Ok(chosen.unwrap_or_else(|| live.user().registered().locale()))
}

fn unavailable(error: &dyn std::fmt::Display) -> Response {
    tracing::error!(error = %error, "the interest tag could not be chosen");
    ErrorCode::Unavailable.into_response()
}

async fn choose(interest: &Interest, asker: &Asker) -> Result<(), Response> {
    let live = &asker.live;
    let locale = language(&interest.preferences, live).await?;
    let Ok(name) = Name::parse(tag_name(locale)) else {
        return Ok(());
    };
    let asking = InterestAsking::new(live.user().user_id(), name, asker.correlation);
    let chosen = interest.book.ensure(asking).await;
    chosen
        .map(drop)
        .map_err(|error: InterestRefusal| unavailable(&error))
}

/// Chooses the person's tag, once, before the request that would show it.
pub async fn ensure(State(interest): State<Interest>, request: Request, next: Next) -> Response {
    if let Some(asker) = asker(&request)
        && let Err(refused) = choose(&interest, &asker).await
    {
        return refused;
    }
    next.run(request).await
}
