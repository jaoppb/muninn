//! The installment refund rule as sent and answered.

use muninn_core::money::InstallmentRefund;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// What a refund does to the installments of a purchase that are not on closed statements:
/// `credit` leaves them and credits the whole refund, `cancel_last` and `cancel_next` remove or
/// reduce the last or the next ones first, `spread` takes the same amount off each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum InstallmentRefundKey {
    /// One credit.
    Credit,
    /// The last installments first.
    CancelLast,
    /// The next installments first.
    CancelNext,
    /// The same off each.
    Spread,
}

impl From<InstallmentRefundKey> for InstallmentRefund {
    fn from(key: InstallmentRefundKey) -> Self {
        match key {
            InstallmentRefundKey::Credit => Self::Credit,
            InstallmentRefundKey::CancelLast => Self::CancelLast,
            InstallmentRefundKey::CancelNext => Self::CancelNext,
            InstallmentRefundKey::Spread => Self::Spread,
        }
    }
}

impl From<InstallmentRefund> for InstallmentRefundKey {
    fn from(rule: InstallmentRefund) -> Self {
        match rule {
            InstallmentRefund::Credit => Self::Credit,
            InstallmentRefund::CancelLast => Self::CancelLast,
            InstallmentRefund::CancelNext => Self::CancelNext,
            InstallmentRefund::Spread => Self::Spread,
        }
    }
}
