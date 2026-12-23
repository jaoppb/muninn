//! What the list tests write and ask, whichever adapter is behind it.

use std::future::Future;

use muninn_core::Uuid;
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::money::{Currency, Money};
use muninn_entries::application::{EntryPage, EntryQuery, EntryRefusal, ListedKind};
use muninn_entries::domain::{
    AccountId, Amount, CounterpartyId, Description, EntryDetails, EntryId, EntryKey, EntryKind,
    Note, PaymentMethod, Posting, TagId, TagSet,
};
use muninn_shared::ids::UuidV7Ids;

use super::support::Outcome;

/// What one entry of a test says.
#[derive(Clone)]
pub(super) struct Draft {
    pub(super) kind: ListedKind,
    pub(super) entry_id: EntryId,
    pub(super) owner: UserId,
    pub(super) account: AccountId,
    pub(super) counterparty: Uuid,
    pub(super) date: &'static str,
    pub(super) tags: Vec<TagId>,
    pub(super) note: Option<&'static str>,
    pub(super) method: Option<PaymentMethod>,
}

impl Draft {
    /// An expense of `owner` on `account`, without counterparty, tags or note.
    pub(super) fn new(owner: UserId, account: AccountId, date: &'static str) -> Self {
        Self {
            kind: ListedKind::Expense,
            entry_id: UuidV7Ids.generate(),
            owner,
            account,
            counterparty: Uuid::nil(),
            date,
            tags: Vec::new(),
            note: None,
            method: None,
        }
    }

    pub(super) const fn pointing_at(mut self, counterparty: Uuid) -> Self {
        self.counterparty = counterparty;
        self
    }

    pub(super) fn details<K: EntryKind>(&self) -> Outcome<EntryDetails<K>> {
        let amount = Amount::new(Money::new(1, Currency::BRL))?;
        let posting = Posting::new(amount, self.date.parse()?, self.account);
        let counterparty: CounterpartyId<K> = self.counterparty.into();
        let note = self.note.map(Note::parse).transpose()?.flatten();
        let tags = TagSet::new(self.tags.iter().copied())?;
        let description = Description::new(counterparty)
            .noted(note)
            .tagged(tags)
            .paid_with(self.method)?;
        Ok(EntryDetails::new(posting, description))
    }
}

/// Writing through whichever book a kind has, and listing.
pub(super) trait Ledger: Send + Sync {
    /// An open account of `owner`.
    fn account(&self, owner: UserId) -> AccountId;
    fn tag(&self, owner: UserId) -> impl Future<Output = Outcome<TagId>> + Send;
    /// A place for expenses, a source for incomes.
    fn named(&self, draft: &Draft, text: &str) -> impl Future<Output = Outcome<Uuid>> + Send;
    fn add(&self, draft: &Draft) -> impl Future<Output = Outcome<()>> + Send;
    /// Voids the entry, when its owner is who `key` says.
    fn void(&self, kind: ListedKind, key: EntryKey) -> impl Future<Output = Outcome<()>> + Send;
    fn page(
        &self,
        query: EntryQuery,
    ) -> impl Future<Output = Result<EntryPage, EntryRefusal>> + Send;
    fn page_of_account(
        &self,
        account: AccountId,
        query: EntryQuery,
    ) -> impl Future<Output = Result<EntryPage, EntryRefusal>> + Send;
}

/// The ids of the page `query` asks for.
pub(super) async fn ids<L: Ledger>(ledger: &L, query: EntryQuery) -> Outcome<Vec<EntryId>> {
    let page = ledger.page(query).await?;
    Ok(ids_of(&page))
}

pub(super) fn ids_of(page: &EntryPage) -> Vec<EntryId> {
    let items = page.items().iter();
    items.map(|one| one.position().entry_id()).collect()
}
