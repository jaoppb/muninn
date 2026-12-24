//! An event and when it happened, which a row keeps of an archiving or a change of cycle.

use muninn_core::calendar::Instant;

pub(super) struct Dated<E> {
    happened: Instant,
    event: E,
}

impl<E> Dated<E> {
    pub(super) const fn new(happened: Instant, event: E) -> Self {
        Self { happened, event }
    }

    pub(super) const fn happened(&self) -> Instant {
        self.happened
    }

    pub(super) const fn event(&self) -> &E {
        &self.event
    }
}
