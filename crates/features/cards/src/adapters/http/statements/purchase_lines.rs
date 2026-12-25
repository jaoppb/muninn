//! The purchases on a statement, as answered.

use muninn_shared::http::{MoneyAmount, RefundBalanceResource};
use serde::Serialize;
use utoipa::ToSchema;

use crate::application::StatementPurchase;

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
    /// Of the whole purchase.
    refunds: RefundBalanceResource,
}

/// Where a purchase was made and what was said about it.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct PurchaseAbout {
    installment: InstallmentResource,
    place_id: String,
    #[schema(required = true)]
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
                refunds: RefundBalanceResource::new(
                    purchase.refunded().into(),
                    purchase.refundable().into(),
                ),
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
