//! The icon in the stored events: registration takes it in place, a change is its own event.

use muninn_cards::adapters::sqlite::CardCodec;
use muninn_cards::domain::{
    BankId, CardBank, CardDetails, CardEvent, CardLabels, CardName, CreditLimit, Cycle, DayOfMonth,
    Icon, Registration,
};
use muninn_core::Uuid;
use muninn_core::money::{Currency, Money};
use muninn_shared::store::events::{EncodedEvent, EventCodec as _, RecordedEvent};

const REGISTERED: &str = "cards.CreditCardRegistered";
const CHANGED: &str = "cards.CreditCardIconChanged";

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

fn registered(icon: Option<&str>) -> Option<CardEvent> {
    let icon = icon.map(Icon::parse).transpose().ok()?;
    let registration = Registration::from(details()?).drawn(icon);
    Some(CardEvent::Registered(registration))
}

#[test]
fn a_registration_with_an_icon_decodes_and_is_written_back() {
    let fixture = include_bytes!("fixtures/cards.CreditCardRegistered.v1.icon.json");
    let found = decoded(REGISTERED, 1, fixture);
    assert_eq!(found, registered(Some("brand-nubank")));
    let written = CardCodec.encode(&found.unwrap()).unwrap();
    let expected = fixture.trim_ascii_end().to_vec();
    assert_eq!(written, EncodedEvent::new(REGISTERED, 1, expected));
}

#[test]
fn a_registration_without_an_icon_decodes_with_none() {
    let fixture = include_bytes!("fixtures/cards.CreditCardRegistered.v1.json");
    assert_eq!(decoded(REGISTERED, 1, fixture), registered(None));
    let written = CardCodec.encode(&registered(None).unwrap()).unwrap();
    let expected = fixture.trim_ascii_end().to_vec();
    assert_eq!(written, EncodedEvent::new(REGISTERED, 1, expected));
}

#[test]
fn a_change_of_icon_of_version_1_decodes() {
    let fixture = include_bytes!("fixtures/cards.CreditCardIconChanged.v1.json");
    let expected = CardEvent::IconChanged(Icon::parse("wallet").ok());
    assert_eq!(decoded(CHANGED, 1, fixture), Some(expected));
}

#[test]
fn a_cleared_icon_is_absent_from_the_record() {
    let cleared = CardCodec.encode(&CardEvent::IconChanged(None)).unwrap();
    assert_eq!(cleared, EncodedEvent::new(CHANGED, 1, b"{}".to_vec()));
}

#[test]
fn an_unknown_key_field_or_version_is_refused() {
    assert_eq!(decoded(CHANGED, 1, br#"{"icon":"landmark"}"#), None);
    assert_eq!(decoded(CHANGED, 1, br#"{"name":"x"}"#), None);
    assert_eq!(decoded(CHANGED, 2, b"{}"), None);
    let with_icon = include_bytes!("fixtures/cards.CreditCardRegistered.v1.icon.json");
    assert_eq!(decoded("cards.CreditCardEdited", 1, with_icon), None);
}
