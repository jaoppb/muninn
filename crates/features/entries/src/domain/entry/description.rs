//! What explains an entry.

use muninn_core::text::Note;

use super::{CounterpartyId, EntryKind, MethodNotAccepted, PaymentMethod, TagSet};

/// What explains an entry: who is on the other side, a note, tags and how it was paid.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Description<K: EntryKind> {
    counterparty: CounterpartyId<K>,
    note: Option<Note>,
    tags: TagSet,
    method: Option<PaymentMethod>,
}

impl<K: EntryKind> Description<K> {
    /// An entry with `counterparty`, without note, tags or method.
    #[must_use]
    pub fn new(counterparty: CounterpartyId<K>) -> Self {
        Self {
            counterparty,
            note: None,
            tags: TagSet::default(),
            method: None,
        }
    }

    /// The same with `note`.
    #[must_use]
    pub fn noted(mut self, note: Option<Note>) -> Self {
        self.note = note;
        self
    }

    /// The same with `tags`.
    #[must_use]
    pub fn tagged(mut self, tags: TagSet) -> Self {
        self.tags = tags;
        self
    }

    /// The same paid by `method`, `None` for an entry from before methods were recorded.
    ///
    /// # Errors
    ///
    /// [`MethodNotAccepted`] when the kind of entry does not take it.
    pub fn paid_with(mut self, method: Option<PaymentMethod>) -> Result<Self, MethodNotAccepted> {
        let accepted = method.is_none_or(|method| K::accepts(method.kind()));
        self.method = method;
        accepted.then_some(self).ok_or(MethodNotAccepted)
    }

    /// The place or source.
    #[must_use]
    pub const fn counterparty(&self) -> CounterpartyId<K> {
        self.counterparty
    }

    /// The note.
    #[must_use]
    pub const fn note(&self) -> Option<&Note> {
        self.note.as_ref()
    }

    /// The tags.
    #[must_use]
    pub const fn tags(&self) -> &TagSet {
        &self.tags
    }

    /// How it was paid.
    #[must_use]
    pub const fn method(&self) -> Option<PaymentMethod> {
        self.method
    }
}
