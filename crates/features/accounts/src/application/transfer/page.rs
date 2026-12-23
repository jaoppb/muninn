//! A page of transfers: by date, then id, the highest first.

use muninn_core::calendar::CalendarDate;
use muninn_core::ids::UserId;

use super::Criteria;
use crate::application::PageSize;
use crate::domain::{BankAccountId, TransferId, TransferProfile};

/// Where a transfer is in the list. The fields are in the order they sort by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct TransferPosition {
    date: CalendarDate,
    transfer_id: TransferId,
}

impl TransferPosition {
    /// The transfer `transfer_id`, dated `date`.
    #[must_use]
    pub const fn new(date: CalendarDate, transfer_id: TransferId) -> Self {
        Self { date, transfer_id }
    }

    /// Where `found` is.
    #[must_use]
    pub const fn holding(found: &TransferProfile) -> Self {
        let date = found.transfer().details().movement().date();
        Self::new(date, found.key().transfer_id())
    }

    /// Its date.
    #[must_use]
    pub const fn date(&self) -> CalendarDate {
        self.date
    }

    /// Its id.
    #[must_use]
    pub const fn transfer_id(&self) -> TransferId {
        self.transfer_id
    }
}

/// What a list asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransferQuery {
    owner: UserId,
    criteria: Criteria,
    after: Option<TransferPosition>,
    size: PageSize,
}

impl TransferQuery {
    /// The first page, of the usual size, of `owner`'s transfers that meet `criteria`.
    #[must_use]
    pub fn new(owner: UserId, criteria: Criteria) -> Self {
        Self {
            owner,
            criteria,
            after: None,
            size: PageSize::default(),
        }
    }

    /// The page after the transfer at `cursor`.
    #[must_use]
    pub const fn after(mut self, cursor: Option<TransferPosition>) -> Self {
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
    pub fn restricted_to(mut self, account: BankAccountId) -> Self {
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

    /// The last transfer of the page before.
    #[must_use]
    pub const fn cursor(&self) -> Option<TransferPosition> {
        self.after
    }

    /// How many a page holds.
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

/// The transfers of one page.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Items(Vec<TransferProfile>);

/// One page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransferPage {
    items: Items,
    next: Option<TransferPosition>,
}

impl TransferPage {
    /// The page of `size` out of what was found, at most one more than it holds.
    #[must_use]
    pub fn from_found(size: PageSize, mut found: Vec<TransferProfile>) -> Self {
        let size = usize::try_from(size.get()).unwrap_or(usize::MAX);
        let more = found.len() > size;
        found.truncate(size);
        let last = found.last().map(TransferPosition::holding);
        Self {
            next: last.filter(|_| more),
            items: Items(found),
        }
    }

    /// The transfers, in the order of the list.
    #[must_use]
    pub fn items(&self) -> &[TransferProfile] {
        &self.items.0
    }

    /// Where the next page starts, when there is one.
    #[must_use]
    pub const fn next(&self) -> Option<TransferPosition> {
        self.next
    }
}
