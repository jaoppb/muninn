//! Which transfers a list shows. The conditions combine with AND.

use std::collections::BTreeSet;

use muninn_core::calendar::CalendarDate;

use crate::domain::{BankAccountId, SearchKey, TagId, TransferDetails, TransferState};

/// The days a list covers, both ends included.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Period {
    first: Option<CalendarDate>,
    last: Option<CalendarDate>,
}

impl Period {
    /// From `first` to `last`, `None` when `first` is after `last`. An absent end is open.
    #[must_use]
    pub fn new(first: Option<CalendarDate>, last: Option<CalendarDate>) -> Option<Self> {
        let backwards = first.zip(last).is_some_and(|(first, last)| first > last);
        (!backwards).then_some(Self { first, last })
    }

    /// The first day, when bounded.
    #[must_use]
    pub const fn first(&self) -> Option<CalendarDate> {
        self.first
    }

    /// The last day, when bounded.
    #[must_use]
    pub const fn last(&self) -> Option<CalendarDate> {
        self.last
    }

    /// Whether `date` is in it.
    #[must_use]
    pub fn admits(&self, date: CalendarDate) -> bool {
        self.first.is_none_or(|first| first <= date) && self.last.is_none_or(|last| date <= last)
    }
}

/// Which transfers by whether they are voided.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ListedState {
    /// Those that count.
    #[default]
    Active,
    /// The voided ones.
    Voided,
    /// Every one.
    All,
}

impl ListedState {
    /// Whether a transfer in `state` is shown.
    #[must_use]
    pub fn admits(self, state: TransferState) -> bool {
        match self {
            Self::Active => state == TransferState::Active,
            Self::Voided => state == TransferState::Voided,
            Self::All => true,
        }
    }
}

/// Some ids, none meaning no restriction.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Named<I>(BTreeSet<I>);

impl<I> Default for Named<I> {
    fn default() -> Self {
        Self(BTreeSet::new())
    }
}

/// The accounts and tags to keep to. A transfer matches any one of each; none named means all.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Among {
    accounts: Named<BankAccountId>,
    tags: Named<TagId>,
}

impl Among {
    /// Keeping to `accounts`, at either end, and `tags`.
    #[must_use]
    pub fn new(
        accounts: impl IntoIterator<Item = BankAccountId>,
        tags: impl IntoIterator<Item = TagId>,
    ) -> Self {
        Self {
            accounts: Named(accounts.into_iter().collect()),
            tags: Named(tags.into_iter().collect()),
        }
    }

    /// The accounts named.
    pub fn accounts(&self) -> impl Iterator<Item = BankAccountId> + '_ {
        self.accounts.0.iter().copied()
    }

    /// The tags named.
    pub fn tags(&self) -> impl Iterator<Item = TagId> + '_ {
        self.tags.0.iter().copied()
    }

    /// Whether a transfer saying `details` matches.
    #[must_use]
    pub fn admits(&self, details: &TransferDetails) -> bool {
        let route = details.movement().route();
        let tags = details.annotation().tags();
        let on_account =
            self.accounts.0.is_empty() || self.accounts().any(|named| route.touches(named));
        on_account && (self.tags.0.is_empty() || self.tags().any(|tag| tags.contains(tag)))
    }
}

/// Everything that narrows a list.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Criteria {
    period: Period,
    among: Among,
    state: ListedState,
    search: Option<SearchKey>,
}

impl Criteria {
    /// The transfers in `state` on any day, account and tag.
    #[must_use]
    pub fn new(state: ListedState) -> Self {
        Self {
            state,
            ..Self::default()
        }
    }

    /// The same within `period`.
    #[must_use]
    pub const fn within(mut self, period: Period) -> Self {
        self.period = period;
        self
    }

    /// The same among some accounts and tags.
    #[must_use]
    pub fn among(mut self, among: Among) -> Self {
        self.among = among;
        self
    }

    /// The same with `search` in the note.
    #[must_use]
    pub fn matching(mut self, search: Option<SearchKey>) -> Self {
        self.search = search;
        self
    }

    /// The same on `account` alone.
    #[must_use]
    pub fn restricted_to(mut self, account: BankAccountId) -> Self {
        self.among.accounts = Named(BTreeSet::from([account]));
        self
    }

    /// The days.
    #[must_use]
    pub const fn period(&self) -> Period {
        self.period
    }

    /// The accounts and tags.
    #[must_use]
    pub const fn accounts_and_tags(&self) -> &Among {
        &self.among
    }

    /// Which states.
    #[must_use]
    pub const fn state(&self) -> ListedState {
        self.state
    }

    /// The text to find.
    #[must_use]
    pub const fn search(&self) -> Option<&SearchKey> {
        self.search.as_ref()
    }
}
