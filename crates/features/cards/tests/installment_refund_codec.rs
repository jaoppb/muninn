//! The installment refund rule in the stored events: registration takes it in place, a change is
//! its own event.

use muninn_cards::adapters::sqlite::CardCodec;
use muninn_cards::domain::CardEvent;
use muninn_core::money::InstallmentRefund;
use muninn_shared::store::events::{EncodedEvent, EventCodec as _, RecordedEvent};

const REGISTERED: &str = "cards.CreditCardRegistered";
const CHANGED: &str = "cards.CreditCardInstallmentRefundChanged";

fn decoded(event_type: &str, json: &[u8]) -> Option<CardEvent> {
    let record = RecordedEvent::new(event_type, 1, json);
    CardCodec.decode(record).ok()
}

fn rule_of(event: Option<CardEvent>) -> Option<InstallmentRefund> {
    match event? {
        CardEvent::Registered(registration) => Some(registration.installment_refund()),
        CardEvent::InstallmentRefundChanged(rule) => Some(rule),
        _ => None,
    }
}

#[test]
fn a_registration_with_a_rule_decodes_and_is_written_back() {
    let fixture = include_bytes!("fixtures/cards.CreditCardRegistered.v1.installment_refund.json");
    let found = decoded(REGISTERED, fixture);
    assert_eq!(rule_of(found.clone()), Some(InstallmentRefund::CancelLast));
    let written = CardCodec.encode(&found.unwrap()).unwrap();
    let expected = fixture.trim_ascii_end().to_vec();
    assert_eq!(written, EncodedEvent::new(REGISTERED, 1, expected));
}

#[test]
fn a_registration_without_a_rule_credits() {
    let fixture = include_bytes!("fixtures/cards.CreditCardRegistered.v1.json");
    let found = decoded(REGISTERED, fixture);
    assert_eq!(rule_of(found), Some(InstallmentRefund::Credit));
}

#[test]
fn a_change_of_rule_of_version_1_decodes_and_is_written_back() {
    let fixture = include_bytes!("fixtures/cards.CreditCardInstallmentRefundChanged.v1.json");
    let found = decoded(CHANGED, fixture);
    assert_eq!(rule_of(found.clone()), Some(InstallmentRefund::Spread));
    let written = CardCodec.encode(&found.unwrap()).unwrap();
    let expected = fixture.trim_ascii_end().to_vec();
    assert_eq!(written, EncodedEvent::new(CHANGED, 1, expected));
}

#[test]
fn an_unknown_rule_is_refused() {
    let found = decoded(CHANGED, br#"{"installment_refund":"later"}"#);
    assert_eq!(found, None);
}
