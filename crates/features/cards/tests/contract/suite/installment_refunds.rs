//! What both repositories must do with the installment refund rule of a card.

use muninn_cards::adapters::sqlite::SqliteCards;
use muninn_cards::application::{CardRefusal, Cards, PageQuery, WriteError};
use muninn_cards::domain::{CardProfile, CreditCardId, Registration};
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::money::InstallmentRefund;
use muninn_shared::ids::UuidV7Ids;
use muninn_shared::store::read_models::Selection;

use super::support::{
    Book, Outcome, book, details, edit, ensure, memory, request, run, sqlite, store, user,
};

async fn ruled<R: Cards>(
    book: &Book<R>,
    owner: UserId,
    rule: InstallmentRefund,
) -> Outcome<CardProfile> {
    let card_id: CreditCardId = UuidV7Ids.generate();
    let registration = Registration::from(details("Roxinho")?).refunding(rule);
    Ok(book.register(request(owner, card_id), registration).await?)
}

fn rule_of(found: &CardProfile) -> InstallmentRefund {
    found.card().installment_refund()
}

async fn a_rule_is_kept_from_the_registration<R: Cards>(book: Book<R>) -> Outcome<()> {
    let first = ruled(&book, user(), InstallmentRefund::Spread).await?;
    ensure!(rule_of(&first) == InstallmentRefund::Spread, "not answered")?;
    ensure!(book.get(first.key()).await? == first, "not stored")
}

async fn a_rule_is_changed<R: Cards>(book: Book<R>) -> Outcome<()> {
    let first = ruled(&book, user(), InstallmentRefund::Credit).await?;
    let changed = book
        .change_installment_refund(edit(&first), InstallmentRefund::CancelLast)
        .await?;
    ensure!(
        rule_of(&changed) == InstallmentRefund::CancelLast,
        "not changed"
    )?;
    ensure!(book.get(first.key()).await? == changed, "not stored")
}

async fn the_same_rule_records_nothing<R: Cards>(book: Book<R>) -> Outcome<()> {
    let first = ruled(&book, user(), InstallmentRefund::Credit).await?;
    let same = book
        .change_installment_refund(edit(&first), InstallmentRefund::Credit)
        .await?;
    ensure!(same == first, "an identical rule changed it")
}

async fn an_archived_card_keeps_its_rule<R: Cards>(book: Book<R>) -> Outcome<()> {
    let first = ruled(&book, user(), InstallmentRefund::Credit).await?;
    let archived = book.archive(edit(&first)).await?;
    let changed = book
        .change_installment_refund(edit(&archived), InstallmentRefund::Spread)
        .await;
    ensure!(matches!(changed, Err(CardRefusal::State(_))), "it changed")
}

async fn a_stale_or_foreign_change_is_refused<R: Cards>(book: Book<R>) -> Outcome<()> {
    let first = ruled(&book, user(), InstallmentRefund::Credit).await?;
    let rule = InstallmentRefund::CancelNext;
    book.change_installment_refund(edit(&first), rule).await?;
    let stale = book
        .change_installment_refund(edit(&first), InstallmentRefund::Spread)
        .await;
    ensure!(
        matches!(stale, Err(CardRefusal::Write(WriteError::Stale))),
        "a stale change went through"
    )?;
    let other = muninn_cards::application::Edit::new(
        request(user(), first.key().card_id()),
        first.version(),
    );
    let foreign = book.change_installment_refund(other, rule).await;
    ensure!(
        matches!(foreign, Err(CardRefusal::Unknown)),
        "another's card"
    )
}

macro_rules! contract {
    ($($behaviour:ident)+) => {
        mod in_memory {
            use super::*;
            $(#[test]
            fn $behaviour() {
                run(super::$behaviour(memory())).unwrap().unwrap();
            })+
        }
        mod on_sqlite {
            use super::*;
            $(#[test]
            fn $behaviour() {
                let book = sqlite().unwrap();
                run(super::$behaviour(book)).unwrap().unwrap();
            })+
        }
    };
}

contract!(
    a_rule_is_kept_from_the_registration
    a_rule_is_changed
    the_same_rule_records_nothing
    an_archived_card_keeps_its_rule
    a_stale_or_foreign_change_is_refused
);

async fn kept_across_a_rebuild(store: muninn_shared::store::Store) -> Outcome<()> {
    let cards = book(SqliteCards::new(store.clone()));
    let ana = user();
    let first = ruled(&cards, ana, InstallmentRefund::Spread).await?;
    cards
        .change_installment_refund(edit(&first), InstallmentRefund::CancelLast)
        .await?;
    ruled(&cards, ana, InstallmentRefund::CancelNext).await?;
    let before = cards.list(ana, PageQuery::default()).await?;
    store.rebuild(&Selection::All).await?;
    let after = cards.list(ana, PageQuery::default()).await?;
    ensure!(after == before, "the rebuild changed the rules")
}

#[test]
fn a_rebuild_keeps_the_rules_of_cards() {
    let store = store().unwrap();
    run(kept_across_a_rebuild(store)).unwrap().unwrap();
}
