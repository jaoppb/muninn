//! The tags of a month with what their entries add up to.

use muninn_core::money::{Currency, Money, MoneyError};
use muninn_core::typed_id;

use super::{Label, Totals};

typed_id! {
    /// The id of a tag, which the `entries` slice owns.
    TagId
}

/// A tag with its current name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tag {
    tag_id: TagId,
    label: Label,
}

impl Tag {
    /// The tag `tag_id`.
    #[must_use]
    pub const fn new(tag_id: TagId, label: Label) -> Self {
        Self { tag_id, label }
    }

    /// Its id.
    #[must_use]
    pub const fn tag_id(&self) -> TagId {
        self.tag_id
    }

    /// Its name and whether it is archived.
    #[must_use]
    pub const fn label(&self) -> &Label {
        &self.label
    }
}

/// The month's entries of one currency with one tag, or with none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagFacts {
    tag: Option<Tag>,
    totals: Totals,
}

impl TagFacts {
    /// `totals` of the entries with `tag`.
    #[must_use]
    pub const fn new(tag: Option<Tag>, totals: Totals) -> Self {
        Self { tag, totals }
    }

    /// The tag, none for the untagged entries.
    #[must_use]
    pub const fn tag(&self) -> Option<&Tag> {
        self.tag.as_ref()
    }

    /// What they add up to.
    #[must_use]
    pub const fn totals(&self) -> Totals {
        self.totals
    }
}

/// Whether `facts` are those of `tag` in `currency`.
fn same(facts: &TagFacts, tag: Option<TagId>, currency: Currency) -> bool {
    facts.totals().currency() == currency && facts.tag().map(Tag::tag_id) == tag
}

fn moved(facts: &mut TagFacts, signed: Money) -> Result<(), MoneyError> {
    let totals = facts.totals().moved(signed)?;
    *facts = TagFacts::new(facts.tag().cloned(), totals);
    Ok(())
}

/// The tags with entries, and the untagged entries.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Tags(Vec<TagFacts>);

impl Tags {
    /// Adds `signed` to what `tag` has, or starts it.
    pub(super) fn add(&mut self, tag: Option<Tag>, signed: Money) -> Result<(), MoneyError> {
        let index = self.position(tag.as_ref(), signed);
        let index = index.unwrap_or_else(|| self.start(tag, signed));
        let found = self.0.get_mut(index);
        let moved = found.map(|facts| moved(facts, signed));
        moved.unwrap_or(Ok(()))
    }

    fn position(&self, tag: Option<&Tag>, signed: Money) -> Option<usize> {
        let wanted = tag.map(Tag::tag_id);
        let currency = signed.currency();
        let mut every = self.0.iter();
        every.position(|facts| same(facts, wanted, currency))
    }

    fn start(&mut self, tag: Option<Tag>, signed: Money) -> usize {
        let totals = Totals::zero(signed.currency());
        self.0.push(TagFacts::new(tag, totals));
        self.0.len().saturating_sub(1)
    }
}

impl Tags {
    pub(super) const fn new(tags: Vec<TagFacts>) -> Self {
        Self(tags)
    }

    pub(super) fn found(&self) -> &[TagFacts] {
        &self.0
    }
}
