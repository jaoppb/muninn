//! The stored JSON of a payment method.

use muninn_core::event_store::Cause;
use serde::{Deserialize, Serialize};

use crate::domain::{MethodKind, PaymentMethod};

/// Which method, as stored.
#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum KindV2 {
    Pix,
    Boleto,
    Debit,
    Cash,
    Ted,
}

/// A method as stored. Only a boleto may hold a due date.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct MethodV2 {
    #[serde(rename = "type")]
    kind: KindV2,
    #[serde(skip_serializing_if = "Option::is_none")]
    due_date: Option<String>,
}

impl From<PaymentMethod> for MethodV2 {
    fn from(method: PaymentMethod) -> Self {
        let kind = match method.kind() {
            MethodKind::Pix => KindV2::Pix,
            MethodKind::Boleto => KindV2::Boleto,
            MethodKind::Debit => KindV2::Debit,
            MethodKind::Cash => KindV2::Cash,
            MethodKind::Ted => KindV2::Ted,
        };
        Self {
            kind,
            due_date: method.due_date().map(|date| date.to_string()),
        }
    }
}

impl TryFrom<MethodV2> for PaymentMethod {
    type Error = Cause;

    fn try_from(record: MethodV2) -> Result<Self, Cause> {
        let due_date = record.due_date.map(|date| date.parse()).transpose()?;
        let method = match record.kind {
            KindV2::Pix => Self::Pix,
            KindV2::Boleto => return Ok(Self::Boleto(due_date)),
            KindV2::Debit => Self::Debit,
            KindV2::Cash => Self::Cash,
            KindV2::Ted => Self::Ted,
        };
        let stray = due_date.is_some();
        (!stray)
            .then_some(method)
            .ok_or_else(|| "only a boleto has a due date".into())
    }
}
