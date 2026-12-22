//! What every slice's HTTP adapter answers with and reads from a request.

mod actor;
mod client;
mod error;
mod money;
mod precondition;

pub use actor::Actor;
pub use client::ClientAddress;
pub use error::{ErrorBody, ErrorCode, Failure};
pub use money::{MoneyAmount, MoneyInput};
pub use precondition::{Precondition, etag};
