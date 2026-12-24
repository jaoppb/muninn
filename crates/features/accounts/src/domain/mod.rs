//! What a bank account is and what happens to it.

mod account;
mod bank;
mod details;
mod label;
mod profile;
mod transfer;

pub use account::{AccountError, AccountEvent, AccountState, BankAccount};
pub use bank::{AccountBank, BankId, BankState, BankTitle};
pub use details::{AccountDetails, Opening};
pub use label::{AccountName, Institution, InvalidLabel};
pub use muninn_core::color::{Color, UnknownColor};
pub use muninn_core::icon::Icon;
pub use muninn_core::text::{InvalidNote, Note, SearchKey};
pub use profile::{AccountKey, AccountProfile, BankAccountId};
pub use transfer::{
    Annotation, InvalidAmount, Movement, Route, SameAccount, TagId, TagSet, TooManyTags, Transfer,
    TransferAmount, TransferDetails, TransferError, TransferEvent, TransferId, TransferKey,
    TransferProfile, TransferState,
};
