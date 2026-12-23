//! The `cards` slice over the store, held with the other records of a person.

use std::sync::Arc;

use axum::extract::FromRef;
use muninn_accounts::adapters::http::AccountService;
use muninn_cards::adapters::http::CardService;
use muninn_cards::adapters::sqlite::SqliteCards;
use muninn_cards::application::CardBook;
use muninn_core::calendar::Clock;
use muninn_shared::store::Store;

use crate::app::AppState;
use crate::entries::Entries;

/// The use cases over what a person records: their entries and their cards.
#[derive(Debug, Clone)]
pub struct Records {
    entries: Entries,
    cards: Arc<CardService>,
}

impl Records {
    /// Both over `store`, the entries asking `accounts` about bank accounts.
    #[must_use]
    pub fn new(store: &Store, clock: Arc<dyn Clock>, accounts: &Arc<AccountService>) -> Self {
        let cards = CardBook::new(SqliteCards::new(store.clone()), Arc::clone(&clock));
        Self {
            entries: Entries::new(store, clock, Arc::clone(accounts)),
            cards: Arc::new(cards),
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
