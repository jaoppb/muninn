//! The color in the stored events: committed records, and records without one.

use muninn_banks::adapters::sqlite::BankCodec;
use muninn_banks::domain::{BankDetails, BankEvent, BankLabel, BankName, Color, KnownBank};
use muninn_core::icon::Icon;
use muninn_shared::store::events::{EncodedEvent, EventCodec as _, RecordedEvent};

fn decoded(event_type: &str, json: &[u8]) -> Option<BankEvent> {
    let record = RecordedEvent::new(event_type, 1, json);
    BankCodec.decode(record).ok()
}

fn created(icon: Option<&str>, color: Option<&str>) -> Option<BankEvent> {
    let icon = icon.map(Icon::parse).transpose().ok()?;
    let color = color.map(Color::parse).transpose().ok()?;
    let label = BankLabel::new(BankName::parse("Nubank").ok()?, icon);
    let details = BankDetails::new(label.tinted(color), KnownBank::find("nubank"));
    Some(BankEvent::Created(details))
}

#[test]
fn a_creation_keeps_its_color() {
    let fixture = include_bytes!("fixtures/banks.BankCreated.v1.color.json");
    let found = decoded("banks.BankCreated", fixture);
    assert_eq!(found, created(Some("brand-nubank"), Some("purple")));
}

#[test]
fn a_creation_without_a_color_decodes_with_none() {
    let fixture = include_bytes!("fixtures/banks.BankCreated.v1.json");
    let found = decoded("banks.BankCreated", fixture);
    assert_eq!(found, created(Some("brand-nubank"), None));
}

#[test]
fn a_change_of_color_of_version_1_decodes() {
    let fixture = include_bytes!("fixtures/banks.BankColorChanged.v1.json");
    let expected = BankEvent::ColorChanged(Color::parse("green").ok());
    assert_eq!(decoded("banks.BankColorChanged", fixture), Some(expected));
}

#[test]
fn no_color_is_absent_from_the_record() {
    let cleared = BankCodec.encode(&BankEvent::ColorChanged(None)).unwrap();
    let expected = EncodedEvent::new("banks.BankColorChanged", 1, b"{}".to_vec());
    assert_eq!(cleared, expected);
}

#[test]
fn an_unknown_color_or_a_hex_value_is_refused() {
    let hex = br##"{"color":"#ffffff"}"##;
    assert_eq!(decoded("banks.BankColorChanged", hex), None);
    let unknown = br#"{"name":"x","color":"gold"}"#;
    assert_eq!(decoded("banks.BankCreated", unknown), None);
}
