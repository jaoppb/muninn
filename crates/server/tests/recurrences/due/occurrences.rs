//! The occurrences of a recurrence, confirmed as entries of the real entries slice.

use std::sync::Arc;

use axum::http::StatusCode;
use muninn_core::calendar::Instant;
use muninn_shared::clock::ManualClock;
use muninn_shared::config::Registration;
use serde_json::{Value, json};

use super::{
    Due, PAID, Settling, agrees_with_a_change_that_meets_its_confirmation,
    is_confirmed_by_one_entry, is_pending_again_once_its_entry_is_voided,
    stays_as_it_was_when_the_entry_is_refused, takes_one_of_two_confirmations_at_once,
};
use crate::support::rebuild::rebuild;
use crate::support::server::{HER, HIM, Server, refused, server_timed};
use crate::{NOW, OTHER, Outcome, RENT, Signed, rent, renting, signed, world};

const HIS_ACCOUNT: &str = "0198c0de-0000-7000-8000-0000000000a9";
const HIS_PLACE: &str = "0198c0de-0000-7000-8000-0000000000b9";

/// The occurrence of the rent in a month.
struct Occurrence(&'static str);

impl Due for Occurrence {
    fn path(&self) -> String {
        format!("/recurrences/{RENT}/occurrences/{}", self.0)
    }

    fn keeper(&self) -> String {
        format!("/recurrences/{RENT}")
    }

    fn taken(&self) -> &'static str {
        "occurrence_confirmed"
    }
}

/// The statuses of the occurrences listed in `body`, with their dates.
fn listed(body: &Value) -> Vec<String> {
    let items = body.get("items").and_then(Value::as_array);
    let lines = items.into_iter().flatten().map(|item| {
        let status = item.get("status").and_then(Value::as_str);
        let date = item.get("date").and_then(Value::as_str);
        format!("{} {}", date.unwrap_or("?"), status.unwrap_or("?"))
    });
    lines.collect()
}

impl Signed<'_> {
    fn upcoming(&self, days: u16) -> Outcome<Vec<String>> {
        Ok(listed(
            &self.get(&format!("/occurrences?days={days}"))?.body,
        ))
    }

    /// Chooses `zone`, over the choice of version `seen`.
    fn lives_in(&self, zone: &str, seen: u64) -> Outcome<()> {
        let chosen = json!({"zone": zone});
        let answer = self.change(("PUT /preferences/time-zone", seen), chosen)?;
        let done = answer.status.is_success();
        done.then_some(())
            .ok_or_else(|| format!("{answer:?}").into())
    }

    /// An account and a place of his own, for someone who is not Ana.
    fn housed(&self) -> Outcome<()> {
        let banks = self.get("/banks")?.body;
        let account = json!({"id": HIS_ACCOUNT, "name": "Conta", "bankId": banks["items"][0]["id"],
            "opening": {"balance": {"minorUnits": 10_000}, "date": "2026-02-01"}});
        self.post("/accounts", account)?;
        self.post("/places", json!({"id": HIS_PLACE, "name": "Casa"}))?;
        Ok(())
    }

    fn declares(&self, recurrence: Value) -> Outcome<()> {
        let answer = self.post("/recurrences", recurrence)?;
        let done = answer.status.is_success();
        done.then_some(())
            .ok_or_else(|| format!("{answer:?}").into())
    }

    /// The rent from its start, so that January is overdue.
    fn owes(&self) -> Outcome<()> {
        let mut owed = rent();
        owed["occurrencesFrom"] = json!("start");
        self.declares(owed)
    }
}

/// A server at noon of 2026-02-05 in UTC, when the east of the world is a day ahead.
fn noon() -> Outcome<Server> {
    let clock = ManualClock::new(Instant::from_unix_millis(NOW + 43_200_000));
    server_timed(Registration::Open, Arc::new(clock))
}

/// A bill of every Thursday from 2026-02-05, the day it is in UTC.
fn weekly(line: &str) -> Value {
    let mut bill = rent();
    bill["id"] = json!(line);
    bill["start"] = json!("2026-02-05");
    bill["rule"] = json!({"type": "week", "every": 1, "weekday": "thursday"});
    bill["occurrencesFrom"] = json!("start");
    bill
}

/// [`weekly`], paid from his account at his place.
fn his() -> Value {
    let mut bill = weekly(OTHER);
    bill["terms"]["placeId"] = json!(HIS_PLACE);
    bill["terms"]["paidFrom"]["accountId"] = json!(HIS_ACCOUNT);
    bill
}

/// Ana with her records, owing the rent of January.
fn owing(server: &Server) -> Outcome<Signed<'_>> {
    let ana = signed(server, HER)?;
    ana.furnished()?;
    ana.owes()?;
    Ok(ana)
}

#[test]
fn an_occurrence_is_confirmed_by_one_entry_however_often_it_is_sent() {
    let server = world().unwrap();
    let ana = renting(&server).unwrap();
    let february = Settling::new(&ana, Occurrence("2026-02"));
    is_confirmed_by_one_entry(&february);
    let entry = ana.get(&format!("/expenses/{PAID}")).unwrap().body;
    assert_eq!(entry["date"], json!("2026-02-28"), "{entry}");
    assert_eq!(entry["value"]["minorUnits"], json!(1_500), "{entry}");
}

#[test]
fn voiding_the_entry_returns_the_occurrence_to_pending_for_a_new_entry() {
    let server = world().unwrap();
    let ana = renting(&server).unwrap();
    let february = Settling::new(&ana, Occurrence("2026-02"));
    is_pending_again_once_its_entry_is_voided(&february);
}

