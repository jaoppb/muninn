//! Which entries a list shows. The conditions combine with AND.

use muninn_core::calendar::CalendarDate;

use super::Among;
use crate::domain::{AccountId, EntryState, SearchKey};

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

/// A kind of entry, in the order the list breaks its last tie by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ListedKind {
    /// Money leaving an account.
    Expense,
    /// Money entering one.
    Income,
}

/// Which entries by whether they are voided.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ListedState {
    /// Those that count.
    #[default]
    Active,
    /// The voided ones.
    Voided,
    /// Both.
    All,
}

impl ListedState {
    /// Whether an entry in `state` is shown.
    #[must_use]
    pub fn admits(self, state: EntryState) -> bool {
        match self {
            Self::Active => state == EntryState::Active,
            Self::Voided => state == EntryState::Voided,
            Self::All => true,
        }
    }
}

/// The kind and state of the entries shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Selection {
    kind: Option<ListedKind>,
    state: ListedState,
}

impl Selection {
    /// Entries of `kind`, or of both, in `state`.
    #[must_use]
    pub const fn new(kind: Option<ListedKind>, state: ListedState) -> Self {
        Self { kind, state }
    }

    /// The only kind shown, `None` for both.
    #[must_use]
    pub const fn kind(&self) -> Option<ListedKind> {
        self.kind
    }

    /// Which states.
    #[must_use]
    pub const fn state(&self) -> ListedState {
        self.state
    }
}

/// Everything that narrows a list.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Criteria {
    period: Period,
    among: Among,
    selection: Selection,
    search: Option<SearchKey>,
}

impl Criteria {
    /// The entries of `selection` on any day, account and tag.
    #[must_use]
    pub fn new(selection: Selection) -> Self {
        Self {
            selection,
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

    /// The same with `search` in the place, source or note.
    #[must_use]
    pub fn matching(mut self, search: Option<SearchKey>) -> Self {
        self.search = search;
        self
    }

    /// The same on `account` alone.
    #[must_use]
    pub fn restricted_to(mut self, account: AccountId) -> Self {
        self.among = self.among.restricted_to(account);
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

    /// The kind and state.
    #[must_use]
    pub const fn selection(&self) -> Selection {
        self.selection
    }

    /// The text to find.
    #[must_use]
    pub const fn search(&self) -> Option<&SearchKey> {
        self.search.as_ref()
    }
}
