//! Paying a statement: what stays outstanding, what is carried and what a void undoes.

use muninn_cards::domain::{
    Asked, Balance, Bought, Cycle, CycleChange, CycleHistory, DayOfMonth, DueDate, Funding, Ledger,
    LedgerError, LedgerEvent, Owed, PayingAccountId, PaymentId, PaymentKey, Proposal,
    StatementState, StatementStatus,
};
use muninn_core::calendar::CalendarDate;
use muninn_core::money::{Currency, Money};

type Outcome<T> = Result<T, Box<dyn std::error::Error>>;

const MARCH: &str = "2026-03-10";
const APRIL: &str = "2026-04-10";

fn date(text: &str) -> Outcome<CalendarDate> {
    Ok(text.parse()?)
}

const fn brl(minor_units: i64) -> Money {
    Money::new(minor_units, Currency::BRL)
}

fn payment(number: u8) -> PaymentId {
    PaymentId::from(muninn_core::Uuid::from_u128(u128::from(number)))
}

fn account(number: u8) -> PayingAccountId {
    PayingAccountId::from(muninn_core::Uuid::from_u128(u128::from(number)))
}

/// Payment `number` of the statement closing on `closing`, from account `from` that day.
#[derive(Clone, Copy)]
struct Ask {
    number: u8,
    closing: &'static str,
    from: u8,
}

const fn march(number: u8) -> Ask {
    Ask {
        number,
        closing: MARCH,
        from: 1,
    }
}

impl Ask {
    fn asking(self, amount: i64, carry: Option<i64>) -> Outcome<Proposal> {
        let closing = date(self.closing)?;
        let funding = Funding::new(account(self.from), closing);
        let asked = Asked::new(brl(amount), carry.map(brl));
        let key = PaymentKey::new(payment(self.number), closing);
        Ok(Proposal::new(key, funding, asked))
    }
}

const fn owed(outstanding: i64) -> Owed {
    Owed::new(brl(outstanding), StatementState::Closed)
}

fn after(ledger: Ledger, event: &LedgerEvent) -> Outcome<Ledger> {
    Ok(ledger.after(event)?)
}

fn paid(ledger: Ledger, proposal: &Proposal, outstanding: i64) -> Outcome<Ledger> {
    let event = ledger.pay(proposal, owed(outstanding))?;
    after(ledger, &event)
}

/// A ledger with one payment of March, which owed 980.00.
fn march_paid(amount: i64, carry: Option<i64>) -> Outcome<Ledger> {
    paid(Ledger::default(), &march(1).asking(amount, carry)?, 98_000)
}

/// The sums of the statement closing on `closing`, with `purchases` on it.
fn balance(ledger: &Ledger, closing: &str, purchases: i64) -> Outcome<Balance> {
    let cycle = Cycle::new(DayOfMonth::new(10)?, DayOfMonth::new(17)?);
    let change = CycleChange::new(date("2025-01-01")?, cycle);
    let history = CycleHistory::new(vec![change]);
    let bought = Bought::new(date(closing)?, brl(purchases));
    Ok(ledger.balance(bought, &history)?)
}

#[test]
fn a_partial_payment_without_a_carry_leaves_the_rest_outstanding() {
    let ledger = march_paid(50_000, None).unwrap();
    let found = balance(&ledger, MARCH, 98_000).unwrap();
    assert_eq!(found.outstanding(), brl(48_000));
    let status = found.status(StatementState::Closed);
    assert_eq!(status, StatementStatus::PartlyPaid);
}

#[test]
fn a_carry_settles_the_statement_and_is_a_line_on_the_next() {
    let ledger = march_paid(50_000, Some(50_720)).unwrap();
    let march = balance(&ledger, MARCH, 98_000).unwrap();
    let april = balance(&ledger, APRIL, 1_000).unwrap();
    assert_eq!(march.status(StatementState::Closed), StatementStatus::Paid);
    assert_eq!(march.paid(), brl(50_000));
    assert_eq!(april.total(), brl(51_720));
    assert_eq!(ledger.freed(Currency::BRL).unwrap(), brl(50_000 - 2_720));
}

#[test]
fn a_late_purchase_reopens_only_the_difference() {
    let ledger = march_paid(50_000, Some(50_720)).unwrap();
    let march = balance(&ledger, MARCH, 99_000).unwrap();
    assert_eq!(march.outstanding(), brl(1_000));
    let status = march.status(StatementState::Closed);
    assert_eq!(status, StatementStatus::PartlyPaid);
}

#[test]
fn a_statement_without_a_payment_is_open_closed_or_paid_when_nothing_is_owed() {
    let ledger = Ledger::default();
    let owing = balance(&ledger, MARCH, 1).unwrap();
    let empty = balance(&ledger, MARCH, 0).unwrap();
    assert_eq!(owing.status(StatementState::Open), StatementStatus::Open);
    assert_eq!(
        owing.status(StatementState::Closed),
        StatementStatus::Closed
    );
    assert_eq!(empty.status(StatementState::Closed), StatementStatus::Paid);
}

