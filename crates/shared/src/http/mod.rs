//! What every slice's HTTP adapter answers with and reads from a request.

mod actor;
mod client;
mod error;

pub use actor::Actor;
pub use client::ClientAddress;
pub use error::{ErrorBody, ErrorCode, Failure};
