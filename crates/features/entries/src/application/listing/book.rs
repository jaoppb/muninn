//! The list use case and its port.

use std::fmt;
use std::future::Future;

use super::{EntryPage, EntryQuery, ListedEntry};
use crate::application::{AccountStandings, EntryRefusal, PortError};
use crate::domain::AccountId;

/// The entries of both kinds, of every person.
pub trait EntryListing: Send + Sync + 'static {
    /// The asker's entries that meet the query, after its cursor, in the order of the list, at
    /// most [`EntryQuery::reach`] of them.
    fn list(
        &self,
        query: EntryQuery,
    ) -> impl Future<Output = Result<Vec<ListedEntry>, PortError>> + Send;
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

impl<L: EntryListing, A: AccountStandings> EntryList<L, A> {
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
