//! The JSON of responses.

use axum::Json;
use axum::http::header;
use axum::response::{AppendHeaders, IntoResponse};
use muninn_shared::http::{MoneyAmount, etag};
use serde::Serialize;
use utoipa::ToSchema;

use super::payment_lines::PaymentResource;
use super::refund_lines::RefundLineResource;
use super::standing::Status;
use crate::application::{StatementDetail, StatementPage, StatementPurchase, StatementSummary};

/// The sums of a statement, and the month it is called by.
#[derive(Serialize, ToSchema)]
pub(super) struct Sums {
    /// `YYYY-MM`: that of its normal due day, by the card's days when it was made.
    month: String,
    /// The purchases and the carried line, less refunds and carried credit. Below zero when
    /// those exceed them: then nothing is paid and the next statement gets the difference.
    total: MoneyAmount,
    paid: MoneyAmount,
    /// What is left to pay or carry.
    outstanding: MoneyAmount,
}

/// A statement of a card.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct StatementSummaryResource {
    /// The closing date, which identifies the statement.
    closing_date: String,
    due_date: String,
    status: Status,
    #[serde(flatten)]
    sums: Sums,
}

impl From<StatementSummary> for StatementSummaryResource {
    fn from(summary: StatementSummary) -> Self {
        let balance = summary.balance();
        Self {
            closing_date: summary.dates().closing().to_string(),
            due_date: summary.dates().due().to_string(),
            status: summary.status().into(),
            sums: Sums {
                month: summary.dates().month().to_string(),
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
    #[serde(flatten)]
    sums: PurchaseSums,
    #[serde(flatten)]
    detail: PurchaseAbout,
}

/// What a purchase line adds up to.
#[derive(Serialize, ToSchema)]
pub(super) struct PurchaseSums {
    /// What this installment adds to the statement.
    amount: MoneyAmount,
    /// The sum of the refunds of the whole purchase that count.
    refunded: MoneyAmount,
    /// What a refund of the whole purchase would be accepted for now.
    refundable: MoneyAmount,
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
            sums: PurchaseSums {
                amount: installment.amount().into(),
                refunded: purchase.refunded().into(),
                refundable: purchase.refundable().into(),
            },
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

/// What a statement receives from the one before, and what the ones around it are called.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct Received {
    /// The credit left over, zero without one.
    carried_credit: MoneyAmount,
    /// The line carried, zero without one.
    carried: MoneyAmount,
    /// `YYYY-MM`, the month of the statement before, which these come from.
    previous_month: String,
    /// `YYYY-MM`, the month of the statement after, which a rest is carried to.
    next_month: String,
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
                    carried_credit: lines.carried_credit().into(),
                    carried: lines.carried().into(),
                    previous_month: view.neighbours().previous().to_string(),
                    next_month: view.neighbours().next().to_string(),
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
