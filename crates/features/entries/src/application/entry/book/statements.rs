//! The closed card statements: what they refuse and which one an entry is on.

use muninn_core::calendar::CalendarDate;
use muninn_core::ids::UserId;
use muninn_core::money::InstallmentCount;

use super::EntryBook;
use crate::application::entry::{
    AccountStandings, CardPurchase, CardStandings, CardStatement, EntryRefusal, EntryRepository,
    Ties,
};
use crate::application::{ItemRepository, RefundStream};
use crate::domain::{
    Entry, EntryDetails, EntryEvent, EntryKey, EntryKind, EntryProfile, RefundBalance, TagKind,
};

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
pub(in crate::application) async fn statement_of<C: CardStandings, K: EntryKind>(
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

async fn open<C: CardStandings, K: EntryKind>(
    cards: &C,
    owner: UserId,
    details: &EntryDetails<K>,
) -> Result<(), EntryRefusal> {
    let found = statement_of(cards, owner, details).await?;
    let closed = found.is_some_and(CardStatement::is_closed);
    (!closed).then_some(()).ok_or(EntryRefusal::StatementClosed)
}

/// The closing date of the statement of `purchase`, `None` unless it has closed.
async fn closing_if_closed<C: CardStandings>(
    cards: &C,
    purchase: CardPurchase,
) -> Result<Option<CalendarDate>, EntryRefusal> {
    let found = cards.statement(purchase).await?;
    let closed = found.filter(|found| found.is_closed());
    Ok(closed.map(CardStatement::closing))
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
    let billed = posting.plan().billed_count().get();
    let (mut date, mut closed) = (Some(posting.date()), 0_u16);
    while let Some(day) = date.filter(|_| closed < billed) {
        let purchase = CardPurchase::new(owner, card, day);
        date = closing_if_closed(cards, purchase).await?;
        closed = closed.saturating_add(u16::from(date.is_some()));
    }
    Ok(closed)
}

/// The event that keeps only the first `closed` installments, refused when that is all of them.
fn left_after<K: EntryKind>(
    details: &EntryDetails<K>,
    closed: InstallmentCount,
) -> Result<EntryEvent<K>, EntryRefusal> {
    let left = details.cancelled_after(closed).map(EntryEvent::Amended);
    left.ok_or(EntryRefusal::StatementClosed)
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

impl<R, P, T, A, V> EntryBook<R, P, T, A, V>
where
    R: EntryRepository,
    R::Kind: EntryKind<Counterparty = P::Kind>,
    P: ItemRepository,
    T: ItemRepository<Kind = TagKind>,
    A: AccountStandings + CardStandings,
    V: Ties,
{
    /// The statement a card entry of `owner` is on, `None` otherwise.
    ///
    /// # Errors
    ///
    /// When the cards cannot be read.
    pub async fn statement(
        &self,
        owner: UserId,
        details: &EntryDetails<R::Kind>,
    ) -> Result<Option<CardStatement>, EntryRefusal> {
        statement_of(self.references.payers(), owner, details).await
    }

    /// What was refunded of a card purchase and what is left, `None` for any other entry.
    ///
    /// # Errors
    ///
    /// When the refunds cannot be read.
    pub async fn refund_balance(
        &self,
        found: &EntryProfile<R::Kind>,
    ) -> Result<Option<RefundBalance>, EntryRefusal> {
        let card = found.entry().details().posting().paid_from().card();
        let stream = match card {
            Some(_) => self.entries.refunds(found.key()).await?,
            None => RefundStream::default(),
        };
        Ok(RefundBalance::for_entry(found.entry(), stream.refunds()))
    }

    /// Refuses to change the amount, date or card of a purchase on a closed statement, and to
    /// move one into it. Anything else may change.
    pub(super) async fn keeps_closed_statements(
        &self,
        change: Restated<'_, R::Kind>,
    ) -> Result<(), EntryRefusal> {
        kept(self.references.payers(), change).await
    }

    /// Refuses a change that leaves a refund of the purchase without what it refunds.
    pub(super) async fn keeps_refunds(
        &self,
        key: EntryKey,
        change: &Restated<'_, R::Kind>,
    ) -> Result<(), EntryRefusal> {
        let stream = self.entries.refunds(key).await?;
        let (before, after) = (change.before.posting(), change.after.posting());
        let allowed = stream.refunds().allows(before, after);
        allowed.then_some(()).ok_or(EntryRefusal::Refunded)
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
        let cut = InstallmentCount::new(closed).map(|closed| left_after(details, closed));
        cut.unwrap_or(Ok(void))
    }
}
