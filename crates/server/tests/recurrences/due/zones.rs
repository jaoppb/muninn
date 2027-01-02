//! The occurrences of a recurrence when the server's default zone changes.

use std::sync::Arc;

use muninn::router::router;
use muninn_core::calendar::{Instant, TimeZone};
use muninn_shared::clock::ManualClock;
use muninn_shared::config::{Registration, RequestIdPolicy};
use serde_json::{Value, json};

use super::{PAID, Settling};
use crate::support::http::ORIGIN;
use crate::support::rebuild::rebuild;
use crate::support::server::{HER, Server, server_timed};
use crate::{NOW, Outcome, RENT, Signed, rent, signed, support};

/// The rent in a month, which nobody else confirms here.
struct Month(&'static str);

impl super::Due for Month {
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

/// The occurrences of the rent from January to March, and those to settle.
fn seen(person: &Signed<'_>) -> Outcome<[Value; 2]> {
    let range = format!("/recurrences/{RENT}/occurrences?from=2026-01-01&to=2026-03-31");
    let upcoming = person.get("/occurrences?days=30")?.body;
    Ok([person.get(&range)?.body, upcoming])
}

#[test]
fn a_rebuild_under_another_default_zone_keeps_every_occurrence_in_its_state() {
    let clock = ManualClock::new(Instant::from_unix_millis(NOW + 43_200_000));
    let server = server_timed(Registration::Open, Arc::new(clock.clone())).unwrap();
    let ana = signed(&server, HER).unwrap();
    ana.furnished().unwrap();
    let mut owed = rent();
    owed["occurrencesFrom"] = json!("start");
    ana.post("/recurrences", owed).unwrap();
    Settling::new(&ana, Month("2026-01")).confirm(PAID).unwrap();
    let before = seen(&ana).unwrap();
    let moved = restarted(&server, &clock, "Pacific/Pago_Pago").unwrap();
    let there = Signed {
        server: &moved,
        cookie: ana.cookie.clone(),
        csrf: ana.csrf,
    };
    assert_eq!(seen(&there).unwrap(), before);
    rebuild(&moved.directory).unwrap();
    assert_eq!(seen(&there).unwrap(), before);
    assert_eq!(before[0]["items"][0]["status"], json!("confirmed"));
}
