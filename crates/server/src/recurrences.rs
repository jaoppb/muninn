//! The `recurrences` slice over the store, and what it asks of the other slices.

use std::sync::Arc;

use axum::extract::FromRef;
use muninn_core::Uuid;
use muninn_core::ids::UserId;
use muninn_entries::adapters::sqlite::{SqlitePlaces, SqliteSources, SqliteTags};
use muninn_entries::application::{
    AccountStanding, AccountStandings, CardStanding, CardStandings, ItemRepository,
    PortError as EntriesPortError,
};
use muninn_entries::domain::{ItemKind, ItemState};
use muninn_recurrences::adapters::http::RecurrenceService;
use muninn_recurrences::adapters::sqlite::SqliteRecurrences;
use muninn_recurrences::adapters::{AnyCatalog, AnyEntries, AnyToday};
use muninn_recurrences::application::{
    Availability, Busy, Catalog, Outside, PortError, RecurrenceBook, Standing,
};
use muninn_recurrences::domain::Reference;
use muninn_shared::store::Store;

use crate::app::AppState;
use crate::confirming::EntryConfirming;
use crate::days::Calendar;
use crate::movements::BookStandings;

/// Whether a record was archived, as the standing of a record that is still offered or not.
trait Archived {
    fn standing(self) -> Standing;
}

impl Archived for bool {
    fn standing(self) -> Standing {
        let archived = self.then_some(Availability::Archived);
        Standing::new(archived.unwrap_or(Availability::Active))
    }
}

/// The named records a recurrence refers to.
#[derive(Debug, Clone)]
struct Shelves {
    places: SqlitePlaces,
    sources: SqliteSources,
    tags: SqliteTags,
}

/// The records of other slices, as `recurrences` asks about them.
#[derive(Debug, Clone)]
struct OtherRecords {
    payers: BookStandings,
    shelves: Shelves,
}

/// The other slices, as `recurrences` reaches them.
#[derive(Debug, Clone)]
pub(crate) struct Others {
    payers: BookStandings,
    entries: EntryConfirming,
}

impl Others {
    /// `payers` for bank accounts and cards, `entries` for what confirming registers.
    pub(crate) const fn new(payers: BookStandings, entries: EntryConfirming) -> Self {
        Self { payers, entries }
    }
}

/// The use cases of recurrences over `store`, asking `others` about bank accounts and cards and
/// for the entry of a confirmed occurrence.
pub(crate) fn recurrences(
    store: &Store,
    calendar: &Calendar,
    others: Others,
) -> Arc<RecurrenceService> {
    let Others { payers, entries } = others;
    let shelves = Shelves {
        places: SqlitePlaces::new(store.clone()),
        sources: SqliteSources::new(store.clone()),
        tags: SqliteTags::new(store.clone()),
    };
    let records = AnyCatalog::new(OtherRecords { payers, shelves });
    let today = AnyToday::new(calendar.days());
    let outside = Outside::new(records, today, AnyEntries::new(entries));
    let kept = SqliteRecurrences::new(store.clone());
    Arc::new(RecurrenceBook::new(kept, outside, calendar.clock()))
}

impl Catalog for OtherRecords {
    async fn standing(
        &self,
        owner: UserId,
        reference: Reference,
    ) -> Result<Option<Standing>, PortError> {
        match reference {
            Reference::Account(found) => self.account(owner, found.into()).await,
            Reference::Card(found) => self.card(owner, found.into()).await,
            Reference::Place(found) => self.place(owner, found.into()).await,
            Reference::Source(found) => self.source(owner, found.into()).await,
            Reference::Tag(found) => self.tag(owner, found.into()).await,
        }
    }
}

impl OtherRecords {
    async fn account(&self, owner: UserId, account: Uuid) -> Result<Option<Standing>, PortError> {
        let found = self.payers.standing(owner, account.into()).await;
        Ok(found.map_err(from_entries)?.map(of_account))
    }

    async fn card(&self, owner: UserId, card: Uuid) -> Result<Option<Standing>, PortError> {
        let found = self.payers.card_standing(owner, card.into()).await;
        Ok(found.map_err(from_entries)?.map(of_card))
    }

    async fn place(&self, owner: UserId, place: Uuid) -> Result<Option<Standing>, PortError> {
        item(&self.shelves.places, owner, place.into()).await
    }

    async fn source(&self, owner: UserId, source: Uuid) -> Result<Option<Standing>, PortError> {
        item(&self.shelves.sources, owner, source.into()).await
    }

    async fn tag(&self, owner: UserId, tag: Uuid) -> Result<Option<Standing>, PortError> {
        item(&self.shelves.tags, owner, tag.into()).await
    }
}

/// The standing of `owner`'s place, source or tag.
async fn item<R: ItemRepository>(
    items: &R,
    owner: UserId,
    item_id: <R::Kind as ItemKind>::ItemId,
) -> Result<Option<Standing>, PortError> {
    let found = items.by_id(item_id).await.map_err(from_entries)?;
    let own = muninn_core::ownership::owned_by(found, owner);
    Ok(own.map(|item| (item.state() == ItemState::Archived).standing()))
}

fn of_account(found: AccountStanding) -> Standing {
    found.is_archived().standing().in_currency(found.currency())
}

fn of_card(found: CardStanding) -> Standing {
    found.is_archived().standing().in_currency(found.currency())
}

fn from_entries(error: EntriesPortError) -> PortError {
    match error {
        EntriesPortError::Busy(_) => PortError::Busy(Busy.into()),
        EntriesPortError::Failed(cause) => PortError::Failed(cause),
    }
}

impl FromRef<AppState> for Arc<RecurrenceService> {
    fn from_ref(state: &AppState) -> Self {
        state.records().recurrences()
    }
}
