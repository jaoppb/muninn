//! The bank of a bank account through the API, on SQLite, openings from before banks included.

use std::error::Error;

use axum::http::StatusCode;
use muninn_accounts::domain::{AccountBank, AccountDetails, AccountEvent, AccountName};
use muninn_accounts::domain::{BankAccount, BankAccountId, Institution, Opening};
use muninn_core::calendar::Instant;
use muninn_core::event_store::{
    Cause, EventContext, EventStream as _, ExpectedVersion, NonEmpty, StreamRef, StreamWrite,
};
use muninn_core::ids::{IdGenerator as _, UserId};
use muninn_core::money::{Currency, Money};
use muninn_shared::config::Registration;
use muninn_shared::ids::UuidV7Ids;
use muninn_shared::store::events::{EncodedEvent, EventCodec, RecordedEvent};
use serde_json::{Value, json};

#[cfg(test)]
pub mod support;

use support::http::{Answer, Sent, send, send_if_match};
use support::server::{
    ANA_ID, HER, HER_INTER, HIM, PASSWORD, Person, Server, WHEN, frozen, refused,
};

type Outcome<T> = Result<T, Box<dyn Error>>;

const ACCOUNT: &str = "0198c0de-0000-7000-8000-0000000000a1";
const BANK: &str = "0198c0de-0000-7000-8000-0000000000a2";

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

    fn open(&self, account: &str, bank: &str) -> Outcome<Answer> {
        let body = json!({"id": account, "name": "Conta", "bankId": bank,
            "opening": {"balance": {"minorUnits": 100, "currency": "BRL"}, "date": "2026-01-01"}});
        self.send("POST /accounts".to_owned(), body)
    }

    fn bank(&self, body: Value) -> Outcome<Answer> {
        self.send("POST /banks".to_owned(), body)
    }

    fn change_bank(&self, asked: (String, u64), body: Value) -> Outcome<Answer> {
        let (line, version) = asked;
        let sent = Sent {
            line: line.leak(),
            body,
            cookie: self.cookie.clone(),
            csrf: self.csrf.clone(),
        };
        send_if_match(&self.server.app, sent, Some(version))
    }

    /// The banks of the person, by name.
    fn bank_names(&self) -> Outcome<Vec<String>> {
        let listed = self.get("/banks?limit=100")?;
        let items = listed.get("items").and_then(Value::as_array);
        let items = items.ok_or("no items")?;
        let names = items.iter().filter_map(|bank| bank.get("name")?.as_str());
        Ok(names.map(str::to_owned).collect())
    }
}

