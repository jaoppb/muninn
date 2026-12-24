//! The credit card use cases and the ports they need.

mod book;
mod error;
mod ledger_ports;
mod page;
mod ports;
mod sheet;
mod statement_purchase;
mod statements;
mod values;

pub use book::CardBook;
pub use error::{AccountProblem, Busy, CardRefusal, PortError, WriteError};
pub use ledger_ports::{
    AccountPayments, LedgerChange, LedgerStream, Ledgers, PaidQuery, PayingAccounts, PayingStanding,
};
pub use page::{Page, PageQuery, PageSize};
pub use ports::{CardChange, Cards, Spending, SpendingQuery};
pub use sheet::{StatementDates, StatementLines, StatementSummary, StatementView};
pub use statement_purchase::StatementPurchase;
pub use statements::{
    StatementBook, StatementDetail, StatementPage, StatementQuery, StatementTarget,
};
pub use values::{Edit, Request};
