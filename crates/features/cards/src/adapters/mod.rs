//! The adapters of the card port.

mod banks;
mod days;
pub mod http;
pub mod memory;
mod memory_banks;
mod memory_ledgers;
mod paying;
mod spending;
pub mod sqlite;

pub use banks::AnyCardBanks;
pub use days::AnyDays;
pub use paying::AnyPayingAccounts;
pub use spending::AnySpending;
