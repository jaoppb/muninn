//! The HTTP adapter: `/months/{month}` (ADR 0017).

mod detail;
mod due;
mod listed;
mod month;
mod wire;

use std::sync::Arc;

use axum::extract::FromRef;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::adapters::AnyDays;
use crate::adapters::sqlite::SqliteMonths;
use crate::application::Reports;

/// The report use cases as the server runs them.
pub type ReportService = Reports<SqliteMonths, AnyDays>;

/// The routes, relative to the API root.
pub fn routes<S>() -> OpenApiRouter<S>
where
    S: Clone + Send + Sync + 'static,
    Arc<ReportService>: FromRef<S>,
{
    OpenApiRouter::new().routes(routes!(month::get))
}
