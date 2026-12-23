//! Names and the life of a tag.

use muninn_core::event_store::Aggregate as _;
use muninn_entries::domain::{Name, Tag, TagError, TagEvent, TagState};

fn name(text: &str) -> Option<Name> {
    Name::parse(text).ok()
}

#[test]
fn names_that_differ_only_in_case_accents_and_spaces_share_a_key() {
    let shown = name("Educação Física").unwrap();
    for other in [
        "educacao fisica",
        "  EDUCAÇÃO   FÍSICA ",
        "Educac\u{327}a\u{303}o Fi\u{301}sica",
    ] {
        assert_eq!(name(other).unwrap().key(), shown.key(), "{other}");
    }
    assert_ne!(name("Educa").unwrap().key(), shown.key());
}

#[test]
fn a_name_is_shown_trimmed_with_single_spaces_and_composed() {
    assert_eq!(
        name("  Pa\u{303}o   de queijo ").unwrap().as_str(),
        "Pão de queijo"
    );
}

#[test]
fn a_name_has_one_to_fifty_characters_and_no_control_character() {
    assert!(Name::parse(&"é".repeat(50)).is_ok());
    assert!(Name::parse(&"e\u{301}".repeat(50)).is_ok());
    assert!(Name::parse("🍕").is_ok());
    for refused in ["", "   ", "a\tb", "a\nb", "a\u{0}b"] {
        assert!(Name::parse(refused).is_err(), "{refused:?}");
    }
    assert!(Name::parse(&"a".repeat(51)).is_err());
}

#[test]
fn a_tag_is_created_renamed_archived_and_brought_back() {
    let events = [
        TagEvent::Created(name("Casa").unwrap().into()),
        TagEvent::Archived,
        TagEvent::Renamed(name("Lar").unwrap()),
        TagEvent::Unarchived,
    ];
    let tag = Tag::fold(&events).unwrap().unwrap();
    assert_eq!(tag.name().as_str(), "Lar");
    assert_eq!(tag.state(), TagState::Active);
}

#[test]
fn a_change_the_state_does_not_allow_is_refused() {
    let tag = Tag::new(name("Casa").unwrap());
    assert_eq!(
        tag.clone().after(&TagEvent::Unarchived),
        Err(TagError::NotArchived)
    );
    let archived = tag.after(&TagEvent::Archived).unwrap();
    assert_eq!(
        archived.after(&TagEvent::Archived),
        Err(TagError::AlreadyArchived)
    );
    assert_eq!(Tag::fold(&[TagEvent::Archived]), Err(TagError::Uncreated));
}
