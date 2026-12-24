//! What a bank is and what happens to it.

mod bank;
mod catalogue;
mod institution;
mod known;
mod name;
mod profile;

pub use bank::{Bank, BankDetails, BankError, BankEvent, BankLabel, BankState};
pub use institution::Institution;
pub use known::{CardProduct, KnownBank};
pub use muninn_core::color::{Color, UnknownColor};
pub use name::{BankName, InvalidName, NameKey};
pub use profile::{BankId, BankKey, BankProfile};
