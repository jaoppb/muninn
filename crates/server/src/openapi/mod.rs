//! The HTTP API as served and as documented.
//!
//! One router yields both, so a route registered with `routes!` cannot be missing from the
//! document. `just openapi` commits it (ADR 0017), with the shapes of ADR 0018.

mod flat;
mod shaped;
mod unions;
mod walk;

use muninn_accounts::adapters::http as accounts;
use muninn_banks::adapters::http as banks;
use muninn_cards::adapters::http as cards;
use muninn_core::money::Currency;
use muninn_entries::adapters::http as entries;
use muninn_identity::adapters::http as identity;
use muninn_preferences::adapters::http as preferences;
use muninn_recurrences::adapters::http as recurrences;
use muninn_reports::adapters::http as reports;
use muninn_shared::http::API_BASE;
use utoipa::OpenApi;
use utoipa::openapi::extensions::Extensions;
use utoipa::openapi::server::Server;
use utoipa::openapi::{RefOr, Schema};
use utoipa_axum::router::OpenApiRouter;

use crate::app::AppState;
use crate::health;

/// What the document holds beyond the routes. The version names the API's contract, not the
/// release, so a release does not make the committed document stale.
#[derive(OpenApi)]
#[openapi(info(
    title = "Muninn API",
    version = "1",
    description = "The HTTP API of Muninn."
))]
struct Document;

/// Lists the error codes as `x-extensible-enum` instead of `enum`: a new code is not a breaking
/// change, and a client has to handle one it does not know.
fn open_error_codes(openapi: &mut utoipa::openapi::OpenApi) {
    let components = openapi.components.as_mut();
    let schema = components.and_then(|all| all.schemas.get_mut("ErrorCode"));
    let Some(RefOr::T(Schema::Object(code))) = schema else {
        return;
    };
    if let Some(codes) = code.enum_values.take() {
        let extension = Extensions::builder().add("x-extensible-enum", codes);
        code.extensions = Some(extension.build());
    }
}

/// Lists the currencies a client offers in `x-offered-currencies`, which `just api-types` turns
/// into the web app's list.
fn offered_currencies(openapi: &mut utoipa::openapi::OpenApi) {
    let codes: Vec<_> = Currency::offered().map(Currency::code).collect();
    let extension = Extensions::builder().add("x-offered-currencies", codes);
    openapi.extensions = Some(extension.build());
}

/// Every route of the API, relative to [`API_BASE`], still waiting for its state.
#[must_use]
pub fn api() -> OpenApiRouter<AppState> {
    let routes = health::routes()
        .merge(identity::routes())
        .merge(preferences::routes())
        .merge(entries::routes())
        .merge(accounts::routes())
        .merge(banks::routes())
        .merge(cards::routes())
        .merge(cards::statement_routes())
        .merge(reports::routes())
        .merge(recurrences::routes());
    OpenApiRouter::with_openapi(Document::openapi()).merge(routes)
}

/// The `OpenAPI` document as committed in `docs/openapi/v1.json`, without the final newline.
///
/// # Errors
///
/// When the document cannot be written as JSON.
pub fn document() -> Result<String, serde_json::Error> {
    let mut openapi = api().into_openapi();
    shaped::shape(&mut openapi)?;
    open_error_codes(&mut openapi);
    offered_currencies(&mut openapi);
    openapi.servers = Some(vec![Server::new(API_BASE)]);
    openapi.to_pretty_json()
}
