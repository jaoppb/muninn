//! Every released event version has a committed record that must decode forever.

use muninn_core::Uuid;
use muninn_core::calendar::{CalendarDate, Weekday};
use muninn_core::money::{Currency, Money};
use muninn_core::text::Note;
use muninn_recurrences::adapters::sqlite::{EVENT_TYPES, RecurrenceCodec};
use muninn_recurrences::domain::{
    Adjustment, Amount, Boundary, DayOfMonth, FallsOn, Interval, Limit, Method, Occurrence,
    Payment, Period, PlaceId, Plan, Reach, RecurrenceEvent, Rule, SourceId, Span, Spending, TagId,
    TagSet, Terms, Times, Version,
};
use muninn_shared::store::events::{EventCodec as _, RecordedEvent};

#[cfg(test)]
fn decoded(event_type: &str, json: &[u8]) -> Option<RecurrenceEvent> {
    let record = RecordedEvent::new(event_type, 1, json);
    RecurrenceCodec.decode(record).ok()
}

#[cfg(test)]
fn day(text: &str) -> CalendarDate {
    text.parse().unwrap()
}

#[cfg(test)]
fn numbered<T: From<Uuid>>(last: u8) -> T {
    let text = format!("019a0000-0000-7000-8000-00000000000{last}");
    T::from(Uuid::parse_str(&text).unwrap())
}

#[cfg(test)]
fn amount(minor_units: i64) -> Amount {
    Amount::new(Money::new(minor_units, Currency::BRL)).unwrap()
}

#[cfg(test)]
fn stored(event_type: &str, json: &[u8]) -> Option<RecurrenceEvent> {
    let record = RecordedEvent::new(event_type, 2, json);
    RecurrenceCodec.decode(record).ok()
}

#[cfg(test)]
fn period(text: &str) -> Period {
    text.parse().unwrap()
}

#[cfg(test)]
fn declared(reach: Reach) -> RecurrenceEvent {
    let payment = Payment::Spent {
        place: numbered::<PlaceId>(1),
        spending: Spending::Account {
            account: numbered(2),
            method: Method::Pix,
        },
    };
    let tags = TagSet::new([numbered::<TagId>(3)]).unwrap();
    let terms = Terms::new(amount(5000), payment)
        .noted(Note::parse("Rent").unwrap())
        .tagged(tags);
    let falls_on = FallsOn::Day(DayOfMonth::new(10).unwrap());
    let rule = Rule::new(Interval::new(1).unwrap(), falls_on);
    let limit = Limit::Times(Times::new(12).unwrap());
    let span = Span::new(day("2027-01-10"), day("2027-01-10"), Boundary::OldDate);
    RecurrenceEvent::Declared {
        day: day("2027-01-05"),
        reach,
        version: Version::new(span, Plan::new(rule, terms, limit)),
    }
}

#[cfg(test)]
fn edited() -> RecurrenceEvent {
    let payment = Payment::Received {
        source: numbered::<SourceId>(1),
        into: numbered(2),
        method: None,
    };
    let rule = Rule::new(Interval::new(2).unwrap(), FallsOn::Weekday(Weekday::Friday));
    let limit = Limit::Until(day("2027-12-31"));
    let span = Span::new(day("2027-03-01"), day("2027-03-01"), Boundary::NewDate);
    let plan = Plan::new(rule, Terms::new(amount(900), payment), limit);
    RecurrenceEvent::Edited(Version::new(span, plan))
}

#[test]
fn recurrence_declared_v1_decodes() {
    let fixture = include_bytes!("fixtures/recurrences.RecurrenceDeclared.v1.json");
    let found = decoded("recurrences.RecurrenceDeclared", fixture);
    assert_eq!(found, Some(declared(Reach::FromToday)));
}

#[test]
fn recurrence_declared_v2_decodes_with_where_its_occurrences_start() {
    let fixture = include_bytes!("fixtures/recurrences.RecurrenceDeclared.v2.json");
    let found = stored("recurrences.RecurrenceDeclared", fixture);
    assert_eq!(found, Some(declared(Reach::FromStart)));
    assert_eq!(decoded("recurrences.RecurrenceDeclared", fixture), None);
}

