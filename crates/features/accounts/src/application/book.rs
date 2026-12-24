//! Open, rename, correct the opening, change the icon, archive, get and list.

use std::fmt;
use std::sync::Arc;

use muninn_core::calendar::Clock;
use muninn_core::event_store::{EventContext, ExpectedVersion, StreamVersion};
use muninn_core::ownership::owned_by;

use super::balance::all_answered;
use super::{
    AccountBalance, AccountChange, AccountRefusal, Accounts, Asking, BankDirectory, Edit,
    Movements, Neighbours, Page, PageQuery, PortError, Request, Standing, WriteError,
};
use crate::domain::{
    AccountDetails, AccountEvent, AccountKey, AccountName, AccountProfile, BankAccount, BankState,
    Icon, Opening,
};

/// An account still at the version the person saw, and the request changing it.
struct Current {
    profile: AccountProfile,
    request: Request,
}

/// The bank account use cases.
pub struct AccountBook<R, M, B> {
    accounts: R,
    neighbours: Neighbours<M, B>,
    clock: Arc<dyn Clock>,
}

impl<R, M, B> fmt::Debug for AccountBook<R, M, B> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AccountBook")
            .finish_non_exhaustive()
    }
}

impl<R: Accounts, M: Movements, B: BankDirectory> AccountBook<R, M, B> {
    /// The use cases over `accounts` and what their `neighbours` say.
    #[must_use]
    pub fn new(accounts: R, neighbours: Neighbours<M, B>, clock: Arc<dyn Clock>) -> Self {
        Self {
            accounts,
            neighbours,
            clock,
        }
    }

    pub(super) const fn neighbours(&self) -> &Neighbours<M, B> {
        &self.neighbours
    }

    /// The person's account.
    ///
    /// # Errors
    ///
    /// [`AccountRefusal::Unknown`] when they have none with this id.
    pub async fn get(&self, request: Request) -> Result<AccountBalance, AccountRefusal> {
        let profile = self.profile(request.key()).await?;
        self.answered(request.asking(), profile).await
    }

    /// Whether the person has the account, whether it is open and its currency: what an entry
    /// needs to know.
    ///
    /// # Errors
    ///
    /// When the store fails.
    pub async fn standing(&self, key: AccountKey) -> Result<Option<Standing>, PortError> {
        let found = self.accounts.by_id(key.account_id()).await?;
        let own = owned_by(found, key.owner());
        Ok(own.as_ref().map(standing_of))
    }

    /// One page of the person's accounts, archived ones included.
    ///
    /// # Errors
    ///
    /// When the store, the movements or the banks fail.
    pub async fn list(
        &self,
        asking: Asking,
        query: PageQuery,
    ) -> Result<Page<AccountBalance>, AccountRefusal> {
        let mut found = self.accounts.list(asking.owner(), query).await?;
        let size = usize::try_from(query.size().get()).unwrap_or(usize::MAX);
        let more = found.len() > size;
        found.truncate(size);
        let last = found.last().map(|profile| profile.key().account_id());
        let items = all_answered(self, asking, found).await?;
        Ok(Page::new(items, last.filter(|_| more)))
    }

    /// A new account.
    ///
    /// # Errors
    ///
    /// When the id is taken, or the bank is not the person's or is archived.
    pub async fn open(
        &self,
        request: Request,
        details: AccountDetails,
    ) -> Result<AccountBalance, AccountRefusal> {
        let taken = self.accounts.by_id(request.key().account_id()).await?;
        taken.is_none().then_some(()).ok_or(WriteError::IdTaken)?;
        self.ensure_offered(request.asking(), &details).await?;
        let event = AccountEvent::Opened(details.clone());
        self.accounts.write(self.change(request, event)).await?;
        let account = BankAccount::new(details);
        let profile = AccountProfile::new(request.key(), account, StreamVersion::FIRST);
        self.answered(request.asking(), profile).await
    }

