//! `GET /months/{month}`.

use std::error::Error as _;
use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::PathRejection;
use axum::extract::{Path, State};
use muninn_shared::http::{Actor, ErrorBody, ErrorCode, Failure};

use super::ReportService;
use super::wire::MonthResource;
use crate::application::{MonthQuery, PortError, ReportError};
use crate::domain::Month;

fn refusal(error: &ReportError) -> Failure {
    let cause = error.source().map(ToString::to_string);
    tracing::error!(error = %error, cause, "reports failed");
    match error {
        ReportError::Port(PortError::Busy(_)) => ErrorCode::Unavailable.into(),
        ReportError::Port(PortError::Failed(_)) | ReportError::Money(_) => {
            ErrorCode::InternalError.into()
        }
    }
}

/// A month: income, expenses and balances per currency, by tag and by bank account.
#[utoipa::path(
    get,
    path = "/months/{month}",
    operation_id = "get_month",
    params(("month" = String, Path, description = "`YYYY-MM`, the calendar month of the entry date")),
    responses(
        (status = 200, description = "The month, empty when there is no account", body = MonthResource),
        (status = 400, description = "`invalid_request`", body = ErrorBody),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 503, description = "`unavailable`", body = ErrorBody),
    )
)]
pub(super) async fn get(
    State(service): State<Arc<ReportService>>,
    actor: Actor,
    path: Result<Path<String>, PathRejection>,
) -> Result<Json<MonthResource>, Failure> {
    let month: Option<Month> = path.ok().and_then(|Path(text)| text.parse().ok());
    let month = month.ok_or_else(|| ErrorCode::InvalidRequest.naming("month"))?;
    let query = MonthQuery::new(actor.user(), month);
    let report = service.month(query).await;
    let report = report.map_err(|error| refusal(&error))?;
    let resource = MonthResource::try_from(&report);
    let resource = resource.map_err(|error| refusal(&ReportError::Money(error)))?;
    Ok(Json(resource))
}
