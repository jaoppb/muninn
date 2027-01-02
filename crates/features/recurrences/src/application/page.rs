//! One page of the list, newest first (ADR 0017).

use std::num::NonZeroU32;

use super::RecurrenceView;
use crate::domain::RecurrenceId;

/// How many recurrences a page holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageSize(NonZeroU32);

impl PageSize {
    const LARGEST: u32 = 100;

    /// From 1 to 100.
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

/// What a list asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PageQuery {
    after: Option<RecurrenceId>,
    size: PageSize,
}

impl PageQuery {
    /// The first page.
    #[must_use]
    pub const fn new(size: PageSize) -> Self {
        Self { after: None, size }
    }

    /// The page after the recurrence `cursor`.
    #[must_use]
    pub const fn after(mut self, cursor: Option<RecurrenceId>) -> Self {
        self.after = cursor;
        self
    }

    /// The last recurrence of the page before.
    #[must_use]
    pub const fn cursor(self) -> Option<RecurrenceId> {
        self.after
    }

    /// How many at most.
    #[must_use]
    pub const fn size(self) -> PageSize {
        self.size
    }

    /// How many a store reads: one more than the page, to know whether another follows.
    #[must_use]
    pub const fn reach(self) -> u32 {
        self.size.get().saturating_add(1)
    }
}

/// The recurrences of a page.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Items(Vec<RecurrenceView>);

/// One page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    items: Items,
    next: Option<RecurrenceId>,
}

impl Page {
    /// The page of `query` out of what was found, at most one more than it holds.
    #[must_use]
    pub fn from_found(query: PageQuery, mut found: Vec<RecurrenceView>) -> Self {
        let size = usize::try_from(query.size().get()).unwrap_or(usize::MAX);
        let more = found.len() > size;
        found.truncate(size);
        let last = found
            .last()
            .map(|view| view.profile().key().recurrence_id());
        Self {
            next: last.filter(|_| more),
            items: Items(found),
        }
    }

    /// The recurrences, newest first.
    #[must_use]
    pub fn items(&self) -> &[RecurrenceView] {
        &self.items.0
    }

    /// Where the next page starts, when there is one.
    #[must_use]
    pub const fn next(&self) -> Option<RecurrenceId> {
        self.next
    }
}
