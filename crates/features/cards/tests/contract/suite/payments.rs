//! Paying statements, on both repositories: what is carried, what a void undoes, what the limit
//! and the accounts see.

use muninn_cards::adapters::sqlite::SqliteCards;
use muninn_cards::application::{
    AccountPayments, AccountProblem, CardRefusal, Cards, PayingStanding, StatementDetail,
    WriteError,
};
use muninn_cards::domain::{LedgerError, PaymentId, StatementStatus};
use muninn_core::money::Currency;

use super::paying::{
    APRIL, Accounts, CLOSED_MARCH, MARCH, Paying, account, brl, date, pay, paying,
};
use super::support::{Outcome, ensure, run, store};

fn sums(found: &StatementDetail) -> (i64, i64, i64, StatementStatus) {
    let summary = found.view().summary();
    let balance = summary.balance();
    (
        balance.total().minor_units(),
        balance.paid().minor_units(),
        balance.outstanding().minor_units(),
        summary.status(),
    )
}

async fn a_full_payment_settles_and_frees_the_limit<R>(repository: R) -> Outcome<()>
where
    R: Cards + AccountPayments + Clone,
{
    let paying = paying(repository, Accounts::default()).await?;
    paying.buy(MARCH, 98_000)?;
    ensure!(paying.available().await? == 402_000, "used")?;
    let found = paying.paid(CLOSED_MARCH, pay(1, 98_000, None)).await?;
    ensure!(
        sums(&found) == (98_000, 98_000, 0, StatementStatus::Paid),
        "settled"
    )?;
    ensure!(paying.available().await? == 500_000, "freed")?;
    ensure!(paying.taken(1).await? == 98_000, "taken from the account")
}

async fn a_partial_payment_without_carry_is_paid_again<R>(repository: R) -> Outcome<()>
where
    R: Cards + AccountPayments + Clone,
{
    let paying = paying(repository, Accounts::default()).await?;
    paying.buy(MARCH, 98_000)?;
    let found = paying.paid(CLOSED_MARCH, pay(1, 50_000, None)).await?;
    ensure!(
        sums(&found) == (98_000, 50_000, 48_000, StatementStatus::PartlyPaid),
        "partly"
    )?;
    let found = paying.paid(CLOSED_MARCH, pay(1, 48_000, None)).await?;
    ensure!(sums(&found).3 == StatementStatus::Paid, "paid")
}

async fn a_carry_shows_on_the_next_statement_and_uses_the_limit<R>(repository: R) -> Outcome<()>
where
    R: Cards + AccountPayments + Clone,
{
    let paying = paying(repository, Accounts::default()).await?;
    paying.buy(MARCH, 98_000)?;
    paying.buy(APRIL, 1_000)?;
    let march = paying
        .paid(CLOSED_MARCH, pay(1, 50_000, Some(50_720)))
        .await?;
    ensure!(
        sums(&march) == (98_000, 50_000, 0, StatementStatus::Paid),
        "settled"
    )?;
    let april = paying.get("2026-04-10").await?;
    ensure!(april.view().lines().carried() == brl(50_720), "the line")?;
    ensure!(sums(&april).0 == 51_720, "in the total")?;
    ensure!(
        paying.available().await? == 500_000 - 51_720,
        "interest used"
    )
}

async fn a_late_purchase_reopens_the_difference<R>(repository: R) -> Outcome<()>
where
    R: Cards + AccountPayments + Clone,
{
    let paying = paying(repository, Accounts::default()).await?;
    paying.buy(MARCH, 98_000)?;
    paying
        .paid(CLOSED_MARCH, pay(1, 50_000, Some(48_000)))
        .await?;
    paying.buy(MARCH, 700)?;
    let march = paying.get(CLOSED_MARCH).await?;
    ensure!(
        sums(&march) == (98_700, 50_000, 700, StatementStatus::PartlyPaid),
        "reopened"
    )?;
    let april = paying.get("2026-04-10").await?;
    ensure!(sums(&april).0 == 48_000, "the line keeps its value")
}

/// March with 980.00 paid in part and carried, then the payment voided.
async fn voided_march<R>(paying: &Paying<R>) -> Outcome<(StatementDetail, PaymentId)>
where
    R: Cards + AccountPayments + Clone,
{
    paying.buy(MARCH, 98_000)?;
    let asked = pay(1, 50_000, Some(60_000));
    let found = paying.paid(CLOSED_MARCH, asked).await?;
    let paid = found
        .view()
        .lines()
        .payments()
        .first()
        .ok_or("no payment")?;
    let payment_id = paid.payment_id();
    let found = paying.voided(found.view().version(), payment_id).await??;
    Ok((found, payment_id))
}

