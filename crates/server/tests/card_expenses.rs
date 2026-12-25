//! Expenses on a credit card through the API, on SQLite.

use std::error::Error;
use std::sync::Arc;

use axum::http::StatusCode;
use muninn_core::calendar::Instant;
use muninn_shared::clock::ManualClock;
use muninn_shared::config::Registration;
use serde_json::{Value, json};

#[cfg(test)]
pub mod support;

use support::http::{Answer, Sent, send, send_if_match};
use support::server::{HER, HER_INTER, HIM, PASSWORD, Person, Server, refused, server_timed};

type Outcome<T> = Result<T, Box<dyn Error>>;

const ACCOUNT: &str = "0198c0de-0000-7000-8000-0000000000a1";
const CARD: &str = "0198c0de-0000-7000-8000-0000000000d1";
const PLACE: &str = "0198c0de-0000-7000-8000-0000000000b1";
const TAG: &str = "0198c0de-0000-7000-8000-0000000000c1";
const EXPENSE: &str = "0198c0de-0000-7000-8000-0000000000e1";

/// 2026-02-05, UTC: the statement closing on 2026-02-10 is open.
const NOW: i64 = 1_770_249_600_000;

/// A signed-in person.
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
    /// `asked` is a line such as `PUT /path`, and the version seen.
    fn change(&self, asked: (&str, u64), body: Value) -> Outcome<Answer> {
        let sent = Sent {
            line: asked.0.to_owned().leak(),
            body,
            cookie: self.cookie.clone(),
            csrf: self.csrf.clone(),
        };
        send_if_match(&self.server.app, sent, Some(asked.1))
    }

    fn send(&self, line: String, body: Value) -> Outcome<Answer> {
        let sent = Sent {
            line: line.leak(),
            body,
            cookie: self.cookie.clone(),
            csrf: self.csrf.clone(),
        };
        send(&self.server.app, sent)
    }

    fn get(&self, path: &str) -> Outcome<Value> {
        Ok(self.send(format!("GET {path}"), Value::Null)?.body)
    }

    fn post(&self, path: &str, body: Value) -> Outcome<Answer> {
        self.send(format!("POST {path}"), body)
    }

    /// An account holding 100.00, a card of limit 50.00 closing on the 10th, a place and a tag.
    fn furnished(&self) -> Outcome<()> {
        let account = json!({"id": ACCOUNT, "name": "Conta", "bankId": HER_INTER,
            "opening": {"balance": {"minorUnits": 10_000}, "date": "2026-01-01"}});
        self.post("/accounts", account)?;
        let card = json!({"id": CARD, "name": "Roxinho", "issuer": {"bankId": HER_INTER},
            "limit": {"minorUnits": 5_000}, "cycle": {"closingDay": 10, "dueDay": 17}});
        self.post("/cards", card)?;
        self.post("/places", json!({"id": PLACE, "name": "Feira"}))?;
        self.post("/tags", json!({"id": TAG, "name": "Casa"}))?;
        Ok(())
    }

    fn available(&self) -> Outcome<Value> {
        let card = self.get(&format!("/cards/{CARD}"))?;
        Ok(field(&card, "/availableLimit/minorUnits"))
    }

    fn balance(&self) -> Outcome<Value> {
        let account = self.get(&format!("/accounts/{ACCOUNT}"))?;
        Ok(field(&account, "/balance/minorUnits"))
    }

    fn month_expenses(&self) -> Outcome<Value> {
        let month = self.get("/months/2026-02")?;
        Ok(field(&month, "/currencies/0/totals/expenses/minorUnits"))
    }
}

fn field(body: &Value, path: &str) -> Value {
    body.pointer(path).cloned().unwrap_or_default()
}

fn on_card(minor_units: i64, date: &str) -> Value {
    json!({"id": EXPENSE, "value": {"minorUnits": minor_units}, "date": date,
        "paidFrom": {"type": "credit_card", "cardId": CARD}, "placeId": PLACE, "tagIds": [TAG]})
}

fn amendment(mut body: Value) -> Value {
    if let Some(object) = body.as_object_mut() {
        object.remove("id");
    }
    body
}

fn world() -> Outcome<(Server, ManualClock)> {
    let clock = ManualClock::new(Instant::from_unix_millis(NOW));
    let server = server_timed(Registration::Open, Arc::new(clock.clone()))?;
    Ok((server, clock))
}

/// The closing date and the month of the February statement.
const FEBRUARY: [&str; 2] = ["2026-02-10", "2026-02"];

