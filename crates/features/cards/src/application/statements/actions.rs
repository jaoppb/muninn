//! The changes to a statement. Each names the version of the card's ledger it saw, so that two
//! of them cannot both act on the same rest.

use muninn_core::calendar::CalendarDate;
use muninn_core::event_store::{EventContext, Guard};
use muninn_core::money::Money;

use super::{StatementBook, StatementDetail, StatementTarget};
use crate::application::Today;
use crate::application::sheet::Sheet;
use crate::application::{
    AccountProblem, CardRefusal, Cards, LedgerChange, PayingAccounts, PortError, Spending,
    WriteError,
};
use crate::domain::{DueDate, LedgerError, LedgerEvent, Owed, PaymentId, Period, Proposal};

fn unchanged(sheet: &Sheet, target: StatementTarget) -> Result<(), CardRefusal> {
    let same = sheet.stream().shown() == target.edit.seen();
    Ok(same.then_some(()).ok_or(WriteError::Stale)?)
}

fn in_card_currency(sheet: &Sheet, proposal: &Proposal) -> Result<(), CardRefusal> {
    let foreign = |money: Money| money.currency() != sheet.currency();
    let asked = proposal.asked();
    if foreign(asked.amount()) {
        return Err(CardRefusal::Currency("amount"));
    }
    if asked.carry().is_some_and(foreign) {
        return Err(CardRefusal::Currency("carry"));
    }
    Ok(())
}

fn owed(sheet: &Sheet, closing: CalendarDate, today: CalendarDate) -> Result<Owed, CardRefusal> {
    let view = sheet.as_of(today)?.statement(closing)?;
    let outstanding = view.summary().balance().outstanding();
    let opened = sheet.history().opening_of(closing);
    let current = sheet.history().closing_after(today);
    let days = opened.zip(current);
    let (opened, current) = days.ok_or_else(|| PortError::Failed("no statement".into()))?;
    Ok(Owed::new(outstanding, Period::new(opened, today, current)))
}

impl<R: Cards, S: Spending + Today, A: PayingAccounts> StatementBook<R, S, A> {
    /// The account can pay a card in the sheet's currency. Answers the account's stream as it
    /// was read, when the accounts say.
    async fn payable(
        &self,
        sheet: &Sheet,
        proposal: &Proposal,
    ) -> Result<Option<Guard>, CardRefusal> {
        let owner = sheet.card().key().owner();
        let account = proposal.funding().account();
        let found = self.accounts.standing(owner, account).await?;
        let found = found.ok_or(AccountProblem::Unknown)?;
        let open = !found.is_archived();
        open.then_some(()).ok_or(AccountProblem::Archived)?;
        let same = found.currency() == sheet.currency();
        same.then_some(()).ok_or(AccountProblem::Currency)?;
        in_card_currency(sheet, proposal)?;
        Ok(found.guard())
    }

    /// Why the payment is refused now, a conflict when it no longer is.
    async fn unpayable(
        &self,
        target: StatementTarget,
        proposal: &Proposal,
    ) -> Result<StatementDetail, CardRefusal> {
        let sheet = self.sheet(target.edit.request().key()).await?;
        self.payable(&sheet, proposal).await?;
        Err(WriteError::Moved.into())
    }

    /// What the statement owes today.
    async fn owing(&self, sheet: &Sheet, target: StatementTarget) -> Result<Owed, CardRefusal> {
        let owner = target.edit.request().key().owner();
        owed(sheet, target.closing, self.cards.today(owner).await?)
    }

    fn change(&self, target: StatementTarget, event: LedgerEvent) -> LedgerChange {
        let request = target.edit.request();
        let now = self.cards.clock().now();
        let context = EventContext::new(request.key().owner(), now, request.correlation());
        LedgerChange::new(request.key(), event, context)
    }

    async fn stored(
        &self,
        change: LedgerChange,
        closing: CalendarDate,
    ) -> Result<StatementDetail, CardRefusal> {
        let key = change.key();
        self.cards.cards().record(change, None).await?;
        self.get(key, closing).await
    }

    /// Pays the closed or the open statement, in full or in part.
    ///
    /// # Errors
    ///
    /// When there is no such statement, the id is used, the ledger moved, the account cannot
    /// pay or the amounts break a rule.
    pub async fn pay(
        &self,
        target: StatementTarget,
        proposal: Proposal,
    ) -> Result<StatementDetail, CardRefusal> {
        let written = self.paid(target, &proposal).await;
        match written {
            Err(CardRefusal::Write(WriteError::Moved)) => self.unpayable(target, &proposal).await,
            other => other,
        }
    }

    /// Records the payment with the paying account held where it was read, so that an account
    /// archived meanwhile stops it.
    async fn paid(
        &self,
        target: StatementTarget,
        proposal: &Proposal,
    ) -> Result<StatementDetail, CardRefusal> {
        let sheet = self.sheet(target.edit.request().key()).await?;
        let owed = self.owing(&sheet, target).await?;
        let new = !sheet.stream().ledger().holds(proposal.payment_id());
        new.then_some(()).ok_or(LedgerError::DuplicatePayment)?;
        unchanged(&sheet, target)?;
        let relied = self.payable(&sheet, proposal).await?;
        let change = self.change(target, sheet.stream().ledger().pay(proposal, owed)?);
        let change = change.expecting(sheet.stream().expected());
        self.cards.cards().record(change, relied).await?;
        self.get(change.key(), target.closing).await
    }

    /// Undoes a payment of the statement, for good.
    ///
    /// # Errors
    ///
    /// When there is no such payment, it is voided, the ledger moved or the next statement,
    /// which holds its carried line, has a payment.
    pub async fn void_payment(
        &self,
        target: StatementTarget,
        payment_id: PaymentId,
    ) -> Result<StatementDetail, CardRefusal> {
        let sheet = self.sheet(target.edit.request().key()).await?;
        let ledger = sheet.stream().ledger();
        let payment = ledger.counting(payment_id)?;
        let here = payment.closing() == target.closing;
        here.then_some(()).ok_or(LedgerError::UnknownPayment)?;
        unchanged(&sheet, target)?;
        let next = sheet.history().closing_after(target.closing);
        let change = self.change(target, ledger.void(payment_id, next)?);
        let change = change.expecting(sheet.stream().expected());
        self.stored(change, target.closing).await
    }

    /// Sets when this statement, and no other, is due.
    ///
    /// # Errors
    ///
    /// When there is no such statement, the ledger moved or the date is before the closing.
    pub async fn change_due(
        &self,
        target: StatementTarget,
        due: CalendarDate,
    ) -> Result<StatementDetail, CardRefusal> {
        let sheet = self.sheet(target.edit.request().key()).await?;
        let today = self
            .cards
            .today(target.edit.request().key().owner())
            .await?;
        sheet.as_of(today)?.statement(target.closing)?;
        unchanged(&sheet, target)?;
        let wanted = DueDate::new(target.closing, due);
        let event = sheet.stream().ledger().change_due(wanted)?;
        let change = event.map(|event| self.change(target, event));
        let change = change.map(|change| change.expecting(sheet.stream().expected()));
        self.stored_if(change, target).await
    }

    async fn stored_if(
        &self,
        change: Option<LedgerChange>,
        target: StatementTarget,
    ) -> Result<StatementDetail, CardRefusal> {
        match change {
            Some(change) => self.stored(change, target.closing).await,
            None => self.get(target.edit.request().key(), target.closing).await,
        }
    }
}
