//! What a bank is and what happens to it.

mod bank;
mod catalogue;
mod known;
mod name;
mod profile;

pub use bank::{Bank, BankDetails, BankError, BankEvent, BankLabel, BankState};
pub use known::{CardProduct, KnownBank};
pub use name::{BankName, InvalidName, NameKey};
pub use profile::{BankId, BankKey, BankProfile};
