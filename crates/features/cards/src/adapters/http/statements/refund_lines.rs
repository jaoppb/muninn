//! The refunds on a statement, as answered.

use muninn_shared::http::MoneyAmount;
use serde::Serialize;
use utoipa::ToSchema;

use crate::application::StatementRefund;

/// What a refund of a purchase puts on a statement.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct RefundLineResource {
    #[serde(flatten)]
    named: RefundName,
    /// `YYYY-MM-DD`.
    date: String,
    /// The whole refund.
    amount: MoneyAmount,
    /// What it takes off this statement's total: the rest came off installments.
    credit: MoneyAmount,
}

/// Which refund, of which purchase.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(super) struct RefundName {
    #[serde(rename = "id")]
    refund_id: String,
    expense_id: String,
}

impl From<&StatementRefund> for RefundLineResource {
    fn from(found: &StatementRefund) -> Self {
        let credited = found.credited();
        let refunding = credited.refunding();
        Self {
            named: RefundName {
                refund_id: refunding.refund().to_string(),
                expense_id: found.purchase().expense_id().to_string(),
            },
            date: refunding.date().to_string(),
            amount: refunding.amount().into(),
            credit: credited.credit().into(),
        }
    }
}
