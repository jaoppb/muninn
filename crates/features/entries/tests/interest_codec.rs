//! The committed record of the choice of the interest tag.

use muninn_core::Uuid;
use muninn_entries::adapters::sqlite::{INTEREST_TAG_CHOSEN, InterestCodec};
use muninn_entries::domain::{InterestEvent, TagId};
use muninn_shared::store::events::{EventCodec, RecordedEvent};

#[test]
fn a_choice_of_version_1_names_its_tag() {
    let json = include_bytes!("fixtures/entries.InterestTagChosen.v1.json");
    let record = RecordedEvent::new(INTEREST_TAG_CHOSEN, 1, json);
    let tag = Uuid::parse_str("0198c0de-0000-7000-8000-0000000000c1").unwrap();
    let decoded = InterestCodec.decode(record).unwrap();
    assert_eq!(decoded, InterestEvent::TagChosen(TagId::from(tag)));
}
