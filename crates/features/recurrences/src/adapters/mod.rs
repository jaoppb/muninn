//! The adapters of the recurrence ports.

mod any;
pub mod http;
pub mod memory;
pub mod sqlite;
mod stored;

pub use any::{AnyCatalog, AnyEntries, AnyToday};
