//! What a bank account is and what happens to it.

mod account;
mod label;
mod profile;
mod transfer;

pub use account::{AccountDetails, AccountError, AccountEvent, AccountState, BankAccount, Opening};
pub use label::{AccountName, Institution, InvalidLabel};
pub use muninn_core::text::{InvalidNote, Note, SearchKey};
pub use profile::{AccountKey, AccountProfile, BankAccountId};
pub use transfer::{
    Annotation, InvalidAmount, Movement, Route, SameAccount, TagId, TagSet, TooManyTags, Transfer,
    TransferAmount, TransferDetails, TransferError, TransferEvent, TransferId, TransferKey,
    TransferProfile, TransferState,
};
