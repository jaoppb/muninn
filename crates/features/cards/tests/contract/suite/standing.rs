//! What a card can still spend, and which statement a purchase is on, on both repositories.

use muninn_cards::adapters::sqlite::SqliteCards;
use muninn_cards::application::{CardRefusal, Cards};
use muninn_cards::domain::{
    CardBank, CardDetails, CardLabels, CardName, CardProfile, CreditLimit, Cycle, DayOfMonth,
    StatementState,
};
use muninn_core::calendar::{CalendarDate, Instant};
use muninn_core::money::{Currency, Money};
use muninn_shared::store::read_models::Selection;

use super::support::{
    Outcome, Timed, edit, ensure, home, register, request, run, store, timed, user,
};

/// The instant a day of 2026 starts at, UTC.
fn midnight(day_of_2026: i64) -> Instant {
    let day = 20_453_i64.saturating_add(day_of_2026);
    Instant::from_unix_millis(day.saturating_mul(86_400_000))
}

fn date(text: &str) -> Outcome<CalendarDate> {
    Ok(text.parse()?)
}

fn closing_on(day: i64) -> Outcome<CardDetails> {
    let cycle = Cycle::new(DayOfMonth::new(day)?, DayOfMonth::new(17)?);
    let limit = CreditLimit::new(Money::new(500_000, Currency::BRL))?;
    let labels = CardLabels::new(CardName::parse("Roxinho")?, CardBank::new(home()));
    Ok(CardDetails::new(labels, limit, cycle))
}

async fn carded<R: Cards>(cards: &Timed<R>, day: i64) -> Outcome<CardProfile> {
    let found = register(&cards.book, user(), "Roxinho").await?;
    Ok(cards.book.edit(edit(&found), closing_on(day)?).await?)
}

async fn closing<R: Cards>(
    cards: &Timed<R>,
    card: &CardProfile,
    purchase: &str,
) -> Outcome<(String, StatementState)> {
    let found = cards.book.statement(card.key(), date(purchase)?).await?;
    let statement = found.statement();
    Ok((statement.closing().to_string(), statement.state()))
}

async fn the_limit_left_follows_what_was_spent<R: Cards>(cards: Timed<R>) -> Outcome<()> {
    let card = register(&cards.book, user(), "Roxinho").await?;
    ensure!(
        cards.book.available(&card).await?.minor_units() == 500_000,
        "all"
    )?;
    cards.spent.set(120_000);
    ensure!(
        cards.book.available(&card).await?.minor_units() == 380_000,
        "less"
    )?;
    cards.spent.set(500_001);
    ensure!(
        cards.book.available(&card).await?.minor_units() == -1,
        "over"
    )
}

async fn a_statement_closes_on_its_closing_day<R: Cards>(cards: Timed<R>) -> Outcome<()> {
    let card = carded(&cards, 10).await?;
    cards.clock.set(midnight(9));
    let open = closing(&cards, &card, "2026-01-09").await?;
    ensure!(open == ("2026-01-10".into(), StatementState::Open), "open")?;
    cards.clock.set(midnight(10));
    let shut = closing(&cards, &card, "2026-01-09").await?;
    ensure!(
        shut == ("2026-01-10".into(), StatementState::Closed),
        "shut"
    )?;
    let next = closing(&cards, &card, "2026-01-10").await?;
    ensure!(next == ("2026-02-10".into(), StatementState::Open), "next")
}

async fn a_day_change_moves_only_the_open_statement<R: Cards>(cards: Timed<R>) -> Outcome<()> {
    let card = carded(&cards, 10).await?;
    cards.clock.set(midnight(12));
    let card = cards.book.edit(edit(&card), closing_on(20)?).await?;
    let past = closing(&cards, &card, "2026-01-09").await?;
    ensure!(
        past == ("2026-01-10".into(), StatementState::Closed),
        "kept"
    )?;
    let open = closing(&cards, &card, "2026-01-11").await?;
    ensure!(open == ("2026-01-20".into(), StatementState::Open), "moved")
}

async fn another_persons_card_places_no_purchase<R: Cards>(cards: Timed<R>) -> Outcome<()> {
    let card = register(&cards.book, user(), "Roxinho").await?;
    let stranger = request(user(), card.key().card_id()).key();
    let found = cards.book.statement(stranger, date("2026-01-09")?).await;
    ensure!(matches!(found, Err(CardRefusal::Unknown)), "leaked")
}

#[test]
fn a_rebuild_keeps_the_closing_days_a_card_had() {
    let store = store().unwrap();
    let cards = timed(SqliteCards::new(store.clone()));
    run(async {
        let card = carded(&cards, 10).await.unwrap();
        cards.clock.set(midnight(12));
        cards
            .book
            .edit(edit(&card), closing_on(20).unwrap())
            .await
            .unwrap();
        let before = closing(&cards, &card, "2026-01-11").await.unwrap();
        store.rebuild(&Selection::All).await.unwrap();
        assert_eq!(closing(&cards, &card, "2026-01-11").await.unwrap(), before);
        assert_eq!(before.0, "2026-01-20");
    })
    .unwrap();
}

macro_rules! contract {
    ($($behaviour:ident)+) => {
        mod in_memory {
            use super::*;
            use muninn_cards::adapters::memory::MemoryCards;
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
    the_limit_left_follows_what_was_spent
    a_statement_closes_on_its_closing_day
    a_day_change_moves_only_the_open_statement
    another_persons_card_places_no_purchase
);
