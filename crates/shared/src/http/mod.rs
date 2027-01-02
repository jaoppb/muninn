//! What every slice's HTTP adapter answers with and reads from a request.

mod actor;
mod api;
mod client;
mod color;
mod error;
mod icon;
mod installment_refund;
mod locale_tag;
mod look;
mod money;
mod precondition;
mod preferences;
mod record_ref;
mod refund_balance;
mod timestamp;

pub use actor::Actor;
pub use api::{API_BASE, API_ROOT, API_VERSION};
pub use client::ClientAddress;
pub use color::{ColorKey, color};
pub use error::{ErrorBody, ErrorCode, Failure};
pub use icon::{IconKey, icon};
pub use installment_refund::InstallmentRefundKey;
pub use locale_tag::LocaleTag;
pub use look::{LookInput, LookResource};
pub use money::{MoneyAmount, MoneyInput};
pub use precondition::{Precondition, etag};
pub use preferences::{
    LocalePreferenceResource, PreferencesResource, ThemePreferenceResource, ThemeTag,
    TimeZonePreferenceResource,
};
pub use record_ref::RecordRef;
pub use refund_balance::RefundBalanceResource;
pub use timestamp::Timestamp;
