//! A page of entries of both kinds: by date, then id, then kind, the highest first.

use muninn_core::calendar::CalendarDate;
use muninn_core::ids::UserId;

use super::{Criteria, ListedKind};
use crate::application::PageSize;
use crate::domain::{AccountId, EntryId, EntryKind, EntryProfile, ExpenseKind, IncomeKind};

/// A kind of entry as the list knows it.
pub trait Listable: EntryKind {
    /// Which kind of the list it is.
    const LISTED: ListedKind;
}

impl Listable for ExpenseKind {
    const LISTED: ListedKind = ListedKind::Expense;
}

impl Listable for IncomeKind {
    const LISTED: ListedKind = ListedKind::Income;
}

/// Where an entry is in the list. The fields are in the order they sort by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct EntryPosition {
    date: CalendarDate,
    entry_id: EntryId,
    kind: ListedKind,
}

impl EntryPosition {
    /// The entry `entry_id` of `kind`, dated `date`.
    #[must_use]
    pub const fn new(date: CalendarDate, entry_id: EntryId, kind: ListedKind) -> Self {
        Self {
            date,
            entry_id,
            kind,
        }
    }

    /// Its date.
    #[must_use]
    pub const fn date(&self) -> CalendarDate {
        self.date
    }

    /// Its id.
    #[must_use]
    pub const fn entry_id(&self) -> EntryId {
        self.entry_id
    }

    /// Its kind.
    #[must_use]
    pub const fn kind(&self) -> ListedKind {
        self.kind
    }
}

/// One entry of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListedEntry {
    /// An expense.
    Expense(EntryProfile<ExpenseKind>),
    /// An income.
    Income(EntryProfile<IncomeKind>),
}

impl ListedEntry {
    /// Where it is in the list.
    #[must_use]
    pub const fn position(&self) -> EntryPosition {
        let (key, posting, kind) = match self {
            Self::Expense(found) => (
                found.key(),
                found.entry().details().posting(),
                ListedKind::Expense,
            ),
            Self::Income(found) => (
                found.key(),
                found.entry().details().posting(),
                ListedKind::Income,
            ),
        };
        EntryPosition::new(posting.date(), key.entry_id(), kind)
    }
}

/// What a list asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryQuery {
    owner: UserId,
    criteria: Criteria,
    after: Option<EntryPosition>,
    size: PageSize,
}

impl EntryQuery {
    /// The first page, of the usual size, of `owner`'s entries that meet `criteria`.
    #[must_use]
    pub fn new(owner: UserId, criteria: Criteria) -> Self {
        Self {
            owner,
            criteria,
            after: None,
            size: PageSize::default(),
        }
    }

    /// The page after the entry at `cursor`.
    #[must_use]
    pub const fn after(mut self, cursor: Option<EntryPosition>) -> Self {
        self.after = cursor;
        self
    }

    /// Pages of `size`.
    #[must_use]
    pub const fn sized(mut self, size: PageSize) -> Self {
        self.size = size;
        self
    }

    /// The same, on `account` alone.
    #[must_use]
    pub fn restricted_to(mut self, account: AccountId) -> Self {
        self.criteria = self.criteria.restricted_to(account);
        self
    }

    /// The person.
    #[must_use]
    pub const fn owner(&self) -> UserId {
        self.owner
    }

    /// What narrows the list.
    #[must_use]
    pub const fn criteria(&self) -> &Criteria {
        &self.criteria
    }

    /// The last entry of the page before.
    #[must_use]
    pub const fn cursor(&self) -> Option<EntryPosition> {
        self.after
    }

    /// How many a page holds.
    #[must_use]
    pub const fn size(&self) -> PageSize {
        self.size
    }

    /// How many a listing reads: one more than the page, to know whether another follows.
    #[must_use]
    pub const fn reach(&self) -> u32 {
        self.size.get().saturating_add(1)
    }
}

/// The entries of one page.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Items(Vec<ListedEntry>);

/// One page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EntryPage {
    items: Items,
    next: Option<EntryPosition>,
}

impl EntryPage {
    /// The page of `size` out of what the listing found, at most one more than it holds.
    #[must_use]
    pub fn from_found(size: PageSize, mut found: Vec<ListedEntry>) -> Self {
        let size = usize::try_from(size.get()).unwrap_or(usize::MAX);
        let more = found.len() > size;
        found.truncate(size);
        let last = found.last().map(ListedEntry::position);
        Self {
            next: last.filter(|_| more),
            items: Items(found),
        }
    }

    /// The entries, in the order of the list.
    #[must_use]
    pub fn items(&self) -> &[ListedEntry] {
        &self.items.0
    }

    /// Where the next page starts, when there is one.
    #[must_use]
    pub const fn next(&self) -> Option<EntryPosition> {
        self.next
    }
}