fn statement_of(entry: &Value) -> [String; 2] {
    let text = |name: &str| {
        let found = entry.pointer(&format!("/paidFrom/statement/{name}"));
        found.and_then(Value::as_str).unwrap_or_default().to_owned()
    };
    [text("closingDate"), text("month")]
}

#[test]
fn a_card_expense_uses_the_limit_and_the_month_but_no_balance() {
    let (server, _) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    let made = her.post("/expenses", on_card(6_000, "2026-02-01")).unwrap();
    assert_eq!(made.status, StatusCode::CREATED, "{:?}", made.body);
    assert_eq!(statement_of(&made.body), FEBRUARY);
    assert_eq!(made.body["paidFrom"]["cardId"], CARD);
    assert_eq!(made.body["paidFrom"].get("method"), None);
    assert_eq!(her.available().unwrap(), json!(-1_000));
    assert_eq!(her.balance().unwrap(), json!(10_000));
    assert_eq!(her.month_expenses().unwrap(), json!(6_000));
}

#[test]
fn a_card_expense_is_listed_by_card_and_by_tag_but_not_under_an_account() {
    let (server, _) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    her.post("/expenses", on_card(100, "2026-02-01")).unwrap();
    let month = her.get("/months/2026-02").unwrap();
    let tagged = &month["currencies"][0]["byTag"]["tags"][0]["totals"]["expenses"]["minorUnits"];
    assert_eq!(tagged, &json!(100));
    let listed = her.get(&format!("/entries?cardId={CARD}")).unwrap();
    assert_eq!(statement_of(&listed["items"][0]), FEBRUARY);
    let none = her.get(&format!("/accounts/{ACCOUNT}/entries")).unwrap();
    assert_eq!(none["items"], json!([]));
}

#[test]
fn a_closed_statement_keeps_its_money_and_lets_the_rest_change() {
    let (server, clock) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    her.post("/expenses", on_card(100, "2026-02-09")).unwrap();
    clock.set(Instant::from_unix_millis(NOW + 5 * 86_400_000));
    let amend = format!("PUT /expenses/{EXPENSE}");
    let more = amendment(on_card(200, "2026-02-09"));
    let refusal = her.change((&amend, 1), more).unwrap();
    refused(
        &refusal,
        StatusCode::UNPROCESSABLE_ENTITY,
        "statement_closed",
    );
    let void = format!("PUT /expenses/{EXPENSE}/voided");
    let refusal = her.change((&void, 1), Value::Null).unwrap();
    refused(
        &refusal,
        StatusCode::UNPROCESSABLE_ENTITY,
        "statement_closed",
    );
    let mut noted = amendment(on_card(100, "2026-02-09"));
    noted["note"] = json!("Pão");
    let kept = her.change((&amend, 1), noted).unwrap();
    assert_eq!(kept.status, StatusCode::OK, "{:?}", kept.body);
}

#[test]
fn what_pays_is_one_thing_and_a_card_takes_no_method() {
    let (server, _) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    let mut both = on_card(100, "2026-02-01");
    both["paidFrom"]["method"] = json!({"type": "pix"});
    let answer = her.post("/expenses", both).unwrap();
    refused(&answer, StatusCode::BAD_REQUEST, "field_not_accepted");
    assert_eq!(answer.body["params"]["field"], "paidFrom.method");
    let mut mixed = on_card(100, "2026-02-01");
    mixed["paidFrom"]["accountId"] = json!(ACCOUNT);
    let answer = her.post("/expenses", mixed).unwrap();
    refused(&answer, StatusCode::BAD_REQUEST, "field_not_accepted");
    assert_eq!(answer.body["params"]["field"], "paidFrom.accountId");
    let mut bare = on_card(100, "2026-02-01");
    bare["paidFrom"] = json!({"type": "account", "accountId": ACCOUNT});
    let answer = her.post("/expenses", bare).unwrap();
    refused(&answer, StatusCode::BAD_REQUEST, "invalid_request");
}

#[test]
fn another_persons_card_cannot_pay() {
    let (server, _) = world().unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    let him = signed(&server, HIM).unwrap();
    him.post("/places", json!({"id": TAG, "name": "Feira"}))
        .unwrap();
    let mut body = on_card(100, "2026-02-01");
    body["placeId"] = json!(TAG);
    body["tagIds"] = json!([]);
    let answer = him.post("/expenses", body).unwrap();
    refused(&answer, StatusCode::UNPROCESSABLE_ENTITY, "unknown_card");
}
