//! The color in the stored events: registration takes it in place, a change is its own event.

use muninn_cards::adapters::sqlite::CardCodec;
use muninn_cards::domain::{
    BankId, CardBank, CardDetails, CardEvent, CardLabels, CardName, Color, CreditLimit, Cycle,
    DayOfMonth, Registration,
};
use muninn_core::Uuid;
use muninn_core::money::{Currency, Money};
use muninn_shared::store::events::{EncodedEvent, EventCodec as _, RecordedEvent};

const REGISTERED: &str = "cards.CreditCardRegistered";
const CHANGED: &str = "cards.CreditCardColorChanged";

fn decoded(event_type: &str, version: u32, json: &[u8]) -> Option<CardEvent> {
    let record = RecordedEvent::new(event_type, version, json);
    CardCodec.decode(record).ok()
}

fn details() -> Option<CardDetails> {
    let limit = CreditLimit::new(Money::new(500_000, Currency::BRL)).ok()?;
    let cycle = Cycle::new(DayOfMonth::new(3).ok()?, DayOfMonth::new(10).ok()?);
    let name = CardName::parse("Roxinho").ok()?;
    let bank = Uuid::parse_str("0198c0de-0000-7000-8000-0000000000b1").ok()?;
    let labels = CardLabels::new(name, CardBank::new(BankId::from(bank)));
    Some(CardDetails::new(labels, limit, cycle))
}

fn registered(color: Option<&str>) -> Option<CardEvent> {
    let color = color.map(Color::parse).transpose().ok()?;
    let registration = Registration::from(details()?).tinted(color);
    Some(CardEvent::Registered(registration))
}

#[test]
fn a_registration_with_a_color_decodes_and_is_written_back() {
    let fixture = include_bytes!("fixtures/cards.CreditCardRegistered.v1.color.json");
    let found = decoded(REGISTERED, 1, fixture);
    assert_eq!(found, registered(Some("orange")));
    let written = CardCodec.encode(&found.unwrap()).unwrap();
    let expected = fixture.trim_ascii_end().to_vec();
    assert_eq!(written, EncodedEvent::new(REGISTERED, 1, expected));
}

#[test]
fn a_registration_without_a_color_decodes_with_none() {
    let fixture = include_bytes!("fixtures/cards.CreditCardRegistered.v1.json");
    assert_eq!(decoded(REGISTERED, 1, fixture), registered(None));
}

#[test]
fn a_change_of_color_of_version_1_decodes() {
    let fixture = include_bytes!("fixtures/cards.CreditCardColorChanged.v1.json");
    let expected = CardEvent::ColorChanged(Color::parse("teal").ok());
    assert_eq!(decoded(CHANGED, 1, fixture), Some(expected));
}

#[test]
fn a_cleared_color_is_absent_from_the_record() {
    let cleared = CardCodec.encode(&CardEvent::ColorChanged(None)).unwrap();
    assert_eq!(cleared, EncodedEvent::new(CHANGED, 1, b"{}".to_vec()));
}

#[test]
fn an_unknown_color_or_a_hex_value_is_refused() {
    assert_eq!(decoded(CHANGED, 1, br##"{"color":"#ffffff"}"##), None);
    assert_eq!(decoded(CHANGED, 1, br#"{"color":"gold"}"#), None);
}
