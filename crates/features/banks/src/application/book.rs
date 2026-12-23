//! Create, rename, archive, unarchive, get and list.

use std::fmt;
use std::sync::Arc;

use muninn_core::calendar::{Clock, Instant};
use muninn_core::event_store::{EventContext, ExpectedVersion, StreamVersion};
use muninn_core::icon::Icon;
use muninn_core::ownership::owned_by;

use super::{
    Asking, BankChange, BankRefusal, Banks, Edit, Page, PageQuery, PortError, Request, WriteError,
};
use crate::domain::{Bank, BankDetails, BankEvent, BankLabel, BankName, BankProfile};

/// A bank still at the version the person saw, and the request changing it.
struct Current {
    profile: BankProfile,
    request: Request,
}

/// The bank use cases. Each first makes the known banks the person is missing.
pub struct BankBook<R> {
    banks: R,
    clock: Arc<dyn Clock>,
}

impl<R> fmt::Debug for BankBook<R> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("BankBook").finish_non_exhaustive()
    }
}

impl<R: Banks> BankBook<R> {
    /// The use cases over `banks`.
    #[must_use]
    pub fn new(banks: R, clock: Arc<dyn Clock>) -> Self {
        Self { banks, clock }
    }

    pub(super) const fn banks(&self) -> &R {
        &self.banks
    }

    pub(super) fn now(&self) -> Instant {
        self.clock.now()
    }

    /// The person's bank.
    ///
    /// # Errors
    ///
    /// [`BankRefusal::Unknown`] when they have none with this id.
    pub async fn get(&self, request: Request) -> Result<BankProfile, BankRefusal> {
        let key = request.key();
        let found = match self.banks.by_id(key.bank_id()).await? {
            Some(found) => Some(found),
            None => self.seeded(request).await?,
        };
        owned_by(found, key.owner()).ok_or(BankRefusal::Unknown)
    }

    /// The bank asked for, if it is a known one the person had not got yet.
    async fn seeded(&self, request: Request) -> Result<Option<BankProfile>, BankRefusal> {
        self.ensure_known(request.asking()).await?;
        Ok(self.banks.by_id(request.key().bank_id()).await?)
    }

    /// One page of the person's banks, A to Z.
    ///
    /// # Errors
    ///
    /// When the store fails.
    pub async fn list(&self, asking: Asking, query: PageQuery) -> Result<Page, BankRefusal> {
        self.ensure_known(asking).await?;
        let size = query.size();
        let found = self.banks.list(asking.owner(), query).await?;
        Ok(Page::from_found(size, found))
    }

    /// A new bank of the person's own.
    ///
    /// # Errors
    ///
    /// When the id or the name is taken.
    pub async fn create(
        &self,
        request: Request,
        label: BankLabel,
    ) -> Result<BankProfile, BankRefusal> {
        self.ensure_known(request.asking()).await?;
        let taken = self.banks.by_id(request.key().bank_id()).await?;
        taken.is_none().then_some(()).ok_or(WriteError::IdTaken)?;
        self.ensure_free(request, label.name()).await?;
        let details = BankDetails::new(label, None);
        let event = BankEvent::Created(details.clone());
        self.banks.write(self.change(request, event)).await?;
        let bank = Bank::new(details);
        Ok(BankProfile::new(request.key(), bank, StreamVersion::FIRST))
    }

    /// Another name. The same name again changes nothing and records nothing.
    ///
    /// # Errors
    ///
    /// When there is no such bank, it changed meanwhile or the name is taken.
    pub async fn rename(&self, edit: Edit, name: BankName) -> Result<BankProfile, BankRefusal> {
        let current = self.current(edit).await?;
        let changed = (*current.profile.name() != name).then_some(name);
        match changed {
            Some(name) => self.renamed(current, name).await,
            None => Ok(current.profile),
        }
    }

    async fn renamed(&self, current: Current, name: BankName) -> Result<BankProfile, BankRefusal> {
        self.ensure_free(current.request, &name).await?;
        self.record(current, BankEvent::Renamed(name)).await
    }

    /// Another icon, or none. The same one again changes nothing and records nothing.
    ///
    /// # Errors
    ///
    /// When there is no such bank or it changed meanwhile.
    pub async fn change_icon(
        &self,
        edit: Edit,
        icon: Option<Icon>,
    ) -> Result<BankProfile, BankRefusal> {
        let current = self.current(edit).await?;
        let changed = (current.profile.icon() != icon).then_some(icon);
        match changed {
            Some(icon) => self.record(current, BankEvent::IconChanged(icon)).await,
            None => Ok(current.profile),
        }
    }

    /// Stops offering the bank.
    ///
    /// # Errors
    ///
    /// When there is no such bank, it changed meanwhile or is archived already.
    pub async fn archive(&self, edit: Edit) -> Result<BankProfile, BankRefusal> {
        let current = self.current(edit).await?;
        let event = current.profile.state().archive()?;
        self.record(current, event).await
    }

    /// Offers the bank again.
    ///
    /// # Errors
    ///
    /// When there is no such bank, it changed meanwhile or is not archived.
    pub async fn unarchive(&self, edit: Edit) -> Result<BankProfile, BankRefusal> {
        let current = self.current(edit).await?;
        let event = current.profile.state().unarchive()?;
        self.record(current, event).await
    }

    /// The bank, if it is still at the version the person saw.
    async fn current(&self, edit: Edit) -> Result<Current, BankRefusal> {
        let profile = self.get(edit.request()).await?;
        let unchanged = profile.version() == edit.seen();
        unchanged.then_some(()).ok_or(WriteError::Stale)?;
        Ok(Current {
            profile,
            request: edit.request(),
        })
    }

    async fn ensure_free(&self, request: Request, name: &BankName) -> Result<(), BankRefusal> {
        let key = request.key();
        let holder = self.banks.named(key.owner(), &name.key()).await?;
        let other = holder.filter(|bank| bank.key() != key);
        other.is_none().then_some(()).ok_or(WriteError::NameTaken)?;
        Ok(())
    }

    fn change(&self, request: Request, event: BankEvent) -> BankChange {
        let asking = request.asking();
        let context = EventContext::new(asking.owner(), self.now(), asking.correlation());
        BankChange::new(request.key(), event, context)
    }

    /// Stores the event and answers the bank after it.
    async fn record(&self, current: Current, event: BankEvent) -> Result<BankProfile, BankRefusal> {
        let Current { profile, request } = current;
        let bank = profile.bank().clone().after(&event)?;
        let change = self.change(request, event);
        let expected = ExpectedVersion::Exact(profile.version());
        self.banks.write(change.expecting(expected)).await?;
        let version = profile.version().advanced_by(1);
        let version = version.ok_or_else(|| PortError::Failed("the stream is full".into()))?;
        Ok(BankProfile::new(profile.key(), bank, version))
    }
}
