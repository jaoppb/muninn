//! What refunds do to the purchases held.

use muninn_entries::events::RefundEvent;

use super::{EntryRef, Held};
use crate::adapters::changes::{EntryChange, refund_change};

pub(super) fn take_refund(held: &mut Held, key: &EntryRef, event: &RefundEvent) {
    let change = refund_change(event);
    let found = held.entries.get_mut(key).into_iter();
    found.for_each(|entry| entry.posted.take_refund(change));
}

/// An amended entry keeps the refunds it had.
pub(super) fn keeping_refunds(held: &Held, key: &EntryRef, change: EntryChange) -> EntryChange {
    let EntryChange::Put(posted) = change else {
        return change;
    };
    let kept = held.entries.get(key);
    let kept = kept.map_or_else(Vec::new, |entry| entry.posted.refunds().to_vec());
    EntryChange::Put(posted.refunded(kept))
}
