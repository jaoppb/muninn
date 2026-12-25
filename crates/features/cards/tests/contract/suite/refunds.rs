//! Refunds on the statements, on both repositories: the credit, the cancelled installments, the
//! negative total that carries forward and the limit freed.

use muninn_cards::adapters::sqlite::SqliteCards;
use muninn_cards::application::{AccountPayments, Cards, StatementDetail};
use muninn_cards::domain::{Refunding, StatementStatus};
use muninn_core::ids::IdGenerator as _;
use muninn_core::money::InstallmentRefund;
use muninn_shared::ids::UuidV7Ids;

use super::paying::{Accounts, CLOSED_MARCH, MARCH, brl, date, pay, paying};
use super::support::{Outcome, Split, ensure, run, store};

const APRIL: &str = "2026-04-10";
const MAY: &str = "2026-05-10";

fn refunding(amount: i64, day: &str, rule: InstallmentRefund) -> Outcome<Refunding> {
    let refund = Refunding::new(UuidV7Ids.generate(), date(day)?, brl(amount));
    Ok(refund.ruled_by(rule))
}

fn total(found: &StatementDetail) -> i64 {
    found.view().summary().balance().total().minor_units()
}

fn status(found: &StatementDetail) -> StatementStatus {
    found.view().summary().status()
}

fn bought(found: &StatementDetail) -> i64 {
    let lines = found.view().lines().purchases().iter();
    lines
        .map(|line| line.installment().amount().minor_units())
        .sum()
}

fn credited(found: &StatementDetail) -> Vec<i64> {
    let lines = found.view().lines().refunds().iter();
    lines
        .map(|line| line.credited().credit().minor_units())
        .collect()
}

/// What was refunded of each purchase line, and what is left.
fn balances(found: &StatementDetail) -> Vec<(i64, i64)> {
    let lines = found.view().lines().purchases().iter();
    let sums = lines.map(|line| {
        let purchase = line.purchase();
        (purchase.refunded(), purchase.refundable())
    });
    sums.map(|(refunded, left)| (refunded.minor_units(), left.minor_units()))
        .collect()
}

fn received(found: &StatementDetail) -> i64 {
    found.view().lines().carried_credit().minor_units()
}

async fn a_refund_is_a_credit_on_the_open_statement<R>(repository: R) -> Outcome<()>
where
    R: Cards + AccountPayments + Clone,
{
    let paying = paying(repository, Accounts::default()).await?;
    paying.buy("2026-03-12", 1_000)?;
    let refund = refunding(300, "2026-03-14", InstallmentRefund::Credit)?;
    paying.spent.refunded(refund);
    let open = paying.get(APRIL).await?;
    ensure!(total(&open) == 700, "the total")?;
    ensure!(bought(&open) == 1_000, "the purchase line stays")?;
    ensure!(credited(&open) == [300], "the refund line")?;
    let available = paying.cards.available(&paying.card).await?;
    ensure!(available == brl(499_300), "the limit is freed")
}

async fn a_cancelled_installment_leaves_its_statement<R>(repository: R) -> Outcome<()>
where
    R: Cards + AccountPayments + Clone,
{
    let paying = paying(repository, Accounts::default()).await?;
    let split = Split {
        minor_units: 900,
        count: 3,
    };
    paying.spent.bought_in(date(MARCH)?, split);
    let refund = refunding(400, "2026-03-14", InstallmentRefund::CancelLast)?;
    paying.spent.refunded(refund);
    ensure!(total(&paying.get(CLOSED_MARCH).await?) == 300, "closed")?;
    ensure!(total(&paying.get(APRIL).await?) == 200, "reduced")?;
    ensure!(total(&paying.get(MAY).await?) == 0, "cancelled")?;
    ensure!(bought(&paying.get(MAY).await?) == 0, "still listed")?;
    ensure!(credited(&paying.get(APRIL).await?) == [0], "no credit left")
}

async fn every_installment_answers_for_the_whole_purchase<R>(repository: R) -> Outcome<()>
where
    R: Cards + AccountPayments + Clone,
{
    let paying = paying(repository, Accounts::default()).await?;
    let split = Split {
        minor_units: 900,
        count: 3,
    };
    paying.spent.bought_in(date(MARCH)?, split);
    ensure!(balances(&paying.get(APRIL).await?) == [(0, 900)], "new")?;
    let refund = refunding(300, "2026-03-14", InstallmentRefund::Spread)?;
    paying.spent.refunded(refund);
    ensure!(
        balances(&paying.get(CLOSED_MARCH).await?) == [(300, 600)],
        "closed"
    )?;
    ensure!(balances(&paying.get(MAY).await?) == [(300, 600)], "later")
}

async fn a_closed_statement_keeps_its_total<R>(repository: R) -> Outcome<()>
where
    R: Cards + AccountPayments + Clone,
{
    let paying = paying(repository, Accounts::default()).await?;
    paying.buy(MARCH, 1_000)?;
    let refund = refunding(1_000, "2026-03-14", InstallmentRefund::CancelNext)?;
    paying.spent.refunded(refund);
    ensure!(total(&paying.get(CLOSED_MARCH).await?) == 1_000, "changed")?;
    ensure!(total(&paying.get(APRIL).await?) == -1_000, "the credit")
}

async fn credit_passes_on_until_purchases_use_it<R>(repository: R) -> Outcome<()>
where
    R: Cards + AccountPayments + Clone,
{
    let paying = paying(repository, Accounts::default()).await?;
    paying.buy("2025-12-20", 1_000)?;
    let refund = refunding(1_000, "2026-01-14", InstallmentRefund::Credit)?;
    paying.spent.refunded(refund);
    paying.buy("2026-02-20", 300)?;
    let february = paying.get("2026-02-10").await?;
    ensure!(total(&february) == -1_000, "negative")?;
    ensure!(status(&february) == StatementStatus::Paid, "nothing to pay")?;
    let march = paying.get(CLOSED_MARCH).await?;
    ensure!(received(&march) == 1_000, "received")?;
    ensure!(total(&march) == -700, "partly used")?;
    let open = paying.get(APRIL).await?;
    ensure!(received(&open) == 700, "passed on")?;
    ensure!(total(&open) == -700, "the open one")?;
    ensure!(
        received(&paying.get(MAY).await?) == 0,
        "not before it closes"
    )?;
    let refused = paying.paid(CLOSED_MARCH, pay(1, 1, None)).await;
    ensure!(refused.is_err(), "a payment of nothing owed")
}

macro_rules! contract {
    ($($behaviour:ident)+) => {
        mod in_memory {
            use muninn_cards::adapters::memory::MemoryCards;

            use super::*;
            $(#[test]
            fn $behaviour() {
                run(super::$behaviour(MemoryCards::default())).unwrap().unwrap();
            })+
        }
        mod on_sqlite {
            use super::*;
            $(#[test]
            fn $behaviour() {
                let cards = SqliteCards::new(store().unwrap());
                run(super::$behaviour(cards)).unwrap().unwrap();
            })+
        }
    };
}

contract!(
    a_refund_is_a_credit_on_the_open_statement
    a_cancelled_installment_leaves_its_statement
    every_installment_answers_for_the_whole_purchase
    a_closed_statement_keeps_its_total
    credit_passes_on_until_purchases_use_it
);
