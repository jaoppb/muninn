//! The book, the accounts and the payments a statement behaviour works with.

use std::collections::HashMap;
use std::future::{Future, ready};
use std::sync::Arc;

use muninn_cards::application::{
    AccountPayments, CardBook, CardRefusal, Cards, Edit, PaidQuery, PayingAccounts, PayingStanding,
    PortError, StatementBook, StatementDetail, StatementTarget,
};
use muninn_cards::domain::{
    Asked, CardDetails, CardKey, CardLabels, CardName, CardProfile, CreditLimit, Cycle, DayOfMonth,
    Funding, Issuer, PayingAccountId, PaymentId, PaymentKey, Proposal,
};
use muninn_core::calendar::{CalendarDate, Instant};
use muninn_core::event_store::StreamVersion;
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::money::{Currency, InstallmentCount, Money};
use muninn_shared::ids::UuidV7Ids;

use super::support::{Outcome, Spent, Timed, edit, register, request, timed, user};

/// The accounts a test knows: every one is open in BRL unless it says otherwise.
#[derive(Debug, Clone, Default)]
pub(super) struct Accounts(Arc<HashMap<PayingAccountId, Option<PayingStanding>>>);

impl Accounts {
    /// These accounts stand as said, every other one is open in BRL.
    pub(super) fn knowing<const N: usize>(
        known: [(PayingAccountId, Option<PayingStanding>); N],
    ) -> Self {
        Self(Arc::new(known.into_iter().collect()))
    }
}

impl PayingAccounts for Accounts {
    fn standing(
        &self,
        _owner: UserId,
        account: PayingAccountId,
    ) -> impl Future<Output = Result<Option<PayingStanding>, PortError>> + Send {
        let found = self.0.get(&account).copied();
        let open = Some(PayingStanding::open(Currency::BRL));
        ready(Ok(found.unwrap_or(open)))
    }
}

/// A card closing on the 10th and due on the 17th, on 2026-03-15.
pub(super) struct Paying<R> {
    pub(super) book: StatementBook<R, Spent, Accounts>,
    pub(super) cards: Arc<CardBook<R, Spent>>,
    pub(super) card: CardProfile,
    spent: Spent,
    repository: R,
}

fn closing_on_the_tenth() -> Outcome<CardDetails> {
    let cycle = Cycle::new(DayOfMonth::new(10)?, DayOfMonth::new(17)?);
    let limit = CreditLimit::new(brl(500_000))?;
    let labels = CardLabels::new(CardName::parse("Roxinho")?, Issuer::parse("Inter")?);
    Ok(CardDetails::new(labels, limit, cycle))
}

pub(super) fn date(text: &str) -> Outcome<CalendarDate> {
    Ok(text.parse()?)
}

pub(super) fn account(number: u8) -> PayingAccountId {
    PayingAccountId::from(muninn_core::Uuid::from_u128(u128::from(number)))
}

pub(super) fn brl(minor_units: i64) -> Money {
    Money::new(minor_units, Currency::BRL)
}

pub(super) async fn paying<R: Cards + AccountPayments + Clone>(
    repository: R,
    accounts: Accounts,
) -> Outcome<Paying<R>> {
    let Timed { book, clock, spent } = timed(repository.clone());
    let card = register(&book, user(), "Roxinho").await?;
    let card = book.edit(edit(&card), closing_on_the_tenth()?).await?;
    // 2026-03-15 00:00 UTC.
    clock.set(Instant::from_unix_millis(1_773_532_800_000));
    let cards = Arc::new(book);
    Ok(Paying {
        book: StatementBook::new(Arc::clone(&cards), accounts),
        cards,
        card,
        spent,
        repository,
    })
}

/// Which account pays, how much now and how much it carries.
#[derive(Debug, Clone, Copy)]
pub(super) struct Pay {
    from: u8,
    amount: i64,
    carry: Option<i64>,
}

pub(super) const fn pay(from: u8, amount: i64, carry: Option<i64>) -> Pay {
    Pay {
        from,
        amount,
        carry,
    }
}

pub(super) const MARCH: &str = "2026-03-03";
pub(super) const APRIL: &str = "2026-04-03";

impl<R: Cards + AccountPayments + Clone> Paying<R> {
    pub(super) fn key(&self) -> CardKey {
        self.card.key()
    }

    pub(super) fn buy(&self, day: &str, minor_units: i64) -> Outcome<()> {
        self.spent.bought(date(day)?, minor_units);
        Ok(())
    }

    pub(super) fn buy_in(&self, day: &str, minor_units: i64, count: u16) -> Outcome<()> {
        let count = InstallmentCount::new(count).ok_or("count")?;
        self.spent.bought_in(date(day)?, minor_units, count);
        Ok(())
    }

    pub(super) async fn get(&self, closing: &str) -> Outcome<StatementDetail> {
        Ok(self.book.get(self.key(), date(closing)?).await?)
    }

    pub(super) fn target(&self, closing: &str, version: StreamVersion) -> Outcome<StatementTarget> {
        let edit = Edit::new(request(self.key().owner(), self.key().card_id()), version);
        Ok(StatementTarget::new(edit, date(closing)?))
    }

    pub(super) fn proposal(closing: &str, asked: Pay) -> Outcome<Proposal> {
        let funding = Funding::new(account(asked.from), date(closing)?);
        let money = Asked::new(brl(asked.amount), asked.carry.map(brl));
        let payment_id: PaymentId = UuidV7Ids.generate();
        let key = PaymentKey::new(payment_id, date(closing)?);
        Ok(Proposal::new(key, funding, money))
    }

    /// Pays the statement closing on `closing` as it is now.
    pub(super) async fn pay(
        &self,
        closing: &str,
        proposal: Proposal,
    ) -> Outcome<Result<StatementDetail, CardRefusal>> {
        let seen = self.get(closing).await?.view().version();
        Ok(self.book.pay(self.target(closing, seen)?, proposal).await)
    }

    pub(super) async fn paid(&self, closing: &str, asked: Pay) -> Outcome<StatementDetail> {
        let proposal = Self::proposal(closing, asked)?;
        Ok(self.pay(closing, proposal).await??)
    }

    pub(super) async fn voided(
        &self,
        seen: StreamVersion,
        payment_id: PaymentId,
    ) -> Outcome<Result<StatementDetail, CardRefusal>> {
        let target = self.target(CLOSED_MARCH, seen)?;
        Ok(self.book.void_payment(target, payment_id).await)
    }

    pub(super) async fn available(&self) -> Outcome<i64> {
        Ok(self.cards.available(&self.card).await?.minor_units())
    }

    pub(super) async fn taken(&self, from: u8) -> Outcome<i64> {
        let owner = self.key().owner();
        let query = PaidQuery::new(owner, account(from), date("2026-01-01")?);
        Ok(self.repository.paid_from(query).await?.minor_units())
    }
}

pub(super) const CLOSED_MARCH: &str = "2026-03-10";
