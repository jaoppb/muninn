//! Every released event version has a committed record that must decode forever.

use muninn_entries::adapters::sqlite::TagCodec;
use muninn_entries::domain::{Name, TagEvent};
use muninn_shared::store::events::{EventCodec as _, RecordedEvent};

fn decoded(event_type: &str, json: &[u8]) -> Option<TagEvent> {
    let record = RecordedEvent::new(event_type, 1, json);
    TagCodec.decode(record).ok()
}

fn name(text: &str) -> Option<Name> {
    Name::parse(text).ok()
}

#[test]
fn tag_created_v1_decodes() {
    let fixture = include_bytes!("fixtures/entries.TagCreated.v1.json");
    let expected = TagEvent::Created(name("Alimentação").unwrap().into());
    assert_eq!(decoded("entries.TagCreated", fixture), Some(expected));
}

#[test]
fn tag_renamed_v1_decodes() {
    let fixture = include_bytes!("fixtures/entries.TagRenamed.v1.json");
    let expected = TagEvent::Renamed(name("Viagem").unwrap());
    assert_eq!(decoded("entries.TagRenamed", fixture), Some(expected));
}

#[test]
fn tag_archived_and_unarchived_v1_decode() {
    let archived = include_bytes!("fixtures/entries.TagArchived.v1.json");
    let unarchived = include_bytes!("fixtures/entries.TagUnarchived.v1.json");
    assert_eq!(
        decoded("entries.TagArchived", archived),
        Some(TagEvent::Archived)
    );
    assert_eq!(
        decoded("entries.TagUnarchived", unarchived),
        Some(TagEvent::Unarchived)
    );
}

#[test]
fn an_unknown_field_or_version_is_refused() {
    let extra = RecordedEvent::new("entries.TagArchived", 1, br#"{"name":"x"}"#);
    assert!(TagCodec.decode(extra).is_err());
    let extra = RecordedEvent::new("entries.TagCreated", 1, br#"{"name":"x","colour":"red"}"#);
    assert!(TagCodec.decode(extra).is_err());
    let later = RecordedEvent::new("entries.TagArchived", 2, b"{}");
    assert!(TagCodec.decode(later).is_err());
}
