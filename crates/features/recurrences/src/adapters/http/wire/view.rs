//! What a response holds.

use muninn_shared::http::{ErrorCode, Failure};
use serde::Serialize;
use utoipa::ToSchema;

use super::rule::{LimitBody, RuleBody};
use super::shown::ShownTerms;
use crate::application::{Page, RecurrenceView};
use crate::domain::{Occurrence, RecurrenceStatus};

/// Where a recurrence stands.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "snake_case")]
enum StatusName {
    Active,
    Paused,
    Ended,
}

/// What was last declared about a recurrence.
#[derive(Serialize, ToSchema)]
struct Declared {
    terms: ShownTerms,
    rule: RuleBody,
    /// `null` when it goes on until ended.
    #[schema(required = true)]
    limit: Option<LimitBody>,
}

/// Where a recurrence stands today.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
struct Standing {
    status: StatusName,
    /// The first date from the person's day on, `null` when none is to come.
    #[schema(required = true)]
    next_date: Option<String>,
    version: u64,
}

/// A recurrence.
#[derive(Serialize, ToSchema)]
pub(in crate::adapters::http) struct RecurrenceResource {
    #[serde(rename = "id")]
    identifier: String,
    /// `YYYY-MM-DD`.
    start: String,
    #[serde(flatten)]
    declared: Declared,
    #[serde(flatten)]
    standing: Standing,
}

/// One page of recurrences, newest first.
#[derive(Serialize, ToSchema)]
pub(in crate::adapters::http) struct RecurrenceList {
    items: Vec<RecurrenceResource>,
    /// The `cursor` of the next page, `null` on the last.
    #[schema(required = true)]
    next: Option<String>,
}

/// One date a recurrence gives.
#[derive(Serialize, ToSchema)]
struct DateBody {
    /// `YYYY-MM-DD`.
    date: String,
    /// The month (`2027-03`) or ISO week (`2027-W10`) it is the date of.
    period: String,
}

/// The dates a recurrence gives in the days asked for, oldest first.
#[derive(Serialize, ToSchema)]
pub(in crate::adapters::http) struct DateList {
    items: Vec<DateBody>,
}

impl From<RecurrenceStatus> for StatusName {
    fn from(status: RecurrenceStatus) -> Self {
        match status {
            RecurrenceStatus::Active => Self::Active,
            RecurrenceStatus::Paused => Self::Paused,
            RecurrenceStatus::Ended => Self::Ended,
        }
    }
}

impl RecurrenceResource {
    /// The body of `view`. A recurrence without a plan cannot have been read.
    pub(in crate::adapters::http) fn from_view(view: &RecurrenceView) -> Result<Self, Failure> {
        let profile = view.profile();
        let recurrence = profile.recurrence();
        let latest = recurrence.latest().ok_or(ErrorCode::InternalError)?;
        let declared = Declared {
            terms: latest.plan().terms().into(),
            rule: latest.plan().rule().into(),
            limit: LimitBody::sent(latest.plan().limit()),
        };
        let standing = Standing {
            status: recurrence.status().into(),
            next_date: view.next_date().map(|date| date.to_string()),
            version: profile.version().get().get(),
        };
        Ok(Self {
            identifier: profile.key().recurrence_id().to_string(),
            start: recurrence.start().to_string(),
            declared,
            standing,
        })
    }
}

impl RecurrenceList {
    /// The body of `page`.
    pub(in crate::adapters::http) fn from_page(page: &Page) -> Result<Self, Failure> {
        let items = page.items().iter().map(RecurrenceResource::from_view);
        Ok(Self {
            items: items.collect::<Result<_, _>>()?,
            next: page.next().map(|found| found.to_string()),
        })
    }
}

impl From<Vec<Occurrence>> for DateList {
    fn from(found: Vec<Occurrence>) -> Self {
        let items = found.into_iter().map(|occurrence| DateBody {
            date: occurrence.date().to_string(),
            period: occurrence.period().to_string(),
        });
        Self {
            items: items.collect(),
        }
    }
}
