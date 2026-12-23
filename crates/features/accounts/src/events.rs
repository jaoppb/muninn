//! The events of this slice, as the read side of `reports` sees them (ADR 0001).

pub use crate::adapters::sqlite::{AccountCodec, EVENT_TYPES, TRANSFER_TYPES, TransferCodec};
pub use crate::domain::{
    AccountDetails, AccountEvent, AccountName, Annotation, BankAccount, BankAccountId, Icon,
    Institution, Movement, Opening, Route, TagSet, Transfer, TransferAmount, TransferDetails,
    TransferEvent, TransferId,
};
