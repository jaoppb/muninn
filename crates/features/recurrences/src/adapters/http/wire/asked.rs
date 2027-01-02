//! What a request about an occurrence holds.

use muninn_core::money::Money;
use muninn_shared::http::{ErrorCode, Failure, MoneyInput};
use serde::Deserialize;
use utoipa::{IntoParams, ToSchema};

use super::super::extract::uuid;
use super::rule::day_of;
use crate::application::{DEFAULT_DAYS, MAX_DAYS};
use crate::domain::{Adjustment, Amount, EntryId, Overdue};

/// The entry that confirms an occurrence.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(in crate::adapters::http) struct ConfirmBody {
    /// A UUID v7 the client chose. The same one again changes nothing.
    entry_id: String,
}

/// The value, the date or both of one occurrence. At least one is sent.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(in crate::adapters::http) struct AdjustBody {
    /// Above zero, in the currency of the recurrence.
    #[schema(inline)]
    value: Option<MoneyInput>,
    /// `YYYY-MM-DD`, any day: the occurrence keeps its period.
    date: Option<String>,
}

/// What becomes of the overdue occurrences of a recurrence that pauses or ends.
#[derive(Clone, Copy, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub(in crate::adapters::http) enum OverdueName {
    Skip,
    Keep,
}

/// What a pause or an end says. The body may be left out when no occurrence is overdue.
#[derive(Deserialize, ToSchema)]
#[serde(deny_unknown_fields)]
pub(in crate::adapters::http) struct StopBody {
    /// Required when an occurrence is overdue.
    overdue: Option<OverdueName>,
}

/// How far ahead to look.
#[derive(Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
pub(in crate::adapters::http) struct UpcomingAsked {
    /// 0 to 366, 30 when absent.
    days: Option<u16>,
}

impl ConfirmBody {
    /// The id chosen for the entry.
    pub(in crate::adapters::http) fn entry(&self) -> Result<EntryId, Failure> {
        let found = uuid(&self.entry_id).map(EntryId::from);
        found.ok_or_else(|| ErrorCode::InvalidRequest.naming("entryId"))
    }
}

fn amount_of(value: &MoneyInput) -> Result<Amount, Failure> {
    let money = Money::try_from(value);
    let money = money.map_err(|_| ErrorCode::UnknownCurrency.naming("value"))?;
    Amount::new(money).map_err(|_| ErrorCode::InvalidAmount.naming("value"))
}

impl AdjustBody {
    /// What the occurrence is given of its own.
    pub(in crate::adapters::http) fn adjustment(&self) -> Result<Adjustment, Failure> {
        let amount = self.value.as_ref().map(amount_of).transpose()?;
        let date = self.date.as_deref().map(|text| day_of(text, "date"));
        let found = Adjustment::new(amount, date.transpose()?);
        found.ok_or_else(|| ErrorCode::InvalidRequest.into())
    }
}

impl From<OverdueName> for Overdue {
    fn from(name: OverdueName) -> Self {
        match name {
            OverdueName::Skip => Self::Skip,
            OverdueName::Keep => Self::Keep,
        }
    }
}

impl StopBody {
    /// The choice in `body`, none when the body is empty.
    pub(in crate::adapters::http) fn choice(body: &[u8]) -> Result<Option<Overdue>, Failure> {
        let sent = (!body.is_empty()).then(|| serde_json::from_slice::<Self>(body));
        let sent = sent.transpose().map_err(|_| ErrorCode::InvalidRequest)?;
        Ok(sent.and_then(|found| found.overdue).map(Overdue::from))
    }
}

impl UpcomingAsked {
    /// The days asked for.
    pub(in crate::adapters::http) fn days(&self) -> Result<u16, Failure> {
        let days = self.days.unwrap_or(DEFAULT_DAYS);
        let allowed = (days <= MAX_DAYS).then_some(days);
        allowed.ok_or_else(|| ErrorCode::InvalidRequest.naming("days"))
    }
}
