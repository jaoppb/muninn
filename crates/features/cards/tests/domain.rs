//! The rules of names, limits, days and of the card itself.

use muninn_cards::domain::{
    BankId, CardBank, CardDetails, CardError, CardEvent, CardLabels, CardName, CardState,
    CreditCard, CreditLimit, Cycle, DayOfMonth, Icon, LastFour, ProductKey, Registration, Revision,
};
use muninn_core::Uuid;
use muninn_core::event_store::Aggregate as _;
use muninn_core::money::{Currency, Money};

fn name(text: &str) -> Option<CardName> {
    CardName::parse(text).ok()
}

fn limit(minor_units: i64, currency: Currency) -> Option<CreditLimit> {
    CreditLimit::new(Money::new(minor_units, currency)).ok()
}

fn cycle() -> Option<Cycle> {
    Some(Cycle::new(
        DayOfMonth::new(3).ok()?,
        DayOfMonth::new(10).ok()?,
    ))
}

fn details(called: &str, currency: Currency) -> Option<CardDetails> {
    let bank = CardBank::new(BankId::from(Uuid::from_u128(1)));
    let limit = limit(500_000, currency)?;
    let labels = CardLabels::new(name(called)?, bank);
    Some(CardDetails::new(labels, limit, cycle()?))
}

fn card() -> Option<CreditCard> {
    Some(CreditCard::new(details("Nubank", Currency::BRL)?))
}

#[test]
fn a_name_is_trimmed_and_holds_1_to_100_characters() {
    assert_eq!(name("  Gold  ").unwrap().as_str(), "Gold");
    assert_eq!(
        name(&"é".repeat(100)).unwrap().as_str().chars().count(),
        100
    );
    for refused in ["", "   ", "a\nb", &"a".repeat(101)] {
        assert!(CardName::parse(refused).is_err(), "{refused:?}");
    }
}

#[test]
fn a_name_holding_a_card_number_is_refused() {
    for refused in [
        "4111111111111111",
        "Nu 4111 1111 1111 1111",
        "4111-1111-1111-1",
        "card 41111111111111111111",
    ] {
        assert!(CardName::parse(refused).is_err(), "{refused:?}");
    }
    for taken in ["Card 123456789012", "4111 1111 gold 1111 1111", "Nu 2026"] {
        assert!(CardName::parse(taken).is_ok(), "{taken:?}");
    }
}

#[test]
fn the_last_four_digits_are_exactly_4_ascii_digits() {
    assert_eq!(LastFour::parse("0042").unwrap().as_str(), "0042");
    for refused in ["", "123", "12345", "12a4", " 1234", "１２３４"] {
        assert!(LastFour::parse(refused).is_err(), "{refused:?}");
    }
}

#[test]
fn a_product_key_is_short_lower_case_and_hyphens() {
    assert_eq!(ProductKey::parse("the-one").unwrap().as_str(), "the-one");
    for refused in ["", "The One", &"a".repeat(51)] {
        assert!(ProductKey::parse(refused).is_err(), "{refused:?}");
    }
}

#[test]
fn a_day_of_month_is_from_1_to_31() {
    assert!(DayOfMonth::new(1).is_ok());
    assert_eq!(DayOfMonth::new(31).unwrap().get(), 31);
    for refused in [0, 32, -1] {
        assert!(DayOfMonth::new(refused).is_err(), "{refused}");
    }
}

#[test]
fn a_limit_is_above_zero() {
    assert!(limit(1, Currency::BRL).is_some());
    for refused in [0, -1] {
        assert!(limit(refused, Currency::BRL).is_none(), "{refused}");
    }
}

#[test]
fn a_history_folds_into_the_edited_and_archived_card() {
    let events = [
        CardEvent::Registered(details("Nubank", Currency::BRL).unwrap().into()),
        CardEvent::Edited(Revision::new(details("Outro", Currency::BRL).unwrap())),
        CardEvent::Archived,
    ];
    let folded = CreditCard::fold(&events).unwrap().unwrap();
    assert_eq!(folded.details().name().as_str(), "Outro");
    assert_eq!(folded.state(), CardState::Archived);
}

#[test]
fn the_same_values_again_are_no_change() {
    let same = details("Nubank", Currency::BRL).unwrap();
    assert_eq!(card().unwrap().edit(same), Ok(None));
}

#[test]
fn the_currency_of_a_card_never_changes() {
    let dollars = details("Nubank", "USD".parse().unwrap()).unwrap();
    let outcome = card().unwrap().edit(dollars);
    assert_eq!(outcome, Err(CardError::CurrencyMismatch));
}

#[test]
fn an_archived_card_refuses_every_change() {
    let archived = card().unwrap().after(&CardEvent::Archived).unwrap();
    let wanted = details("Outro", Currency::BRL).unwrap();
    assert_eq!(archived.edit(wanted), Err(CardError::Archived));
    assert_eq!(archived.archive(), Err(CardError::Archived));
}

#[test]
fn an_edit_keeps_the_icon() {
    let registration = Registration::from(details("Nubank", Currency::BRL).unwrap());
    let events = [
        CardEvent::Registered(registration.drawn(Icon::parse("wallet").ok())),
        CardEvent::Edited(Revision::new(details("Outro", Currency::BRL).unwrap())),
    ];
    let folded = CreditCard::fold(&events).unwrap().unwrap();
    assert_eq!(folded.icon(), Icon::parse("wallet").ok());
}

#[test]
fn an_archived_card_still_changes_its_icon() {
    let archived = card().unwrap().after(&CardEvent::Archived).unwrap();
    let star = Icon::parse("star").ok();
    let event = archived.change_icon(star).unwrap();
    assert_eq!(archived.after(&event).unwrap().icon(), star);
    assert_eq!(card().unwrap().change_icon(None), None);
}

#[test]
fn a_history_must_start_with_one_registration() {
    let archived = [CardEvent::Archived];
    assert_eq!(CreditCard::fold(&archived), Err(CardError::Unregistered));
    let registered = CardEvent::Registered(details("Nubank", Currency::BRL).unwrap().into());
    let twice = [registered.clone(), registered];
    assert_eq!(CreditCard::fold(&twice), Err(CardError::RegisteredTwice));
}

#[test]
fn debug_prints_neither_the_name_nor_the_issuer() {
    let printed = format!("{:?}", details("Segredo", Currency::BRL).unwrap());
    assert!(!printed.contains("Segredo"), "{printed}");
    assert!(!printed.contains("Inter"), "{printed}");
}
