//! Incomes through the API, on SQLite, and the account balance they move.

use std::error::Error;

use axum::http::StatusCode;
use muninn_shared::config::Registration;
use serde_json::{Value, json};

#[cfg(test)]
pub mod support;

use support::http::{Answer, Sent, send, send_if_match};
use support::server::{HER, HER_INTER, HIM, PASSWORD, Person, Server, refused, server};

type Outcome<T> = Result<T, Box<dyn Error>>;

const ACCOUNT: &str = "0198c0de-0000-7000-8000-0000000000a1";
const SOURCE: &str = "0198c0de-0000-7000-8000-0000000000b1";
const PLACE: &str = "0198c0de-0000-7000-8000-0000000000b2";
const TAG: &str = "0198c0de-0000-7000-8000-0000000000c1";
const INCOME: &str = "0198c0de-0000-7000-8000-0000000000e1";
const OTHER: &str = "0198c0de-0000-7000-8000-0000000000e2";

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

    fn get(&self, path: &str) -> Outcome<Answer> {
        self.send(format!("GET {path}"), Value::Null)
    }

    fn post(&self, path: &str, body: Value) -> Outcome<Answer> {
        self.send(format!("POST {path}"), body)
    }

    /// An account holding 100.00 since 2026-02-01, a source, a place and a tag.
    fn furnished(&self) -> Outcome<()> {
        let account = json!({"id": ACCOUNT, "name": "Conta", "bankId": HER_INTER,
            "opening": {"balance": {"minorUnits": 10_000}, "date": "2026-02-01"}});
        self.post("/accounts", account)?;
        self.post("/sources", json!({"id": SOURCE, "name": "Trabalho"}))?;
        self.post("/places", json!({"id": PLACE, "name": "Feira"}))?;
        self.post("/tags", json!({"id": TAG, "name": "Casa"}))?;
        Ok(())
    }

    fn balance(&self) -> Outcome<Value> {
        let account = self.get(&format!("/accounts/{ACCOUNT}"))?;
        let balance = account.body.pointer("/balance/minorUnits");
        Ok(balance.cloned().unwrap_or_default())
    }
}

fn income(minor_units: i64, date: &str) -> Value {
    json!({"id": INCOME, "value": {"minorUnits": minor_units}, "date": date,
        "accountId": ACCOUNT, "sourceId": SOURCE, "tagIds": [TAG, TAG], "note": " salário ",
        "method": {"type": "ted"}})
}

/// `value` with `field` replaced.
fn with(mut value: Value, field: &str, replacement: Value) -> Value {
    if let Some(object) = value.as_object_mut() {
        object.insert(field.to_owned(), replacement);
    }
    value
}

/// The body of an amendment to `minor_units`, .
fn amendment(minor_units: i64) -> Value {
    let mut body = income(minor_units, "2026-02-03");
    if let Some(object) = body.as_object_mut() {
        object.remove("id");
    }
    body
}

fn resource(minor_units: i64, date: &str, version: u64) -> Value {
    json!({"id": INCOME, "value": {"minorUnits": minor_units, "currency": "BRL"}, "date": date,
        "accountId": ACCOUNT, "sourceId": SOURCE, "tagIds": [TAG], "note": "salário",
        "method": {"type": "ted"},
        "voidedAt": null, "version": version})
}

#[test]
fn the_balance_follows_register_and_amend() {
    let server = server(Registration::Open).unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    let made = her.post("/incomes", income(2_500, "2026-02-02")).unwrap();
    assert_eq!(made.status, StatusCode::CREATED);
    assert_eq!(made.body, resource(2_500, "2026-02-02", 1));
    assert_eq!(her.balance().unwrap(), json!(12_500));
    let amend = format!("PUT /incomes/{INCOME}");
    let amended = her.change((&amend, 1), amendment(4_000)).unwrap();
    assert_eq!(amended.body, resource(4_000, "2026-02-03", 2));
    assert_eq!(her.balance().unwrap(), json!(14_000));
}

/// The balance of the account and the income as read back.
fn balance_and_read(her: &Signed<'_>) -> Outcome<[Value; 2]> {
    let read = her.get(&format!("/incomes/{INCOME}"))?;
    Ok([her.balance()?, read.body])
}

#[test]
fn voiding_restores_the_balance_and_keeps_the_income() {
    let server = server(Registration::Open).unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    her.post("/incomes", income(2_500, "2026-02-02")).unwrap();
    let void = format!("PUT /incomes/{INCOME}/voided");
    let voided = her.change((&void, 1), Value::Null).unwrap();
    let since = voided.body["voidedAt"].clone();
    assert!(since.is_string(), "{}", voided.body);
    let kept = with(resource(2_500, "2026-02-02", 2), "voidedAt", since);
    assert_eq!(voided.body, kept);
    assert_eq!(balance_and_read(&her).unwrap(), [json!(10_000), kept]);
    let twice = her.change((&void, 2), Value::Null).unwrap();
    refused(&twice, StatusCode::CONFLICT, "entry_voided");
}

/// The status and code of each refused registration.
fn refusals(her: &Signed<'_>) -> Outcome<Vec<(StatusCode, Value)>> {
    let good = with(income(1, "2026-02-02"), "id", json!(OTHER));
    let bad = [
        ("sourceId", json!(OTHER)),
        ("sourceId", json!(PLACE)),
        ("placeId", json!(PLACE)),
        ("method", json!({"type": "debit"})),
    ];
    let answers = bad.map(|(field, value)| her.post("/incomes", with(good.clone(), field, value)));
    answers
        .into_iter()
        .map(|answer| {
            let answer = answer?;
            let code = answer.body.get("code").cloned().unwrap_or_default();
            Ok((answer.status, code))
        })
        .collect()
}

