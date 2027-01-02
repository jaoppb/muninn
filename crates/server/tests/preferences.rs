//! A person's language, theme and time zone, through the API on SQLite.

use std::error::Error;

use axum::http::StatusCode;
use muninn_shared::config::Registration;
use serde_json::{Value, json};

#[cfg(test)]
pub mod support;

use support::http::{Answer, Sent, send, send_if_match};
use support::server::{HER, HIM, PASSWORD, Person, Server, server};

type Outcome<T> = Result<T, Box<dyn Error>>;

const VERSIONS: &str = "preferences-version";

/// A person who has registered and signed in.
struct Signed<'server> {
    server: &'server Server,
    cookie: String,
    csrf: String,
}

fn signed(server: &Server, person: Person) -> Outcome<Signed<'_>> {
    server.register(person)?;
    let cookie = server.sign_in(person.email, PASSWORD)?.cookie();
    let csrf = server.csrf(&cookie)?;
    Ok(Signed {
        server,
        cookie,
        csrf,
    })
}

impl Signed<'_> {
    fn sent(&self, line: &'static str, body: Value) -> Sent {
        Sent {
            line,
            body,
            cookie: self.cookie.clone(),
            csrf: self.csrf.clone(),
        }
    }

    fn get(&self, line: &'static str) -> Outcome<Answer> {
        send(&self.server.app, self.sent(line, Value::Null))
    }

    /// `asked` is a line and the version seen.
    fn put(&self, asked: (&'static str, u64), chosen: &str) -> Outcome<Answer> {
        let sent = self.sent(asked.0, json!({"chosen": chosen}));
        send_if_match(&self.server.app, sent, Some(asked.1))
    }
}

fn open() -> Outcome<Server> {
    server(Registration::Open)
}

fn unchosen(effective: &str) -> Value {
    json!({"chosen": null, "effective": effective, "version": 0})
}

fn versions(answer: &Answer) -> Option<&str> {
    let header = answer.headers.get(VERSIONS)?;
    header.to_str().ok()
}

#[test]
fn nothing_chosen_reads_as_the_registration_language_and_the_system_theme() {
    let server = open().unwrap();
    let ana = signed(&server, HER).unwrap();
    let found = ana.get("GET /preferences").unwrap();
    assert_eq!(found.status, StatusCode::OK);
    assert_eq!(found.body["locale"], unchosen("pt-BR"));
    assert_eq!(found.body["theme"], unchosen("system"));
    assert_eq!(found.body["timeZone"]["chosen"], Value::Null);
    assert_eq!(versions(&found), Some("0.0.0"));
}

#[test]
fn a_choice_is_answered_by_the_preferences_and_the_session() {
    let server = open().unwrap();
    let ana = signed(&server, HER).unwrap();
    let chosen = ana.put(("PUT /preferences/locale", 0), "en").unwrap();
    let expected = json!({"chosen": "en", "effective": "en", "version": 1});
    assert_eq!(chosen.body, expected);
    assert_eq!(chosen.headers["etag"], "\"1\"");
    assert_eq!(versions(&chosen), Some("1.0.0"));
    ana.put(("PUT /preferences/theme", 0), "dark").unwrap();
    let session = ana.get("GET /sessions/current").unwrap().body;
    assert_eq!(session["preferences"]["locale"], expected);
    assert_eq!(session["preferences"]["theme"]["effective"], "dark");
    assert_eq!(session["user"]["locale"], "en");
}

#[test]
fn a_choice_made_elsewhere_shows_in_the_version_of_any_answer() {
    let server = open().unwrap();
    let ana = signed(&server, HER).unwrap();
    assert_eq!(versions(&ana.get("GET /tags").unwrap()), Some("0.0.0"));
    let cookie = server.sign_in(HER.email, PASSWORD).unwrap().cookie();
    let csrf = server.csrf(&cookie).unwrap();
    let other = Signed {
        server: &server,
        cookie,
        csrf,
    };
    other.put(("PUT /preferences/theme", 0), "light").unwrap();
    assert_eq!(versions(&ana.get("GET /tags").unwrap()), Some("0.1.0"));
}

#[test]
fn a_change_needs_the_version_that_was_seen() {
    let server = open().unwrap();
    let ana = signed(&server, HER).unwrap();
    let sent = ana.sent("PUT /preferences/theme", json!({"chosen": "dark"}));
    let unnamed = send(&server.app, sent).unwrap();
    assert_eq!(unnamed.status, StatusCode::PRECONDITION_REQUIRED);
    ana.put(("PUT /preferences/theme", 0), "dark").unwrap();
    let stale = ana.put(("PUT /preferences/theme", 0), "light").unwrap();
    assert_eq!(stale.status, StatusCode::PRECONDITION_FAILED);
}

#[test]
fn an_unknown_language_or_theme_is_refused() {
    let server = open().unwrap();
    let ana = signed(&server, HER).unwrap();
    let language = ana.put(("PUT /preferences/locale", 0), "fr").unwrap();
    assert_eq!(language.status, StatusCode::BAD_REQUEST);
    let theme = ana.put(("PUT /preferences/theme", 0), "sepia").unwrap();
    assert_eq!(theme.status, StatusCode::BAD_REQUEST);
}

#[test]
fn nobody_reads_or_changes_the_preferences_of_another() {
    let server = open().unwrap();
    let ana = signed(&server, HER).unwrap();
    ana.put(("PUT /preferences/theme", 0), "dark").unwrap();
    let bia = signed(&server, HIM).unwrap();
    let found = bia.get("GET /preferences").unwrap().body;
    assert_eq!(found["theme"], unchosen("system"));
    let stolen = bia.put(("PUT /preferences/theme", 1), "light").unwrap();
    assert_eq!(stolen.status, StatusCode::PRECONDITION_FAILED);
    let kept = ana.get("GET /preferences").unwrap().body;
    assert_eq!(kept["theme"]["effective"], "dark");
}

#[test]
fn nothing_is_answered_without_a_session() {
    let server = open().unwrap();
    let refused = server.post("PUT /preferences/theme", json!({"chosen": "dark"}));
    assert_eq!(refused.unwrap().status, StatusCode::UNAUTHORIZED);
}
