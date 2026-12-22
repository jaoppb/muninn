//! The isolation contract catches the ways a slice can leak.

use std::collections::HashMap;
use std::future::{Future, ready};
use std::pin::pin;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll, Waker};

use muninn_core::Uuid;
use muninn_core::event_store::Cause;
use muninn_core::ids::UserId;
use muninn_core::testing::isolation::{Breach, Subject, check};

/// Which ownership checks the notes leave out.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Leak {
    Nothing,
    Read,
    Change,
    List,
}

type Rows = HashMap<u128, (UserId, u32)>;

/// Notes: an owner and how often each was changed.
struct Notes {
    leak: Leak,
    rows: Mutex<Rows>,
}

/// Who asks for which note, through which operation.
#[derive(Clone, Copy)]
struct Asked {
    actor: UserId,
    record: u128,
}

impl Notes {
    fn rows(&self) -> MutexGuard<'_, Rows> {
        self.rows.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn answer(&self, asked: Asked, operation: Leak) -> Option<u32> {
        let found = self.rows().get(&asked.record).copied();
        let open = self.leak == operation;
        let visible = found.filter(|(owner, _)| open || *owner == asked.actor);
        visible.map(|(_, changes)| changes)
    }

    fn edit(&self, asked: Asked) -> Option<u32> {
        let found = self.answer(asked, Leak::Change);
        let mut rows = self.rows();
        let row = rows.get(&asked.record).filter(|_| found.is_some());
        let bumped = row.map(|(owner, changes)| (*owner, changes.saturating_add(1)));
        rows.extend(bumped.map(|row| (asked.record, row)));
        drop(rows);
        found
    }
}

impl Subject for Notes {
    type Key = u128;
    type Answer = Option<u32>;

    fn create(&self, owner: UserId) -> impl Future<Output = Result<u128, Cause>> + Send {
        self.rows().insert(1, (owner, 0));
        ready(Ok(1))
    }

    fn missing(&self) -> u128 {
        2
    }

    fn read(
        &self,
        actor: UserId,
        record: u128,
    ) -> impl Future<Output = Result<Option<u32>, Cause>> + Send {
        ready(Ok(self.answer(Asked { actor, record }, Leak::Read)))
    }

    fn change(
        &self,
        actor: UserId,
        record: u128,
    ) -> impl Future<Output = Result<Option<u32>, Cause>> + Send {
        ready(Ok(self.edit(Asked { actor, record })))
    }

    fn list(&self, actor: UserId) -> impl Future<Output = Result<Vec<u128>, Cause>> + Send {
        let shown = self.answer(Asked { actor, record: 1 }, Leak::List);
        ready(Ok(shown.map(|_| 1).into_iter().collect()))
    }
}

fn checked(leak: Leak) -> Result<(), Breach> {
    let notes = Notes {
        leak,
        rows: Mutex::default(),
    };
    let owner = UserId::from(Uuid::from_u128(1));
    let stranger = UserId::from(Uuid::from_u128(2));
    block_on(check(&notes, owner, stranger))
}

/// The fake's futures never wait, so one poll finishes them.
fn block_on(future: impl Future<Output = Result<(), Breach>>) -> Result<(), Breach> {
    let mut context = Context::from_waker(Waker::noop());
    match pin!(future).poll(&mut context) {
        Poll::Ready(outcome) => outcome,
        Poll::Pending => Err(Breach::Failed("the fake waited".into())),
    }
}

#[test]
fn a_slice_that_checks_ownership_passes() {
    checked(Leak::Nothing).unwrap();
}

#[test]
fn each_missing_ownership_check_is_caught() {
    assert!(matches!(checked(Leak::Read), Err(Breach::Read)));
    assert!(matches!(checked(Leak::Change), Err(Breach::Change)));
    assert!(matches!(checked(Leak::List), Err(Breach::Listed)));
}
