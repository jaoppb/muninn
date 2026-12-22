//! Every released version of the expense events has a committed record that must decode forever.

use muninn_core::Uuid;
use muninn_core::money::{Currency, Money};
use muninn_entries::adapters::sqlite::ExpenseCodec;
use muninn_entries::domain::{
    AccountId, Amount, Description, EntryDetails, EntryEvent, ExpenseKind, Note, PlaceId, Posting,
    TagId, TagSet,
};
use muninn_shared::store::events::{EventCodec as _, RecordedEvent};

fn decoded(event_type: &str, json: &[u8]) -> Option<EntryEvent<ExpenseKind>> {
    let record = RecordedEvent::new(event_type, 1, json);
    ExpenseCodec.decode(record).ok()
}

fn id<T: From<Uuid>>(last: &str) -> T {
    let text = format!("0198c0de-0000-7000-8000-0000000000{last}");
    T::from(Uuid::parse_str(&text).unwrap())
}

fn details(minor_units: i64, date: &str) -> EntryDetails<ExpenseKind> {
    let money = Money::new(minor_units, Currency::BRL);
    let amount = Amount::new(money).unwrap();
    let account: AccountId = id("a1");
    let posting = Posting::new(amount, date.parse().unwrap(), account);
    EntryDetails::new(posting, Description::new(id::<PlaceId>("b1")))
}

fn full() -> EntryDetails<ExpenseKind> {
    let plain = details(4590, "2026-02-03");
    let tags = TagSet::new([id::<TagId>("c1")]).unwrap();
    let described = Description::new(id::<PlaceId>("b1"))
        .noted(Note::parse("Feira\nda semana").unwrap())
        .tagged(tags);
    EntryDetails::new(*plain.posting(), described)
}

#[test]
fn expense_registered_v1_decodes() {
    let fixture = include_bytes!("fixtures/entries.ExpenseRegistered.v1.json");
    let expected = EntryEvent::Registered(full());
    assert_eq!(
        decoded("entries.ExpenseRegistered", fixture),
        Some(expected)
    );
}

#[test]
fn expense_amended_and_voided_v1_decode() {
    let amended = include_bytes!("fixtures/entries.ExpenseAmended.v1.json");
    let voided = include_bytes!("fixtures/entries.ExpenseVoided.v1.json");
    let expected = EntryEvent::Amended(details(100, "2026-02-04"));
    assert_eq!(decoded("entries.ExpenseAmended", amended), Some(expected));
    assert_eq!(
        decoded("entries.ExpenseVoided", voided),
        Some(EntryEvent::Voided)
    );
}

#[test]
fn an_unknown_field_or_version_is_refused() {
    let extra = RecordedEvent::new("entries.ExpenseVoided", 1, br#"{"why":"x"}"#);
    assert!(ExpenseCodec.decode(extra).is_err());
    let later = RecordedEvent::new("entries.ExpenseVoided", 2, b"{}");
    assert!(ExpenseCodec.decode(later).is_err());
}
