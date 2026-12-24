//! The JSON of responses.

use axum::Json;
use axum::http::header;
use axum::response::{AppendHeaders, IntoResponse};
use muninn_shared::http::{MoneyAmount, etag};
use serde::Serialize;
use utoipa::ToSchema;

use super::refund_lines::RefundLineResource;
use crate::application::{StatementDetail, StatementPage, StatementPurchase, StatementSummary};
use crate::domain::{Payment, StatementStatus};

/// Where a statement stands.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(super) enum Status {
    /// Not closed yet.
    Open,
    /// Closed, with nothing paid.
    Closed,
    /// Closed, with something paid and something outstanding.
    PartlyPaid,
    /// Closed, with nothing outstanding.
    Paid,
}

impl From<StatementStatus> for Status {
    fn from(status: StatementStatus) -> Self {
        match status {
            StatementStatus::Open => Self::Open,
            StatementStatus::Closed => Self::Closed,
            StatementStatus::PartlyPaid => Self::PartlyPaid,
            StatementStatus::Paid => Self::Paid,
        }
    }
}

/// The sums of a statement.
#[derive(Serialize, ToSchema)]
pub(super) struct Sums {
    /// The purchases and the carried line, less refunds and carried credit. Below zero when
    /// those exceed them: then nothing is paid and the next statement gets the difference.
    total: MoneyAmount,
    paid: MoneyAmount,
    /// What is left to pay or carry.
    outstanding: MoneyAmount,
}

/// Which statement, what it is called and when it is due.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct StatementName {
    /// The closing date, which identifies the statement.
    closing_date: String,
    /// `YYYY-MM`, the month it is called by: that of its normal due day, by the card's days when
    /// it was made.
    month: String,
    due_date: String,
}

/// A statement of a card.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct StatementSummaryResource {
    #[serde(flatten)]
    named: StatementName,
    status: Status,
    #[serde(flatten)]
    sums: Sums,
}

impl From<StatementSummary> for StatementSummaryResource {
    fn from(summary: StatementSummary) -> Self {
        let balance = summary.balance();
        Self {
            named: StatementName {
                closing_date: summary.dates().closing().to_string(),
                month: summary.dates().month().to_string(),
                due_date: summary.dates().due().to_string(),
            },
            status: summary.status().into(),
            sums: Sums {
                total: balance.total().into(),
                paid: balance.paid().into(),
                outstanding: balance.outstanding().into(),
            },
        }
    }
}

/// Which installment of how many.
#[derive(Serialize, ToSchema)]
pub(super) struct InstallmentResource {
    /// From 1.
    number: u16,
    /// The number the purchase was made in.
    #[serde(rename = "of")]
    total: u16,
}

/// The installment of a purchase that is on a statement.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct PurchaseResource {
    /// The expense.
    #[serde(rename = "id")]
    expense_id: String,
    /// The day of the purchase.
    date: String,
    /// What this installment adds to the statement.
    amount: MoneyAmount,
    #[serde(flatten)]
    detail: PurchaseAbout,
}

/// Where a purchase was made and what was said about it.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct PurchaseAbout {
    installment: InstallmentResource,
    place_id: String,
    note: Option<String>,
    tag_ids: Vec<String>,
}

impl From<&StatementPurchase> for PurchaseResource {
    fn from(found: &StatementPurchase) -> Self {
        let (purchase, installment) = (found.purchase(), found.installment());
        let detail = purchase.detail();
        Self {
            expense_id: purchase.expense_id().to_string(),
            date: purchase.date().to_string(),
            amount: installment.amount().into(),
            detail: PurchaseAbout {
                installment: InstallmentResource {
                    number: installment.number().get(),
                    total: purchase.plan().count().get(),
                },
                place_id: detail.place().to_string(),
                note: detail.note().map(|note| note.as_str().to_owned()),
                tag_ids: detail.tags().iter().map(ToString::to_string).collect(),
            },
        }
    }
}

/// Which payment, and the account it left.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct PaymentName {
    #[serde(rename = "id")]
    payment_id: String,
    account_id: String,
}

/// A payment of a statement.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct PaymentResource {
    #[serde(flatten)]
    named: PaymentName,
    amount: MoneyAmount,
    date: String,
    /// The line it put on the next statement, `null` when it carried nothing.
    carried: Option<MoneyAmount>,
}

impl From<&Payment> for PaymentResource {
    fn from(payment: &Payment) -> Self {
        let settlement = payment.settlement();
        Self {
            named: PaymentName {
                payment_id: payment.payment_id().to_string(),
                account_id: payment.funding().account().to_string(),
            },
            amount: settlement.amount().into(),
            date: payment.funding().date().to_string(),
            carried: settlement.carry().map(|carry| carry.line().into()),
        }
    }
}

/// What a statement receives from the one before.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct Received {
    /// The credit left over, zero without one.
    carried_credit: MoneyAmount,
    /// The line carried, zero without one.
    carried: MoneyAmount,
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
    #[serde(flatten)]
    neighbours: NeighbourMonths,
    #[serde(flatten)]
    acting: ActingOn,
}

/// The months of the statements around one, `YYYY-MM`.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct NeighbourMonths {
    /// That of the statement whose carried line and credit come into this one.
    previous_month: String,
    /// That of the statement a rest is carried to.
    next_month: String,
}

/// What an action on a statement starts from.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct ActingOn {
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
                    carried_credit: lines.carried_credit().into(),
                    carried: lines.carried().into(),
                },
                payments: lines.payments().iter().map(Into::into).collect(),
            },
            neighbours: NeighbourMonths {
                previous_month: view.neighbours().previous().to_string(),
                next_month: view.neighbours().next().to_string(),
            },
            acting: ActingOn {
                suggested_account_id: detail.suggested().map(|account| account.to_string()),
                version: view.version().get().get(),
            },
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