/// Writes the opening record of version 1, at this institution.
struct OldOpening(&'static str);

impl EventCodec<AccountEvent> for OldOpening {
    fn encode(&self, _: &AccountEvent) -> Result<EncodedEvent, Cause> {
        let json = format!(
            r#"{{"name":"Conta","institution":"{}","opening_balance":{{"minor_units":0,"currency":"BRL"}},"opening_date":"2026-01-01"}}"#,
            self.0
        );
        let opened = "accounts.BankAccountOpened";
        Ok(EncodedEvent::new(opened, 1, json.into_bytes()))
    }

    fn decode(&self, _: RecordedEvent<'_>) -> Result<AccountEvent, Cause> {
        Err("only writes".into())
    }
}

/// Any opening: the codec writes its own record instead.
fn opening() -> Outcome<AccountEvent> {
    let held = Money::new(0, Currency::BRL);
    let details = AccountDetails::new(
        AccountName::parse("Conta")?,
        AccountBank::Institution(Institution::parse("x")?),
        Opening::new(held, "2026-01-01".parse()?),
    );
    Ok(AccountEvent::Opened(details))
}

/// An account of Ana opened by v0.1.0 at `institution`.
fn old_account(server: &Server, institution: &'static str) -> Outcome<String> {
    let store = support::store_in(&server.directory)?;
    let owner = UserId::from(ANA_ID.parse::<muninn_core::Uuid>()?);
    let account_id: BankAccountId = UuidV7Ids.generate();
    let context = EventContext::new(owner, Instant::from_unix_millis(1), UuidV7Ids.generate());
    let event = NonEmpty::new(opening()?);
    let write = StreamWrite::new(ExpectedVersion::NoStream, event, context);
    let stream = store.events::<BankAccount, _>(OldOpening(institution));
    let runtime = tokio::runtime::Runtime::new()?;
    runtime.block_on(stream.append(StreamRef::new(owner, account_id), write))?;
    Ok(account_id.to_string())
}

#[test]
fn an_account_is_opened_only_at_an_active_bank_of_the_person() {
    let server = frozen(Registration::Open).unwrap();
    let ana = signed(&server, HER).unwrap();
    let bia = signed(&server, HIM).unwrap();
    ana.bank(json!({"id": BANK, "name": "Coop"})).unwrap();
    for bank in [BANK, HER_INTER] {
        let answer = bia.open(ACCOUNT, bank).unwrap();
        refused(&answer, StatusCode::UNPROCESSABLE_ENTITY, "unknown_bank");
        assert_eq!(answer.body.pointer("/params/field"), Some(&json!("bankId")));
    }
    let archive = format!("PUT /banks/{BANK}/archived");
    ana.change_bank((archive, 1), Value::Null).unwrap();
    let answer = ana.open(ACCOUNT, BANK).unwrap();
    refused(&answer, StatusCode::UNPROCESSABLE_ENTITY, "archived_bank");
    assert_eq!(bia.get("/accounts").unwrap()["items"], json!([]));
}

#[test]
fn an_opening_names_its_bank_by_id_only() {
    let server = frozen(Registration::Closed).unwrap();
    let ana = signed(&server, HER).unwrap();
    let worded = ana.open(ACCOUNT, "inter").unwrap();
    refused(&worded, StatusCode::BAD_REQUEST, "invalid_request");
    let body = json!({"id": ACCOUNT, "name": "Conta", "institution": "Inter",
        "opening": {"balance": {"minorUnits": 1, "currency": "BRL"}, "date": "2026-01-01"}});
    let typed = ana.send("POST /accounts".to_owned(), body).unwrap();
    refused(&typed, StatusCode::BAD_REQUEST, "invalid_request");
}

#[test]
fn an_account_answers_its_bank_as_it_is_now() {
    let server = frozen(Registration::Closed).unwrap();
    let ana = signed(&server, HER).unwrap();
    ana.bank(json!({"id": BANK, "name": "Coop"})).unwrap();
    let opened = ana.open(ACCOUNT, BANK).unwrap();
    assert_eq!(opened.status, StatusCode::CREATED, "{}", opened.body);
    let rename = format!("PUT /banks/{BANK}/name");
    ana.change_bank((rename, 1), json!({"name": "Nova"}))
        .unwrap();
    let archive = format!("PUT /banks/{BANK}/archived");
    ana.change_bank((archive, 2), Value::Null).unwrap();
    let found = ana.get(&format!("/accounts/{ACCOUNT}")).unwrap();
    let bank = json!({"id": BANK, "name": "Nova", "look": {"icon": null, "color": null}, "archivedAt": WHEN});
    assert_eq!(found["bank"], bank);
}

#[test]
fn an_old_account_keeps_its_institution_as_its_bank() {
    let server = frozen(Registration::Closed).unwrap();
    let ana = signed(&server, HER).unwrap();
    let known = old_account(&server, "Banco Inter").unwrap();
    let own = old_account(&server, "Cooperativa").unwrap();
    let inter = ana.get(&format!("/accounts/{known}")).unwrap();
    assert_eq!(inter["bank"]["id"], HER_INTER, "{inter}");
    let first = ana.get(&format!("/accounts/{own}")).unwrap();
    assert_eq!(first["bank"]["name"], "Cooperativa");
    let bank = first["bank"]["id"].as_str().unwrap();
    let rename = format!("PUT /banks/{bank}/name");
    ana.change_bank((rename, 1), json!({"name": "Nova"}))
        .unwrap();
    let again = ana.get(&format!("/accounts/{own}")).unwrap();
    assert_eq!(again["bank"]["name"], "Nova");
    assert_eq!(again["bank"]["id"], bank);
    let names = ana.bank_names().unwrap();
    assert_eq!(names.len(), 21, "{names:?}");
}