#[test]
fn a_confirmation_the_entries_refuse_answers_their_code_and_changes_nothing() {
    let server = world().unwrap();
    let ana = renting(&server).unwrap();
    let february = Settling::new(&ana, Occurrence("2026-02"));
    stays_as_it_was_when_the_entry_is_refused(&february);
}

#[test]
fn two_confirmations_at_once_leave_one_entry() {
    let server = world().unwrap();
    let ana = renting(&server).unwrap();
    let february = Settling::new(&ana, Occurrence("2026-02"));
    takes_one_of_two_confirmations_at_once(&february);
}

#[test]
fn a_skip_or_an_adjustment_that_meets_a_confirmation_leaves_them_agreeing() {
    let moved = json!({"value": null, "date": "2026-03-02"});
    for met in [("PUT /skipped", Value::Null), ("PUT /adjustment", moved)] {
        let server = world().unwrap();
        let ana = renting(&server).unwrap();
        let february = Settling::new(&ana, Occurrence("2026-02"));
        agrees_with_a_change_that_meets_its_confirmation(&february, met);
    }
}

#[test]
fn an_adjustment_is_listed_and_the_confirmation_registers_it() {
    let server = world().unwrap();
    let ana = renting(&server).unwrap();
    let line = format!("PUT /recurrences/{RENT}/occurrences/2026-02/adjustment");
    let adjusted = json!({"value": {"minorUnits": 1_800}, "date": "2026-03-02"});
    let answer = ana.change((&line, 1), adjusted).unwrap();
    assert_eq!(answer.status, StatusCode::OK, "{answer:?}");
    assert_eq!(ana.upcoming(30).unwrap(), ["2026-03-02 pending"]);
    let february = Settling::new(&ana, Occurrence("2026-02"));
    february.confirm(PAID).unwrap();
    let entry = ana.get(&format!("/expenses/{PAID}")).unwrap().body;
    assert_eq!(entry["date"], json!("2026-03-02"), "{entry}");
    assert_eq!(entry["value"]["minorUnits"], json!(1_800), "{entry}");
}

#[test]
fn the_list_has_every_overdue_occurrence_then_the_days_asked() {
    let server = world().unwrap();
    let ana = owing(&server).unwrap();
    assert_eq!(ana.upcoming(7).unwrap(), ["2026-01-31 overdue"]);
    let month = ["2026-01-31 overdue", "2026-02-28 pending"];
    assert_eq!(ana.upcoming(30).unwrap(), month);
    let far = ana.get("/occurrences?days=367").unwrap();
    refused(&far, StatusCode::BAD_REQUEST, "invalid_request");
}

#[test]
fn pausing_with_an_overdue_occurrence_needs_the_choice() {
    let server = world().unwrap();
    let ana = owing(&server).unwrap();
    let line = format!("PUT /recurrences/{RENT}/paused");
    let silent = ana.change((&line, 1), Value::Null).unwrap();
    let unprocessable = StatusCode::UNPROCESSABLE_ENTITY;
    refused(&silent, unprocessable, "overdue_choice_required");
    let skipping = ana.change((&line, 1), json!({"overdue": "skip"})).unwrap();
    assert_eq!(skipping.body["status"], json!("paused"), "{skipping:?}");
    let range = format!("/recurrences/{RENT}/occurrences?from=2026-01-01&to=2026-01-31");
    let january = ana.get(&range).unwrap().body;
    assert_eq!(listed(&january), ["2026-01-31 skipped"]);
    assert_eq!(ana.upcoming(30).unwrap(), Vec::<String>::new());
}

/// It is 2026-02-06 in Kiritimati and still 2026-02-05 in Pago Pago. A person's day never goes
/// back, so moving west leaves what was overdue as it is.
#[test]
fn overdue_starts_at_the_midnight_of_each_persons_day() {
    let server = noon().unwrap();
    let ana = signed(&server, HER).unwrap();
    ana.furnished().unwrap();
    ana.lives_in("Pacific/Kiritimati", 0).unwrap();
    ana.declares(weekly(RENT)).unwrap();
    let bia = signed(&server, HIM).unwrap();
    bia.lives_in("Pacific/Pago_Pago", 0).unwrap();
    bia.housed().unwrap();
    bia.declares(his()).unwrap();
    assert_eq!(ana.upcoming(0).unwrap(), ["2026-02-05 overdue"]);
    assert_eq!(bia.upcoming(0).unwrap(), ["2026-02-05 pending"]);
    ana.lives_in("Pacific/Pago_Pago", 1).unwrap();
    rebuild(&server.directory).unwrap();
    assert_eq!(ana.upcoming(0).unwrap(), ["2026-02-05 overdue"]);
    assert_eq!(bia.upcoming(0).unwrap(), ["2026-02-05 pending"]);
}

#[test]
fn a_rebuild_keeps_every_occurrence_in_its_state() {
    let server = world().unwrap();
    let ana = owing(&server).unwrap();
    Settling::new(&ana, Occurrence("2026-01"))
        .confirm(PAID)
        .unwrap();
    let range = format!("/recurrences/{RENT}/occurrences?from=2026-01-01&to=2026-03-31");
    let before = ana.get(&range).unwrap().body;
    rebuild(&server.directory).unwrap();
    assert_eq!(ana.get(&range).unwrap().body, before);
    assert_eq!(
        listed(&before).first().map(String::as_str),
        Some("2026-01-31 confirmed")
    );
}
