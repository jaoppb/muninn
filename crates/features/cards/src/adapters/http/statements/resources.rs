//! The JSON of responses.

use axum::Json;
use axum::http::header;
use axum::response::{AppendHeaders, IntoResponse};
use muninn_shared::http::{MoneyAmount, etag};
use serde::Serialize;
use utoipa::ToSchema;

use super::payment_lines::PaymentResource;
use super::purchase_lines::PurchaseResource;
use super::refund_lines::RefundLineResource;
use super::standing::Status;
use crate::application::{StatementDetail, StatementPage, StatementSummary};

/// The days whose purchases a statement holds.
#[derive(Serialize, ToSchema)]
pub(super) struct PeriodResource {
    /// The closing date before it, `YYYY-MM-DD`, by the days in force for this statement.
    #[serde(rename = "firstDay")]
    first: String,
    /// The closing date, which identifies the statement. A purchase on it is on the next one.
    #[serde(rename = "closingDate")]
    closing: String,
}

/// When a statement is due, and the month it is called by.
#[derive(Serialize, ToSchema)]
pub(super) struct DueResource {
    /// `YYYY-MM-DD`.
    #[serde(rename = "dueDate")]
    due: String,
    /// `YYYY-MM`: that of its normal due day, by the card's days when it was made.
    month: String,
}

/// What a statement adds up to.
#[derive(Serialize, ToSchema)]
pub(super) struct AmountsResource {
    /// The purchases and the carried line, less refunds and carried credit. Below zero when
    /// those exceed them: then nothing is paid and the next statement gets the difference.
    total: MoneyAmount,
    paid: MoneyAmount,
    /// What is left to pay or carry.
    outstanding: MoneyAmount,
}

/// A statement of a card.
#[derive(Serialize, ToSchema)]
pub(super) struct StatementSummaryResource {
    period: PeriodResource,
    #[serde(flatten)]
    due: DueResource,
    status: Status,
    amounts: AmountsResource,
}

impl From<StatementSummary> for StatementSummaryResource {
    fn from(summary: StatementSummary) -> Self {
        let (dates, balance) = (summary.dates(), summary.balance());
        Self {
            period: PeriodResource {
                first: dates.opening().to_string(),
                closing: dates.closing().to_string(),
            },
            due: DueResource {
                due: dates.due().to_string(),
                month: dates.month().to_string(),
            },
            status: summary.status().into(),
            amounts: AmountsResource {
                total: balance.total().into(),
                paid: balance.paid().into(),
                outstanding: balance.outstanding().into(),
            },
        }
    }
}

/// What a statement receives from the one before.
#[derive(Serialize, ToSchema)]
pub(super) struct CarriedResource {
    /// The line carried, zero without one.
    line: MoneyAmount,
    /// The credit left over, zero without one.
    credit: MoneyAmount,
}

/// The months of the statements around one.
#[derive(Serialize, ToSchema)]
pub(super) struct NeighboursResource {
    /// `YYYY-MM`, of the statement before, which what is carried comes from.
    #[serde(rename = "previousMonth")]
    previous: String,
    /// `YYYY-MM`, of the statement after, which a rest is carried to.
    #[serde(rename = "nextMonth")]
    next: String,
}

/// What a statement receives, and what the ones around it are called.
#[derive(Serialize, ToSchema)]
pub(super) struct Received {
    carried: CarriedResource,
    neighbours: NeighboursResource,
}

/// What a statement is made of.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct Lines {
    /// The installments billed; one wholly cancelled by a refund is not listed.
    purchases: Vec<PurchaseResource>,
    refunds: Vec<RefundLineResource>,
    #[serde(flatten)]
    received: Received,
    payments: Vec<PaymentResource>,
}

/// One statement in full.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct StatementResource {
    #[serde(flatten)]
    summary: StatementSummaryResource,
    #[serde(flatten)]
    lines: Lines,
    /// The account to suggest for paying: the one that paid this card most.
    #[schema(required = true)]
    suggested_account_id: Option<String>,
    version: u64,
}

impl From<&StatementDetail> for StatementResource {
    fn from(detail: &StatementDetail) -> Self {
        let view = detail.view();
        let lines = view.lines();
        Self {
            summary: view.summary().into(),
            lines: Lines {
                purchases: lines.purchases().iter().map(Into::into).collect(),
                refunds: lines.refunds().iter().map(Into::into).collect(),
                received: Received {
                    carried: CarriedResource {
                        line: lines.carried().into(),
                        credit: lines.carried_credit().into(),
                    },
                    neighbours: NeighboursResource {
                        previous: view.neighbours().previous().to_string(),
                        next: view.neighbours().next().to_string(),
                    },
                },
                payments: lines.payments().iter().map(Into::into).collect(),
            },
            suggested_account_id: detail.suggested().map(|account| account.to_string()),
            version: view.version().get().get(),
        }
    }
}

/// A page of statements, the latest first.
#[derive(Serialize, ToSchema)]
pub(super) struct StatementList {
    items: Vec<StatementSummaryResource>,
    /// The `cursor` of the next page, `null` on the last one.
    #[schema(required = true)]
    next: Option<String>,
}

impl From<&StatementPage> for StatementList {
    fn from(page: &StatementPage) -> Self {
        Self {
            items: page.items().iter().map(|item| (*item).into()).collect(),
            next: page.next().map(|closing| closing.to_string()),
        }
    }
}

/// A statement as the answer to a request for it, with its `ETag`.
pub(super) fn answer(found: &StatementDetail) -> impl IntoResponse + use<> {
    let headers = AppendHeaders([(header::ETAG, etag(found.view().version()))]);
    (headers, Json(StatementResource::from(found)))
}
