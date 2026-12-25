//! The in-memory fake of [`EntryListing`]: it filters and sorts what the in-memory events fold to.

use std::collections::HashMap;

use muninn_core::Uuid;

use crate::adapters::memory::{MemoryPlaces, MemorySources};
use crate::adapters::memory_entries::{MemoryExpenses, MemoryIncomes};
use crate::application::{
    Criteria, EntryListing, EntryPosition, EntryQuery, ItemRepository, Listable, ListedEntry,
    PageRefunds, PortError, Purchases, RefundRepository,
};
use crate::domain::{EntryKey, EntryKind, EntryProfile, ItemKind, SearchKey};

/// Both kinds of entries in memory, with the names they point at.
#[derive(Debug, Clone)]
pub struct MemoryListing {
    expenses: MemoryExpenses,
    incomes: MemoryIncomes,
    places: MemoryPlaces,
    sources: MemorySources,
}

impl MemoryListing {
    /// Over the fakes the entries are written to, pointing at no names until
    /// [`MemoryListing::naming`].
    #[must_use]
    pub fn new(expenses: MemoryExpenses, incomes: MemoryIncomes) -> Self {
        Self {
            expenses,
            incomes,
            places: MemoryPlaces::default(),
            sources: MemorySources::default(),
        }
    }

    /// The same with the names of `places` and `sources`.
    #[must_use]
    pub fn naming(mut self, places: MemoryPlaces, sources: MemorySources) -> Self {
        self.places = places;
        self.sources = sources;
        self
    }
}

/// Whether everything but the text admits the entry.
fn admitted<K: Listable>(found: &EntryProfile<K>, criteria: &Criteria) -> bool {
    let (entry, selection) = (found.entry(), criteria.selection());
    let (posting, description) = (entry.details().posting(), entry.details().description());
    selection.kind().is_none_or(|wanted| wanted == K::LISTED)
        && selection.state().admits(entry.state())
        && criteria.period().admits(posting.date())
        && criteria
            .accounts_and_tags()
            .admits(posting.paid_from(), description.tags())
        && criteria
            .accounts_and_tags()
            .admits_method(description.method())
}

/// Whether the text is in the note or in the name of the counterparty.
async fn found_in<K, P>(
    found: &EntryProfile<K>,
    names: &P,
    search: Option<&SearchKey>,
) -> Result<bool, PortError>
where
    K: EntryKind<Counterparty = P::Kind>,
    P: ItemRepository,
{
    let Some(search) = search else {
        return Ok(true);
    };
    let description = found.entry().details().description();
    let note = description
        .note()
        .and_then(|note| SearchKey::parse(note.as_str()));
    let item_id: <P::Kind as ItemKind>::ItemId = Uuid::into(description.counterparty().into());
    let item = names.by_id(item_id).await?;
    let in_name = item.is_some_and(|item| item.name().key().as_str().contains(search.as_str()));
    Ok(in_name || note.is_some_and(|note| note.as_str().contains(search.as_str())))
}

async fn matching<K, P>(
    entries: Vec<EntryProfile<K>>,
    names: &P,
    criteria: &Criteria,
) -> Result<Vec<EntryProfile<K>>, PortError>
where
    K: Listable + EntryKind<Counterparty = P::Kind>,
    P: ItemRepository,
{
    let mut matched = Vec::new();
    for found in entries {
        let kept = admitted(&found, criteria) && found_in(&found, names, criteria.search()).await?;
        matched.extend(kept.then_some(found));
    }
    Ok(matched)
}

/// The refunds of each of the purchases.
async fn refunds_of(
    expenses: &MemoryExpenses,
    purchases: &Purchases,
) -> Result<PageRefunds, PortError> {
    let mut found = HashMap::new();
    for purchase in purchases.ids() {
        let key = EntryKey::new(purchases.owner(), *purchase);
        let stream = expenses.refunds(key).await?;
        found.insert(*purchase, stream.refunds().clone());
    }
    Ok(PageRefunds::new(found))
}

/// Whether `entry` comes after the one at `cursor`.
fn follows(entry: &ListedEntry, cursor: Option<EntryPosition>) -> bool {
    cursor.is_none_or(|last| entry.position() < last)
}

impl EntryListing for MemoryListing {
    async fn refunds(&self, purchases: Purchases) -> Result<PageRefunds, PortError> {
        refunds_of(&self.expenses, &purchases).await
    }

    async fn list(&self, query: EntryQuery) -> Result<Vec<ListedEntry>, PortError> {
        let (owner, criteria) = (query.owner(), query.criteria());
        let expenses = self.expenses.all(owner).await?;
        let expenses = matching(expenses, &self.places, criteria);
        let incomes = self.incomes.all(owner).await?;
        let incomes = matching(incomes, &self.sources, criteria);
        let mut listed: Vec<_> = expenses
            .await?
            .into_iter()
            .map(ListedEntry::Expense)
            .collect();
        listed.extend(incomes.await?.into_iter().map(ListedEntry::Income));
        let cursor = query.cursor();
        listed.retain(|entry| follows(entry, cursor));
        listed.sort_by_key(|entry| std::cmp::Reverse(entry.position()));
        listed.truncate(usize::try_from(query.reach()).unwrap_or(usize::MAX));
        Ok(listed)
    }
}
