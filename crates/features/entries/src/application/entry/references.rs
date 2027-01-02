//! What an entry points at. A new reference must exist and be active; one the entry already has
//! may stay after it was archived.

use std::fmt;

use muninn_core::event_store::{Guard, StreamRef};
use muninn_core::ids::UserId;

use super::{AccountStanding, AccountStandings, CardStandings, Reference, ReferenceRefusal};
use crate::application::{EntryRefusal, ItemRepository};
use crate::domain::{
    CounterpartyId, EntryDetails, EntryKind, Item, ItemKind, ItemState, PaidFrom, TagId, TagKind,
};

/// Where the references of entries are looked up.
pub struct References<P, T, A> {
    counterparties: P,
    tags: T,
    accounts: A,
}

impl<P, T, A> fmt::Debug for References<P, T, A> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("References")
    }
}

/// What a change asks for, and what the entry had before it.
pub(super) struct Proposed<'entry, K: EntryKind> {
    owner: UserId,
    details: &'entry EntryDetails<K>,
    kept: Option<&'entry EntryDetails<K>>,
}

impl<'entry, K: EntryKind> Proposed<'entry, K> {
    /// A new entry of `owner` saying `details`.
    pub(super) const fn new(owner: UserId, details: &'entry EntryDetails<K>) -> Self {
        Self {
            owner,
            details,
            kept: None,
        }
    }

    /// The same for an entry that said `kept` before.
    pub(super) const fn keeping(mut self, kept: &'entry EntryDetails<K>) -> Self {
        self.kept = Some(kept);
        self
    }
}

impl<P, T, A> References<P, T, A>
where
    P: ItemRepository,
    T: ItemRepository<Kind = TagKind>,
    A: AccountStandings + CardStandings,
{
    /// Over the places or sources, the tags and the accounts and cards.
    #[must_use]
    pub const fn new(counterparties: P, tags: T, accounts: A) -> Self {
        Self {
            counterparties,
            tags,
            accounts,
        }
    }

    /// Where accounts and cards are looked up.
    pub(super) const fn payers(&self) -> &A {
        &self.accounts
    }

    /// Refuses what the entry cannot point at. Gives where each record it looked at was: the
    /// entry is written only while they are all still there.
    pub(super) async fn check<K>(
        &self,
        proposed: &Proposed<'_, K>,
    ) -> Result<Vec<Guard>, EntryRefusal>
    where
        K: EntryKind<Counterparty = P::Kind>,
    {
        let paid_from = self.paid_from(proposed).await?;
        let counterparty = self.counterparty(proposed).await?;
        let mut guards = self.tagged(proposed).await?;
        guards.extend(paid_from.into_iter().chain(counterparty));
        Ok(guards)
    }

    async fn paid_from<K: EntryKind>(
        &self,
        proposed: &Proposed<'_, K>,
    ) -> Result<Option<Guard>, EntryRefusal> {
        let (owner, source) = (proposed.owner, proposed.details.posting().paid_from());
        let standing = match source {
            PaidFrom::Account(account) => self.accounts.standing(owner, account).await?,
            PaidFrom::CreditCard(card) => self.accounts.card_standing(owner, card).await?,
        };
        let reference = match source {
            PaidFrom::Account(_) => Reference::Account,
            PaidFrom::CreditCard(_) => Reference::Card,
        };
        let standing = standing.ok_or(ReferenceRefusal::Unknown(reference))?;
        accepts(standing, proposed)?;
        Ok(standing.guard())
    }

    async fn counterparty<K>(
        &self,
        proposed: &Proposed<'_, K>,
    ) -> Result<Option<Guard>, EntryRefusal>
    where
        K: EntryKind<Counterparty = P::Kind>,
    {
        let asked: CounterpartyId<K> = proposed.details.description().counterparty();
        let kept = proposed
            .kept
            .map(|details| details.description().counterparty());
        let asked = (kept != Some(asked)).then(|| Asked::new(asked, Reference::Counterparty));
        usable(&self.counterparties, proposed.owner, asked).await
    }

    async fn tagged<K: EntryKind>(
        &self,
        proposed: &Proposed<'_, K>,
    ) -> Result<Vec<Guard>, EntryRefusal> {
        all_usable(&self.tags, proposed.owner, added(proposed).collect()).await
    }
}

/// Refuses unless `owner` may start using every one of `tags`.
async fn all_usable<T: ItemRepository<Kind = TagKind>>(
    items: &T,
    owner: UserId,
    tags: Vec<TagId>,
) -> Result<Vec<Guard>, EntryRefusal> {
    let mut guards = Vec::new();
    for tag in tags {
        guards.extend(usable(items, owner, Some(Asked::new(tag, Reference::Tag))).await?);
    }
    Ok(guards)
}

/// Refuses an account or card the entry starts to use after it was archived, and one in
/// another currency.
fn accepts<K: EntryKind>(
    standing: AccountStanding,
    proposed: &Proposed<'_, K>,
) -> Result<(), ReferenceRefusal> {
    let posting = proposed.details.posting();
    let kept = proposed.kept.map(|details| details.posting().paid_from());
    let closed = standing.is_archived() && kept != Some(posting.paid_from());
    let reference = if posting.paid_from().card().is_some() {
        Reference::Card
    } else {
        Reference::Account
    };
    let open = (!closed).then_some(standing);
    let open = open.ok_or(ReferenceRefusal::Archived(reference))?;
    let same = open.currency() == posting.amount().money().currency();
    same.then_some(()).ok_or(ReferenceRefusal::Currency)
}

/// The tags the entry did not have before.
fn added<'entry, K: EntryKind>(
    proposed: &Proposed<'entry, K>,
) -> impl Iterator<Item = TagId> + use<'entry, K> {
    let kept = proposed.kept.map(|details| details.description().tags());
    let tags = proposed.details.description().tags().iter();
    tags.filter(move |tag| !kept.is_some_and(|had| had.contains(*tag)))
}

/// One named item an entry starts to point at.
struct Asked<I> {
    item_id: I,
    reference: Reference,
}

impl<I> Asked<I> {
    const fn new(item_id: I, reference: Reference) -> Self {
        Self { item_id, reference }
    }
}

/// Refuses unless `owner` has the item and it is active, and gives where the item was. Nothing
/// asked is nothing to refuse.
async fn usable<R: ItemRepository>(
    items: &R,
    owner: UserId,
    asked: Option<Asked<<R::Kind as ItemKind>::ItemId>>,
) -> Result<Option<Guard>, EntryRefusal> {
    let Some(asked) = asked else {
        return Ok(None);
    };
    let found = items.by_id(asked.item_id).await?;
    let own = muninn_core::ownership::owned_by(found, owner);
    let item = own.ok_or(ReferenceRefusal::Unknown(asked.reference))?;
    let active = item.state() == ItemState::Active;
    let active = active.then_some(());
    active.ok_or(ReferenceRefusal::Archived(asked.reference))?;
    let stream = StreamRef::<Item<R::Kind>>::new(owner, asked.item_id);
    Ok(Some(Guard::held_at(stream, item.version())))
}
