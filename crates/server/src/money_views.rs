//! What the router serves about money: the accounts and the reports over them.

use std::sync::Arc;

use axum::extract::FromRef;
use muninn_accounts::adapters::http::AccountService;
use muninn_reports::adapters::http::ReportService;
use muninn_reports::adapters::sqlite::SqliteMonths;
use muninn_reports::application::Reports;
use muninn_shared::store::Store;

use crate::app::AppState;

/// The account and report use cases.
#[derive(Debug, Clone)]
pub struct MoneyViews {
    accounts: Arc<AccountService>,
    reports: Arc<ReportService>,
}

impl MoneyViews {
    /// `accounts`, and the reports over `store`.
    #[must_use]
    pub fn new(store: &Store, accounts: Arc<AccountService>) -> Self {
        let months = SqliteMonths::new(store.clone());
        Self {
            accounts,
            reports: Arc::new(Reports::new(months)),
        }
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
