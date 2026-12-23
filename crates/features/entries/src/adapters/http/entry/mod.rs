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

use super::{EntryListService, ExpenseService, IncomeService};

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