    /// Only an active bank of the person takes a new account.
    async fn ensure_offered(
        &self,
        asking: Asking,
        details: &AccountDetails,
    ) -> Result<(), AccountRefusal> {
        let bank = self.linked(asking, details.bank()).await?;
        let state = bank.ok_or(AccountRefusal::UnknownBank)?.state();
        let offered = state == BankState::Active;
        offered.then_some(()).ok_or(AccountRefusal::ArchivedBank)
    }

    /// Another name. The same name again changes nothing and records nothing.
    ///
    /// # Errors
    ///
    /// When there is no such account, it changed meanwhile or is archived.
    pub async fn rename(
        &self,
        edit: Edit,
        name: AccountName,
    ) -> Result<AccountBalance, AccountRefusal> {
        let current = self.current(edit).await?;
        let event = current.profile.account().rename(name)?;
        self.record(current, event).await
    }

    /// Replaces a mistyped opening balance or date.
    ///
    /// # Errors
    ///
    /// As [`AccountBook::rename`], and when the currency is not the account's.
    pub async fn correct_opening(
        &self,
        edit: Edit,
        opening: Opening,
    ) -> Result<AccountBalance, AccountRefusal> {
        let current = self.current(edit).await?;
        let event = current.profile.account().correct(opening)?;
        self.record(current, event).await
    }

    /// Another icon, or none. The same one again changes nothing and records nothing.
    ///
    /// # Errors
    ///
    /// When there is no such account or it changed meanwhile.
    pub async fn change_icon(
        &self,
        edit: Edit,
        icon: Option<Icon>,
    ) -> Result<AccountBalance, AccountRefusal> {
        let current = self.current(edit).await?;
        let event = current.profile.account().change_icon(icon);
        self.record(current, event).await
    }

    /// Closes the account to new entries, for good.
    ///
    /// # Errors
    ///
    /// When there is no such account, it changed meanwhile or is archived already.
    pub async fn archive(&self, edit: Edit) -> Result<AccountBalance, AccountRefusal> {
        let current = self.current(edit).await?;
        let event = current.profile.account().archive()?;
        self.record(current, Some(event)).await
    }

    async fn profile(&self, key: AccountKey) -> Result<AccountProfile, AccountRefusal> {
        let found = self.accounts.by_id(key.account_id()).await?;
        owned_by(found, key.owner()).ok_or(AccountRefusal::Unknown)
    }

    /// The account, if it is still at the version the person saw.
    async fn current(&self, edit: Edit) -> Result<Current, AccountRefusal> {
        let profile = self.profile(edit.request().key()).await?;
        let unchanged = profile.version() == edit.seen();
        unchanged.then_some(()).ok_or(WriteError::Stale)?;
        Ok(Current {
            profile,
            request: edit.request(),
        })
    }

    fn change(&self, request: Request, event: AccountEvent) -> AccountChange {
        let actor = request.key().owner();
        let context = EventContext::new(actor, self.clock.now(), request.correlation());
        AccountChange::new(request.key(), event, context)
    }

    /// Stores the event, if there is one, and answers the account after it.
    async fn record(
        &self,
        current: Current,
        event: Option<AccountEvent>,
    ) -> Result<AccountBalance, AccountRefusal> {
        let asking = current.request.asking();
        match event {
            Some(event) => self.appended(current, event).await,
            None => self.answered(asking, current.profile).await,
        }
    }

    async fn appended(
        &self,
        current: Current,
        event: AccountEvent,
    ) -> Result<AccountBalance, AccountRefusal> {
        let Current { profile, request } = current;
        let account = profile.account().clone().after(&event)?;
        let change = self.change(request, event);
        let expected = ExpectedVersion::Exact(profile.version());
        self.accounts.write(change.expecting(expected)).await?;
        let version = profile.version().advanced_by(1);
        let version = version.ok_or_else(|| PortError::Failed("the stream is full".into()))?;
        let profile = AccountProfile::new(profile.key(), account, version);
        self.answered(request.asking(), profile).await
    }
}

const fn standing_of(profile: &AccountProfile) -> Standing {
    let account = profile.account();
    let currency = account.details().opening().balance().currency();
    Standing::new(account.state(), currency)
}
