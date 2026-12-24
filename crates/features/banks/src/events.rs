//! The events of this slice, as the read side sees them (ADR 0001).

pub use crate::adapters::sqlite::{BankCodec, EVENT_TYPES};
pub use crate::domain::{
    Bank, BankDetails, BankEvent, BankId, BankLabel, BankName, Color, KnownBank,
};
