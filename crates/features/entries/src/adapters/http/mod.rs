//! The HTTP adapter: `/tags`, `/places`, `/sources`, `/expenses` and `/incomes` (ADR 0017).

mod entry;
mod extract;
mod handlers;
mod refund;
mod refusal;
mod serve;
mod statement_ref;
mod wire;

mod places;
mod sources;
mod tags;

pub use entry::{expense_refusal, income_refusal};
use std::sync::Arc;

use axum::extract::FromRef;
use utoipa_axum::router::OpenApiRouter;

use crate::adapters::sqlite::{
    SqliteExpenses, SqliteIncomes, SqliteKind, SqliteListing, SqlitePlaces, SqliteSources,
    SqliteTags,
};
use crate::adapters::{AnyDays, AnyStandings, AnyTies};
use crate::application::{EntryBook, EntryList, ItemBook, RefundBook};
use crate::domain::{PlaceKind, SourceKind, TagKind};
use muninn_shared::http::ErrorCode;

/// The tag use cases as the server runs them.
pub type TagService = ItemBook<SqliteTags>;
/// The place use cases as the server runs them.
pub type PlaceService = ItemBook<SqlitePlaces>;
/// The source use cases as the server runs them.
pub type SourceService = ItemBook<SqliteSources>;
/// The expense use cases as the server runs them.
pub type ExpenseService =
    EntryBook<SqliteExpenses, SqlitePlaces, SqliteTags, AnyStandings, AnyTies>;
/// The income use cases as the server runs them.
pub type IncomeService = EntryBook<SqliteIncomes, SqliteSources, SqliteTags, AnyStandings, AnyTies>;

/// The refund use cases as the server runs them.
pub type RefundService = RefundBook<SqliteExpenses, AnyStandings, AnyDays>;

/// The list of both kinds as the server runs it.
pub type EntryListService = EntryList<SqliteListing, AnyStandings>;

/// A kind as the API serves it.
trait HttpKind: SqliteKind {
    /// Where its collection is, under the API root.
    const COLLECTION: &'static str;
    /// The code of archiving an archived item.
    const ALREADY_ARCHIVED: ErrorCode;
    /// The code of unarchiving an active item.
    const NOT_ARCHIVED: ErrorCode;
}

impl HttpKind for TagKind {
    const COLLECTION: &'static str = "tags";
    const ALREADY_ARCHIVED: ErrorCode = ErrorCode::TagAlreadyArchived;
    const NOT_ARCHIVED: ErrorCode = ErrorCode::TagNotArchived;
}

impl HttpKind for PlaceKind {
    const COLLECTION: &'static str = "places";
    const ALREADY_ARCHIVED: ErrorCode = ErrorCode::PlaceAlreadyArchived;
    const NOT_ARCHIVED: ErrorCode = ErrorCode::PlaceNotArchived;
}

impl HttpKind for SourceKind {
    const COLLECTION: &'static str = "sources";
    const ALREADY_ARCHIVED: ErrorCode = ErrorCode::SourceAlreadyArchived;
    const NOT_ARCHIVED: ErrorCode = ErrorCode::SourceNotArchived;
}

/// The routes, relative to the API root.
#[must_use]
pub fn routes<S>() -> OpenApiRouter<S>
where
    S: Clone + Send + Sync + 'static,
    Arc<TagService>: FromRef<S>,
    Arc<PlaceService>: FromRef<S>,
    Arc<SourceService>: FromRef<S>,
    Arc<ExpenseService>: FromRef<S>,
    Arc<IncomeService>: FromRef<S>,
    Arc<EntryListService>: FromRef<S>,
    Arc<RefundService>: FromRef<S>,
{
    tags::routes()
        .merge(places::routes())
        .merge(sources::routes())
        .merge(entry::routes())
        .merge(refund::routes())
}
