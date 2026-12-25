//! The query string of the entry list. A filter with several values repeats its key, which
//! `serde` cannot read into a struct, so the pairs are read one by one.

use std::fmt;

use muninn_core::calendar::CalendarDate;
use muninn_core::ids::UserId;
use muninn_shared::http::{ErrorCode, Failure};
use serde::de::value::{Error as ValueError, StrDeserializer};
use serde::de::{DeserializeOwned, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use utoipa::ToSchema;

use super::cursor;
use crate::adapters::http::wire::item_id;
use crate::application::{
    Among, Criteria, EntryQuery, ListedKind, ListedState, PageSize, Period, Selection,
};
use crate::domain::{MethodKind, SearchKey};

/// The kinds `kind` names.
#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub(super) enum KindParam {
    Expense,
    Income,
}

/// The states `state` names.
#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub(super) enum StateParam {
    Active,
    Voided,
    All,
}

/// The methods `method` names.
#[derive(Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub(super) enum MethodParam {
    Pix,
    Boleto,
    Debit,
    Cash,
    Ted,
    Payroll,
    None,
}

impl MethodParam {
    const fn kind(&self) -> Option<MethodKind> {
        match self {
            Self::Pix => Some(MethodKind::Pix),
            Self::Boleto => Some(MethodKind::Boleto),
            Self::Debit => Some(MethodKind::Debit),
            Self::Cash => Some(MethodKind::Cash),
            Self::Ted => Some(MethodKind::Ted),
            Self::Payroll => Some(MethodKind::Payroll),
            Self::None => None,
        }
    }
}

/// The parameters both lists take. `GET /entries` also takes `accountId` and `cardId`.
const SHARED: [&str; 9] = [
    "from", "to", "tagId", "kind", "state", "method", "search", "limit", "cursor",
];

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

    fn ids<I: From<muninn_core::Uuid>>(&self, name: &str) -> Result<Vec<I>, Failure> {
        let ids = self.all(name);
        ids.map(|text| item_id(text).ok_or_else(|| unreadable(name)))
            .collect()
    }

    fn methods(&self) -> Result<Vec<Option<MethodKind>>, Failure> {
        let sent = self.all("method").map(named::<MethodParam>);
        let methods = sent.map(|method| method.ok_or_else(|| unreadable("method")));
        methods
            .map(|method| method.map(|method| method.kind()))
            .collect()
    }

    fn period(&self) -> Result<Period, Failure> {
        let date = |text: &str| text.parse::<CalendarDate>().ok();
        let first = self.parsed("from", date)?;
        let last = self.parsed("to", date)?;
        Period::new(first, last).ok_or_else(|| unreadable("from"))
    }

    fn selection(&self) -> Result<Selection, Failure> {
        let kind = self
            .parsed("kind", named::<KindParam>)?
            .map(|kind| match kind {
                KindParam::Expense => ListedKind::Expense,
                KindParam::Income => ListedKind::Income,
            });
        let state = self.parsed("state", named::<StateParam>)?;
        let state = state.map_or_else(ListedState::default, |state| match state {
            StateParam::Active => ListedState::Active,
            StateParam::Voided => ListedState::Voided,
            StateParam::All => ListedState::All,
        });
        Ok(Selection::new(kind, state))
    }

    fn criteria(&self) -> Result<Criteria, Failure> {
        let among = Among::new(self.ids("accountId")?, self.ids("tagId")?);
        let among = among.paying_with(self.methods()?);
        let among = among.charged_to(self.ids("cardId")?);
        let search = self.one("search")?.and_then(SearchKey::parse);
        let criteria = Criteria::new(self.selection()?).within(self.period()?);
        Ok(criteria.among(among).matching(search))
    }

    /// What `owner` asks for.
    pub(super) fn query(&self, owner: UserId) -> Result<EntryQuery, Failure> {
        let size = |text: &str| text.parse().ok().and_then(PageSize::new);
        let size = self.parsed("limit", size)?.unwrap_or_default();
        let after = self.parsed("cursor", cursor::read)?;
        let query = EntryQuery::new(owner, self.criteria()?);
        Ok(query.sized(size).after(after))
    }
}

/// The variant of `T` that `text` names.
fn named<T: DeserializeOwned>(text: &str) -> Option<T> {
    T::deserialize(StrDeserializer::<ValueError>::new(text)).ok()
}
