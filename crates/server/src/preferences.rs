//! What the server does with `preferences` for the rest of the API: the session answers them,
//! and every signed-in answer says which state of them it saw (so the web app knows to read
//! them again).

use std::sync::Arc;

use axum::extract::{Request, State};
use axum::http::{HeaderName, HeaderValue};
use axum::middleware::Next;
use axum::response::Response;
use muninn_identity::adapters::http::{PreferencesAnswer, SessionPreferences};
use muninn_identity::application::Live;
use muninn_identity::domain::UserProfile;
use muninn_preferences::adapters::http::{PreferenceService, RegisteredLocale, snapshot};

/// The header of the versions of the person's preferences: locale, theme and time zone, joined
/// by dots.
pub const VERSION_HEADER: HeaderName = HeaderName::from_static("preferences-version");

/// The preferences a session answers with.
#[derive(Debug, Clone)]
pub struct SessionView(Arc<PreferenceService>);

impl SessionView {
    /// Over the preference use cases.
    #[must_use]
    pub const fn new(service: Arc<PreferenceService>) -> Self {
        Self(service)
    }
}

impl SessionPreferences for SessionView {
    fn preferences<'port>(&'port self, user: &'port UserProfile) -> PreferencesAnswer<'port> {
        let registered = RegisteredLocale::new(user.registered().locale());
        Box::pin(snapshot(&self.0, user.user_id(), registered))
    }
}

/// Adds [`VERSION_HEADER`] to the answer of a request that has a session, as the request left
/// the preferences. An answer goes without it when they cannot be read.
pub async fn stamp(
    State(service): State<Arc<PreferenceService>>,
    request: Request,
    next: Next,
) -> Response {
    let live = request.extensions().get::<Live>().cloned();
    let mut response = next.run(request).await;
    let value = match live {
        Some(live) => version_of(&SessionView::new(service), &live).await,
        None => None,
    };
    response
        .headers_mut()
        .extend(value.map(|value| (VERSION_HEADER, value)));
    response
}

async fn version_of(view: &SessionView, live: &Live) -> Option<HeaderValue> {
    let found = view.preferences(live.user()).await.ok()?;
    HeaderValue::from_str(&found.revision()).ok()
}
