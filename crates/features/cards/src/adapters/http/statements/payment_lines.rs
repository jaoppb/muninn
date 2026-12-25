//! The payments on a statement, as answered.

use muninn_shared::http::MoneyAmount;
use serde::Serialize;
use utoipa::ToSchema;

use crate::domain::Payment;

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
    #[schema(required = true)]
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
