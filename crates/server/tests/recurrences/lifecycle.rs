//! A recurrence from its declaration to its end.

use axum::http::{StatusCode, header};
use serde_json::{Value, json};

use super::support::rebuild::rebuild;
use super::support::server::HER;
use super::{ACCOUNT, OTHER, RENT, SOURCE, rent, renting, signed, spent, world};

#[test]
fn a_declared_recurrence_answers_its_rule_status_and_next_date() {
    let server = world().unwrap();
    let ana = signed(&server, HER).unwrap();
    ana.furnished().unwrap();
    let created = ana.post("/recurrences", rent()).unwrap();
    assert_eq!(created.status, StatusCode::CREATED, "{created:?}");
    let location = format!("/api/v1/recurrences/{RENT}");
    let sent = created.headers.get(header::LOCATION);
    assert_eq!(
        sent.and_then(|value| value.to_str().ok()),
        Some(location.as_str())
    );
    let read = ana.get(&format!("/recurrences/{RENT}")).unwrap().body;
    assert_eq!(read["status"], json!("active"), "{read}");
    assert_eq!(read["nextDate"], json!("2026-02-28"), "{read}");
    assert_eq!(read["rule"], rent()["rule"], "{read}");
    assert_eq!(read["version"], json!(1), "{read}");
}

#[test]
fn a_day_a_month_lacks_falls_on_its_last_day() {
    let server = world().unwrap();
    let ana = renting(&server).unwrap();
    let dates = ana.dates("2026-01-01", "2026-04-30").unwrap();
    assert_eq!(
        dates,
        ["2026-01-31", "2026-02-28", "2026-03-31", "2026-04-30"]
    );
}

#[test]
fn an_income_every_two_weeks_stops_after_its_number_of_times() {
    let server = world().unwrap();
    let ana = signed(&server, HER).unwrap();
    ana.furnished().unwrap();
    let income = json!({"id": RENT, "start": "2026-02-05",
        "terms": {"type": "income", "value": {"minorUnits": 900}, "accountId": ACCOUNT,
            "sourceId": SOURCE},
        "rule": {"type": "week", "every": 2, "weekday": "friday"},
        "limit": {"type": "times", "times": 2}});
    let created = ana.post("/recurrences", income).unwrap();
    assert_eq!(created.status, StatusCode::CREATED, "{created:?}");
    let dates = ana.dates("2026-02-01", "2026-12-31").unwrap();
    assert_eq!(dates, ["2026-02-06", "2026-02-20"]);
}

#[test]
fn an_edit_applies_from_the_chosen_day_and_keeps_earlier_dates() {
    let server = world().unwrap();
    let ana = renting(&server).unwrap();
    let edit = json!({"from": "2026-03-01", "terms": spent(),
        "rule": {"type": "month", "every": 1, "day": 10}});
    let line = format!("PUT /recurrences/{RENT}");
    let edited = ana.change((&line, 1), edit).unwrap();
    assert_eq!(edited.status, StatusCode::OK, "{edited:?}");
    let dates = ana.dates("2026-01-01", "2026-04-30").unwrap();
    assert_eq!(
        dates,
        ["2026-01-31", "2026-02-28", "2026-03-10", "2026-04-10"]
    );
}

#[test]
fn a_recurrence_is_paused_resumed_and_ended() {
    let server = world().unwrap();
    let ana = renting(&server).unwrap();
    let paused = format!("PUT /recurrences/{RENT}/paused");
    let answer = ana.change((&paused, 1), Value::Null).unwrap();
    assert_eq!(answer.body["status"], json!("paused"), "{answer:?}");
    assert_eq!(answer.body["nextDate"], Value::Null, "{answer:?}");
    let resumed = format!("DELETE /recurrences/{RENT}/paused");
    let answer = ana.change((&resumed, 2), Value::Null).unwrap();
    assert_eq!(answer.body["nextDate"], json!("2026-02-28"), "{answer:?}");
    let ended = format!("PUT /recurrences/{RENT}/ended");
    let answer = ana.change((&ended, 3), Value::Null).unwrap();
    assert_eq!(answer.body["status"], json!("ended"), "{answer:?}");
    assert_eq!(
        ana.dates("2026-01-01", "2026-12-31").unwrap(),
        ["2026-01-31"]
    );
}

#[test]
fn recurrences_are_listed_newest_first() {
    let server = world().unwrap();
    let ana = renting(&server).unwrap();
    let mut second = rent();
    second["id"] = json!(OTHER);
    ana.post("/recurrences", second).unwrap();
    let page = ana.get("/recurrences?limit=1").unwrap().body;
    assert_eq!(page["items"][0]["id"], json!(OTHER), "{page}");
    assert_eq!(page["next"], json!(OTHER), "{page}");
    let rest = ana
        .get(&format!("/recurrences?limit=1&cursor={OTHER}"))
        .unwrap()
        .body;
    assert_eq!(rest["items"][0]["id"], json!(RENT), "{rest}");
    assert_eq!(rest["next"], Value::Null, "{rest}");
}

#[test]
fn rebuilding_the_read_models_keeps_every_recurrence() {
    let server = world().unwrap();
    let ana = renting(&server).unwrap();
    ana.change((&format!("PUT /recurrences/{RENT}/paused"), 1), Value::Null)
        .unwrap();
    let before = ana.get("/recurrences").unwrap().body;
    rebuild(&server.directory).unwrap();
    assert_eq!(ana.get("/recurrences").unwrap().body, before);
}
