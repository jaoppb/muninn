//! A write that commits or rolls back with the events.

use muninn_core::event_store::{Cause, ExpectedVersion};
use muninn_shared::store::events::Accompanied;

use super::support::{CounterEvent, Outcome, Scratch, counters, run, stream, user, write};

fn events_stored(scratch: &Scratch) -> Outcome<i64> {
    let query = "SELECT COUNT(*) FROM events";
    Ok(scratch.raw()?.query_row(query, [], |row| row.get(0))?)
}

#[test]
fn a_failing_accompanying_write_rolls_the_append_back() {
    let scratch = Scratch::new().unwrap();
    let adapter = counters(&scratch.store().unwrap());
    let target = stream(user());
    for (outcome, stored) in [(Err("refused"), 0), (Ok(()), 1)] {
        let opened = write(target, ExpectedVersion::NoStream, &[CounterEvent::Opened]).unwrap();
        let accompanied = Accompanied::new(opened, move |_| outcome.map_err(Cause::from));
        let appended = run(adapter.append_with(target, accompanied)).unwrap();
        assert_eq!(appended.is_ok(), outcome.is_ok());
        assert_eq!(events_stored(&scratch).unwrap(), stored);
    }
}
