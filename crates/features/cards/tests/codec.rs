//! Every released event version has a committed record that must decode forever.

use muninn_cards::adapters::sqlite::CardCodec;
use muninn_cards::domain::{
    BankId, CardBank, CardDetails, CardEvent, CardLabels, CardName, CreditLimit, Cycle, DayOfMonth,
    LastFour, ProductKey, Registration, Revision,
};
use muninn_core::Uuid;
use muninn_core::money::{Currency, Money};
use muninn_shared::store::events::{EventCodec as _, RecordedEvent};

fn decoded(event_type: &str, json: &[u8]) -> Option<CardEvent> {
    versioned(event_type, 1, json)
}

fn versioned(event_type: &str, version: u32, json: &[u8]) -> Option<CardEvent> {
    let record = RecordedEvent::new(event_type, version, json);
    CardCodec.decode(record).ok()
}

const BANK: &str = "0198c0de-0000-7000-8000-0000000000b1";

fn bank() -> Option<CardBank> {
    Some(CardBank::new(BankId::from(Uuid::parse_str(BANK).ok()?)))
}

fn carded(found: Option<CardBank>, product: &str, digits: &str) -> Option<CardBank> {
    let product = ProductKey::parse(product).ok()?;
    let digits = LastFour::parse(digits).ok()?;
    Some(found?.as_product(Some(product)).ending(Some(digits)))
}

fn details(texts: (&str, CardBank), limit: (i64, &str), days: (i64, i64)) -> Option<CardDetails> {
    let currency: Currency = limit.1.parse().ok()?;
    let limit = CreditLimit::new(Money::new(limit.0, currency)).ok()?;
    let cycle = Cycle::new(DayOfMonth::new(days.0).ok()?, DayOfMonth::new(days.1).ok()?);
    let name = CardName::parse(texts.0).ok()?;
    let labels = CardLabels::new(name, texts.1);
    Some(CardDetails::new(labels, limit, cycle))
}

#[test]
fn credit_card_registered_v1_decodes() {
    let fixture = include_bytes!("fixtures/cards.CreditCardRegistered.v1.json");
    let expected = details(("Roxinho", bank().unwrap()), (500_000, "BRL"), (3, 10)).unwrap();
    let found = decoded("cards.CreditCardRegistered", fixture);
    assert_eq!(
        found,
        Some(CardEvent::Registered(Registration::from(expected)))
    );
}

#[test]
fn credit_card_edited_v1_decodes() {
    let fixture = include_bytes!("fixtures/cards.CreditCardEdited.v1.json");
    let expected = details(("Black", bank().unwrap()), (1_000_000, "USD"), (31, 7)).unwrap();
    let found = decoded("cards.CreditCardEdited", fixture);
    assert_eq!(found, Some(CardEvent::Edited(Revision::new(expected))));
}

#[test]
fn credit_card_edited_v2_states_the_day_it_was_made() {
    let fixture = include_bytes!("fixtures/cards.CreditCardEdited.v2.json");
    let expected = details(("Black", bank().unwrap()), (1_000_000, "USD"), (31, 7)).unwrap();
    let revision = Revision::new(expected).dated("2027-03-01".parse().unwrap());
    let found = versioned("cards.CreditCardEdited", 2, fixture);
    assert_eq!(found, Some(CardEvent::Edited(revision)));
}

#[test]
fn a_registration_with_a_product_and_last_four_digits_decodes() {
    let fixture = include_bytes!("fixtures/cards.CreditCardRegistered.v1.product.json");
    let held = carded(bank(), "ultravioleta", "0042").unwrap();
    let expected = details(("Roxinho", held), (500_000, "BRL"), (3, 10)).unwrap();
    let found = decoded("cards.CreditCardRegistered", fixture);
    assert_eq!(
        found,
        Some(CardEvent::Registered(Registration::from(expected)))
    );
}

#[test]
fn an_edit_with_a_product_and_last_four_digits_decodes() {
    let fixture = include_bytes!("fixtures/cards.CreditCardEdited.v1.product.json");
    let held = carded(bank(), "the-one", "9999").unwrap();
    let expected = details(("Black", held), (1_000_000, "USD"), (31, 7)).unwrap();
    let found = decoded("cards.CreditCardEdited", fixture);
    assert_eq!(found, Some(CardEvent::Edited(Revision::new(expected))));
}

#[test]
fn a_record_with_a_typed_issuer_or_wrong_digits_is_refused() {
    let typed = br#"{"name":"x","issuer":"y","limit":{"minor_units":1,"currency":"BRL"},"closing_day":1,"due_day":2}"#;
    let five = br#"{"name":"x","bank_id":"0198c0de-0000-7000-8000-0000000000b1","last_four":"12345","limit":{"minor_units":1,"currency":"BRL"},"closing_day":1,"due_day":2}"#;
    assert_eq!(decoded("cards.CreditCardRegistered", typed), None);
    assert_eq!(decoded("cards.CreditCardRegistered", five), None);
}

#[test]
fn credit_card_archived_v1_decodes() {
    let fixture = include_bytes!("fixtures/cards.CreditCardArchived.v1.json");
    let found = decoded("cards.CreditCardArchived", fixture);
    assert_eq!(found, Some(CardEvent::Archived));
}

#[test]
fn an_unknown_field_or_version_is_refused() {
    let extra = br#"{"name":"x","bank_id":"0198c0de-0000-7000-8000-0000000000b1","limit":{"minor_units":1,"currency":"BRL"},"closing_day":1,"due_day":2,"colour":"red"}"#;
    assert_eq!(decoded("cards.CreditCardRegistered", extra), None);
    assert_eq!(decoded("cards.CreditCardArchived", br#"{"a":1}"#), None);
    let later = RecordedEvent::new("cards.CreditCardArchived", 2, b"{}");
    assert!(CardCodec.decode(later).is_err());
}
