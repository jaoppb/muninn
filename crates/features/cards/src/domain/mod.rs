//! What a credit card is and what happens to it.

mod card;
mod holiday;
mod label;
mod ledger;
mod profile;
mod purchase;
mod statement;
mod terms;

pub use card::{CardError, CardEvent, CardState, CreditCard, Registration};
pub use muninn_core::icon::Icon;

pub use holiday::{is_business_day, next_business_day};
pub use label::{CardLabels, CardName, InvalidLabel, Issuer};
pub use ledger::{
    Asked, Balance, Bought, Carry, DueDate, Funding, Ledger, LedgerError, LedgerEvent, Owed,
    PayingAccountId, Payment, PaymentId, PaymentKey, Proposal, Settlement, StatementStatus,
};
pub use profile::{CardKey, CardProfile, CreditCardId};
pub use purchase::{
    Installment, PlaceRef, Purchase, PurchaseDetail, PurchaseDraft, PurchaseId, TagRef,
};
pub use statement::{CycleChange, CycleHistory, Statement, StatementState};
pub use terms::{CardDetails, CreditLimit, Cycle, DayOfMonth, InvalidDay, InvalidLimit};
