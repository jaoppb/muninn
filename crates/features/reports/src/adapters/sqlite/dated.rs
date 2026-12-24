//! An event and when it happened, which a row keeps of an archiving or a change of cycle.

use muninn_core::calendar::Instant;

pub(super) struct Dated<E> {
    at: Instant,
    event: E,
}

impl<E> Dated<E> {
    pub(super) const fn new(at: Instant, event: E) -> Self {
        Self { at, event }
    }

    pub(super) const fn at(&self) -> Instant {
        self.at
    }

    pub(super) const fn event(&self) -> &E {
        &self.event
    }
}
