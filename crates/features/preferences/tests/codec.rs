//! Every released event version has a committed record that must decode forever.

use muninn_preferences::adapters::sqlite::PreferenceCodec;
use muninn_preferences::domain::PreferenceEvent;
use muninn_shared::store::events::{EventCodec as _, RecordedEvent};

fn decoded(event_type: &str, json: &[u8]) -> Option<PreferenceEvent> {
    let record = RecordedEvent::new(event_type, 1, json);
    PreferenceCodec.decode(record).ok()
}

#[test]
fn time_zone_chosen_v1_decodes() {
    let fixture = include_bytes!("fixtures/preferences.TimeZoneChosen.v1.json");
    let zone = "America/Sao_Paulo".parse().unwrap();
    let expected = PreferenceEvent::TimeZoneChosen(zone);
    let found = decoded("preferences.TimeZoneChosen", fixture);
    assert_eq!(found, Some(expected));
}

#[test]
fn time_zone_cleared_v1_decodes() {
    let fixture = include_bytes!("fixtures/preferences.TimeZoneCleared.v1.json");
    let found = decoded("preferences.TimeZoneCleared", fixture);
    assert_eq!(found, Some(PreferenceEvent::TimeZoneCleared));
}

#[test]
fn an_unknown_field_zone_or_version_is_refused() {
    let extra = br#"{"zone":"UTC","offset":1}"#;
    assert_eq!(decoded("preferences.TimeZoneChosen", extra), None);
    let stranger = br#"{"zone":"Mars/Olympus"}"#;
    assert_eq!(decoded("preferences.TimeZoneChosen", stranger), None);
    assert_eq!(decoded("preferences.TimeZoneCleared", br#"{"a":1}"#), None);
    let later = RecordedEvent::new("preferences.TimeZoneCleared", 2, b"{}");
    assert!(PreferenceCodec.decode(later).is_err());
}
