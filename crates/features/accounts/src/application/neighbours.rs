//! The other slices an account asks.

/// What other slices say about an account.
#[derive(Debug, Clone)]
pub struct Neighbours<M, B> {
    /// What moved it.
    movements: M,
    /// Where it is held.
    banks: B,
}

impl<M, B> Neighbours<M, B> {
    /// The `movements` of accounts and the `banks` they are held at.
    #[must_use]
    pub const fn new(movements: M, banks: B) -> Self {
        Self { movements, banks }
    }

    pub(super) const fn movements(&self) -> &M {
        &self.movements
    }

    pub(super) const fn banks(&self) -> &B {
        &self.banks
    }
}
