//! The closed card statements: what they refuse and which one an entry is on.

use muninn_core::calendar::CalendarDate;
use muninn_core::ids::UserId;
use muninn_core::money::InstallmentCount;

use super::EntryBook;
use crate::application::ItemRepository;
use crate::application::entry::{
    AccountStandings, CardPurchase, CardStandings, CardStatement, EntryRefusal, EntryRepository,
};
use crate::domain::{Entry, EntryDetails, EntryEvent, EntryKind, TagKind};

/// What an amendment turns an entry into.
pub(super) struct Restated<'entry, K: EntryKind> {
    owner: UserId,
    before: &'entry EntryDetails<K>,
    after: &'entry EntryDetails<K>,
}

impl<'entry, K: EntryKind> Restated<'entry, K> {
    pub(super) const fn new(
        owner: UserId,
        before: &'entry EntryDetails<K>,
        after: &'entry EntryDetails<K>,
    ) -> Self {
        Self {
            owner,
            before,
            after,
        }
    }
}

/// The statement of a card entry, `None` for one on an account.
async fn statement_of<C: CardStandings, K: EntryKind>(
    cards: &C,
    owner: UserId,
    details: &EntryDetails<K>,
) -> Result<Option<CardStatement>, EntryRefusal> {
    let posting = details.posting();
    let Some(card) = posting.paid_from().card() else {
        return Ok(None);
    };
    let purchase = CardPurchase::new(owner, card, posting.date());
    Ok(cards.statement(purchase).await?)
}

/// The closing date of the statement of a card entry, `None` for one on an account.
pub(in crate::application) async fn closing_date<C: CardStandings, K: EntryKind>(
    cards: &C,
    owner: UserId,
    details: &EntryDetails<K>,
) -> Result<Option<CalendarDate>, EntryRefusal> {
    let found = statement_of(cards, owner, details).await?;
    Ok(found.map(CardStatement::closing))
}

async fn open<C: CardStandings, K: EntryKind>(
    cards: &C,
    owner: UserId,
    details: &EntryDetails<K>,
) -> Result<(), EntryRefusal> {
    let found = statement_of(cards, owner, details).await?;
    let closed = found.is_some_and(CardStatement::is_closed);
    (!closed).then_some(()).ok_or(EntryRefusal::StatementClosed)
}

/// How many of the first installments of a card entry are on closed statements, 0 for one on an
/// account.
async fn closed_installments<C: CardStandings, K: EntryKind>(
    cards: &C,
    owner: UserId,
    details: &EntryDetails<K>,
) -> Result<u16, EntryRefusal> {
    let posting = details.posting();
    let Some(card) = posting.paid_from().card() else {
        return Ok(0);
    };
    let (mut date, mut closed) = (posting.date(), 0_u16);
    while closed < posting.plan().billed_count().get() {
        let purchase = CardPurchase::new(owner, card, date);
        let found = cards.statement(purchase).await?;
        let Some(found) = found.filter(|found| found.is_closed()) else {
            break;
        };
        (date, closed) = (found.closing(), closed.saturating_add(1));
    }
    Ok(closed)
}

async fn kept<C: CardStandings, K: EntryKind>(
    cards: &C,
    change: Restated<'_, K>,
) -> Result<(), EntryRefusal> {
    let moved = change.before.posting() != change.after.posting();
    let before = moved.then_some(change.before);
    let after = moved.then_some(change.after);
    for details in before.into_iter().chain(after) {
        open(cards, change.owner, details).await?;
    }
    Ok(())
}

impl<R, P, T, A> EntryBook<R, P, T, A>
where
    R: EntryRepository,
    R::Kind: EntryKind<Counterparty = P::Kind>,
    P: ItemRepository,
    T: ItemRepository<Kind = TagKind>,
    A: AccountStandings + CardStandings,
{
    /// The closing date of the statement a card entry of `owner` is on, `None` otherwise.
    ///
    /// # Errors
    ///
    /// When the cards cannot be read.
    pub async fn statement_closing(
        &self,
        owner: UserId,
        details: &EntryDetails<R::Kind>,
    ) -> Result<Option<CalendarDate>, EntryRefusal> {
        closing_date(self.references.payers(), owner, details).await
    }

    /// Refuses to change the amount, date or card of a purchase on a closed statement, and to
    /// move one into it. Anything else may change.
    pub(super) async fn keeps_closed_statements(
        &self,
        change: Restated<'_, R::Kind>,
    ) -> Result<(), EntryRefusal> {
        kept(self.references.payers(), change).await
    }

    /// What voiding does: the whole entry while nothing of it is on a closed statement,
    /// otherwise only the installments after those that are.
    pub(super) async fn voiding(
        &self,
        owner: UserId,
        entry: &Entry<R::Kind>,
    ) -> Result<EntryEvent<R::Kind>, EntryRefusal> {
        let void = entry.void()?;
        let details = entry.details();
        let closed = closed_installments(self.references.payers(), owner, details).await?;
        let Some(closed) = InstallmentCount::new(closed) else {
            return Ok(void);
        };
        let left = details.cancelled_after(closed).map(EntryEvent::Amended);
        left.ok_or(EntryRefusal::StatementClosed)
    }
}
