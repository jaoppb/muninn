//! What comes due and is confirmed as an entry. The rules are written over [`Due`], so that the
//! payments of a loan can run them too (#243).

use axum::http::StatusCode;
use serde_json::{Value, json};

use super::support::http::Answer;
use super::support::server::refused;
use super::{ACCOUNT, Outcome, Signed};

#[cfg(test)]
mod occurrences;
#[cfg(test)]
mod zones;

/// The entry that confirms first.
const PAID: &str = "0198c0de-0000-7000-8000-0000000000f1";
/// The entry that is sent next.
const AGAIN: &str = "0198c0de-0000-7000-8000-0000000000f2";

/// Something that comes due and is confirmed as an expense, by `PUT {path}/confirmed`.
trait Due: Sync {
    /// Where it is read.
    fn path(&self) -> String;
    /// The record whose version `If-Match` states.
    fn keeper(&self) -> String;
    /// The code that refuses another entry once one confirms it.
    fn taken(&self) -> &'static str;
}

/// One thing that is due, and the person it is due to.
struct Settling<'world, D> {
    person: &'world Signed<'world>,
    due: D,
}

impl<'world, D: Due> Settling<'world, D> {
    const fn new(person: &'world Signed<'world>, due: D) -> Self {
        Self { person, due }
    }

    fn version(&self, path: &str) -> Outcome<u64> {
        let body = self.person.get(path)?.body;
        let version = body.get("version").and_then(Value::as_u64);
        version.ok_or_else(|| format!("{path}: {body}").into())
    }

    fn seen(&self) -> Outcome<u64> {
        self.version(&self.due.keeper())
    }

    fn confirm_at(&self, entry: &str, seen: u64) -> Outcome<Answer> {
        let line = format!("PUT {}/confirmed", self.due.path());
        self.person.change((&line, seen), json!({"entryId": entry}))
    }

    fn confirm(&self, entry: &str) -> Outcome<Answer> {
        self.confirm_at(entry, self.seen()?)
    }

    fn read(&self) -> Outcome<Value> {
        Ok(self.person.get(&self.due.path())?.body)
    }

    fn act(&self, path: &str, state: &str) -> Outcome<()> {
        let line = format!("PUT {path}/{state}");
        let answer = self
            .person
            .change((&line, self.version(path)?), Value::Null)?;
        let done = answer.status.is_success();
        done.then_some(())
            .ok_or_else(|| format!("{answer:?}").into())
    }

    /// The ids of the entries that are not voided.
    fn active(&self) -> Outcome<Vec<String>> {
        let body = self.person.get("/entries")?.body;
        let items = body.get("items").and_then(Value::as_array);
        let ids = items
            .into_iter()
            .flatten()
            .filter_map(|item| item.get("id"));
        Ok(ids.filter_map(Value::as_str).map(str::to_owned).collect())
    }

    fn raced(&self, entry: &str, seen: u64) -> Result<StatusCode, String> {
        let answer = self.confirm_at(entry, seen);
        answer
            .map(|answer| answer.status)
            .map_err(|error| error.to_string())
    }
}

fn is_confirmed_by_one_entry<D: Due>(world: &Settling<'_, D>) {
    let first = world.confirm(PAID).unwrap();
    assert_eq!(first.status, StatusCode::OK, "{first:?}");
    assert_eq!(first.body["status"], json!("confirmed"), "{first:?}");
    assert_eq!(first.body["entryId"], json!(PAID), "{first:?}");
    let again = world.confirm(PAID).unwrap();
    assert_eq!(again.status, StatusCode::OK, "{again:?}");
    assert_eq!(again.body, first.body);
    let other = world.confirm(AGAIN).unwrap();
    refused(&other, StatusCode::CONFLICT, world.due.taken());
    assert_eq!(world.active().unwrap(), [PAID]);
}

fn is_pending_again_once_its_entry_is_voided<D: Due>(world: &Settling<'_, D>) {
    let pending = world.read().unwrap();
    world.confirm(PAID).unwrap();
    world.act(&format!("/expenses/{PAID}"), "voided").unwrap();
    let read = world.read().unwrap();
    assert_eq!(read["status"], pending["status"], "{read}");
    assert_eq!(read["entryId"], Value::Null, "{read}");
    assert_eq!(read["history"], json!("had_entry"), "{read}");
    let voided = world.confirm(PAID).unwrap();
    refused(&voided, StatusCode::CONFLICT, "already_exists");
    assert_eq!(world.read().unwrap(), read);
    let next = world.confirm(AGAIN).unwrap();
    assert_eq!(next.body["entryId"], json!(AGAIN), "{next:?}");
    assert_eq!(world.active().unwrap(), [AGAIN]);
}

fn stays_as_it_was_when_the_entry_is_refused<D: Due>(world: &Settling<'_, D>) {
    let before = world.read().unwrap();
    world
        .act(&format!("/accounts/{ACCOUNT}"), "archived")
        .unwrap();
    let answer = world.confirm(PAID).unwrap();
    refused(
        &answer,
        StatusCode::UNPROCESSABLE_ENTITY,
        "account_archived",
    );
    assert_eq!(world.read().unwrap(), before);
    assert_eq!(world.active().unwrap(), Vec::<String>::new());
}

fn takes_one_of_two_confirmations_at_once<D: Due>(world: &Settling<'_, D>) {
    let seen = world.seen().unwrap();
    let answers = std::thread::scope(|scope| {
        let one = scope.spawn(|| world.raced(PAID, seen));
        let two = scope.spawn(|| world.raced(AGAIN, seen));
        [one.join(), two.join()]
    });
    let statuses = answers.map(|answer| answer.map_err(|_| "a confirmation panicked"));
    let won = statuses.iter().flatten().flatten();
    assert_eq!(
        won.filter(|status| status.is_success()).count(),
        1,
        "{statuses:?}"
    );
    let active = world.active().unwrap();
    assert_eq!(active.len(), 1, "{active:?}");
    assert_eq!(world.read().unwrap()["entryId"], json!(active.first()));
}

/// `met` is a line under the path such as `PUT /skipped`, and its body, sent while an entry
/// confirms.
fn agrees_with_a_change_that_meets_its_confirmation<D: Due>(
    world: &Settling<'_, D>,
    met: (&str, Value),
) {
    let seen = world.seen().unwrap();
    let (method, state) = met.0.split_once(' ').unwrap();
    let line = format!("{method} {}{state}", world.due.path());
    let change = || {
        world
            .person
            .change((&line, seen), met.1)
            .map(|answer| answer.status)
    };
    std::thread::scope(|scope| {
        let confirming = scope.spawn(|| world.raced(PAID, seen));
        let changing = scope.spawn(|| change().map_err(|error| error.to_string()));
        [confirming.join().is_ok(), changing.join().is_ok()]
    });
    let confirmed = world.read().unwrap()["status"] == json!("confirmed");
    let entries = if confirmed {
        vec![PAID.to_owned()]
    } else {
        Vec::new()
    };
    assert_eq!(world.active().unwrap(), entries);
}
