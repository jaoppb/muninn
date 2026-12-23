//! What a transfer points at. A new reference must exist and be active; one the transfer already
//! has may stay after it was archived. Both accounts hold the currency of the value.

use std::fmt;

use muninn_core::ids::UserId;
use muninn_core::money::Currency;
use muninn_core::ownership::owned_by;

use super::{Side, TagStanding, TagStandings, TransferReferenceRefusal, TransferRefusal};
use crate::application::Accounts;
use crate::domain::{AccountKey, AccountState, BankAccount, BankAccountId, TagId, TransferDetails};

/// Where the references of transfers are looked up.
pub(super) struct References<A, T> {
    accounts: A,
    tags: T,
}

impl<A, T> fmt::Debug for References<A, T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("References")
    }
}

/// What a change asks for, and what the transfer had before it.
pub(super) struct Proposed<'transfer> {
    owner: UserId,
    details: &'transfer TransferDetails,
    kept: Option<&'transfer TransferDetails>,
}

impl<'transfer> Proposed<'transfer> {
    pub(super) const fn new(owner: UserId, details: &'transfer TransferDetails) -> Self {
        Self {
            owner,
            details,
            kept: None,
        }
    }

    pub(super) const fn keeping(mut self, kept: &'transfer TransferDetails) -> Self {
        self.kept = Some(kept);
        self
    }

    /// Whether the transfer was already on `account`, at either end.
    fn had(&self, account: BankAccountId) -> bool {
        let route = self.kept.map(|details| details.movement().route());
        route.is_some_and(|route| route.touches(account))
    }
}

/// One account a change names.
#[derive(Debug, Clone, Copy)]
struct Named {
    account: BankAccountId,
    side: Side,
}

/// The currency `found` holds, refusing an account the change starts to use after it was
/// archived.
fn usable(
    found: &BankAccount,
    named: Named,
    proposed: &Proposed<'_>,
) -> Result<Currency, TransferReferenceRefusal> {
    let closed = found.state() == AccountState::Archived && !proposed.had(named.account);
    let currency = found.details().opening().balance().currency();
    (!closed)
        .then_some(currency)
        .ok_or(TransferReferenceRefusal::ArchivedAccount(named.side))
}

/// Refuses unless `owner` may start using every one of `tags`.
async fn all_usable<T: TagStandings>(
    standings: &T,
    owner: UserId,
    tags: Vec<TagId>,
) -> Result<(), TransferRefusal> {
    for tag in tags {
        usable_tag(standings.standing(owner, tag).await?)?;
    }
    Ok(())
}

fn usable_tag(found: Option<TagStanding>) -> Result<(), TransferReferenceRefusal> {
    let found = found.ok_or(TransferReferenceRefusal::UnknownTag)?;
    let active = (found == TagStanding::Active).then_some(());
    active.ok_or(TransferReferenceRefusal::ArchivedTag)
}

impl<A: Accounts, T: TagStandings> References<A, T> {
    pub(super) const fn new(accounts: A, tags: T) -> Self {
        Self { accounts, tags }
    }

    pub(super) const fn accounts(&self) -> &A {
        &self.accounts
    }

    /// Refuses what the transfer cannot point at.
    pub(super) async fn check(&self, proposed: Proposed<'_>) -> Result<(), TransferRefusal> {
        self.route(&proposed).await?;
        self.tagged(&proposed).await
    }

    async fn route(&self, proposed: &Proposed<'_>) -> Result<(), TransferRefusal> {
        let movement = proposed.details.movement();
        let (route, side) = (movement.route(), Side::Source);
        let account = route.source();
        let held = self.currency(Named { account, side }, proposed).await?;
        let (account, side) = (route.destination(), Side::Destination);
        let other = self.currency(Named { account, side }, proposed).await?;
        let same = (held == other).then_some(());
        same.ok_or(TransferReferenceRefusal::AccountCurrencies)?;
        let fits = (held == movement.amount().money().currency()).then_some(());
        Ok(fits.ok_or(TransferReferenceRefusal::ValueCurrency)?)
    }

    async fn currency(
        &self,
        named: Named,
        proposed: &Proposed<'_>,
    ) -> Result<Currency, TransferRefusal> {
        let found = self.accounts.by_id(named.account).await?;
        let key = AccountKey::new(proposed.owner, named.account);
        let own = owned_by(found, key.owner());
        let own = own.ok_or(TransferReferenceRefusal::UnknownAccount(named.side))?;
        Ok(usable(own.account(), named, proposed)?)
    }

    /// Refuses a tag the transfer did not have that the person lacks or has archived.
    async fn tagged(&self, proposed: &Proposed<'_>) -> Result<(), TransferRefusal> {
        let kept = proposed.kept.map(|details| details.annotation().tags());
        let tags = proposed.details.annotation().tags().iter();
        let added = tags.filter(|tag| !kept.is_some_and(|had| had.contains(*tag)));
        all_usable(&self.tags, proposed.owner, added.collect()).await
    }
}
