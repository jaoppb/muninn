//! Every released event version has a committed record that must decode forever.

use muninn_cards::adapters::sqlite::CardCodec;
use muninn_cards::domain::{
    CardDetails, CardEvent, CardLabels, CardName, CreditLimit, Cycle, DayOfMonth, Issuer,
    Registration,
};
use muninn_core::money::{Currency, Money};
use muninn_shared::store::events::{EventCodec as _, RecordedEvent};

fn decoded(event_type: &str, json: &[u8]) -> Option<CardEvent> {
    let record = RecordedEvent::new(event_type, 1, json);
    CardCodec.decode(record).ok()
}

fn details(texts: (&str, &str), limit: (i64, &str), days: (i64, i64)) -> Option<CardDetails> {
    let currency: Currency = limit.1.parse().ok()?;
    let limit = CreditLimit::new(Money::new(limit.0, currency)).ok()?;
    let cycle = Cycle::new(DayOfMonth::new(days.0).ok()?, DayOfMonth::new(days.1).ok()?);
    let name = CardName::parse(texts.0).ok()?;
    let labels = CardLabels::new(name, Issuer::parse(texts.1).ok()?);
    Some(CardDetails::new(labels, limit, cycle))
}

#[test]
fn credit_card_registered_v1_decodes() {
    let fixture = include_bytes!("fixtures/cards.CreditCardRegistered.v1.json");
    let expected = details(("Roxinho", "Nubank"), (500_000, "BRL"), (3, 10)).unwrap();
    let found = decoded("cards.CreditCardRegistered", fixture);
    assert_eq!(
        found,
        Some(CardEvent::Registered(Registration::from(expected)))
    );
}

#[test]
fn credit_card_edited_v1_decodes() {
    let fixture = include_bytes!("fixtures/cards.CreditCardEdited.v1.json");
    let expected = details(("Black", "Itaú"), (1_000_000, "USD"), (31, 7)).unwrap();
    let found = decoded("cards.CreditCardEdited", fixture);
    assert_eq!(found, Some(CardEvent::Edited(expected)));
}

#[test]
fn credit_card_archived_v1_decodes() {
    let fixture = include_bytes!("fixtures/cards.CreditCardArchived.v1.json");
    let found = decoded("cards.CreditCardArchived", fixture);
    assert_eq!(found, Some(CardEvent::Archived));
}

#[test]
fn an_unknown_field_or_version_is_refused() {
    let extra = br#"{"name":"x","issuer":"y","limit":{"minor_units":1,"currency":"BRL"},"closing_day":1,"due_day":2,"colour":"red"}"#;
    assert_eq!(decoded("cards.CreditCardRegistered", extra), None);
    assert_eq!(decoded("cards.CreditCardArchived", br#"{"a":1}"#), None);
    let later = RecordedEvent::new("cards.CreditCardArchived", 2, b"{}");
    assert!(CardCodec.decode(later).is_err());
}