fn refusal(amount: i64, carry: Option<i64>, owed: Owed) -> Option<LedgerError> {
    let proposal = march(1).asking(amount, carry).ok()?;
    Ledger::default().pay(&proposal, owed).err()
}

#[test]
fn a_payment_of_an_open_statement_or_of_a_wrong_amount_is_refused() {
    let open = Owed::new(brl(100), StatementState::Open);
    let found = [
        refusal(10, None, open),
        refusal(0, None, owed(100)),
        refusal(101, None, owed(100)),
        refusal(40, Some(59), owed(100)),
        refusal(100, Some(1), owed(100)),
    ];
    let expected = [
        LedgerError::StatementOpen,
        LedgerError::NotPositive,
        LedgerError::ExceedsOutstanding,
        LedgerError::CarryBelowRemainder,
        LedgerError::NothingToCarry,
    ];
    assert_eq!(found, expected.map(Some));
}

#[test]
fn a_payment_dated_before_the_closing_date_is_refused() {
    let funding = Funding::new(account(1), date("2026-03-09").unwrap());
    let key = PaymentKey::new(payment(1), date(MARCH).unwrap());
    let early = Proposal::new(key, funding, Asked::new(brl(10), None));
    let found = Ledger::default().pay(&early, owed(100));
    assert_eq!(found.unwrap_err(), LedgerError::BeforeClosing);
}

fn voided() -> Outcome<Ledger> {
    let ledger = march_paid(50_000, Some(48_000))?;
    let event = ledger.void(payment(1), Some(date(APRIL)?))?;
    after(ledger, &event)
}

#[test]
fn a_void_undoes_the_payment_and_its_carried_line() {
    let ledger = voided().unwrap();
    assert_eq!(balance(&ledger, APRIL, 0).unwrap().total(), brl(0));
    assert_eq!(ledger.freed(Currency::BRL).unwrap(), brl(0));
}

#[test]
fn a_void_is_final_and_its_id_stays_taken() {
    let ledger = voided().unwrap();
    let void = |number| ledger.void(payment(number), None).unwrap_err();
    assert_eq!(void(1), LedgerError::Voided);
    assert_eq!(void(9), LedgerError::UnknownPayment);
    let again = ledger.pay(&march(1).asking(1, None).unwrap(), owed(98_000));
    assert_eq!(again.unwrap_err(), LedgerError::DuplicatePayment);
}

#[test]
fn a_carry_cannot_be_voided_while_the_next_statement_is_paid() {
    let ledger = paid(
        Ledger::default(),
        &march(1).asking(50, Some(60)).unwrap(),
        100,
    )
    .unwrap();
    let april = Ask {
        closing: APRIL,
        ..march(2)
    };
    let ledger = paid(ledger, &april.asking(60, None).unwrap(), 60).unwrap();
    let next = Some(date(APRIL).unwrap());
    let found = ledger.void(payment(1), next);
    assert_eq!(found.unwrap_err(), LedgerError::NextStatementPaid);
}

#[test]
fn a_due_date_is_changed_to_a_day_from_the_closing_on() {
    let closing = date(MARCH).unwrap();
    let early = DueDate::new(closing, date("2026-03-09").unwrap());
    let found = Ledger::default().change_due(early);
    assert_eq!(found.unwrap_err(), LedgerError::DueBeforeClosing);
    let change = DueDate::new(closing, date("2026-03-22").unwrap());
    let event = Ledger::default().change_due(change).unwrap().unwrap();
    let ledger = after(Ledger::default(), &event).unwrap();
    assert_eq!(
        ledger.due_override(closing),
        Some(date("2026-03-22").unwrap())
    );
    assert_eq!(ledger.change_due(change).unwrap(), None);
}

/// Pays 0.01 of March from account `from`.
fn used(ledger: Ledger, number: u8, from: u8) -> Outcome<Ledger> {
    let ask = Ask {
        from,
        ..march(number)
    };
    paid(ledger, &ask.asking(1, None)?, 100)
}

#[test]
fn the_accounts_of_a_card_rank_by_use_then_by_the_latest() {
    let ledger = used(used(Ledger::default(), 1, 1).unwrap(), 2, 2).unwrap();
    let ledger = used(ledger, 3, 3).unwrap();
    let ranked = [account(3), account(2), account(1)];
    assert_eq!(ledger.accounts_by_use(), ranked);
    let ledger = used(ledger, 4, 1).unwrap();
    assert_eq!(ledger.accounts_by_use().first(), Some(&account(1)));
}
