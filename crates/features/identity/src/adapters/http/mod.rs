//! The HTTP adapter: `/users` and `/sessions` (ADR 0011 and 0012).

mod cookie;
mod guard;
mod refusal;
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

/// The routes, relative to the API root.
pub fn routes<S>() -> OpenApiRouter<S>
where
    S: Clone + Send + Sync + 'static,
    Arc<Service>: FromRef<S>,
{
    OpenApiRouter::new()
        .routes(routes!(users::register))
        .routes(routes!(sessions::sign_in))
        .routes(routes!(sessions::current))
        .routes(routes!(sessions::sign_out))
}
