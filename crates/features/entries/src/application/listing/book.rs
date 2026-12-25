//! The list use case and its port.

use std::fmt;
use std::future::Future;

use muninn_core::ids::UserId;

use super::{EntryPage, EntryQuery, ListedEntry, PageRefunds, Purchases};
use crate::application::entry::statement_of;
use crate::application::{AccountStandings, CardStandings, CardStatement, EntryRefusal, PortError};
use crate::domain::{AccountId, EntryDetails, EntryKind};

/// The entries of both kinds, of every person.
pub trait EntryListing: Send + Sync + 'static {
    /// The asker's entries that meet the query, after its cursor, in the order of the list, at
    /// most [`EntryQuery::reach`] of them.
    fn list(
        &self,
        query: EntryQuery,
    ) -> impl Future<Output = Result<Vec<ListedEntry>, PortError>> + Send;

    /// The refunds of the asker's purchases named, all of them read at once.
    fn refunds(
        &self,
        purchases: Purchases,
    ) -> impl Future<Output = Result<PageRefunds, PortError>> + Send;
}

/// Lists a person's entries.
pub struct EntryList<L, A> {
    listing: L,
    accounts: A,
}

impl<L, A> fmt::Debug for EntryList<L, A> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("EntryList").finish_non_exhaustive()
    }
}

impl<L: EntryListing, A: AccountStandings + CardStandings> EntryList<L, A> {
    /// Over `listing`, asking `accounts` whose an account is.
    #[must_use]
    pub const fn new(listing: L, accounts: A) -> Self {
        Self { listing, accounts }
    }

    /// One page of the person's entries.
    ///
    /// # Errors
    ///
    /// When the listing cannot be read.
    pub async fn page(&self, query: EntryQuery) -> Result<EntryPage, EntryRefusal> {
        let size = query.size();
        let found = self.listing.list(query).await?;
        Ok(EntryPage::from_found(size, found))
    }

    /// The refunds of the expenses on `page`, which is `owner`'s.
    ///
    /// # Errors
    ///
    /// When the listing cannot be read.
    pub async fn refunds(
        &self,
        owner: UserId,
        page: &EntryPage,
    ) -> Result<PageRefunds, EntryRefusal> {
        let expenses = page.items().iter().filter_map(|item| match item {
            ListedEntry::Expense(found) => Some(found.key().entry_id()),
            ListedEntry::Income(_) => None,
        });
        let purchases = Purchases::new(owner, expenses.collect());
        Ok(self.listing.refunds(purchases).await?)
    }

    /// The statement a card entry of `owner` is on, `None` otherwise.
    ///
    /// # Errors
    ///
    /// When the cards cannot be read.
    pub async fn statement<K: EntryKind>(
        &self,
        owner: UserId,
        details: &EntryDetails<K>,
    ) -> Result<Option<CardStatement>, EntryRefusal> {
        statement_of(&self.accounts, owner, details).await
    }

    /// One page of the entries on one of the person's accounts, archived or not.
    ///
    /// # Errors
    ///
    /// [`EntryRefusal::Unknown`] when they have no account with this id.
    pub async fn page_of_account(
        &self,
        account: AccountId,
        query: EntryQuery,
    ) -> Result<EntryPage, EntryRefusal> {
        let standing = self.accounts.standing(query.owner(), account).await?;
        standing.ok_or(EntryRefusal::Unknown)?;
        self.page(query.restricted_to(account)).await
    }
}
