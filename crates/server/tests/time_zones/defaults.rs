//! Changes of zone, by the person or of the server's default, and what they leave of the past.

use std::sync::Arc;

use muninn::router::router;
use muninn_core::calendar::TimeZone;
use muninn_shared::clock::ManualClock;
use muninn_shared::config::{Registration, RequestIdPolicy};
use serde_json::{Value, json};

use super::support::http::ORIGIN;
use super::support::rebuild::rebuild;
use super::support::server::{HER, Server};
use super::{
    FEB_10, HOUR, Outcome, SAO_PAULO, Signed, TOKYO, back, buyer, instant_of, support, world,
};

/// The server started again with `zone` as its default.
fn restarted(server: &Server, clock: &ManualClock, zone: &str) -> Outcome<Server> {
    let clock = Arc::new(clock.clone());
    let state = support::app_at(&server.directory, Registration::Open, clock)?;
    let zone: TimeZone = zone.parse()?;
    let runtime = tokio::runtime::Runtime::new()?;
    runtime.block_on(state.preferences().record_default(zone))?;
    let edge = support::edge(ORIGIN, &[])?;
    Ok(Server {
        directory: server.directory.clone(),
        app: router(RequestIdPolicy::Generate, edge, state),
        setup: None,
    })
}

/// Her last closed and her open statement, whether each is open.
fn open(her: &Signed<'_>) -> [bool; 2] {
    ["2026-02-10", "2026-03-10"].map(|closing| her.open(closing).unwrap())
}

/// Who changes the zone a person follows.
#[derive(Debug, Clone, Copy)]
enum Through {
    /// The person, through their own choice.
    Person,
    /// The operator, through the server's default.
    Default,
}

/// Changes it to `zone` at `instant`, and answers which of her statements are open.
fn changed(through: Through, instant: i64, zone: &str) -> [bool; 2] {
    let (server, clock) = world().unwrap();
    buyer(&server).unwrap();
    clock.set(instant_of(instant));
    if matches!(through, Through::Default) {
        let server = restarted(&server, &clock, zone).unwrap();
        return open(&back(&server, HER).unwrap());
    }
    let her = back(&server, HER).unwrap();
    her.choose(zone, 0).unwrap();
    open(&her)
}

#[test]
fn a_move_east_closes_the_open_statement_once_its_day_has_come_there() {
    // 16:00 on the 9th in UTC is already the 10th in Tokyo.
    for through in [Through::Person, Through::Default] {
        let seen = changed(through, FEB_10 - 8 * HOUR, TOKYO);
        assert_eq!(seen, [false, true], "{through:?}");
    }
}

#[test]
fn a_move_west_reopens_no_closed_statement() {
    // Midnight of the 10th in UTC, still the 9th in São Paulo.
    for through in [Through::Person, Through::Default] {
        let seen = changed(through, FEB_10, SAO_PAULO);
        assert_eq!(seen, [false, true], "{through:?}");
    }
}

/// The card's statements and February as the server tells them.
fn past(her: &Signed<'_>) -> Value {
    let february = her.due("2026-02").unwrap();
    json!([
        her.told("2026-02-10").unwrap(),
        february,
        her.statements().unwrap()
    ])
}

#[test]
fn rebuilding_after_a_change_of_zone_and_of_default_gives_the_same_past_statements() {
    let (server, clock) = world().unwrap();
    buyer(&server).unwrap();
    clock.set(instant_of(FEB_10));
    let server = restarted(&server, &clock, SAO_PAULO).unwrap();
    let her = back(&server, HER).unwrap();
    her.choose(TOKYO, 0).unwrap();
    her.close_on_the_20th().unwrap();
    let before = past(&her);
    rebuild(&server.directory).unwrap();
    assert_eq!(past(&her), before);
    assert!(!her.open("2026-02-10").unwrap());
}
