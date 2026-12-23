//! The events of this slice, as the read side of `reports` sees them (ADR 0001).

pub use crate::adapters::sqlite::{AccountCodec, EVENT_TYPES};
pub use crate::domain::{
    AccountDetails, AccountEvent, AccountName, BankAccount, BankAccountId, Institution, Opening,
};
