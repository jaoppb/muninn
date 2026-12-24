//! The query string of a transfer list. A filter with several values repeats its key, which
//! `serde` cannot read into a struct, so the pairs are read one by one.

use std::fmt;

use muninn_core::Uuid;
use muninn_core::calendar::CalendarDate;
use muninn_core::ids::UserId;
use muninn_shared::http::{ErrorCode, Failure};
use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer};

use super::list::cursor;
use super::wire::id_in;
use crate::application::{Among, Criteria, ListedState, PageSize, Period, TransferQuery};
use crate::domain::SearchKey;

/// The parameters both lists take. `GET /transfers` also takes `accountId`.
const SHARED: [&str; 7] = ["from", "to", "tagId", "state", "search", "limit", "cursor"];

/// One `name=value` of the query string.
struct Pair {
    name: String,
    value: String,
}

/// The query string as sent, repeated names included.
pub(super) struct Asked(Vec<Pair>);

struct Pairs;

impl<'de> Visitor<'de> for Pairs {
    type Value = Asked;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a query string")
    }

    fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Asked, M::Error> {
        let entries = std::iter::from_fn(|| map.next_entry().transpose());
        let pairs = entries.map(|entry| entry.map(|(name, value)| Pair { name, value }));
        pairs.collect::<Result<_, _>>().map(Asked)
    }
}

impl<'de> Deserialize<'de> for Asked {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(Pairs)
    }
}

fn unreadable(field: &str) -> Failure {
    ErrorCode::InvalidRequest.naming(field)
}

fn state(text: &str) -> Option<ListedState> {
    match text {
        "active" => Some(ListedState::Active),
        "voided" => Some(ListedState::Voided),
        "all" => Some(ListedState::All),
        _ => None,
    }
}

impl Asked {
    /// Refuses a parameter that is not of the list: `extra` adds to the shared ones.
    pub(super) fn knowing(self, extra: &[&str]) -> Result<Self, Failure> {
        let known = |name: &str| SHARED.contains(&name) || extra.contains(&name);
        let stranger = self.0.iter().find(|pair| !known(&pair.name));
        let refused = stranger.map(|pair| unreadable(&pair.name));
        refused.map_or(Ok(self), Err)
    }

    fn all<'asked>(&'asked self, name: &'asked str) -> impl Iterator<Item = &'asked str> {
        let named = self.0.iter().filter(move |pair| pair.name == name);
        named.map(|pair| pair.value.as_str())
    }

    /// The value of a parameter that takes one, refusing it twice.
    fn one<'asked>(&'asked self, name: &'asked str) -> Result<Option<&'asked str>, Failure> {
        let mut values = self.all(name);
        let first = values.next();
        values.next().map_or(Ok(first), |_| Err(unreadable(name)))
    }

    fn parsed<T>(
        &self,
        name: &str,
        parse: impl FnOnce(&str) -> Option<T>,
    ) -> Result<Option<T>, Failure> {
        let value = self.one(name)?;
        let parsed = value.map(|text| parse(text).ok_or_else(|| unreadable(name)));
        parsed.transpose()
    }

    fn ids<I: From<Uuid>>(&self, name: &str) -> Result<Vec<I>, Failure> {
        let ids = self.all(name);
        ids.map(|text| id_in(text).ok_or_else(|| unreadable(name)))
            .collect()
    }

    fn period(&self) -> Result<Period, Failure> {
        let date = |text: &str| text.parse::<CalendarDate>().ok();
        let first = self.parsed("from", date)?;
        let last = self.parsed("to", date)?;
        Period::new(first, last).ok_or_else(|| unreadable("from"))
    }

    fn criteria(&self) -> Result<Criteria, Failure> {
        let among = Among::new(self.ids("accountId")?, self.ids("tagId")?);
        let search = self.one("search")?.and_then(SearchKey::parse);
        let state = self.parsed("state", state)?.unwrap_or_default();
        let criteria = Criteria::new(state).within(self.period()?);
        Ok(criteria.among(among).matching(search))
    }

    /// What `owner` asks for.
    pub(super) fn query(&self, owner: UserId) -> Result<TransferQuery, Failure> {
        let size = |text: &str| text.parse().ok().and_then(PageSize::new);
        let size = self.parsed("limit", size)?.unwrap_or_default();
        let after = self.parsed("cursor", cursor::read)?;
        let query = TransferQuery::new(owner, self.criteria()?);
        Ok(query.sized(size).after(after))
    }
}
