//! One page of a list, A to Z (ADR 0011).

use std::num::NonZeroU32;

use muninn_core::text::SearchKey;

use crate::domain::{BankId, BankProfile, BankState};

/// How many banks a page holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageSize(NonZeroU32);

impl PageSize {
    const LARGEST: u32 = 100;

    /// From 1 to 100 banks.
    #[must_use]
    pub fn new(size: u32) -> Option<Self> {
        NonZeroU32::new(size)
            .filter(|size| size.get() <= Self::LARGEST)
            .map(Self)
    }

    /// The number.
    #[must_use]
    pub const fn get(self) -> u32 {
        self.0.get()
    }
}

impl Default for PageSize {
    fn default() -> Self {
        Self(NonZeroU32::MIN.saturating_add(49))
    }
}

/// Which banks a list shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Filter {
    /// Every bank.
    #[default]
    All,
    /// Those in this state.
    Only(BankState),
}

impl Filter {
    /// Whether a bank in `state` is shown.
    #[must_use]
    pub fn admits(self, state: BankState) -> bool {
        match self {
            Self::All => true,
            Self::Only(wanted) => wanted == state,
        }
    }
}

/// What a list asks for.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PageQuery {
    filter: Filter,
    search: Option<SearchKey>,
    after: Option<BankId>,
    size: PageSize,
}

impl PageQuery {
    /// The same query showing what `filter` does.
    #[must_use]
    pub const fn filtered(mut self, filter: Filter) -> Self {
        self.filter = filter;
        self
    }

    /// The same query for names holding `search`.
    #[must_use]
    pub fn searching(mut self, search: Option<SearchKey>) -> Self {
        self.search = search;
        self
    }

    /// The same query in pages of `size`.
    #[must_use]
    pub const fn sized(mut self, size: PageSize) -> Self {
        self.size = size;
        self
    }

    /// The page after the bank `cursor`.
    #[must_use]
    pub const fn after(mut self, cursor: Option<BankId>) -> Self {
        self.after = cursor;
        self
    }

    /// Which banks.
    #[must_use]
    pub const fn filter(&self) -> Filter {
        self.filter
    }

    /// What their names hold.
    #[must_use]
    pub const fn search(&self) -> Option<&SearchKey> {
        self.search.as_ref()
    }

    /// The last bank of the page before.
    #[must_use]
    pub const fn cursor(&self) -> Option<BankId> {
        self.after
    }

    /// How many at most.
    #[must_use]
    pub const fn size(&self) -> PageSize {
        self.size
    }

    /// How many a repository reads: one more than the page, to know whether another follows.
    #[must_use]
    pub const fn reach(&self) -> u32 {
        self.size.get().saturating_add(1)
    }
}

/// The banks of one page.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Items(Vec<BankProfile>);

/// One page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    items: Items,
    next: Option<BankId>,
}

impl Page {
    /// The page of `size` out of what the repository found, at most one more than it holds.
    #[must_use]
    pub fn from_found(size: PageSize, mut found: Vec<BankProfile>) -> Self {
        let size = usize::try_from(size.get()).unwrap_or(usize::MAX);
        let more = found.len() > size;
        found.truncate(size);
        let last = found.last().map(|bank| bank.key().bank_id());
        Self {
            next: last.filter(|_| more),
            items: Items(found),
        }
    }

    /// The banks, A to Z.
    #[must_use]
    pub fn items(&self) -> &[BankProfile] {
        &self.items.0
    }

    /// Where the next page starts, when there is one.
    #[must_use]
    pub const fn next(&self) -> Option<BankId> {
        self.next
    }
}
