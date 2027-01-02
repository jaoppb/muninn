//! The `cards` and `banks` slices over the store, held with the other records of a person.

use std::sync::Arc;

use axum::extract::FromRef;
use muninn_accounts::adapters::http::AccountService;
use muninn_banks::adapters::http::BankService;
use muninn_banks::adapters::sqlite::SqliteBanks;
use muninn_banks::application::BankBook;
use muninn_cards::adapters::http::{CardService, StatementService};
use muninn_cards::adapters::sqlite::SqliteCards;
use muninn_cards::adapters::{AnyCardBanks, AnyDays, AnyPayingAccounts, AnySpending};
use muninn_cards::application::{CardBook, Neighbours, StatementBook};
use muninn_entries::adapters::sqlite::SqliteCardCharges;
use muninn_shared::store::Store;

use crate::app::AppState;
use crate::bank_directory::BookBanks;
use crate::charges::EntrySpending;
use crate::days::Calendar;
use crate::entries::Entries;
use crate::movements::{BookPayers, BookStandings};

/// The use cases over what a person records: their entries, cards and banks.
#[derive(Debug, Clone)]
pub struct Records {
    entries: Entries,
    cards: Arc<CardService>,
    statements: Arc<StatementService>,
    banks: Arc<BankService>,
}

impl Records {
    /// All over `store`, the entries asking `accounts` and the cards about what pays, the cards
    /// asking the entries what was spent on them.
    #[must_use]
    pub fn new(store: &Store, calendar: &Calendar, accounts: &Arc<AccountService>) -> Self {
        let clock = calendar.clock();
        let spending = AnySpending::new(EntrySpending::new(SqliteCardCharges::new(store.clone())));
        let cards = SqliteCards::new(store.clone());
        let asked = AnyCardBanks::new(BookBanks::new(store.clone(), Arc::clone(&clock)));
        let days = AnyDays::new(calendar.days());
        let neighbours = Neighbours::new(spending, asked, days);
        let cards = Arc::new(CardBook::new(cards, neighbours, Arc::clone(&clock)));
        let banks = BankBook::new(SqliteBanks::new(store.clone()), Arc::clone(&clock));
        let payers = BookStandings::new(Arc::clone(accounts), Arc::clone(&cards));
        let paying = AnyPayingAccounts::new(BookPayers::new(Arc::clone(accounts)));
        let statements = StatementBook::new(Arc::clone(&cards), paying);
        Self {
            entries: Entries::new(store, calendar, payers),
            statements: Arc::new(statements),
            cards,
            banks: Arc::new(banks),
        }
    }

    /// The entries use cases.
    #[must_use]
    pub const fn entries(&self) -> &Entries {
        &self.entries
    }
}

impl FromRef<AppState> for Arc<CardService> {
    fn from_ref(state: &AppState) -> Self {
        Self::clone(&state.records().cards)
    }
}

impl FromRef<AppState> for Arc<StatementService> {
    fn from_ref(state: &AppState) -> Self {
        Self::clone(&state.records().statements)
    }
}

impl FromRef<AppState> for Arc<BankService> {
    fn from_ref(state: &AppState) -> Self {
        Self::clone(&state.records().banks)
    }
}
