//! How a card purchase splits over consecutive statements (ADR 0003).

use std::num::NonZeroU16;

use super::Money;

/// The most installments a purchase has.
const MOST: u16 = 24;

fn checked(sum: Money, part: Money) -> Option<Money> {
    sum.checked_add(part).ok()
}

/// A number of installments, from 1 to 24.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct InstallmentCount(NonZeroU16);

impl InstallmentCount {
    /// One installment: the purchase is paid at once.
    pub const ONE: Self = Self(NonZeroU16::MIN);

    /// `count` installments, `None` outside 1 to 24.
    #[must_use]
    pub fn new(count: u16) -> Option<Self> {
        NonZeroU16::new(count)
            .filter(|found| found.get() <= MOST)
            .map(Self)
    }

    /// The number.
    #[must_use]
    pub const fn get(self) -> u16 {
        self.0.get()
    }
}

/// What a cancellation left: the first `kept` parts of what was `total`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Cut {
    kept: InstallmentCount,
    total: Money,
}

/// What a purchase bills, and in which installments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Billing {
    billed: Money,
    plan: InstallmentPlan,
}

impl Billing {
    /// The amount billed.
    #[must_use]
    pub const fn billed(self) -> Money {
        self.billed
    }

    /// Its installments.
    #[must_use]
    pub const fn plan(self) -> InstallmentPlan {
        self.plan
    }
}

/// The installments of a purchase. The amount of a purchase is what is billed: all of it, or,
/// after a cancellation, the parts that stayed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InstallmentPlan {
    count: InstallmentCount,
    cut: Option<Cut>,
}

impl Default for InstallmentPlan {
    fn default() -> Self {
        Self::over(InstallmentCount::ONE)
    }
}

impl InstallmentPlan {
    /// `count` installments, none cancelled.
    #[must_use]
    pub const fn over(count: InstallmentCount) -> Self {
        Self { count, cut: None }
    }

    /// The plan of `count` installments of `total` of which the first `kept` stayed. `None` unless
    /// `kept` is below `count`.
    #[must_use]
    pub fn cancelled(
        count: InstallmentCount,
        kept: InstallmentCount,
        total: Money,
    ) -> Option<Self> {
        let cut = Some(Cut { kept, total });
        (kept < count).then_some(Self { count, cut })
    }

    /// The number the purchase was made in.
    #[must_use]
    pub const fn count(self) -> InstallmentCount {
        self.count
    }

    /// The number that stayed after a cancellation, `None` without one.
    #[must_use]
    pub fn cancelled_after(self) -> Option<InstallmentCount> {
        self.cut.map(|cut| cut.kept)
    }

    /// The number billed.
    #[must_use]
    pub fn billed_count(self) -> InstallmentCount {
        self.cancelled_after().unwrap_or(self.count)
    }

    /// The amount of the whole purchase when `billed` is billed.
    #[must_use]
    pub fn total(self, billed: Money) -> Money {
        self.cut.map_or(billed, |cut| cut.total)
    }

    /// The billed parts in order, the first taking the remainder. They sum to `billed`.
    #[must_use]
    pub fn parts(self, billed: Money) -> Vec<Money> {
        let mut parts = self.total(billed).split(self.count.0);
        parts.truncate(usize::from(self.billed_count().get()));
        parts
    }

    /// Whether every installment of a purchase billed at `billed` has at least a minor unit.
    #[must_use]
    pub fn fits(self, billed: Money) -> bool {
        self.total(billed).minor_units() >= i64::from(self.count.get())
    }

    /// What is billed once only the first `kept` installments stay. `None` unless
    /// that cancels something, or when the sum is out of range.
    #[must_use]
    pub fn cut_after(self, billed: Money, kept: InstallmentCount) -> Option<Billing> {
        (kept < self.billed_count()).then_some(())?;
        let zero = Money::new(0, billed.currency());
        let mut stay = self.parts(billed).into_iter().take(usize::from(kept.get()));
        let left = stay.try_fold(zero, checked)?;
        let plan = Self::cancelled(self.count, kept, self.total(billed))?;
        Some(Billing { billed: left, plan })
    }
}
