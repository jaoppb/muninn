//! A refund of a card purchase. The refunds of one purchase share a stream, so that together
//! they can never come to more than was bought.

mod aggregate;
mod balance;
mod value;

pub use aggregate::{RefundError, RefundEvent, Refunds};
pub use balance::RefundBalance;
pub use value::{Refund, RefundDetails, RefundId, RefundTerms, Refunded, Registration};
