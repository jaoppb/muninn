//! Every released event version has a committed record that must decode forever.

use muninn_banks::adapters::sqlite::BankCodec;
use muninn_banks::domain::{BankDetails, BankEvent, BankLabel, BankName, KnownBank};
use muninn_core::icon::Icon;
use muninn_shared::store::events::{EventCodec as _, RecordedEvent};

fn decoded(event_type: &str, json: &[u8]) -> Option<BankEvent> {
    let record = RecordedEvent::new(event_type, 1, json);
    BankCodec.decode(record).ok()
}

#[test]
fn bank_created_v1_decodes() {
    let fixture = include_bytes!("fixtures/banks.BankCreated.v1.json");
    let name = BankName::parse("Nubank").unwrap();
    let label = BankLabel::new(name, Some(Icon::parse("brand-nubank").unwrap()));
    let details = BankDetails::new(label, KnownBank::find("nubank"));
    let found = decoded("banks.BankCreated", fixture);
    assert_eq!(found, Some(BankEvent::Created(details)));
}

#[test]
fn bank_renamed_v1_decodes() {
    let fixture = include_bytes!("fixtures/banks.BankRenamed.v1.json");
    let expected = BankEvent::Renamed(BankName::parse("Banco da Vila").unwrap());
    assert_eq!(decoded("banks.BankRenamed", fixture), Some(expected));
}

#[test]
fn bank_archived_and_unarchived_v1_decode() {
    let archived = include_bytes!("fixtures/banks.BankArchived.v1.json");
    let back = include_bytes!("fixtures/banks.BankUnarchived.v1.json");
    let found = decoded("banks.BankArchived", archived);
    assert_eq!(found, Some(BankEvent::Archived));
    let found = decoded("banks.BankUnarchived", back);
    assert_eq!(found, Some(BankEvent::Unarchived));
}

#[test]
fn bank_icon_changed_v1_decodes() {
    let fixture = include_bytes!("fixtures/banks.BankIconChanged.v1.json");
    let expected = BankEvent::IconChanged(Some(Icon::parse("wallet").unwrap()));
    assert_eq!(decoded("banks.BankIconChanged", fixture), Some(expected));
}

#[test]
fn an_unknown_field_known_bank_or_version_is_refused() {
    let extra = br#"{"name":"x","colour":"red"}"#;
    assert_eq!(decoded("banks.BankCreated", extra), None);
    let stranger = br#"{"name":"x","known":"nobody"}"#;
    assert_eq!(decoded("banks.BankCreated", stranger), None);
    assert_eq!(decoded("banks.BankArchived", br#"{"a":1}"#), None);
    let later = RecordedEvent::new("banks.BankArchived", 2, b"{}");
    assert!(BankCodec.decode(later).is_err());
}
