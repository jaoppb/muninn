//! The HTTP adapter: `/users`, `/sessions` and `/registration` (ADR 0017, 0012 and 0015).

mod answer;
mod cookie;
mod guard;
mod preferences;
mod refusal;
mod registration;
mod sessions;
mod users;
mod wire;

use std::sync::Arc;

use axum::extract::FromRef;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::adapters::Argon2Hasher;
use crate::adapters::sqlite::SqliteIdentity;
use crate::application::Identity;

/// The use cases as the server runs them.
pub type Service = Identity<SqliteIdentity, Argon2Hasher>;

pub use guard::{admit_registration, authenticate, clearing_cookie};
pub use preferences::{PreferencesAnswer, SessionPreferences, SharedPreferences};

/// The routes, relative to the API root.
pub fn routes<S>() -> OpenApiRouter<S>
where
    S: Clone + Send + Sync + 'static,
    Arc<Service>: FromRef<S>,
    SharedPreferences: FromRef<S>,
{
    OpenApiRouter::new()
        .routes(routes!(registration::status))
        .routes(routes!(users::register))
        .routes(routes!(sessions::sign_in))
        .routes(routes!(sessions::current, sessions::sign_out))
}
