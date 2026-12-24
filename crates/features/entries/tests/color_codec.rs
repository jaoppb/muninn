//! The color in the stored events: committed records of each kind, and records without one.

use muninn_entries::adapters::sqlite::{PlaceCodec, SourceCodec, TagCodec};
use muninn_entries::domain::{Color, Icon, ItemEvent, Label, Name};
use muninn_shared::store::events::{EncodedEvent, EventCodec, RecordedEvent};

macro_rules! fixture {
    ($name:literal) => {
        include_bytes!(concat!("fixtures/", $name, ".json"))
    };
}

fn decoded(event_type: &str, version: u32, json: &[u8]) -> Option<ItemEvent> {
    let record = RecordedEvent::new(event_type, version, json);
    match event_type.split_once('.')?.1 {
        name if name.starts_with("Tag") => TagCodec.decode(record).ok(),
        name if name.starts_with("Place") => PlaceCodec.decode(record).ok(),
        _ => SourceCodec.decode(record).ok(),
    }
}

fn created(name: &str, icon: Option<&str>, color: Option<&str>) -> Option<ItemEvent> {
    let icon = icon.map(Icon::parse).transpose().ok()?;
    let color = color.map(Color::parse).transpose().ok()?;
    let label = Label::new(Name::parse(name).ok()?, icon);
    Some(ItemEvent::Created(label.tinted(color)))
}

#[test]
fn a_creation_keeps_its_color() {
    let tag = decoded(
        "entries.TagCreated",
        2,
        fixture!("entries.TagCreated.v2.color"),
    );
    assert_eq!(tag, created("Mercado", Some("supermarket"), Some("teal")));
    let place = fixture!("entries.PlaceCreated.v2.color");
    let place = decoded("entries.PlaceCreated", 2, place);
    assert_eq!(place, created("Padaria", None, Some("amber")));
    let source = fixture!("entries.SourceCreated.v2.color");
    let source = decoded("entries.SourceCreated", 2, source);
    assert_eq!(source, created("Firma", Some("work"), Some("pink")));
}

#[test]
fn a_change_of_color_of_version_1_decodes() {
    let records: [(&str, &[u8], &str); 3] = [
        (
            "entries.TagColorChanged",
            fixture!("entries.TagColorChanged.v1"),
            "teal",
        ),
        (
            "entries.PlaceColorChanged",
            fixture!("entries.PlaceColorChanged.v1"),
            "amber",
        ),
        (
            "entries.SourceColorChanged",
            fixture!("entries.SourceColorChanged.v1"),
            "pink",
        ),
    ];
    for (event_type, json, color) in records {
        let expected = ItemEvent::ColorChanged(Color::parse(color).ok());
        assert_eq!(decoded(event_type, 1, json), Some(expected));
    }
}

#[test]
fn a_creation_without_a_color_decodes_with_none() {
    let second = fixture!("entries.TagCreated.v2");
    let second = decoded("entries.TagCreated", 2, second);
    assert_eq!(second, created("Mercado", Some("supermarket"), None));
    let first = decoded("entries.TagCreated", 1, br#"{"name":"Mercado"}"#);
    assert_eq!(first, created("Mercado", None, None));
}

#[test]
fn no_color_is_absent_from_the_record() {
    let cleared = TagCodec.encode(&ItemEvent::ColorChanged(None)).unwrap();
    let expected = EncodedEvent::new("entries.TagColorChanged", 1, b"{}".to_vec());
    assert_eq!(cleared, expected);
    let event = created("Mercado", None, None).unwrap();
    let json = br#"{"name":"Mercado"}"#.to_vec();
    let expected = EncodedEvent::new("entries.TagCreated", 2, json);
    assert_eq!(TagCodec.encode(&event).unwrap(), expected);
}

#[test]
fn an_unknown_color_or_a_hex_value_is_refused() {
    let hex = br##"{"color":"#ffffff"}"##;
    assert_eq!(decoded("entries.TagColorChanged", 1, hex), None);
    let unknown = br#"{"name":"x","color":"gold"}"#;
    assert_eq!(decoded("entries.TagCreated", 2, unknown), None);
    let early = br#"{"name":"x","color":"red"}"#;
    assert_eq!(decoded("entries.TagCreated", 1, early), None);
}
