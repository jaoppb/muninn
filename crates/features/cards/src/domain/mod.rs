//! What a credit card is and what happens to it.

mod bank;
mod billing;
mod card;
mod holiday;
mod label;
mod ledger;
mod profile;
mod purchase;
mod registration;
mod statement;
mod terms;

pub use bank::{
    BankId, BankState, BankTitle, CardBank, InvalidLastFour, InvalidProductKey, LastFour,
    ProductKey,
};
pub use billing::{Billable, Billed, CreditSpan, Credited, RefundRef, Refunding};
pub use card::{CardError, CardEvent, CardState, CreditCard};
pub use muninn_core::color::{Color, UnknownColor};
pub use muninn_core::icon::Icon;
pub use registration::Registration;

pub use holiday::{is_business_day, next_business_day};
pub use label::{CardLabels, CardName, InvalidLabel};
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
