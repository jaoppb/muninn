//! The dates a list of versions gives, each one overriding those before it from its day on.

use muninn_core::calendar::CalendarDate;

use super::{Boundary, Limit, Period, Version};

/// One date of a recurrence and the week or month it belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Occurrence {
    period: Period,
    date: CalendarDate,
}

impl Occurrence {
    /// The occurrence of `period` on `date`.
    #[must_use]
    pub const fn new(period: Period, date: CalendarDate) -> Self {
        Self { period, date }
    }

    /// The week or month.
    #[must_use]
    pub const fn period(self) -> Period {
        self.period
    }

    /// The date.
    #[must_use]
    pub const fn date(self) -> CalendarDate {
        self.date
    }
}

/// A date with the limit of the version that gave it.
#[derive(Debug, Clone, Copy)]
pub(in crate::domain) struct Dated {
    occurrence: Occurrence,
    limit: Limit,
}

impl Dated {
    pub(in crate::domain) const fn occurrence(self) -> Occurrence {
        self.occurrence
    }

    pub(in crate::domain) const fn limit(self) -> Limit {
        self.limit
    }
}

/// What `version` gives its week or month of `period`.
fn dated(version: &Version, period: Period) -> Option<Dated> {
    let date = version.plan().rule().date_in(period)?;
    Some(Dated {
        occurrence: Occurrence { period, date },
        limit: version.plan().limit(),
    })
}

/// The dates of the rule of `version` from its anchor up to `horizon`, whatever day it applies
/// from.
fn grid(version: &Version, horizon: CalendarDate) -> impl Iterator<Item = Dated> + '_ {
    let every = version.plan().rule().every();
    let anchor = version.period_of(version.span().anchor());
    let periods = std::iter::successors(Some(anchor), move |period| period.after(every));
    periods
        .map_while(|period| dated(version, period))
        .take_while(move |found| found.occurrence.date <= horizon)
}

/// The one of `old` and `new` that a week or month keeps, when they are on opposite sides of the
/// day `version` applies from.
fn contested(old: &[Dated], new: &[Dated], version: &Version) -> Option<Dated> {
    let from = version.span().from();
    let period = version.period_of(from);
    let find = |side: &[Dated]| {
        side.iter()
            .find(|found| found.occurrence.period == period)
            .copied()
    };
    let (before, after) = (find(old)?, find(new)?);
    let opposite = (before.occurrence.date < from) != (after.occurrence.date < from);
    opposite.then(|| match version.span().boundary() {
        Boundary::OldDate => before,
        Boundary::NewDate => after,
    })
}

/// `old` with `version` taking over from its day on.
fn overlaid(old: Vec<Dated>, version: &Version, horizon: CalendarDate) -> Vec<Dated> {
    let from = version.span().from();
    let new: Vec<Dated> = grid(version, horizon).collect();
    let kept = contested(&old, &new, version);
    let taken = kept.map(|found| found.occurrence.period);
    let free = move |found: &Dated| Some(found.occurrence.period) != taken;
    let earlier = old.into_iter().filter(|found| found.occurrence.date < from);
    let later = new
        .into_iter()
        .filter(|found| found.occurrence.date >= from);
    let between = earlier.filter(free).chain(kept);
    between.chain(later.filter(free)).collect()
}

/// The dates `versions` give up to `horizon`, before limits, pauses and the end.
pub(in crate::domain) fn dates(versions: &[Version], horizon: CalendarDate) -> Vec<Dated> {
    let mut all = versions.iter();
    let first = all.next().map_or_else(Vec::new, |version| {
        let from = version.span().from();
        let grid = grid(version, horizon);
        grid.filter(|found| found.occurrence.date >= from).collect()
    });
    all.fold(first, |old, version| overlaid(old, version, horizon))
}
