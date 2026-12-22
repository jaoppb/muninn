//! What a bank account is and what happens to it.

mod account;
mod label;
mod profile;

pub use account::{AccountDetails, AccountError, AccountEvent, AccountState, BankAccount, Opening};
pub use label::{AccountName, Institution, InvalidLabel};
pub use profile::{AccountKey, AccountProfile, BankAccountId};
