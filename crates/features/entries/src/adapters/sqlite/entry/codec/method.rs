//! The stored JSON of a payment method.

use muninn_core::event_store::Cause;
use serde::{Deserialize, Serialize};

use crate::domain::PaymentMethod;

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

/// Which method, as stored since version 3 of an income: those of version 2 and payroll.
#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum KindV3 {
    Pix,
    Boleto,
    Debit,
    Cash,
    Ted,
    Payroll,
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

/// A method as version 3 of an income stores it.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct MethodV3 {
    #[serde(rename = "type")]
    kind: KindV3,
    #[serde(skip_serializing_if = "Option::is_none")]
    due_date: Option<String>,
}

impl MethodV2 {
    /// `method` as version 2 stores it, `None` for payroll, which only an income takes.
    pub(super) fn stored(method: PaymentMethod) -> Option<Self> {
        let kind = match method {
            PaymentMethod::Pix => KindV2::Pix,
            PaymentMethod::Boleto(_) => KindV2::Boleto,
            PaymentMethod::Debit => KindV2::Debit,
            PaymentMethod::Cash => KindV2::Cash,
            PaymentMethod::Ted => KindV2::Ted,
            PaymentMethod::Payroll => return None,
        };
        let due_date = method.due_date().map(|date| date.to_string());
        Some(Self { kind, due_date })
    }
}

impl From<PaymentMethod> for MethodV3 {
    fn from(method: PaymentMethod) -> Self {
        let kind = match method {
            PaymentMethod::Pix => KindV3::Pix,
            PaymentMethod::Boleto(_) => KindV3::Boleto,
            PaymentMethod::Debit => KindV3::Debit,
            PaymentMethod::Cash => KindV3::Cash,
            PaymentMethod::Ted => KindV3::Ted,
            PaymentMethod::Payroll => KindV3::Payroll,
        };
        let due_date = method.due_date().map(|date| date.to_string());
        Self { kind, due_date }
    }
}

impl From<MethodV2> for MethodV3 {
    fn from(old: MethodV2) -> Self {
        let kind = match old.kind {
            KindV2::Pix => KindV3::Pix,
            KindV2::Boleto => KindV3::Boleto,
            KindV2::Debit => KindV3::Debit,
            KindV2::Cash => KindV3::Cash,
            KindV2::Ted => KindV3::Ted,
        };
        Self {
            kind,
            due_date: old.due_date,
        }
    }
}

impl TryFrom<MethodV2> for PaymentMethod {
    type Error = Cause;

    fn try_from(record: MethodV2) -> Result<Self, Cause> {
        MethodV3::from(record).try_into()
    }
}

impl TryFrom<MethodV3> for PaymentMethod {
    type Error = Cause;

    fn try_from(record: MethodV3) -> Result<Self, Cause> {
        let due_date = record.due_date.map(|date| date.parse()).transpose()?;
        let method = match record.kind {
            KindV3::Pix => Self::Pix,
            KindV3::Boleto => return Ok(Self::Boleto(due_date)),
            KindV3::Debit => Self::Debit,
            KindV3::Cash => Self::Cash,
            KindV3::Ted => Self::Ted,
            KindV3::Payroll => Self::Payroll,
        };
        let stray = due_date.is_some();
        (!stray)
            .then_some(method)
            .ok_or_else(|| "only a boleto has a due date".into())
    }
}
