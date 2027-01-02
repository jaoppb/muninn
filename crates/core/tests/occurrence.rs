//! The rules of an occurrence, and the suite that holds a slice to them.

use muninn_core::calendar::CalendarDate;
use muninn_core::occurrence::{Confirmation, Refusal, Standing};
use muninn_core::testing::occurrence::{Broken, Subject, check};

/// Which rule an occurrence leaves out.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Flaw {
    Nothing,
    ConfirmsTwice,
    ForgetsItsEntry,
    SkipsConfirmed,
    UndoesAnything,
}

/// An occurrence kept in memory, with a flaw.
struct Kept {
    flaw: Flaw,
    standing: Standing<u32>,
    entries: u32,
}

impl Kept {
    const fn with(flaw: Flaw) -> Self {
        Self {
            flaw,
            standing: Standing::pending(),
            entries: 0,
        }
    }
}

impl Subject for Kept {
    type Entry = u32;

    fn entry(&mut self) -> u32 {
        self.entries = self.entries.wrapping_add(1);
        self.entries
    }

    fn standing(&self) -> Standing<u32> {
        self.standing
    }

    fn confirm(&mut self, entry: u32) -> Result<(), Refusal> {
        let before = match self.flaw {
            Flaw::ConfirmsTwice => Standing::pending(),
            _ => self.standing,
        };
        self.standing = match before.confirm(entry)? {
            Confirmation::New(confirmed) => confirmed,
            Confirmation::Repeated => before,
        };
        Ok(())
    }

    fn void(&mut self, entry: u32) -> Result<(), Refusal> {
        let voided = self.standing.void(entry)?;
        self.standing = match self.flaw {
            Flaw::ForgetsItsEntry => Standing::pending(),
            _ => voided,
        };
        Ok(())
    }

    fn skip(&mut self) -> Result<(), Refusal> {
        let skipped = match self.flaw {
            Flaw::SkipsConfirmed => Standing::pending().skip(),
            _ => self.standing.skip(),
        };
        self.standing = skipped?;
        Ok(())
    }

    fn undo_skip(&mut self) -> Result<(), Refusal> {
        let undone = match self.flaw {
            Flaw::UndoesAnything => Ok(self.standing),
            _ => self.standing.undo_skip(),
        };
        self.standing = undone?;
        Ok(())
    }

    fn adjust(&mut self) -> Result<(), Refusal> {
        self.standing.adjustable()
    }
}

#[test]
fn an_occurrence_that_keeps_the_rules_passes() {
    assert_eq!(check(&mut Kept::with(Flaw::Nothing)), Ok(()));
}

#[test]
fn a_second_entry_for_a_confirmed_occurrence_is_caught() {
    let found = check(&mut Kept::with(Flaw::ConfirmsTwice));
    assert_eq!(found, Err(Broken::ConfirmedChanged));
}

#[test]
fn an_occurrence_that_forgets_its_voided_entry_is_caught() {
    let found = check(&mut Kept::with(Flaw::ForgetsItsEntry));
    assert_eq!(found, Err(Broken::Void));
}

#[test]
fn a_skip_of_a_confirmed_occurrence_is_caught() {
    let found = check(&mut Kept::with(Flaw::SkipsConfirmed));
    assert_eq!(found, Err(Broken::ConfirmedChanged));
}

#[test]
fn an_undo_without_a_skip_is_caught() {
    let found = check(&mut Kept::with(Flaw::UndoesAnything));
    assert_eq!(found, Err(Broken::Undo));
}

#[test]
fn a_pending_occurrence_is_overdue_from_the_day_after_its_date() {
    let day = |day| CalendarDate::new(2027, 3, day).unwrap();
    let pending = Standing::<u32>::pending();
    assert!(!pending.is_overdue(day(10), day(9)));
    assert!(!pending.is_overdue(day(10), day(10)));
    assert!(pending.is_overdue(day(10), day(11)));
}

#[test]
fn a_confirmed_or_skipped_occurrence_is_never_overdue() {
    let day = |day| CalendarDate::new(2027, 3, day).unwrap();
    let skipped = Standing::<u32>::pending().skip().unwrap();
    assert!(!skipped.is_overdue(day(10), day(20)));
    let mut confirmed = Kept::with(Flaw::Nothing);
    confirmed.confirm(1).unwrap();
    assert!(!confirmed.standing().is_overdue(day(10), day(20)));
}

#[test]
fn an_occurrence_pending_again_after_a_void_is_overdue_again() {
    let day = |day| CalendarDate::new(2027, 3, day).unwrap();
    let mut kept = Kept::with(Flaw::Nothing);
    kept.confirm(1).unwrap();
    kept.void(1).unwrap();
    assert!(kept.standing().is_overdue(day(10), day(20)));
    assert!(kept.standing().had_entry());
}
