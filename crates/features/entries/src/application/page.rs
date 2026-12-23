//! One page of a list, newest first (ADR 0011).

use std::num::NonZeroU32;

use crate::domain::{ItemKind, ItemProfile, ItemState, SearchKey};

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

/// Which items a list shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Filter {
    /// Every item.
    #[default]
    All,
    /// Those in this state.
    Only(ItemState),
}

impl Filter {
    /// Whether an item in `state` is shown.
    #[must_use]
    pub fn admits(self, state: ItemState) -> bool {
        match self {
            Self::All => true,
            Self::Only(wanted) => wanted == state,
        }
    }
}

/// What a list asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageQuery<I> {
    filter: Filter,
    after: Option<I>,
    size: PageSize,
    search: Option<SearchKey>,
}

impl<I> Default for PageQuery<I> {
    fn default() -> Self {
        Self {
            filter: Filter::default(),
            after: None,
            size: PageSize::default(),
            search: None,
        }
    }
}

impl<I: Copy> PageQuery<I> {
    /// The first page of what `filter` shows.
    #[must_use]
    pub const fn new(filter: Filter, size: PageSize) -> Self {
        Self {
            filter,
            after: None,
            size,
            search: None,
        }
    }

    /// The page after the item `cursor`.
    #[must_use]
    pub const fn after(mut self, cursor: Option<I>) -> Self {
        self.after = cursor;
        self
    }

    /// The same, showing only the names `search` is part of.
    #[must_use]
    pub fn matching(mut self, search: Option<SearchKey>) -> Self {
        self.search = search;
        self
    }

    /// What the names must hold.
    #[must_use]
    pub const fn search(&self) -> Option<&SearchKey> {
        self.search.as_ref()
    }

    /// Which items.
    #[must_use]
    pub const fn filter(&self) -> Filter {
        self.filter
    }

    /// The last item of the page before.
    #[must_use]
    pub const fn cursor(&self) -> Option<I> {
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
struct Items<K: ItemKind>(Vec<ItemProfile<K>>);

/// One page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page<K: ItemKind> {
    items: Items<K>,
    next: Option<K::ItemId>,
}

impl<K: ItemKind> Page<K> {
    /// The page of `query` out of what the repository found, at most one more than it holds.
    #[must_use]
    pub fn from_found(query: &PageQuery<K::ItemId>, mut found: Vec<ItemProfile<K>>) -> Self {
        let size = usize::try_from(query.size().get()).unwrap_or(usize::MAX);
        let more = found.len() > size;
        found.truncate(size);
        let last = found.last().map(|item| item.key().item_id());
        Self {
            next: last.filter(|_| more),
            items: Items(found),
        }
    }

    /// The items, newest first.
    #[must_use]
    pub fn items(&self) -> &[ItemProfile<K>] {
        &self.items.0
    }

    /// Where the next page starts, when there is one.
    #[must_use]
    pub const fn next(&self) -> Option<K::ItemId> {
        self.next
    }
}
