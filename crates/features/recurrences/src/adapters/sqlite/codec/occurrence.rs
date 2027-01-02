//! What happens to one occurrence, as stored.

use muninn_core::calendar::CalendarDate;
use muninn_core::event_store::Cause;
use muninn_shared::store::events::{EncodedEvent, RecordedEvent};
use serde::{Deserialize, Serialize};

use super::terms::{MoneyV1, parsed, text};
use crate::domain::{Adjustment, EntryId, Occurrence, Period, RecurrenceEvent};

pub(super) const CONFIRMED: &str = "recurrences.OccurrenceConfirmed";
pub(super) const ENTRY_VOIDED: &str = "recurrences.OccurrenceEntryVoided";
pub(super) const ADJUSTED: &str = "recurrences.OccurrenceAdjusted";
pub(super) const ADJUSTMENT_REMOVED: &str = "recurrences.OccurrenceAdjustmentRemoved";
pub(super) const SKIPPED: &str = "recurrences.OccurrencesSkipped";
pub(super) const SKIP_UNDONE: &str = "recurrences.OccurrenceSkipUndone";

/// An occurrence and the date it had.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DatedV1 {
    period: String,
    date: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ConfirmedV1 {
    period: String,
    date: String,
    entry_id: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct EntryVoidedV1 {
    period: String,
    entry_id: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct AdjustedV1 {
    period: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    value: Option<MoneyV1>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    date: Option<String>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PeriodV1 {
    period: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SkippedV1 {
    occurrences: Vec<DatedV1>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SkipUndoneV1 {
    period: String,
    day: String,
}

impl From<&Occurrence> for DatedV1 {
    fn from(occurrence: &Occurrence) -> Self {
        Self {
            period: occurrence.period().to_string(),
            date: occurrence.date().to_string(),
        }
    }
}

impl TryFrom<&DatedV1> for Occurrence {
    type Error = Cause;

    fn try_from(record: &DatedV1) -> Result<Self, Cause> {
        Ok(Self::new(record.period.parse()?, record.date.parse()?))
    }
}

fn confirmed_json(occurrence: Occurrence, entry: EntryId) -> serde_json::Result<Vec<u8>> {
    serde_json::to_vec(&ConfirmedV1 {
        period: occurrence.period().to_string(),
        date: occurrence.date().to_string(),
        entry_id: text(entry),
    })
}

fn voided_json(period: Period, entry: EntryId) -> serde_json::Result<Vec<u8>> {
    serde_json::to_vec(&EntryVoidedV1 {
        period: period.to_string(),
        entry_id: text(entry),
    })
}

fn adjusted_json(period: Period, adjustment: Adjustment) -> serde_json::Result<Vec<u8>> {
    serde_json::to_vec(&AdjustedV1 {
        period: period.to_string(),
        value: adjustment.amount().map(MoneyV1::from),
        date: adjustment.date().map(|date| date.to_string()),
    })
}

fn period_json(period: Period) -> serde_json::Result<Vec<u8>> {
    let period = period.to_string();
    serde_json::to_vec(&PeriodV1 { period })
}

fn skipped_json(skipped: &[Occurrence]) -> serde_json::Result<Vec<u8>> {
    let occurrences = skipped.iter().map(DatedV1::from).collect();
    serde_json::to_vec(&SkippedV1 { occurrences })
}

fn undone_json(period: Period, day: CalendarDate) -> serde_json::Result<Vec<u8>> {
    serde_json::to_vec(&SkipUndoneV1 {
        period: period.to_string(),
        day: day.to_string(),
    })
}

fn confirmed(json: &[u8]) -> Result<RecurrenceEvent, Cause> {
    let record: ConfirmedV1 = serde_json::from_slice(json)?;
    let occurrence = Occurrence::new(record.period.parse()?, record.date.parse()?);
    let entry = parsed(&record.entry_id)?;
    Ok(RecurrenceEvent::OccurrenceConfirmed { occurrence, entry })
}

fn voided(json: &[u8]) -> Result<RecurrenceEvent, Cause> {
    let record: EntryVoidedV1 = serde_json::from_slice(json)?;
    let period = record.period.parse()?;
    let entry = parsed(&record.entry_id)?;
    Ok(RecurrenceEvent::OccurrenceEntryVoided { period, entry })
}

fn adjusted(json: &[u8]) -> Result<RecurrenceEvent, Cause> {
    let record: AdjustedV1 = serde_json::from_slice(json)?;
    let period = record.period.parse()?;
    let amount = record.value.map(TryInto::try_into).transpose()?;
    let date = record.date.map(|date| date.parse()).transpose()?;
    let adjustment = Adjustment::new(amount, date).ok_or("the adjustment changes nothing")?;
    Ok(RecurrenceEvent::OccurrenceAdjusted { period, adjustment })
}

fn unadjusted(json: &[u8]) -> Result<RecurrenceEvent, Cause> {
    let record: PeriodV1 = serde_json::from_slice(json)?;
    let period = record.period.parse()?;
    Ok(RecurrenceEvent::OccurrenceAdjustmentRemoved(period))
}

fn skipped(json: &[u8]) -> Result<RecurrenceEvent, Cause> {
    let record: SkippedV1 = serde_json::from_slice(json)?;
    let occurrences = record.occurrences.iter().map(Occurrence::try_from);
    let occurrences = occurrences.collect::<Result<Vec<_>, _>>()?;
    Ok(RecurrenceEvent::OccurrencesSkipped(occurrences))
}

fn undone(json: &[u8]) -> Result<RecurrenceEvent, Cause> {
    let record: SkipUndoneV1 = serde_json::from_slice(json)?;
    let period = record.period.parse()?;
    let day = record.day.parse()?;
    Ok(RecurrenceEvent::OccurrenceSkipUndone { period, day })
}

/// The record of an event about occurrences.
pub(super) fn encoded(event: &RecurrenceEvent) -> Result<EncodedEvent, Cause> {
    let (event_type, json) = match *event {
        RecurrenceEvent::OccurrenceConfirmed { occurrence, entry } => {
            (CONFIRMED, confirmed_json(occurrence, entry))
        }
        RecurrenceEvent::OccurrenceEntryVoided { period, entry } => {
            (ENTRY_VOIDED, voided_json(period, entry))
        }
        RecurrenceEvent::OccurrenceAdjusted { period, adjustment } => {
            (ADJUSTED, adjusted_json(period, adjustment))
        }
        RecurrenceEvent::OccurrenceAdjustmentRemoved(period) => {
            (ADJUSTMENT_REMOVED, period_json(period))
        }
        RecurrenceEvent::OccurrencesSkipped(ref skipped) => (SKIPPED, skipped_json(skipped)),
        RecurrenceEvent::OccurrenceSkipUndone { period, day } => {
            (SKIP_UNDONE, undone_json(period, day))
        }
        _ => return Err("not an event about occurrences".into()),
    };
    Ok(EncodedEvent::new(event_type, 1, json?))
}

/// The event about occurrences a record holds.
pub(super) fn decoded(record: RecordedEvent<'_>) -> Result<RecurrenceEvent, Cause> {
    let json = record.json();
    match (record.event_type(), record.schema_version()) {
        (CONFIRMED, 1) => confirmed(json),
        (ENTRY_VOIDED, 1) => voided(json),
        (ADJUSTED, 1) => adjusted(json),
        (ADJUSTMENT_REMOVED, 1) => unadjusted(json),
        (SKIPPED, 1) => skipped(json),
        (SKIP_UNDONE, 1) => undone(json),
        _ => Err("unknown recurrence event".into()),
    }
}