async fn a_void_undoes_the_payment<R>(repository: R) -> Outcome<()>
where
    R: Cards + AccountPayments + Clone,
{
    let paying = paying(repository, Accounts::default()).await?;
    let (found, payment_id) = voided_march(&paying).await?;
    ensure!(
        sums(&found) == (98_000, 0, 98_000, StatementStatus::Closed),
        "undone"
    )?;
    ensure!(found.view().lines().payments().is_empty(), "gone")?;
    ensure!(paying.available().await? == 402_000, "limit")?;
    ensure!(paying.taken(1).await? == 0, "balance")?;
    let again = paying.voided(found.view().version(), payment_id).await?;
    ensure!(
        matches!(again, Err(CardRefusal::Ledger(LedgerError::Voided))),
        "final"
    )
}

async fn an_old_version_pays_nothing<R>(repository: R) -> Outcome<()>
where
    R: Cards + AccountPayments + Clone,
{
    let paying = paying(repository, Accounts::default()).await?;
    paying.buy(MARCH, 98_000)?;
    let seen = paying.get(CLOSED_MARCH).await?.view().version();
    paying.paid(CLOSED_MARCH, pay(1, 98_000, None)).await?;
    let target = paying.target(CLOSED_MARCH, seen)?;
    let proposal = Paying::<R>::proposal(CLOSED_MARCH, pay(1, 98_000, None))?;
    let found = paying.book.pay(target, proposal).await;
    ensure!(
        matches!(found, Err(CardRefusal::Write(WriteError::Stale))),
        "stale"
    )
}

async fn an_open_or_missing_statement_is_not_paid<R>(repository: R) -> Outcome<()>
where
    R: Cards + AccountPayments + Clone,
{
    let paying = paying(repository, Accounts::default()).await?;
    paying.buy("2026-04-12", 100)?;
    let proposal = Paying::<R>::proposal("2026-05-10", pay(1, 100, None))?;
    let later = paying.pay("2026-05-10", proposal).await?;
    ensure!(
        matches!(later, Err(CardRefusal::Ledger(LedgerError::StatementOpen))),
        "later"
    )?;
    let none = paying.book.get(paying.key(), date("2026-03-11")?).await;
    ensure!(matches!(none, Err(CardRefusal::Unknown)), "no statement")
}

async fn an_account_that_cannot_pay_is_refused<R>(repository: R) -> Outcome<()>
where
    R: Cards + AccountPayments + Clone,
{
    let closed = PayingStanding::open(Currency::BRL).archived();
    let dollar = PayingStanding::open("USD".parse()?);
    let known = [
        (account(2), Some(closed)),
        (account(3), Some(dollar)),
        (account(4), None),
    ];
    let accounts = Accounts::knowing(known);
    let paying = paying(repository, accounts).await?;
    paying.buy(MARCH, 100)?;
    let wanted = [
        (2, AccountProblem::Archived),
        (3, AccountProblem::Currency),
        (4, AccountProblem::Unknown),
    ];
    for (from, problem) in wanted {
        let proposal = Paying::<R>::proposal(CLOSED_MARCH, pay(from, 100, None))?;
        let found = paying.pay(CLOSED_MARCH, proposal).await?;
        let refused = matches!(found, Err(CardRefusal::Account(found)) if found == problem);
        ensure!(refused, "account")?;
    }
    Ok(())
}

macro_rules! contract {
    ($($behaviour:ident)+) => {
        mod in_memory {
            use super::*;
            use muninn_cards::adapters::memory::MemoryCards;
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
    a_full_payment_settles_and_frees_the_limit
    a_partial_payment_without_carry_is_paid_again
    a_carry_shows_on_the_next_statement_and_uses_the_limit
    a_late_purchase_reopens_the_difference
    a_void_undoes_the_payment
    an_old_version_pays_nothing
    an_open_or_missing_statement_is_not_paid
    an_account_that_cannot_pay_is_refused
);

#[test]
fn a_rebuild_keeps_what_the_accounts_paid() {
    let store = store().unwrap();
    run(async {
        let cards = SqliteCards::new(store.clone());
        let paying = paying(cards, Accounts::default()).await.unwrap();
        paying.buy(MARCH, 100).unwrap();
        paying.paid(CLOSED_MARCH, pay(1, 100, None)).await.unwrap();
        store
            .rebuild(&muninn_shared::store::read_models::Selection::All)
            .await
            .unwrap();
        assert_eq!(paying.taken(1).await.unwrap(), 100);
    })
    .unwrap();
}
