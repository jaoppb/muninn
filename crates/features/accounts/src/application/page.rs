//! One page of a list, newest first (ADR 0017).

use std::num::NonZeroU32;

use crate::domain::BankAccountId;

/// How many items a page holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageSize(NonZeroU32);

impl PageSize {
    const LARGEST: u32 = 100;

    /// From 1 to 100 items.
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
    after: Option<BankAccountId>,
    size: PageSize,
}

impl PageQuery {
    /// The first page.
    #[must_use]
    pub const fn new(size: PageSize) -> Self {
        Self { after: None, size }
    }

    /// The page after the account `cursor`.
    #[must_use]
    pub const fn after(mut self, cursor: Option<BankAccountId>) -> Self {
        self.after = cursor;
        self
    }

    /// The last account of the page before.
    #[must_use]
    pub const fn cursor(&self) -> Option<BankAccountId> {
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

/// The items of one page.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Items<T>(Vec<T>);

/// One page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page<T> {
    items: Items<T>,
    next: Option<BankAccountId>,
}

impl<T> Page<T> {
    /// A page of `items`, followed by the page after `next`.
    #[must_use]
    pub const fn new(items: Vec<T>, next: Option<BankAccountId>) -> Self {
        Self {
            items: Items(items),
            next,
        }
    }

    /// The items, newest first.
    #[must_use]
    pub fn items(&self) -> &[T] {
        &self.items.0
    }

    /// Where the next page starts, when there is one.
    #[must_use]
    pub const fn next(&self) -> Option<BankAccountId> {
        self.next
    }
}
