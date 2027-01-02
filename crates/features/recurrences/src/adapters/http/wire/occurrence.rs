//! The JSON of an occurrence.

use muninn_core::occurrence::State;
use muninn_shared::http::MoneyAmount;
use serde::Serialize;
use utoipa::ToSchema;

use super::shown::ShownTerms;
use crate::application::OccurrenceView;
use crate::domain::{Adjustment, Kept};

/// Where an occurrence stands. `overdue` is a pending one whose date is before the person's
/// day.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
enum OccurrenceStatus {
    Pending,
    Overdue,
    Confirmed,
    Skipped,
}

/// Whether an entry ever confirmed the occurrence. `had_entry` on a pending one means that
/// entry was voided.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
enum HistoryName {
    NoEntry,
    HadEntry,
}

/// Which occurrence, and the version of its recurrence.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct Located {
    recurrence_id: String,
    /// The month (`2027-03`) or ISO week (`2027-W10`) it is the occurrence of.
    period: String,
    /// The version of the recurrence, which `If-Match` states.
    version: u64,
}

/// The days of an occurrence.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct Days {
    /// `YYYY-MM-DD`: the date the rule gives.
    scheduled_date: String,
    /// `YYYY-MM-DD`: the adjusted date when there is one, the scheduled one otherwise.
    date: String,
}

/// Where an occurrence stands today.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct Stand {
    status: OccurrenceStatus,
    history: HistoryName,
    /// The entry that confirms it, `null` unless confirmed.
    #[schema(required = true)]
    entry_id: Option<String>,
}

/// The value, the date or both that an occurrence has of its own.
#[derive(Serialize, ToSchema)]
struct AdjustmentBody {
    /// `null` when the value is the one of the recurrence.
    #[schema(required = true, inline)]
    value: Option<MoneyAmount>,
    /// `null` when the date is the scheduled one.
    #[schema(required = true)]
    date: Option<String>,
}

/// What confirming an occurrence registers.
#[derive(Serialize, ToSchema)]
struct Registered {
    /// The entry it registers, with the adjusted value when there is one.
    terms: ShownTerms,
    /// `null` when nothing is adjusted.
    #[schema(required = true)]
    adjustment: Option<AdjustmentBody>,
}

/// An occurrence: one date of a recurrence.
#[derive(Serialize, ToSchema)]
pub(in crate::adapters::http) struct OccurrenceResource {
    #[serde(flatten)]
    located: Located,
    #[serde(flatten)]
    days: Days,
    #[serde(flatten)]
    stand: Stand,
    #[serde(flatten)]
    registered: Registered,
}

/// Occurrences, oldest first.
#[derive(Serialize, ToSchema)]
pub(in crate::adapters::http) struct OccurrenceList {
    items: Vec<OccurrenceResource>,
}

fn status_of(view: &OccurrenceView) -> OccurrenceStatus {
    match view.kept().standing().state() {
        State::Confirmed(_) => OccurrenceStatus::Confirmed,
        State::Skipped => OccurrenceStatus::Skipped,
        State::Pending if view.is_overdue() => OccurrenceStatus::Overdue,
        State::Pending => OccurrenceStatus::Pending,
    }
}

fn entry_of(kept: &Kept) -> Option<String> {
    match kept.standing().state() {
        State::Confirmed(entry) => Some(entry.to_string()),
        State::Pending | State::Skipped => None,
    }
}

const fn history_of(kept: &Kept) -> HistoryName {
    if kept.standing().had_entry() {
        HistoryName::HadEntry
    } else {
        HistoryName::NoEntry
    }
}

impl From<Adjustment> for AdjustmentBody {
    fn from(adjustment: Adjustment) -> Self {
        Self {
            value: adjustment.amount().map(|amount| amount.money().into()),
            date: adjustment.date().map(|date| date.to_string()),
        }
    }
}

impl From<&OccurrenceView> for OccurrenceResource {
    fn from(view: &OccurrenceView) -> Self {
        let (place, kept) = (view.place(), view.kept());
        let located = Located {
            recurrence_id: place.key().recurrence_id().to_string(),
            period: kept.period().to_string(),
            version: place.version().get().get(),
        };
        let days = Days {
            scheduled_date: kept.scheduled().to_string(),
            date: kept.date().to_string(),
        };
        let stand = Stand {
            status: status_of(view),
            history: history_of(kept),
            entry_id: entry_of(kept),
        };
        let registered = Registered {
            terms: view.terms().into(),
            adjustment: kept.adjustment().map(AdjustmentBody::from),
        };
        Self {
            located,
            days,
            stand,
            registered,
        }
    }
}

impl From<&[OccurrenceView]> for OccurrenceList {
    fn from(views: &[OccurrenceView]) -> Self {
        let items = views.iter().map(OccurrenceResource::from);
        Self {
            items: items.collect(),
        }
    }
}
