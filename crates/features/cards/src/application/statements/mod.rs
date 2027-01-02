//! List, get, pay, void a payment and change a due date.

mod actions;

use std::fmt;
use std::sync::Arc;

use muninn_core::calendar::CalendarDate;

use super::sheet::Sheet;
use super::{
    CardBook, CardRefusal, Cards, Edit, PageSize, PayingAccounts, Spending, SpendingQuery,
    StatementSummary, StatementView, Today,
};
use crate::domain::{CardKey, PayingAccountId};

/// Which statements a list asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StatementQuery {
    after: Option<CalendarDate>,
    size: PageSize,
}

impl StatementQuery {
    /// The first page of `size`.
    #[must_use]
    pub const fn new(size: PageSize) -> Self {
        Self { after: None, size }
    }

    /// The page of the statements closing before `cursor`.
    #[must_use]
    pub const fn after(mut self, cursor: Option<CalendarDate>) -> Self {
        self.after = cursor;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Summaries(Vec<StatementSummary>);

/// One page of statements, the latest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatementPage {
    items: Summaries,
    next: Option<CalendarDate>,
}

impl StatementPage {
    /// The statements.
    #[must_use]
    pub fn items(&self) -> &[StatementSummary] {
        &self.items.0
    }

    /// The cursor of the next page, when there is one.
    #[must_use]
    pub const fn next(&self) -> Option<CalendarDate> {
        self.next
    }
}

/// One statement and the account to suggest for paying it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatementDetail {
    view: StatementView,
    suggested: Option<PayingAccountId>,
}

impl StatementDetail {
    /// The statement.
    #[must_use]
    pub const fn view(&self) -> &StatementView {
        &self.view
    }

    /// The account that paid this card most, never an archived one.
    #[must_use]
    pub const fn suggested(&self) -> Option<PayingAccountId> {
        self.suggested
    }
}

/// An action on one statement: the card, the version seen and the statement's closing date.
#[derive(Debug, Clone, Copy)]
pub struct StatementTarget {
    edit: Edit,
    closing: CalendarDate,
}

impl StatementTarget {
    /// The statement closing on `closing`, as `edit` saw it.
    #[must_use]
    pub const fn new(edit: Edit, closing: CalendarDate) -> Self {
        Self { edit, closing }
    }
}

/// The most used account that can still pay.
async fn suggested<A: PayingAccounts>(
    accounts: &A,
    sheet: &Sheet,
) -> Result<Option<PayingAccountId>, CardRefusal> {
    let owner = sheet.card().key().owner();
    let mut ranked = Vec::new();
    for account in sheet.stream().ledger().accounts_by_use() {
        let found = accounts.standing(owner, account).await?;
        let open = found.is_some_and(|standing| !standing.is_archived());
        ranked.extend(open.then_some(account));
    }
    Ok(ranked.first().copied())
}

/// The statement use cases.
pub struct StatementBook<R, S, A> {
    cards: Arc<CardBook<R, S>>,
    accounts: A,
}

impl<R, S, A> fmt::Debug for StatementBook<R, S, A> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("StatementBook")
            .finish_non_exhaustive()
    }
}

impl<R: Cards, S: Spending + Today, A: PayingAccounts> StatementBook<R, S, A> {
    /// The statements of the cards of `cards`, paid from `accounts`.
    #[must_use]
    pub const fn new(cards: Arc<CardBook<R, S>>, accounts: A) -> Self {
        Self { cards, accounts }
    }

    async fn sheet(&self, key: CardKey) -> Result<Sheet, CardRefusal> {
        let card = self.cards.get(key).await?;
        let currency = card.card().details().limit().money().currency();
        let query = SpendingQuery::new(key, currency);
        let history = self.cards.cards().cycles(key.card_id()).await?;
        let stream = self.cards.cards().ledger(key).await?;
        let purchases = self.cards.neighbours().purchases(query).await?;
        Sheet::new(card, history, stream).with_purchases(purchases)
    }

    /// One page of the card's statements.
    ///
    /// # Errors
    ///
    /// [`CardRefusal::Unknown`] when the person has no such card.
    pub async fn list(
        &self,
        key: CardKey,
        query: StatementQuery,
    ) -> Result<StatementPage, CardRefusal> {
        let sheet = self.sheet(key).await?;
        let today = self.cards.today(key.owner()).await?;
        let size = usize::try_from(query.size.get()).unwrap_or(usize::MAX);
        let dated = sheet.as_of(today)?;
        let mut closings = dated.closings();
        closings.retain(|closing| query.after.is_none_or(|after| *closing < after));
        let more = closings.len() > size;
        closings.truncate(size);
        let next = closings.last().copied().filter(|_| more);
        let items = closings.iter().map(|closing| dated.summary(*closing));
        Ok(StatementPage {
            items: Summaries(items.collect::<Result<_, _>>()?),
            next,
        })
    }

    /// The statement of the card closing on `closing`.
    ///
    /// # Errors
    ///
    /// [`CardRefusal::Unknown`] when the person has no such card or statement.
    pub async fn get(
        &self,
        key: CardKey,
        closing: CalendarDate,
    ) -> Result<StatementDetail, CardRefusal> {
        let sheet = self.sheet(key).await?;
        let today = self.cards.today(key.owner()).await?;
        let view = sheet.as_of(today)?.statement(closing)?;
        Ok(StatementDetail {
            view,
            suggested: suggested(&self.accounts, &sheet).await?,
        })
    }
}
