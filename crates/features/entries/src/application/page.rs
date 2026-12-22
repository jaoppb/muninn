//! One page of a list, newest first (ADR 0011).

use std::num::NonZeroU32;

use crate::domain::{TagId, TagProfile, TagState};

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

/// Which tags a list shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Filter {
    /// Every tag.
    #[default]
    All,
    /// Those in this state.
    Only(TagState),
}

impl Filter {
    /// Whether a tag in `state` is shown.
    #[must_use]
    pub fn admits(self, state: TagState) -> bool {
        match self {
            Self::All => true,
            Self::Only(wanted) => wanted == state,
        }
    }
}

/// What a list asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PageQuery {
    filter: Filter,
    after: Option<TagId>,
    size: PageSize,
}

impl PageQuery {
    /// The first page of what `filter` shows.
    #[must_use]
    pub const fn new(filter: Filter, size: PageSize) -> Self {
        Self {
            filter,
            after: None,
            size,
        }
    }

    /// The page after the tag `cursor`.
    #[must_use]
    pub const fn after(mut self, cursor: Option<TagId>) -> Self {
        self.after = cursor;
        self
    }

    /// Which tags.
    #[must_use]
    pub const fn filter(&self) -> Filter {
        self.filter
    }

    /// The last tag of the page before.
    #[must_use]
    pub const fn cursor(&self) -> Option<TagId> {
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

/// The tags of one page.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Items(Vec<TagProfile>);

/// One page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    items: Items,
    next: Option<TagId>,
}

impl Page {
    /// The page of `query` out of what the repository found, at most one more than it holds.
    #[must_use]
    pub fn from_found(query: PageQuery, mut found: Vec<TagProfile>) -> Self {
        let size = usize::try_from(query.size().get()).unwrap_or(usize::MAX);
        let more = found.len() > size;
        found.truncate(size);
        let last = found.last().map(|tag| tag.key().tag_id());
        Self {
            next: last.filter(|_| more),
            items: Items(found),
        }
    }

    /// The tags, newest first.
    #[must_use]
    pub fn items(&self) -> &[TagProfile] {
        &self.items.0
    }

    /// Where the next page starts, when there is one.
    #[must_use]
    pub const fn next(&self) -> Option<TagId> {
        self.next
    }
}
