//! What a request holds.

use muninn_core::calendar::CalendarDate;
use muninn_shared::http::{ErrorCode, Failure};
use serde::Deserialize;
use serde_json::Value;
use utoipa::{IntoParams, ToSchema};

use super::super::extract::uuid;
use super::super::unknown::Unknown;
use super::rule::{LimitBody, RuleBody, day_of, limit_of};
use super::terms::TermsInput;
use super::union::{LIMIT, PAID_FROM, RULE, TERMS};
use crate::application::{DateRange, PageQuery, PageSize};
use crate::domain::{
    Boundary, Declaration, EditRequest, Limit, Plan, Reach, RecurrenceId, Rhythm, Terms,
};

/// What a recurrence registers and when.
#[derive(Deserialize, ToSchema)]
pub(in crate::adapters::http) struct PlanInput {
    #[schema(value_type = TermsInput)]
    terms: Value,
    #[schema(value_type = RuleBody)]
    rule: Value,
    /// Absent to go on until ended.
    #[schema(value_type = Option<LimitBody>)]
    limit: Option<Value>,
}

/// How an edit treats what came before it.
#[derive(Deserialize, ToSchema)]
pub(in crate::adapters::http) struct CountingInput {
    /// By default it is kept when every N stays the same, and restarts otherwise.
    rhythm: Option<RhythmName>,
    /// `old_date` when absent.
    boundary: Option<BoundaryName>,
}

/// A new recurrence.
#[derive(Deserialize, ToSchema)]
pub(in crate::adapters::http) struct DeclareBody {
    /// A UUID v7 the client chose.
    #[serde(rename = "id")]
    identifier: String,
    #[serde(flatten)]
    opening: Opening,
    #[serde(flatten)]
    plan: PlanInput,
    #[serde(flatten)]
    #[schema(ignore)]
    unknown: Unknown,
}

/// Where a new recurrence starts and how far back its occurrences reach.
#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub(in crate::adapters::http) struct Opening {
    /// `YYYY-MM-DD`: the first date is the first one the rule gives on or after it.
    start: String,
    /// `today` when absent: the dates before the person's day are not occurrences. `start`
    /// keeps them all, so that those already past are overdue.
    occurrences_from: Option<ReachName>,
}

/// From which day on the dates of a recurrence are occurrences.
#[derive(Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(in crate::adapters::http) enum ReachName {
    Start,
    Today,
}

impl From<ReachName> for Reach {
    fn from(name: ReachName) -> Self {
        match name {
            ReachName::Start => Self::FromStart,
            ReachName::Today => Self::FromToday,
        }
    }
}

/// Whether an edit counts every N from where it did or from the chosen day.
#[derive(Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(in crate::adapters::http) enum RhythmName {
    Keep,
    Restart,
}

/// Which date a week or month keeps when the old and the new one are on opposite sides of the
/// chosen day.
#[derive(Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(in crate::adapters::http) enum BoundaryName {
    OldDate,
    NewDate,
}

/// The values and rule of a recurrence from a day on. They replace the old ones.
#[derive(Deserialize, ToSchema)]
pub(in crate::adapters::http) struct EditBody {
    /// `YYYY-MM-DD`, not before the start.
    from: String,
    #[serde(flatten)]
    plan: PlanInput,
    #[serde(flatten)]
    counting: CountingInput,
    #[serde(flatten)]
    #[schema(ignore)]
    unknown: Unknown,
}

/// The page asked for.
#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub(in crate::adapters::http) struct ListAsked {
    /// 1 to 100, 50 when absent.
    limit: Option<u32>,
    /// The `next` of the page before.
    cursor: Option<String>,
}

/// The days asked for, both included.
#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub(in crate::adapters::http) struct DatesAsked {
    /// `YYYY-MM-DD`.
    from: String,
    /// `YYYY-MM-DD`, less than 1830 days after `from`.
    #[serde(rename = "to")]
    until: String,
}

impl PlanInput {
    fn terms(&self) -> Result<Terms, Failure> {
        PAID_FROM.accepts(&self.terms)?;
        TERMS.read::<TermsInput>(&self.terms)?.terms()
    }

    fn limit(&self) -> Result<Limit, Failure> {
        let sent = self.limit.as_ref();
        let sent = sent.map(|value| LIMIT.read::<LimitBody>(value));
        limit_of(sent.transpose()?.as_ref())
    }

    fn plan(&self) -> Result<Plan, Failure> {
        let rule = RULE.read::<RuleBody>(&self.rule)?.rule()?;
        Ok(Plan::new(rule, self.terms()?, self.limit()?))
    }
}

impl CountingInput {
    fn applied_to(&self, edit: EditRequest) -> EditRequest {
        let boundary = self.boundary.map_or_else(Boundary::default, Boundary::from);
        let edit = edit.counting(self.rhythm.map(Rhythm::from));
        edit.keeping(boundary)
    }
}

impl DeclareBody {
    /// The id chosen.
    pub(in crate::adapters::http) fn recurrence_id(&self) -> Result<RecurrenceId, Failure> {
        let found = uuid(&self.identifier).map(RecurrenceId::from);
        found.ok_or_else(|| ErrorCode::InvalidRequest.naming("id"))
    }

    pub(in crate::adapters::http) fn declaration(&self) -> Result<Declaration, Failure> {
        self.unknown.refuse()?;
        let start: CalendarDate = day_of(&self.opening.start, "start")?;
        let reach = self.opening.occurrences_from.map(Reach::from);
        let declaration = Declaration::new(self.plan.plan()?, start);
        Ok(declaration.reaching(reach.unwrap_or_default()))
    }
}

impl From<RhythmName> for Rhythm {
    fn from(name: RhythmName) -> Self {
        match name {
            RhythmName::Keep => Self::Keep,
            RhythmName::Restart => Self::Restart,
        }
    }
}

impl From<BoundaryName> for Boundary {
    fn from(name: BoundaryName) -> Self {
        match name {
            BoundaryName::OldDate => Self::OldDate,
            BoundaryName::NewDate => Self::NewDate,
        }
    }
}

impl EditBody {
    pub(in crate::adapters::http) fn request(&self) -> Result<EditRequest, Failure> {
        self.unknown.refuse()?;
        let from = day_of(&self.from, "from")?;
        let edit = EditRequest::new(self.plan.plan()?, from);
        Ok(self.counting.applied_to(edit))
    }
}

fn page_size(limit: u32) -> Result<PageSize, Failure> {
    PageSize::new(limit).ok_or_else(|| ErrorCode::InvalidRequest.naming("limit"))
}

fn cursor_of(text: &str) -> Result<RecurrenceId, Failure> {
    let found = uuid(text).map(RecurrenceId::from);
    found.ok_or_else(|| ErrorCode::InvalidRequest.naming("cursor"))
}

impl ListAsked {
    pub(in crate::adapters::http) fn query(&self) -> Result<PageQuery, Failure> {
        let size = self.limit.map(page_size).transpose()?.unwrap_or_default();
        let cursor = self.cursor.as_deref().map(cursor_of).transpose()?;
        Ok(PageQuery::new(size).after(cursor))
    }
}

impl DatesAsked {
    pub(in crate::adapters::http) fn range(&self) -> Result<DateRange, Failure> {
        let first = day_of(&self.from, "from")?;
        let last = day_of(&self.until, "to")?;
        DateRange::new(first, last).ok_or_else(|| ErrorCode::InvalidRequest.naming("to"))
    }
}
