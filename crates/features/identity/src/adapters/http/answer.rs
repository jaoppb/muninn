//! What a session answer is made of.

use std::future::{Future, ready};
use std::sync::Arc;

use axum::extract::{FromRef, FromRequestParts};
use axum::http::request::Parts;
use muninn_shared::http::Failure;

use super::refusal::refusal;
use super::wire::SessionResource;
use super::{Service, SharedPreferences};
use crate::domain::{CsrfToken, UserProfile};

/// The use cases and the preferences a session answers with.
pub(super) struct SessionAnswer {
    service: Arc<Service>,
    preferences: SharedPreferences,
}

impl SessionAnswer {
    pub(super) fn service(&self) -> &Service {
        &self.service
    }

    /// The session of `user`, with the token under a new mask.
    pub(super) async fn answer(
        &self,
        user: &UserProfile,
        csrf: CsrfToken,
    ) -> Result<SessionResource, Failure> {
        let csrf = self.service.masked(csrf);
        let csrf = csrf.map_err(|error| refusal(&error))?;
        let kept = self.preferences.preferences(user).await?;
        Ok(SessionResource::new(user, csrf, kept))
    }
}

impl<S: Send + Sync> FromRequestParts<S> for SessionAnswer
where
    Arc<Service>: FromRef<S>,
    SharedPreferences: FromRef<S>,
{
    type Rejection = Failure;

    fn from_request_parts(
        _parts: &mut Parts,
        state: &S,
    ) -> impl Future<Output = Result<Self, Failure>> + Send {
        ready(Ok(Self {
            service: FromRef::from_ref(state),
            preferences: FromRef::from_ref(state),
        }))
    }
}
