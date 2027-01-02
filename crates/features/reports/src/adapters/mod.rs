//! The adapters of the query port.

mod changes;
mod days;
mod due;
pub mod http;
pub mod memory;
mod placing;
mod posted;
pub mod sqlite;
mod statements;

pub use days::AnyDays;
