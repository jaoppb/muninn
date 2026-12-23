//! The icon in the stored events: committed records of each version, and the brand a version 1
//! creation gets from its name.

use muninn_entries::adapters::sqlite::{PlaceCodec, SourceCodec, TagCodec};
use muninn_entries::domain::{Icon, ItemEvent, Label, Name};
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

fn label(name: &str, icon: Option<&str>) -> Option<Label> {
    let icon = icon.map(Icon::parse).transpose().ok()?;
    Some(Label::new(Name::parse(name).ok()?, icon))
}

fn created(name: &str, icon: Option<&str>) -> Option<ItemEvent> {
    label(name, icon).map(ItemEvent::Created)
}

#[test]
fn a_creation_of_version_2_keeps_its_icon() {
    let records: [(&str, &[u8], &str, &str); 3] = [
        (
            "entries.TagCreated",
            fixture!("entries.TagCreated.v2"),
            "Mercado",
            "supermarket",
        ),
        (
            "entries.PlaceCreated",
            fixture!("entries.PlaceCreated.v2"),
            "Padaria",
            "bakery",
        ),
        (
            "entries.SourceCreated",
            fixture!("entries.SourceCreated.v2"),
            "Firma",
            "work",
        ),
    ];
    for (event_type, json, name, icon) in records {
        assert_eq!(decoded(event_type, 2, json), created(name, Some(icon)));
    }
}

#[test]
fn a_change_of_icon_of_version_1_decodes() {
    let records: [(&str, &[u8], &str); 3] = [
        (
            "entries.TagIconChanged",
            fixture!("entries.TagIconChanged.v1"),
            "supermarket",
        ),
        (
            "entries.PlaceIconChanged",
            fixture!("entries.PlaceIconChanged.v1"),
            "bakery",
        ),
        (
            "entries.SourceIconChanged",
            fixture!("entries.SourceIconChanged.v1"),
            "work",
        ),
    ];
    for (event_type, json, icon) in records {
        let expected = ItemEvent::IconChanged(Icon::parse(icon).ok());
        assert_eq!(decoded(event_type, 1, json), Some(expected));
    }
}

#[test]
fn no_icon_is_absent_from_the_record() {
    let cleared = TagCodec.encode(&ItemEvent::IconChanged(None)).unwrap();
    let expected = EncodedEvent::new("entries.TagIconChanged", 1, b"{}".to_vec());
    assert_eq!(cleared, expected);
    let event = created("Nubank", None).unwrap();
    let json = br#"{"name":"Nubank"}"#.to_vec();
    let expected = EncodedEvent::new("entries.TagCreated", 2, json);
    assert_eq!(TagCodec.encode(&event).unwrap(), expected);
}

const BRANDED: [(&str, &str); 16] = [
    ("Banco do Brasil", "brand-banco-do-brasil"),
    ("BB", "brand-banco-do-brasil"),
    ("Bradesco", "brand-bradesco"),
    ("Banco Bradesco", "brand-bradesco"),
    ("Flash", "brand-flash"),
    ("iCloud", "brand-icloud"),
    ("Inter", "brand-inter"),
    ("Banco Inter", "brand-inter"),
    ("Itaú", "brand-itau"),
    ("banco  ITAÚ", "brand-itau"),
    ("Itaú Unibanco", "brand-itau"),
    ("Netflix", "brand-netflix"),
    ("Nubank", "brand-nubank"),
    ("Nu", "brand-nubank"),
    ("Nu Bank", "brand-nubank"),
    ("Spotify", "brand-spotify"),
];

fn check_brand(kind: &str, name: &str, brand: &str) {
    let event_type = format!("entries.{kind}Created");
    let json = format!(r#"{{"name":"{name}"}}"#);
    let found = decoded(&event_type, 1, json.as_bytes());
    assert_eq!(found, created(name, Some(brand)), "{kind} {name}");
}

#[test]
fn a_creation_of_version_1_gets_the_brand_its_name_answered_to() {
    for (name, brand) in BRANDED {
        check_brand("Tag", name, brand);
        check_brand("Place", name, brand);
        check_brand("Source", name, brand);
    }
}

#[test]
fn another_name_of_version_1_gets_no_icon() {
    let json = r#"{"name":"Nubank Cartão"}"#.as_bytes();
    let found = decoded("entries.PlaceCreated", 1, json);
    assert_eq!(found, created("Nubank Cartão", None));
}

#[test]
fn an_unknown_key_field_or_version_is_refused() {
    let unknown = br#"{"name":"x","icon":"landmark"}"#;
    assert_eq!(decoded("entries.TagCreated", 2, unknown), None);
    assert_eq!(
        decoded("entries.TagIconChanged", 1, br#"{"icon":"x"}"#),
        None
    );
    assert_eq!(
        decoded("entries.TagIconChanged", 1, br#"{"name":"x"}"#),
        None
    );
    assert_eq!(
        decoded("entries.TagCreated", 1, br#"{"name":"x","icon":"star"}"#),
        None
    );
    assert_eq!(decoded("entries.TagCreated", 3, br#"{"name":"x"}"#), None);
}
