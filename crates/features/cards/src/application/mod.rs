//! The credit card use cases and the ports they need.

mod banked;
mod banks;
mod book;
mod error;
mod ledger_ports;
mod looks;
mod neighbours;
mod page;
mod ports;
mod sheet;
mod statement_purchase;
mod statements;
mod values;

pub use banks::{Asking, CardBanks, LinkedBank, LinkedProduct};
pub use book::CardBook;
pub use error::{AccountProblem, BankProblem, Busy, CardRefusal, PortError, WriteError};
pub use ledger_ports::{
    AccountPayments, LedgerChange, LedgerStream, Ledgers, PaidQuery, PayingAccounts, PayingStanding,
};
pub use neighbours::Neighbours;
pub use page::{Page, PageQuery, PageSize};
pub use ports::{CardChange, Cards, Spending, SpendingQuery};
pub use sheet::{StatementDates, StatementLines, StatementSummary, StatementView};
pub use statement_purchase::{StatementPurchase, StatementRefund};
pub use statements::{
    StatementBook, StatementDetail, StatementPage, StatementQuery, StatementTarget,
};
pub use values::{Edit, Request};
