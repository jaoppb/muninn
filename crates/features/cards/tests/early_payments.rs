//! Paying the open statement: from which day, how much, and what a surplus leaves.

use muninn_cards::domain::{
    Asked, Bought, Cycle, CycleChange, CycleHistory, DayOfMonth, Funding, Ledger, LedgerError,
    Owed, PayingAccountId, PaymentId, PaymentKey, Period, Proposal,
};
use muninn_core::calendar::CalendarDate;
use muninn_core::money::{Currency, Money};

type Outcome<T> = Result<T, Box<dyn std::error::Error>>;

/// The open statement: from 2026-02-10 up to 2026-03-09.
const MARCH: &str = "2026-03-10";
const TODAY: &str = "2026-02-24";

fn date(text: &str) -> Outcome<CalendarDate> {
    Ok(text.parse()?)
}

const fn brl(minor_units: i64) -> Money {
    Money::new(minor_units, Currency::BRL)
}

fn history() -> Outcome<CycleHistory> {
    let cycle = Cycle::new(DayOfMonth::new(10)?, DayOfMonth::new(17)?);
    let change = CycleChange::new(date("2025-01-01")?, cycle);
    Ok(CycleHistory::new(vec![change]))
}

/// What a payment asks: of which statement, dated when, how much and carrying what.
#[derive(Clone, Copy)]
struct Ask {
    closing: &'static str,
    dated: &'static str,
    amount: i64,
    carry: Option<i64>,
}

const fn march(dated: &'static str, amount: i64) -> Ask {
    Ask {
        closing: MARCH,
        dated,
        amount,
        carry: None,
    }
}

impl Ask {
    /// The ledger after paying on `today` a statement owing 100.00.
    fn paid_on(self, today: &str) -> Outcome<Result<Ledger, LedgerError>> {
        let payment_id = PaymentId::from(muninn_core::Uuid::from_u128(1));
        let account = PayingAccountId::from(muninn_core::Uuid::from_u128(2));
        let key = PaymentKey::new(payment_id, date(self.closing)?);
        let funding = Funding::new(account, date(self.dated)?);
        let asked = Asked::new(brl(self.amount), self.carry.map(brl));
        let history = history()?;
        let opened = history.opening_of(date(self.closing)?).ok_or("no start")?;
        let current = history.closing_after(date(today)?).ok_or("no current")?;
        let period = Period::new(opened, date(today)?, current);
        let owed = Owed::new(brl(10_000), period);
        let ledger = Ledger::default();
        let paid = ledger.pay(&Proposal::new(key, funding, asked), owed);
        Ok(match paid {
            Ok(event) => Ok(ledger.after(&event)?),
            Err(refusal) => Err(refusal),
        })
    }

    fn refusal(self) -> Option<LedgerError> {
        self.paid_on(TODAY).ok()?.err()
    }
}

#[test]
fn a_statement_starts_on_the_closing_date_before_it() {
    let opened = history().unwrap().opening_of(date(MARCH).unwrap());
    assert_eq!(opened, Some(date("2026-02-10").unwrap()));
}

#[test]
fn the_open_statement_is_paid_from_its_start_up_to_today() {
    let found = ["2026-02-10", TODAY].map(|dated| march(dated, 10_000).refusal());
    assert_eq!(found, [None, None]);
}

#[test]
fn an_early_payment_dated_before_the_start_or_after_today_is_refused() {
    let dates = ["2026-02-09", "2026-02-25", MARCH];
    let found = dates.map(|dated| march(dated, 100).refusal());
    assert_eq!(found, [Some(LedgerError::OutsideStatement); 3]);
}

#[test]
fn a_later_statement_is_not_paid_before_it_closes() {
    let later = Ask {
        closing: "2026-04-10",
        ..march(TODAY, 100)
    };
    assert_eq!(later.refusal(), Some(LedgerError::StatementOpen));
}

#[test]
fn an_early_payment_is_capped_and_carries_nothing() {
    let carrying = Ask {
        carry: Some(10_000),
        ..march(TODAY, 100)
    };
    let found = [march(TODAY, 10_001).refusal(), carrying.refusal()];
    let expected = [
        LedgerError::ExceedsOutstanding,
        LedgerError::CarryBeforeClosing,
    ];
    assert_eq!(found, expected.map(Some));
}

#[test]
fn an_early_payment_is_recorded_after_closing_with_its_date() {
    let found = march("2026-03-01", 100).paid_on("2026-03-20").unwrap();
    assert!(found.is_ok());
    let early = march("2026-02-09", 100).paid_on("2026-03-20").unwrap();
    assert_eq!(early.unwrap_err(), LedgerError::OutsideStatement);
}

#[test]
fn more_paid_than_bought_leaves_the_statement_below_zero() {
    let ledger = march(TODAY, 10_000).paid_on(TODAY).unwrap().unwrap();
    let bought = Bought::new(date(MARCH).unwrap(), brl(8_000));
    let found = ledger.balance(bought, &history().unwrap()).unwrap();
    assert_eq!(found.outstanding(), brl(-2_000));
    let settled = ledger.settled(date(MARCH).unwrap(), Currency::BRL);
    assert_eq!(settled.unwrap(), brl(10_000));
}
