//! A transfer: money moved between two accounts of one person. It is neither an expense nor an
//! income.

mod aggregate;
mod profile;
mod value;

pub use aggregate::{Transfer, TransferError, TransferEvent, TransferState};
pub use profile::{TransferKey, TransferProfile};
pub use value::{
    Annotation, InvalidAmount, Movement, Route, SameAccount, TagId, TagSet, TooManyTags,
    TransferAmount, TransferDetails, TransferId,
};
