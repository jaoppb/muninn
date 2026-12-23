//! Where a card stands: what it can still spend and which statement a purchase is on.

use muninn_core::calendar::CalendarDate;
use muninn_core::money::Money;

use super::{CardBook, CardRefusal, Cards, PortError, Spending, SpendingQuery};
use crate::domain::{CardKey, CardProfile, Statement};

impl<R: Cards, S: Spending> CardBook<R, S> {
    /// The limit less every purchase on the card. Below zero when they exceed it.
    ///
    /// # Errors
    ///
    /// When the purchases cannot be summed.
    pub async fn available(&self, profile: &CardProfile) -> Result<Money, CardRefusal> {
        let limit = profile.card().details().limit().money();
        let query = SpendingQuery::new(profile.key(), limit.currency());
        let spent = self.spending.spent(query).await?;
        let left = limit.checked_sub(spent);
        Ok(left.map_err(|error| PortError::Failed(error.into()))?)
    }

    /// The statement a purchase on `date` of the person's card is on, as of today (UTC).
    ///
    /// # Errors
    ///
    /// [`CardRefusal::Unknown`] when they have no card with this id.
    pub async fn statement(
        &self,
        key: CardKey,
        date: CalendarDate,
    ) -> Result<Statement, CardRefusal> {
        self.get(key).await?;
        let history = self.cards.cycles(key.card_id()).await?;
        let closing = history.closing_after(date);
        let closing = closing.ok_or_else(|| PortError::Failed("no statement".into()))?;
        let today = self.clock.now().utc_date();
        Ok(Statement::as_of(closing, today))
    }
}
