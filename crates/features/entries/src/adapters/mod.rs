//! The adapters of the item and entry ports.

pub mod http;
pub mod memory;
pub mod memory_entries;
pub mod sqlite;
mod standings;

pub use standings::AnyStandings;
