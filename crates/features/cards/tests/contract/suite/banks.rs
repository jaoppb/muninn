//! What both repositories must do with the bank, product and digits of a card.

use muninn_cards::adapters::memory::MemoryCards;
use muninn_cards::adapters::sqlite::SqliteCards;
use muninn_cards::application::{BankProblem, CardRefusal, Cards, LinkedBank, PageQuery};
use muninn_cards::domain::{
    BankId, BankState, BankTitle, CardBank, CardDetails, CardLabels, CardProfile, CreditCardId,
    LastFour, ProductKey,
};
use muninn_core::calendar::Instant;
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_shared::ids::UuidV7Ids;

use super::support::{
    Outcome, Timed, details, edit, ensure, home, product, register, request, run, store, timed,
    user,
};

/// A card called `name` at `bank`.
fn held_at(name: &str, bank: CardBank) -> Outcome<CardDetails> {
    let base = details(name)?;
    let labels = CardLabels::new(base.name().clone(), bank);
    Ok(CardDetails::new(labels, base.limit(), base.cycle()))
}

fn offered(bank_id: BankId, key: &str) -> Outcome<CardBank> {
    let key = ProductKey::parse(key)?;
    Ok(CardBank::new(bank_id).as_product(Some(key)))
}

/// Gives `owner` a bank that offers `key`.
fn kept<R>(cards: &Timed<R>, owner: UserId, key: &str) -> LinkedBank {
    let bank = LinkedBank::new(UuidV7Ids.generate(), BankTitle::new("Nova".to_owned()));
    let bank = bank.offering(product(key).into_iter().collect());
    cards.banks.0.keep(owner, bank.clone());
    bank
}

fn archive<R>(cards: &Timed<R>, owner: UserId, bank: &LinkedBank) {
    let archived = bank
        .clone()
        .standing(BankState::Archived(Instant::from_unix_millis(5)));
    cards.banks.0.keep(owner, archived);
}

async fn registered<R: Cards>(
    cards: &Timed<R>,
    owner: UserId,
    bank: CardBank,
) -> Result<CardProfile, CardRefusal> {
    let card_id: CreditCardId = UuidV7Ids.generate();
    let details = held_at("Roxinho", bank).map_err(|_| CardRefusal::Unknown)?;
    let request = request(owner, card_id);
    cards.book.register(request, details.into()).await
}

fn refused<T>(found: &Result<T, CardRefusal>, problem: BankProblem) -> Outcome<()> {
    let matched = matches!(found, Err(CardRefusal::Bank(said)) if *said == problem);
    ensure!(matched, format!("not refused as {problem:?}"))
}

async fn a_card_keeps_its_bank_product_and_digits<R: Cards>(cards: Timed<R>) -> Outcome<()> {
    let digits = LastFour::parse("0042")?;
    let bank = offered(home(), "gold")?.ending(Some(digits));
    let card = registered(&cards, user(), bank.clone()).await?;
    let read = cards.book.get(card.key()).await?;
    ensure!(*read.card().details().bank() == bank, "not what was sent")?;
    let cleared = held_at("Roxinho", CardBank::new(home()))?;
    cards.book.edit(edit(&read), cleared).await?;
    let read = cards.book.get(card.key()).await?;
    ensure!(
        *read.card().details().bank() == CardBank::new(home()),
        "not cleared"
    )
}

async fn an_unknown_or_anothers_bank_is_refused<R: Cards>(cards: Timed<R>) -> Outcome<()> {
    let theirs = kept(&cards, user(), "gold");
    let ana = user();
    let own = register(&cards.book, ana, "Meu").await?;
    for bank_id in [theirs.bank_id(), UuidV7Ids.generate()] {
        let new = registered(&cards, ana, CardBank::new(bank_id)).await;
        refused(&new, BankProblem::Unknown)?;
        let moved = held_at("Meu", CardBank::new(bank_id))?;
        let edited = cards.book.edit(edit(&own), moved).await;
        refused(&edited, BankProblem::Unknown)?;
    }
    let page = cards.book.list(ana, PageQuery::default()).await?;
    ensure!(page.items() == [own], "something changed")
}

async fn a_product_the_bank_lacks_is_refused<R: Cards>(cards: Timed<R>) -> Outcome<()> {
    let ana = user();
    let mine = kept(&cards, ana, "carbon");
    let other = registered(&cards, ana, offered(mine.bank_id(), "gold")?).await;
    refused(&other, BankProblem::Product)?;
    let card = registered(&cards, ana, offered(home(), "gold")?).await?;
    let moved = held_at("Roxinho", offered(mine.bank_id(), "gold")?)?;
    refused(
        &cards.book.edit(edit(&card), moved).await,
        BankProblem::Product,
    )?;
    let moved = held_at("Roxinho", offered(mine.bank_id(), "carbon")?)?;
    cards.book.edit(edit(&card), moved).await?;
    Ok(())
}

async fn an_archived_bank_takes_no_new_card<R: Cards>(cards: Timed<R>) -> Outcome<()> {
    let ana = user();
    let mine = kept(&cards, ana, "carbon");
    let elsewhere = register(&cards.book, ana, "Outro").await?;
    archive(&cards, ana, &mine);
    let new = registered(&cards, ana, CardBank::new(mine.bank_id())).await;
    refused(&new, BankProblem::Archived)?;
    let moved = held_at("Outro", CardBank::new(mine.bank_id()))?;
    let edited = cards.book.edit(edit(&elsewhere), moved).await;
    refused(&edited, BankProblem::Archived)
}

async fn a_card_stays_editable_with_its_archived_bank<R: Cards>(cards: Timed<R>) -> Outcome<()> {
    let ana = user();
    let mine = kept(&cards, ana, "carbon");
    let card = registered(&cards, ana, CardBank::new(mine.bank_id())).await?;
    archive(&cards, ana, &mine);
    let renamed = held_at("Black", offered(mine.bank_id(), "carbon")?)?;
    let edited = cards.book.edit(edit(&card), renamed).await?;
    ensure!(
        edited.card().details().name().as_str() == "Black",
        "old name"
    )
}

macro_rules! contract {
    ($($behaviour:ident)+) => {
        mod in_memory {
            use super::*;
            $(#[test]
            fn $behaviour() {
                run(super::$behaviour(timed(MemoryCards::default()))).unwrap().unwrap();
            })+
        }
        mod on_sqlite {
            use super::*;
            $(#[test]
            fn $behaviour() {
                let cards = SqliteCards::new(store().unwrap());
                run(super::$behaviour(timed(cards))).unwrap().unwrap();
            })+
        }
    };
}

contract!(
    a_card_keeps_its_bank_product_and_digits
    an_unknown_or_anothers_bank_is_refused
    a_product_the_bank_lacks_is_refused
    an_archived_bank_takes_no_new_card
    a_card_stays_editable_with_its_archived_bank
);
