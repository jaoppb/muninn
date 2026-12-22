//! The adapters of the item and entry ports.

pub mod http;
pub mod memory;
pub mod memory_entries;
mod standings;
pub mod sqlite;

pub use standings::AnyStandings;
