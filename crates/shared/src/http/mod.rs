//! What every slice's HTTP adapter answers with and reads from a request.

mod actor;
mod api;
mod client;
mod error;
mod icon;
mod money;
mod precondition;

pub use actor::Actor;
pub use api::{API_BASE, API_ROOT, API_VERSION};
pub use client::ClientAddress;
pub use error::{ErrorBody, ErrorCode, Failure};
pub use icon::{IconKey, icon};
pub use money::{MoneyAmount, MoneyInput};
pub use precondition::{Precondition, etag};
