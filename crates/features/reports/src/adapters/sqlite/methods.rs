//! How a method is written in the entry rows.

use crate::adapters::changes::Holder;
use crate::domain::Method;

pub(super) fn method_of(stored: Option<&str>) -> Method {
    match stored {
        Some("pix") => Method::Pix,
        Some("boleto") => Method::Boleto,
        Some("debit") => Method::Debit,
        Some("cash") => Method::Cash,
        Some("ted") => Method::Ted,
        _ => Method::Unstated,
    }
}

/// None for a card purchase and for an entry that names no method.
pub(super) const fn stored_method(holder: Holder) -> Option<&'static str> {
    let Holder::Account(_, method) = holder else {
        return None;
    };
    match method {
        Method::Pix => Some("pix"),
        Method::Boleto => Some("boleto"),
        Method::Debit => Some("debit"),
        Method::Cash => Some("cash"),
        Method::Ted => Some("ted"),
        Method::CreditCard | Method::Unstated => None,
    }
}
