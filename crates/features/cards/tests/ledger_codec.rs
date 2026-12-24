//! Every released statement event version has a committed record that must decode forever.

use muninn_cards::adapters::sqlite::LedgerCodec;
use muninn_cards::domain::{
    Carry, DueDate, Funding, LedgerEvent, PayingAccountId, Payment, PaymentId, PaymentKey,
    Settlement,
};
use muninn_core::Uuid;
use muninn_core::money::{Currency, Money};
use muninn_shared::store::events::{EventCodec as _, RecordedEvent};

fn decoded(event_type: &str, json: &[u8]) -> Option<LedgerEvent> {
    let record = RecordedEvent::new(event_type, 1, json);
    LedgerCodec.decode(record).ok()
}

const fn brl(minor_units: i64) -> Money {
    Money::new(minor_units, Currency::BRL)
}

fn uuid(text: &str) -> Option<Uuid> {
    Uuid::parse_str(text).ok()
}

fn payment_id() -> Option<PaymentId> {
    uuid("0198c0de-0000-7000-8000-0000000000f1").map(PaymentId::from)
}

#[test]
fn statement_payment_recorded_v1_decodes() {
    let fixture = include_bytes!("fixtures/cards.StatementPaymentRecorded.v1.json");
    let key = PaymentKey::new(payment_id().unwrap(), "2026-03-10".parse().unwrap());
    let account = PayingAccountId::from(uuid("0198c0de-0000-7000-8000-0000000000a1").unwrap());
    let funding = Funding::new(account, "2026-03-15".parse().unwrap());
    let carry = Carry::new(brl(48_000), brl(50_720));
    let expected = Payment::new(key, funding, Settlement::new(brl(50_000), Some(carry)));
    let found = decoded("cards.StatementPaymentRecorded", fixture);
    assert_eq!(found, Some(LedgerEvent::PaymentRecorded(expected)));
}

#[test]
fn statement_payment_voided_v1_decodes() {
    let fixture = include_bytes!("fixtures/cards.StatementPaymentVoided.v1.json");
    let found = decoded("cards.StatementPaymentVoided", fixture);
    assert_eq!(
        found,
        Some(LedgerEvent::PaymentVoided(payment_id().unwrap()))
    );
}

#[test]
fn statement_due_date_changed_v1_decodes() {
    let fixture = include_bytes!("fixtures/cards.StatementDueDateChanged.v1.json");
    let closing = "2026-03-10".parse().unwrap();
    let change = DueDate::new(closing, "2026-03-21".parse().unwrap());
    let found = decoded("cards.StatementDueDateChanged", fixture);
    assert_eq!(found, Some(LedgerEvent::DueDateChanged(change)));
}

#[test]
fn an_unknown_field_or_version_is_refused() {
    let extra = br#"{"closing":"2026-03-10","due":"2026-03-21","why":"x"}"#;
    assert_eq!(decoded("cards.StatementDueDateChanged", extra), None);
    let later = RecordedEvent::new("cards.StatementPaymentVoided", 2, b"{}");
    assert!(LedgerCodec.decode(later).is_err());
}
