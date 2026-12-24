//! What the router serves about money: the accounts and the reports over them.

use std::sync::Arc;

use axum::extract::FromRef;
use muninn_accounts::adapters::http::{AccountService, TransferService};
use muninn_reports::adapters::http::ReportService;

use crate::app::AppState;

/// The account, transfer and report use cases.
#[derive(Debug, Clone)]
pub struct MoneyViews {
    accounts: Arc<AccountService>,
    reports: Arc<ReportService>,
    transfers: Arc<TransferService>,
}

impl MoneyViews {
    /// `accounts`, their `transfers`, and the `reports`.
    #[must_use]
    pub const fn new(
        reports: Arc<ReportService>,
        accounts: Arc<AccountService>,
        transfers: Arc<TransferService>,
    ) -> Self {
        Self {
            accounts,
            reports,
            transfers,
        }
    }

    pub(crate) fn transfers(&self) -> Arc<TransferService> {
        Arc::clone(&self.transfers)
    }
}

impl FromRef<AppState> for Arc<AccountService> {
    fn from_ref(state: &AppState) -> Self {
        Self::clone(&state.money().accounts)
    }
}

impl FromRef<AppState> for Arc<ReportService> {
    fn from_ref(state: &AppState) -> Self {
        Self::clone(&state.money().reports)
    }
}
