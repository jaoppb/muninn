//! A payment method in the columns of the read model.

use muninn_core::event_store::Cause;

use crate::domain::{MethodKind, PaymentMethod};

/// What the `method` column holds.
pub(super) const fn column(method: MethodKind) -> &'static str {
    match method {
        MethodKind::Pix => "pix",
        MethodKind::Boleto => "boleto",
        MethodKind::Debit => "debit",
        MethodKind::Cash => "cash",
        MethodKind::Ted => "ted",
        MethodKind::Payroll => "payroll",
    }
}

/// The method in the two columns.
pub(super) fn read(name: &str, due_date: Option<&str>) -> Result<PaymentMethod, Cause> {
    Ok(match name {
        "pix" => PaymentMethod::Pix,
        "boleto" => PaymentMethod::Boleto(due_date.map(str::parse).transpose()?),
        "debit" => PaymentMethod::Debit,
        "cash" => PaymentMethod::Cash,
        "ted" => PaymentMethod::Ted,
        "payroll" => PaymentMethod::Payroll,
        _ => return Err("unknown method".into()),
    })
}