#[test]
fn occurrence_confirmed_and_entry_voided_v1_decode() {
    let occurrence = Occurrence::new(period("2027-02"), day("2027-02-15"));
    let entry = numbered(4);
    let fixture = include_bytes!("fixtures/recurrences.OccurrenceConfirmed.v1.json");
    let found = decoded("recurrences.OccurrenceConfirmed", fixture);
    let confirmed = RecurrenceEvent::OccurrenceConfirmed { occurrence, entry };
    assert_eq!(found, Some(confirmed));
    let fixture = include_bytes!("fixtures/recurrences.OccurrenceEntryVoided.v1.json");
    let found = decoded("recurrences.OccurrenceEntryVoided", fixture);
    let period = period("2027-02");
    let voided = RecurrenceEvent::OccurrenceEntryVoided { period, entry };
    assert_eq!(found, Some(voided));
}

#[test]
fn occurrence_adjusted_and_adjustment_removed_v1_decode() {
    let adjustment = Adjustment::new(Some(amount(700)), Some(day("2027-02-03"))).unwrap();
    let fixture = include_bytes!("fixtures/recurrences.OccurrenceAdjusted.v1.json");
    let found = decoded("recurrences.OccurrenceAdjusted", fixture);
    let period = period("2027-W05");
    let adjusted = RecurrenceEvent::OccurrenceAdjusted { period, adjustment };
    assert_eq!(found, Some(adjusted));
    let only_date = br#"{"period":"2027-02","date":"2027-02-03"}"#;
    assert!(decoded("recurrences.OccurrenceAdjusted", only_date).is_some());
    let nothing = br#"{"period":"2027-02"}"#;
    assert_eq!(decoded("recurrences.OccurrenceAdjusted", nothing), None);
    let fixture = include_bytes!("fixtures/recurrences.OccurrenceAdjustmentRemoved.v1.json");
    let found = decoded("recurrences.OccurrenceAdjustmentRemoved", fixture);
    let removed = RecurrenceEvent::OccurrenceAdjustmentRemoved(self::period("2027-02"));
    assert_eq!(found, Some(removed));
}

#[test]
fn occurrences_skipped_and_skip_undone_v1_decode() {
    let first = Occurrence::new(period("2027-01"), day("2027-01-10"));
    let second = Occurrence::new(period("2027-02"), day("2027-02-12"));
    let fixture = include_bytes!("fixtures/recurrences.OccurrencesSkipped.v1.json");
    let found = decoded("recurrences.OccurrencesSkipped", fixture);
    let skipped = RecurrenceEvent::OccurrencesSkipped(vec![first, second]);
    assert_eq!(found, Some(skipped));
    let fixture = include_bytes!("fixtures/recurrences.OccurrenceSkipUndone.v1.json");
    let found = decoded("recurrences.OccurrenceSkipUndone", fixture);
    let undone = RecurrenceEvent::OccurrenceSkipUndone {
        period: period("2027-02"),
        day: day("2027-03-01"),
    };
    assert_eq!(found, Some(undone));
}

#[test]
fn recurrence_edited_v1_decodes() {
    let fixture = include_bytes!("fixtures/recurrences.RecurrenceEdited.v1.json");
    let found = decoded("recurrences.RecurrenceEdited", fixture);
    assert_eq!(found, Some(edited()));
}

#[test]
fn recurrence_paused_resumed_and_ended_v1_decode() {
    let seen = day("2027-04-02");
    let fixture = include_bytes!("fixtures/recurrences.RecurrencePaused.v1.json");
    let found = decoded("recurrences.RecurrencePaused", fixture);
    assert_eq!(found, Some(RecurrenceEvent::Paused(seen)));
    let fixture = include_bytes!("fixtures/recurrences.RecurrenceResumed.v1.json");
    let found = decoded("recurrences.RecurrenceResumed", fixture);
    assert_eq!(found, Some(RecurrenceEvent::Resumed(seen)));
    let fixture = include_bytes!("fixtures/recurrences.RecurrenceEnded.v1.json");
    let found = decoded("recurrences.RecurrenceEnded", fixture);
    assert_eq!(found, Some(RecurrenceEvent::Ended(seen)));
}

#[test]
fn an_unknown_field_type_or_version_is_refused() {
    for event_type in EVENT_TYPES {
        let extra = br#"{"day":"2027-04-02","extra":1}"#;
        assert_eq!(decoded(event_type, extra), None);
    }
    assert_eq!(decoded("recurrences.Renamed", b"{}"), None);
    let later = RecordedEvent::new("recurrences.RecurrenceEnded", 2, br#"{"day":"2027-04-02"}"#);
    assert!(RecurrenceCodec.decode(later).is_err());
}