#[test]
fn a_registration_that_cannot_be_is_refused() {
    let server = server(Registration::Open).unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    let unknown = (StatusCode::UNPROCESSABLE_ENTITY, json!("unknown_source"));
    let expected = [
        unknown.clone(),
        unknown,
        (StatusCode::BAD_REQUEST, json!("invalid_request")),
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            json!("method_not_accepted"),
        ),
    ];
    assert_eq!(refusals(&her).unwrap(), expected);
    let archive = format!("PUT /sources/{SOURCE}/archived");
    her.change((&archive, 1), Value::Null).unwrap();
    let archived = her.post("/incomes", income(1, "2026-02-02")).unwrap();
    refused(
        &archived,
        StatusCode::UNPROCESSABLE_ENTITY,
        "source_archived",
    );
    assert_eq!(her.balance().unwrap(), json!(10_000));
}

/// An expense under the id of the income.
fn expense_with_the_same_id(minor_units: i64) -> Value {
    json!({"id": INCOME, "value": {"minorUnits": minor_units}, "date": "2026-02-02",
        "paidFrom": {"type": "account", "accountId": ACCOUNT, "method": {"type": "debit"}},
        "placeId": PLACE})
}

#[test]
fn an_expense_and_an_income_may_share_an_id_and_both_count() {
    let server = server(Registration::Open).unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    her.post("/incomes", income(2_500, "2026-02-02")).unwrap();
    let spent = her.post("/expenses", expense_with_the_same_id(1_000));
    assert_eq!(spent.unwrap().status, StatusCode::CREATED);
    assert_eq!(her.balance().unwrap(), json!(11_500));
    let read = balance_and_read(&her).unwrap();
    assert_eq!(read[1], resource(2_500, "2026-02-02", 1));
    let again = her.post("/incomes", income(1, "2026-02-02")).unwrap();
    refused(&again, StatusCode::CONFLICT, "already_exists");
}

/// `value` without `field`.
fn without(mut value: Value, field: &str) -> Value {
    if let Some(object) = value.as_object_mut() {
        object.remove(field);
    }
    value
}

#[test]
fn an_income_is_registered_and_amended_without_a_method() {
    let server = server(Registration::Open).unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    let unstated = without(income(2_500, "2026-02-02"), "method");
    let made = her.post("/incomes", unstated).unwrap();
    assert_eq!(made.status, StatusCode::CREATED);
    assert_eq!(made.body["method"], Value::Null);
    let amend = format!("PUT /incomes/{INCOME}");
    let stated = her.change((&amend, 1), amendment(2_500)).unwrap();
    assert_eq!(stated.body["method"], json!({"type": "ted"}));
    let cleared = with(amendment(2_500), "method", Value::Null);
    let cleared = her.change((&amend, 2), cleared).unwrap();
    assert_eq!(cleared.body["method"], Value::Null);
    let omitted = without(amendment(3_000), "method");
    let omitted = her.change((&amend, 3), omitted).unwrap();
    assert_eq!(omitted.body["method"], Value::Null);
    assert_eq!(her.balance().unwrap(), json!(13_000));
}

/// How many incomes the list holds for `method`.
fn listed_by(her: &Signed<'_>, method: &str) -> Outcome<usize> {
    let listed = her.get(&format!("/entries?method={method}"))?;
    let items = listed.body.get("items").and_then(Value::as_array);
    Ok(items.ok_or("no items")?.len())
}

#[test]
fn an_income_paid_through_payroll_is_listed_by_its_method() {
    let server = server(Registration::Open).unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    let paid = json!({"type": "payroll"});
    let made = her.post("/incomes", with(income(1, "2026-02-02"), "method", paid));
    assert_eq!(made.unwrap().body["method"], json!({"type": "payroll"}));
    assert_eq!(listed_by(&her, "payroll").unwrap(), 1);
    assert_eq!(listed_by(&her, "none").unwrap(), 0);
}

#[test]
fn an_expense_still_needs_a_method_and_never_takes_payroll() {
    let server = server(Registration::Open).unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    let mut spent = expense_with_the_same_id(1_000);
    spent["paidFrom"]["method"] = json!({"type": "payroll"});
    let refusal = her.post("/expenses", spent.clone()).unwrap();
    refused(
        &refusal,
        StatusCode::UNPROCESSABLE_ENTITY,
        "method_not_accepted",
    );
    spent["paidFrom"] = without(spent["paidFrom"].clone(), "method");
    let missing = her.post("/expenses", spent).unwrap();
    refused(&missing, StatusCode::BAD_REQUEST, "invalid_request");
}

#[test]
fn another_persons_income_is_not_found() {
    let server = server(Registration::Open).unwrap();
    let her = signed(&server, HER).unwrap();
    her.furnished().unwrap();
    her.post("/incomes", income(1, "2026-02-02")).unwrap();
    let him = signed(&server, HIM).unwrap();
    let path = format!("/incomes/{INCOME}");
    let read = him.get(&path).unwrap();
    refused(&read, StatusCode::NOT_FOUND, "not_found");
    let line = format!("PUT {path}");
    let amended = him.change((&line, 1), amendment(2)).unwrap();
    refused(&amended, StatusCode::NOT_FOUND, "not_found");
    let line = format!("PUT {path}/voided");
    let voided = him.change((&line, 1), Value::Null).unwrap();
    refused(&voided, StatusCode::NOT_FOUND, "not_found");
    assert_eq!(her.balance().unwrap(), json!(10_001));
}
