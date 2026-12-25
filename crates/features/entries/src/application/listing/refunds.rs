//! The refunds of the purchases of one page, read together.

use std::collections::HashMap;

use muninn_core::ids::UserId;

use crate::domain::{EntryId, EntryKind, EntryProfile, RefundBalance, Refunds};

#[derive(Debug, Clone, PartialEq, Eq)]
struct Ids(Vec<EntryId>);

/// Some purchases of one person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Purchases {
    owner: UserId,
    ids: Ids,
}

impl Purchases {
    /// The purchases `ids` of `owner`.
    #[must_use]
    pub const fn new(owner: UserId, ids: Vec<EntryId>) -> Self {
        Self {
            owner,
            ids: Ids(ids),
        }
    }

    /// The person.
    #[must_use]
    pub const fn owner(&self) -> UserId {
        self.owner
    }

    /// The purchases.
    #[must_use]
    pub fn ids(&self) -> &[EntryId] {
        &self.ids.0
    }
}

/// The refunds of some purchases, by purchase.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PageRefunds(HashMap<EntryId, Refunds>);

impl PageRefunds {
    /// The refunds found, leaving out the purchases that have none.
    #[must_use]
    pub const fn new(found: HashMap<EntryId, Refunds>) -> Self {
        Self(found)
    }

    /// What was refunded of `found` and what is left, `None` for one paid from an account.
    #[must_use]
    pub fn balance<K: EntryKind>(&self, found: &EntryProfile<K>) -> Option<RefundBalance> {
        let none = Refunds::default();
        let refunds = self.0.get(&found.key().entry_id()).unwrap_or(&none);
        RefundBalance::for_entry(found.entry(), refunds)
    }
}
