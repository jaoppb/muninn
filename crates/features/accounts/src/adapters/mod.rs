//! The adapters of the account ports.

mod banks;
pub mod http;
pub mod memory;
pub mod memory_banks;
pub mod memory_transfers;
mod movements;
pub mod sqlite;
mod tags;

pub use banks::AnyBankDirectory;
pub use movements::{AnyMovements, Summed};
pub use tags::AnyTagStandings;
