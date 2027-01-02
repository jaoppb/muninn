//! Whether a person's terms may refer to what they name.

use muninn_core::ids::UserId;

use super::{Availability, Catalog, RecurrenceRefusal, ReferenceRefusal, Standing};
use crate::domain::{Reference, Terms};

/// Terms a person asks for, and those the recurrence already has.
#[derive(Debug, Clone, Copy)]
pub(super) struct Asked<'terms> {
    owner: UserId,
    terms: &'terms Terms,
    kept: Option<&'terms Terms>,
}

impl<'terms> Asked<'terms> {
    pub(super) const fn new(owner: UserId, terms: &'terms Terms) -> Self {
        Self {
            owner,
            terms,
            kept: None,
        }
    }

    /// The same for a recurrence that had `kept`: what it refers to may be archived by now.
    pub(super) const fn keeping(mut self, kept: Option<&'terms Terms>) -> Self {
        self.kept = kept;
        self
    }

    fn judge(self, reference: Reference, found: Option<Standing>) -> Result<(), ReferenceRefusal> {
        let standing = found.ok_or(ReferenceRefusal::Unknown(reference))?;
        let mut kept = self.kept.into_iter().flat_map(Terms::references);
        let usable =
            standing.availability() == Availability::Active || kept.any(|held| held == reference);
        usable
            .then_some(())
            .ok_or(ReferenceRefusal::Archived(reference))?;
        let money = self.terms.value().money().currency();
        let same = standing.currency().is_none_or(|held| held == money);
        same.then_some(()).ok_or(ReferenceRefusal::CurrencyMismatch)
    }

    /// Checks the method and every record the terms refer to.
    pub(super) async fn check(self, catalog: &impl Catalog) -> Result<(), RecurrenceRefusal> {
        self.terms.payment().accepted()?;
        let references = self.terms.references().collect();
        judged(self, catalog, references).await
    }
}

async fn judged(
    asked: Asked<'_>,
    catalog: &impl Catalog,
    references: Vec<Reference>,
) -> Result<(), RecurrenceRefusal> {
    for reference in references {
        let found = catalog.standing(asked.owner, reference).await?;
        asked.judge(reference, found)?;
    }
    Ok(())
}
