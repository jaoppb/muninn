//! Every released event version has a committed record that must decode forever.

use muninn_identity::adapters::sqlite::UserCodec;
use muninn_identity::domain::{Email, Locale, Registered, UserEvent};
use muninn_shared::store::events::{EventCodec as _, RecordedEvent};

fn decoded(event_type: &str, json: &[u8]) -> Option<UserEvent> {
    let record = RecordedEvent::new(event_type, 1, json);
    UserCodec.decode(record).ok()
}

fn ana() -> Option<UserEvent> {
    let email = Email::parse("ana@example.org").ok()?;
    let registered = Registered::new(email, Locale::PtBr);
    Some(UserEvent::Registered(registered))
}

#[test]
fn user_registered_v1_decodes() {
    let fixture = include_bytes!("fixtures/identity.UserRegistered.v1.json");
    assert_eq!(decoded("identity.UserRegistered", fixture), ana());
    assert!(ana().is_some());
}

#[test]
fn password_reset_v1_decodes() {
    let fixture = include_bytes!("fixtures/identity.PasswordReset.v1.json");
    assert_eq!(
        decoded("identity.PasswordReset", fixture),
        Some(UserEvent::PasswordReset)
    );
}

#[test]
fn an_unknown_field_or_version_is_refused() {
    let extra = RecordedEvent::new("identity.PasswordReset", 1, br#"{"hash":"x"}"#);
    assert!(UserCodec.decode(extra).is_err());
    let later = RecordedEvent::new("identity.PasswordReset", 2, b"{}");
    assert!(UserCodec.decode(later).is_err());
}
