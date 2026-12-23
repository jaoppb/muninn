//! Every released event version of places and sources has a committed record that must decode
//! forever.

use muninn_entries::adapters::sqlite::{PlaceCodec, SourceCodec};
use muninn_entries::domain::{ItemEvent, Name};
use muninn_shared::store::events::{EventCodec, RecordedEvent};

macro_rules! fixture {
    ($name:literal) => {
        (
            $name,
            include_bytes!(concat!("fixtures/", $name, ".v1.json")),
        )
    };
}

fn check(codec: &impl EventCodec<ItemEvent>, records: [(&str, &[u8]); 4]) {
    let named = |text: &str| Name::parse(text).ok();
    let expected = [
        named("Alimentação").map(|name| ItemEvent::Created(name.into())),
        named("Viagem").map(ItemEvent::Renamed),
        Some(ItemEvent::Archived),
        Some(ItemEvent::Unarchived),
    ];
    for ((event_type, json), event) in records.into_iter().zip(expected) {
        let record = RecordedEvent::new(event_type, 1, json);
        assert_eq!(codec.decode(record).ok(), event);
    }
}

#[test]
fn place_events_v1_decode() {
    let records: [(&str, &[u8]); 4] = [
        fixture!("entries.PlaceCreated"),
        fixture!("entries.PlaceRenamed"),
        fixture!("entries.PlaceArchived"),
        fixture!("entries.PlaceUnarchived"),
    ];
    check(&PlaceCodec, records);
}

#[test]
fn source_events_v1_decode() {
    let records: [(&str, &[u8]); 4] = [
        fixture!("entries.SourceCreated"),
        fixture!("entries.SourceRenamed"),
        fixture!("entries.SourceArchived"),
        fixture!("entries.SourceUnarchived"),
    ];
    check(&SourceCodec, records);
}

#[test]
fn a_record_of_another_kind_is_refused() {
    let tag = RecordedEvent::new("entries.TagArchived", 1, b"{}");
    assert!(PlaceCodec.decode(tag).is_err());
}
