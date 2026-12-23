//! Every released transfer event version has a committed record that must decode forever.

use muninn_accounts::adapters::sqlite::TransferCodec;
use muninn_accounts::domain::{
    Annotation, BankAccountId, Movement, Note, Route, TagId, TagSet, TransferAmount,
    TransferDetails, TransferEvent,
};
use muninn_core::Uuid;
use muninn_core::money::{Currency, Money};
use muninn_shared::store::events::{EventCodec as _, RecordedEvent};

fn decoded(event_type: &str, json: &[u8]) -> Option<TransferEvent> {
    let record = RecordedEvent::new(event_type, 1, json);
    TransferCodec.decode(record).ok()
}

fn identified<I: From<Uuid>>(tail: &str) -> Option<I> {
    let text = format!("0198c0de-0000-7000-8000-0000000000{tail}");
    Uuid::parse_str(&text).ok().map(I::from)
}

fn details() -> Option<TransferDetails> {
    let source: BankAccountId = identified("a1")?;
    let route = Route::new(source, identified("a2")?).ok()?;
    let amount = TransferAmount::new(Money::new(1250, Currency::BRL)).ok()?;
    let movement = Movement::new(route, amount, "2026-03-02".parse().ok()?);
    let tags = TagSet::new([identified::<TagId>("c1")?]).ok()?;
    let annotation = Annotation::new(Note::parse("Aluguel").ok()?, tags);
    Some(TransferDetails::new(movement, annotation))
}

#[test]
fn a_transfer_registered_and_amended_v1_decode() {
    let registered = include_bytes!("fixtures/accounts.TransferRegistered.v1.json");
    let found = decoded("accounts.TransferRegistered", registered);
    assert_eq!(found, Some(TransferEvent::Registered(details().unwrap())));
    let amended = include_bytes!("fixtures/accounts.TransferAmended.v1.json");
    let found = decoded("accounts.TransferAmended", amended);
    assert_eq!(found, Some(TransferEvent::Amended(details().unwrap())));
}

#[test]
fn a_transfer_voided_v1_decodes_and_extra_fields_are_refused() {
    let voided = include_bytes!("fixtures/accounts.TransferVoided.v1.json");
    let found = decoded("accounts.TransferVoided", voided);
    assert_eq!(found, Some(TransferEvent::Voided));
    assert_eq!(decoded("accounts.TransferVoided", br#"{"a":1}"#), None);
}
