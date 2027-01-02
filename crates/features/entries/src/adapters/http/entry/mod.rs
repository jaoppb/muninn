//! `/expenses` and `/incomes`. The handlers state each kind's routes; `serve`, `refusal` and
//! `extract` do what does not depend on the kind.

mod asked;
mod cursor;
mod expenses;
mod extract;
mod incomes;
mod list;
mod refusal;
mod serve;
mod wire;

use std::sync::Arc;

use axum::extract::FromRef;
use utoipa_axum::router::OpenApiRouter;

use muninn_shared::http::Failure;

use self::serve::HttpEntry;
use super::{EntryListService, ExpenseService, IncomeService};
use crate::application::EntryRefusal;
use crate::domain::{ExpenseKind, IncomeKind};

/// The answer an expense refused with `error` gets, for another slice that registers one.
#[must_use]
pub fn expense_refusal(error: &EntryRefusal) -> Failure {
    refusal::refusal(error, ExpenseKind::COUNTERPARTY)
}

/// The answer an income refused with `error` gets, for another slice that registers one.
#[must_use]
pub fn income_refusal(error: &EntryRefusal) -> Failure {
    refusal::refusal(error, IncomeKind::COUNTERPARTY)
}

pub(super) fn routes<S>() -> OpenApiRouter<S>
where
    S: Clone + Send + Sync + 'static,
    Arc<ExpenseService>: FromRef<S>,
    Arc<IncomeService>: FromRef<S>,
    Arc<EntryListService>: FromRef<S>,
{
    expenses::routes()
        .merge(incomes::routes())
        .merge(list::routes())
}
