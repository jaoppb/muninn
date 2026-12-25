//! Register, amend, void, get and list.

use std::fmt;
use std::sync::Arc;

use muninn_core::calendar::Clock;
use muninn_core::event_store::{EventContext, ExpectedVersion, StreamVersion};
use muninn_core::ids::CorrelationId;
use muninn_core::ownership::owned_by;

use super::references::{Proposed, References};
use super::{
    TagStandings, TransferChange, TransferPage, TransferQuery, TransferRefusal, Transfers,
};
use crate::application::{Accounts, PortError, WriteError};
use crate::domain::{
    AccountKey, Transfer, TransferDetails, TransferEvent, TransferKey, TransferProfile,
};

/// The acting person, the transfer they name and the request that asks.
#[derive(Debug, Clone, Copy)]
pub struct TransferRequest {
    key: TransferKey,
    correlation: CorrelationId,
}

impl TransferRequest {
    /// The request `correlation` about `key`, whose owner is the acting user.
    #[must_use]
    pub const fn new(key: TransferKey, correlation: CorrelationId) -> Self {
        Self { key, correlation }
    }
}

/// A change to a transfer the person saw at a version.
#[derive(Debug, Clone, Copy)]
pub struct TransferEdit {
    request: TransferRequest,
    seen: StreamVersion,
}

impl TransferEdit {
    /// A change to what was seen at `seen`.
    #[must_use]
    pub const fn new(request: TransferRequest, seen: StreamVersion) -> Self {
        Self { request, seen }
    }
}

/// A transfer still at the version the person saw, and the request changing it.
struct Current {
    profile: TransferProfile,
    request: TransferRequest,
}

/// The transfer use cases.
pub struct TransferBook<R, A, T> {
    transfers: R,
    references: References<A, T>,
    clock: Arc<dyn Clock>,
}

impl<R, A, T> fmt::Debug for TransferBook<R, A, T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("TransferBook")
            .finish_non_exhaustive()
    }
}

/// Where the transfers of a book point: the accounts and the tags.
#[derive(Debug)]
pub struct Targets<A, T> {
    accounts: A,
    tags: T,
}

impl<A, T> Targets<A, T> {
    /// `accounts` and `tags`.
    #[must_use]
    pub const fn new(accounts: A, tags: T) -> Self {
        Self { accounts, tags }
    }
}

impl<R: Transfers, A: Accounts, T: TagStandings> TransferBook<R, A, T> {
    /// The use cases over `transfers`, which point at `targets`.
    #[must_use]
    pub fn new(transfers: R, targets: Targets<A, T>, clock: Arc<dyn Clock>) -> Self {
        Self {
            transfers,
            references: References::new(targets.accounts, targets.tags),
            clock,
        }
    }

    /// The person's transfer, voided or not.
    ///
    /// # Errors
    ///
    /// [`TransferRefusal::Unknown`] when they have none with this id.
    pub async fn get(&self, key: TransferKey) -> Result<TransferProfile, TransferRefusal> {
        let found = self.transfers.by_id(key.transfer_id()).await?;
        owned_by(found, key.owner()).ok_or(TransferRefusal::Unknown)
    }

    /// One page of the person's transfers.
    ///
    /// # Errors
    ///
    /// When the store fails.
    pub async fn list(&self, query: TransferQuery) -> Result<TransferPage, TransferRefusal> {
        let size = query.size();
        let found = self.transfers.list(query).await?;
        Ok(TransferPage::from_found(size, found))
    }

    /// One page of the transfers of one account, archived or not.
    ///
    /// # Errors
    ///
    /// [`TransferRefusal::Unknown`] when the person has no such account.
    pub async fn list_of_account(
        &self,
        key: AccountKey,
        query: TransferQuery,
    ) -> Result<TransferPage, TransferRefusal> {
        let found = self.references.accounts().by_id(key.account_id()).await?;
        owned_by(found, key.owner()).ok_or(TransferRefusal::Unknown)?;
        self.list(query.restricted_to(key.account_id())).await
    }

    /// A new transfer.
    ///
    /// # Errors
    ///
    /// When the id is taken or a reference cannot be used.
    pub async fn register(
        &self,
        request: TransferRequest,
        details: TransferDetails,
    ) -> Result<TransferProfile, TransferRefusal> {
        let taken = self.transfers.by_id(request.key.transfer_id()).await?;
        taken.is_none().then_some(()).ok_or(WriteError::IdTaken)?;
        let proposed = Proposed::new(request.key.owner(), &details);
        self.references.check(proposed).await?;
        let event = TransferEvent::Registered(details.clone());
        self.transfers.write(self.change(request, event)).await?;
        let transfer = Transfer::new(details);
        Ok(TransferProfile::new(
            request.key,
            transfer,
            StreamVersion::FIRST,
        ))
    }

    /// Replaces the values. The same values again change nothing and record nothing.
    ///
    /// # Errors
    ///
    /// When there is no such transfer, it changed meanwhile, it is voided or a new reference
    /// cannot be used.
    pub async fn amend(
        &self,
        edit: TransferEdit,
        details: TransferDetails,
    ) -> Result<TransferProfile, TransferRefusal> {
        let current = self.current(edit).await?;
        match current.profile.transfer().amend(details)? {
            Some(event) => self.amended(current, event).await,
            None => Ok(current.profile),
        }
    }

    /// Checks what the amendment newly points at, then records it.
    async fn amended(
        &self,
        current: Current,
        event: TransferEvent,
    ) -> Result<TransferProfile, TransferRefusal> {
        let transfer = current.profile.transfer();
        let after = transfer.clone().after(&event)?;
        let owner = current.request.key.owner();
        let proposed = Proposed::new(owner, after.details()).keeping(transfer.details());
        self.references.check(proposed).await?;
        self.record(current, event).await
    }

    /// Stops the transfer from counting, for good.
    ///
    /// # Errors
    ///
    /// When there is no such transfer, it changed meanwhile or is voided already.
    pub async fn void(&self, edit: TransferEdit) -> Result<TransferProfile, TransferRefusal> {
        let current = self.current(edit).await?;
        let event = current.profile.transfer().void()?;
        self.record(current, event).await
    }

    /// The transfer, if it is still at the version the person saw.
    async fn current(&self, edit: TransferEdit) -> Result<Current, TransferRefusal> {
        let profile = self.get(edit.request.key).await?;
        let unchanged = profile.version() == edit.seen;
        unchanged.then_some(()).ok_or(WriteError::Stale)?;
        Ok(Current {
            profile,
            request: edit.request,
        })
    }

    fn change(&self, request: TransferRequest, event: TransferEvent) -> TransferChange {
        let actor = request.key.owner();
        let context = EventContext::new(actor, self.clock.now(), request.correlation);
        TransferChange::new(request.key, event, context)
    }

    async fn record(
        &self,
        current: Current,
        event: TransferEvent,
    ) -> Result<TransferProfile, TransferRefusal> {
        let Current { profile, request } = current;
        let transfer = profile.transfer().clone().after(&event)?;
        let change = self.change(request, event);
        let voided = matches!(change.event(), TransferEvent::Voided);
        let since = voided.then(|| change.context().occurred_at());
        let expected = ExpectedVersion::Exact(profile.version());
        self.transfers.write(change.expecting(expected)).await?;
        let version = profile.version().advanced_by(1);
        let version = version.ok_or_else(|| PortError::Failed("the stream is full".into()))?;
        Ok(TransferProfile::new(profile.key(), transfer, version).since(since))
    }
}
