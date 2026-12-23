//! The transfers of the `accounts` slice over the store, and the tags they ask the `entries`
//! slice about.

use std::sync::Arc;

use axum::extract::FromRef;
use muninn_accounts::adapters::AnyTagStandings;
use muninn_accounts::adapters::http::TransferService;
use muninn_accounts::adapters::sqlite::{SqliteAccounts, SqliteTransfers};
use muninn_accounts::application::{PortError, TagStanding, TagStandings, Targets, TransferBook};
use muninn_accounts::domain::TagId;
use muninn_core::Uuid;
use muninn_core::calendar::Clock;
use muninn_core::ids::UserId;
use muninn_entries::adapters::sqlite::SqliteTags;
use muninn_entries::application::{ItemRepository, PortError as EntriesPortError};
use muninn_entries::domain::{ItemState, TagId as EntryTagId};
use muninn_shared::store::Store;

use crate::app::AppState;

/// Whether a person's tag may be used, asked of the `entries` slice.
#[derive(Debug, Clone)]
struct BookTags(SqliteTags);

fn to_accounts(error: EntriesPortError) -> PortError {
    match error {
        EntriesPortError::Busy(cause) => PortError::Busy(cause),
        EntriesPortError::Failed(cause) => PortError::Failed(cause),
    }
}

impl TagStandings for BookTags {
    async fn standing(&self, owner: UserId, tag: TagId) -> Result<Option<TagStanding>, PortError> {
        let tag = EntryTagId::from(Uuid::from(tag));
        let found = self.0.by_id(tag).await.map_err(to_accounts)?;
        let own = muninn_core::ownership::owned_by(found, owner);
        Ok(own.map(|item| match item.state() {
            ItemState::Active => TagStanding::Active,
            ItemState::Archived => TagStanding::Archived,
        }))
    }
}

/// The transfer use cases over `store`.
pub fn transfers(store: &Store, clock: Arc<dyn Clock>) -> Arc<TransferService> {
    let tags = AnyTagStandings::new(BookTags(SqliteTags::new(store.clone())));
    let targets = Targets::new(SqliteAccounts::new(store.clone()), tags);
    let transfers = SqliteTransfers::new(store.clone());
    Arc::new(TransferBook::new(transfers, targets, clock))
}

impl FromRef<AppState> for Arc<TransferService> {
    fn from_ref(state: &AppState) -> Self {
        state.money().transfers()
    }
}
