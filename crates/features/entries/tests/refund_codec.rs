//! The stored refund events of version 1.

use muninn_entries::adapters::sqlite::RefundCodec;
use muninn_entries::domain::RefundEvent;
use muninn_shared::store::events::{EncodedEvent, EventCodec as _, RecordedEvent};

const REGISTERED: &str = "entries.RefundRegistered";
const AMENDED: &str = "entries.RefundAmended";
const VOIDED: &str = "entries.RefundVoided";

fn decoded(event_type: &str, json: &[u8]) -> Option<RefundEvent> {
    let record = RecordedEvent::new(event_type, 1, json);
    RefundCodec.decode(record).ok()
}

/// The fixture decoded and written back, beside what was expected.
fn round_trip(event_type: &'static str, fixture: &[u8]) -> Option<(EncodedEvent, EncodedEvent)> {
    let found = decoded(event_type, fixture)?;
    let written = RefundCodec.encode(&found).ok()?;
    let expected = fixture.trim_ascii_end().to_vec();
    Some((written, EncodedEvent::new(event_type, 1, expected)))
}

#[test]
fn a_registration_round_trips() {
    let fixture = include_bytes!("fixtures/entries.RefundRegistered.v1.json");
    let (written, expected) = round_trip(REGISTERED, fixture).unwrap();
    assert_eq!(written, expected);
}

#[test]
fn an_amendment_round_trips() {
    let fixture = include_bytes!("fixtures/entries.RefundAmended.v1.json");
    let (written, expected) = round_trip(AMENDED, fixture).unwrap();
    assert_eq!(written, expected);
}

#[test]
fn a_void_round_trips() {
    let fixture = include_bytes!("fixtures/entries.RefundVoided.v1.json");
    let (written, expected) = round_trip(VOIDED, fixture).unwrap();
    assert_eq!(written, expected);
}

#[test]
fn an_unknown_rule_is_refused() {
    let json = br#"{"refund_id":"0198c0de-0000-7000-8000-0000000000f1","value":{"minor_units":1,"currency":"BRL"},"date":"2026-03-05","posted_on":"2026-03-05","installment_refund":"later"}"#;
    assert_eq!(decoded(AMENDED, json), None);
}
