//! The color in the stored events: committed records, and records without one.

use muninn_accounts::adapters::sqlite::AccountCodec;
use muninn_accounts::domain::{AccountEvent, Color};
use muninn_shared::store::events::{EncodedEvent, EventCodec as _, RecordedEvent};

const OPENED: &str = "accounts.BankAccountOpened";
const CHANGED: &str = "accounts.BankAccountColorChanged";

fn decoded(event_type: &str, version: u32, json: &[u8]) -> Option<AccountEvent> {
    let record = RecordedEvent::new(event_type, version, json);
    AccountCodec.decode(record).ok()
}

/// The color of an opening, `None` when the record does not decode to one.
fn color_of(event: Option<AccountEvent>) -> Option<String> {
    match event? {
        AccountEvent::Opened(details) => {
            Some(details.color().map_or("none", Color::key).to_owned())
        }
        _ => None,
    }
}

#[test]
fn an_opening_keeps_its_color() {
    let fixture = include_bytes!("fixtures/accounts.BankAccountOpened.v2.color.json");
    let found = decoded(OPENED, 2, fixture);
    assert_eq!(color_of(found).as_deref(), Some("teal"));
}

#[test]
fn an_opening_without_a_color_decodes_with_none() {
    let second = include_bytes!("fixtures/accounts.BankAccountOpened.v2.json");
    assert_eq!(
        color_of(decoded(OPENED, 2, second)).as_deref(),
        Some("none")
    );
    let first = include_bytes!("fixtures/accounts.BankAccountOpened.v1.json");
    assert_eq!(color_of(decoded(OPENED, 1, first)).as_deref(), Some("none"));
}

#[test]
fn a_change_of_color_of_version_1_decodes() {
    let fixture = include_bytes!("fixtures/accounts.BankAccountColorChanged.v1.json");
    let expected = AccountEvent::ColorChanged(Color::parse("purple").ok());
    assert_eq!(decoded(CHANGED, 1, fixture), Some(expected));
}

#[test]
fn no_color_is_absent_from_the_record() {
    let cleared = AccountCodec
        .encode(&AccountEvent::ColorChanged(None))
        .unwrap();
    assert_eq!(cleared, EncodedEvent::new(CHANGED, 1, b"{}".to_vec()));
}

#[test]
fn an_unknown_color_or_a_hex_value_is_refused() {
    assert_eq!(decoded(CHANGED, 1, br##"{"color":"#ffffff"}"##), None);
    assert_eq!(decoded(CHANGED, 1, br#"{"color":"gold"}"#), None);
}
