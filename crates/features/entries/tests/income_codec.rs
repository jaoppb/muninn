//! Every released version of the income events has a committed record that must decode forever.

use muninn_core::Uuid;
use muninn_core::money::{Currency, Money};
use muninn_entries::adapters::sqlite::IncomeCodec;
use muninn_entries::domain::{
    AccountId, Amount, Description, EntryDetails, EntryEvent, IncomeKind, Note, Posting, SourceId,
    TagId, TagSet,
};
use muninn_shared::store::events::{EventCodec as _, RecordedEvent};

fn decoded(event_type: &str, json: &[u8]) -> Option<EntryEvent<IncomeKind>> {
    let record = RecordedEvent::new(event_type, 1, json);
    IncomeCodec.decode(record).ok()
}

type Outcome<T> = Result<T, Box<dyn std::error::Error>>;

fn typed<T: From<Uuid>>(last: &str) -> Outcome<T> {
    let text = format!("0198c0de-0000-7000-8000-0000000000{last}");
    Ok(T::from(Uuid::parse_str(&text)?))
}

fn details(minor_units: i64, date: &str) -> Outcome<EntryDetails<IncomeKind>> {
    let amount = Amount::new(Money::new(minor_units, Currency::BRL))?;
    let account: AccountId = typed("a1")?;
    let posting = Posting::new(amount, date.parse()?, account);
    let description = Description::new(typed::<SourceId>("b1")?);
    Ok(EntryDetails::new(posting, description))
}

fn full() -> Outcome<EntryDetails<IncomeKind>> {
    let plain = details(4590, "2026-02-03")?;
    let tags = TagSet::new([typed::<TagId>("c1")?])?;
    let described = Description::new(typed::<SourceId>("b1")?)
        .noted(Note::parse("Salário\nde fevereiro")?)
        .tagged(tags);
    Ok(EntryDetails::new(*plain.posting(), described))
}

#[test]
fn income_registered_v1_decodes() {
    let fixture = include_bytes!("fixtures/entries.IncomeRegistered.v1.json");
    let expected = EntryEvent::Registered(full().unwrap());
    assert_eq!(decoded("entries.IncomeRegistered", fixture), Some(expected));
}

#[test]
fn income_amended_and_voided_v1_decode() {
    let amended = include_bytes!("fixtures/entries.IncomeAmended.v1.json");
    let voided = include_bytes!("fixtures/entries.IncomeVoided.v1.json");
    let expected = EntryEvent::Amended(details(100, "2026-02-04").unwrap());
    assert_eq!(decoded("entries.IncomeAmended", amended), Some(expected));
    assert_eq!(
        decoded("entries.IncomeVoided", voided),
        Some(EntryEvent::Voided)
    );
}

#[test]
fn an_unknown_field_or_version_is_refused() {
    let extra = RecordedEvent::new("entries.IncomeVoided", 1, br#"{"why":"x"}"#);
    assert!(IncomeCodec.decode(extra).is_err());
    let fixture = include_str!("fixtures/entries.IncomeAmended.v1.json");
    let coloured = fixture.replacen('{', r#"{"colour":"red","#, 1);
    let extra = RecordedEvent::new("entries.IncomeAmended", 1, coloured.as_bytes());
    assert!(IncomeCodec.decode(extra).is_err());
    let later = RecordedEvent::new("entries.IncomeVoided", 2, b"{}");
    assert!(IncomeCodec.decode(later).is_err());
}
