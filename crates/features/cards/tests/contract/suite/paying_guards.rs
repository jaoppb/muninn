//! The account that pays a statement is still as it was seen when the payment is written, on
//! both repositories.

use muninn_cards::adapters::sqlite::SqliteCards;
use muninn_cards::application::{AccountPayments, CardRefusal, Cards, PayingStanding, WriteError};
use muninn_cards::domain::{CreditCard, CreditCardId};
use muninn_core::event_store::{ExpectedVersion, Guard, StreamRef, StreamVersion};
use muninn_core::ids::IdGenerator as _;
use muninn_core::money::Currency;
use muninn_shared::ids::UuidV7Ids;

use super::paying::{Accounts, CLOSED_MARCH, MARCH, Paying, account, pay, paying};
use super::support::{Outcome, ensure, run, store, user};

/// Account 2, open and read from a stream nobody wrote, which stands for the account's: it
/// is where `expected` says only while that is no stream.
fn seen(expected: ExpectedVersion) -> Accounts {
    let card: CreditCardId = UuidV7Ids.generate();
    let guard = Guard::expecting(StreamRef::<CreditCard>::new(user(), card), expected);
    let open = PayingStanding::open(Currency::BRL).seen_at(guard);
    Accounts::knowing([(account(2), Some(open))])
}

async fn a_payment_is_written_while_its_account_is_as_it_was_seen<R>(repository: R) -> Outcome<()>
where
    R: Cards + AccountPayments + Clone,
{
    let paying = paying(repository, seen(ExpectedVersion::NoStream)).await?;
    paying.buy(MARCH, 100)?;
    paying.paid(CLOSED_MARCH, pay(2, 100, None)).await?;
    ensure!(paying.taken(2).await? == 100, "the payment was not written")
}

async fn an_account_that_changed_since_it_was_seen_pays_nothing<R>(repository: R) -> Outcome<()>
where
    R: Cards + AccountPayments + Clone,
{
    let first = StreamVersion::new(1_u64.try_into()?);
    let paying = paying(repository, seen(ExpectedVersion::Exact(first))).await?;
    paying.buy(MARCH, 100)?;
    let proposal = Paying::<R>::proposal(CLOSED_MARCH, pay(2, 100, None))?;
    let found = paying.pay(CLOSED_MARCH, proposal).await?;
    let moved = matches!(found, Err(CardRefusal::Write(WriteError::Moved)));
    ensure!(moved, "the payment was not refused as moved")?;
    ensure!(paying.taken(2).await? == 0, "a payment was written")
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
    a_payment_is_written_while_its_account_is_as_it_was_seen
    an_account_that_changed_since_it_was_seen_pays_nothing
);
