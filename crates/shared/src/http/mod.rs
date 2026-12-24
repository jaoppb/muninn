//! What every slice's HTTP adapter answers with and reads from a request.

mod actor;
mod api;
mod client;
mod color;
mod error;
mod icon;
mod installment_refund;
mod look;
mod money;
mod precondition;
mod timestamp;

pub use actor::Actor;
pub use api::{API_BASE, API_ROOT, API_VERSION};
pub use client::ClientAddress;
pub use color::{ColorKey, color};
pub use error::{ErrorBody, ErrorCode, Failure};
pub use icon::{IconKey, icon};
pub use installment_refund::InstallmentRefundKey;
pub use look::LookResource;
pub use money::{MoneyAmount, MoneyInput};
pub use precondition::{Precondition, etag};
pub use timestamp::Timestamp;
