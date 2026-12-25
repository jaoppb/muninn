//! The entry list through the API, on SQLite.

use std::error::Error;

use axum::http::StatusCode;
use muninn_shared::config::Registration;
use serde_json::{Value, json};

#[cfg(test)]
pub mod support;

use support::http::{Answer, Sent, send, send_if_match};
use support::server::{HER, HER_INTER, HIM, PASSWORD, Person, Server, server};

type Outcome<T> = Result<T, Box<dyn Error>>;

const ACCOUNT: &str = "0198c0de-0000-7000-8000-0000000000a1";
const PLACE: &str = "0198c0de-0000-7000-8000-0000000000b1";
const SOURCE: &str = "0198c0de-0000-7000-8000-0000000000b2";
const TAG: &str = "0198c0de-0000-7000-8000-0000000000c1";
const OTHER_TAG: &str = "0198c0de-0000-7000-8000-0000000000c2";
const EXPENSE: &str = "0198c0de-0000-7000-8000-0000000000e1";
const INCOME: &str = "0198c0de-0000-7000-8000-0000000000f1";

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

    fn post(&self, path: &str, body: Value) -> Outcome<()> {
        let answer = self.send(format!("POST {path}"), body)?;
        let accepted = answer.status.is_success();
        let refused = || format!("{path}: {:?}", answer.body);
        Ok(accepted.then_some(()).ok_or_else(refused)?)
    }

    /// An expense on 2026-02-01 and an income on 2026-02-02 on one account.
    fn recorded(&self) -> Outcome<()> {
        let account = json!({"id": ACCOUNT, "name": "Conta", "bankId": HER_INTER,
            "opening": {"balance": {"minorUnits": 0}, "date": "2026-01-01"}});
        self.post("/accounts", account)?;
        self.post("/places", json!({"id": PLACE, "name": "Feira"}))?;
        self.post("/sources", json!({"id": SOURCE, "name": "Salário"}))?;
        self.post("/tags", json!({"id": TAG, "name": "Casa"}))?;
        self.post("/tags", json!({"id": OTHER_TAG, "name": "Lazer"}))?;
        let expense = json!({"id": EXPENSE, "value": {"minorUnits": 100}, "date": "2026-02-01",
            "paidFrom": {"type": "account", "accountId": ACCOUNT}, "placeId": PLACE, "tagIds": [TAG], "note": "Pão",
            "method": {"type": "cash"}});
        self.post("/expenses", expense)?;
        let income = json!({"id": INCOME, "value": {"minorUnits": 200}, "date": "2026-02-02",
            "accountId": ACCOUNT, "sourceId": SOURCE, "tagIds": [OTHER_TAG],
            "method": {"type": "pix"}});
        self.post("/incomes", income)
    }

    /// The ids listed at `path`.
    fn listed(&self, path: &str) -> Outcome<Vec<String>> {
        let answer = self.get(path)?;
        let items = answer.body.get("items").and_then(Value::as_array);
        let refused = || format!("{path}: {:?}", answer.body);
        let ids = items.ok_or_else(refused)?.iter();
        let ids = ids.filter_map(|item| item.get("id").and_then(Value::as_str));
        Ok(ids.map(str::to_owned).collect())
    }
}

#[test]
fn the_list_answers_each_kind_with_its_own_fields() {
    let server = server(Registration::Open).unwrap();
    let ana = signed(&server, HER).unwrap();
    ana.recorded().unwrap();
    let body = ana.get("/entries").unwrap().body;
    assert_eq!(body["next"], Value::Null);
    assert_eq!(body["items"][0]["kind"], "income");
    assert_eq!(body["items"][0]["sourceId"], SOURCE);
    assert_eq!(body["items"][1]["kind"], "expense");
    assert_eq!(body["items"][1]["placeId"], PLACE);
    assert_eq!(body["items"][1]["value"]["minorUnits"], 100);
    assert_eq!(body["items"][1]["voidedAt"], Value::Null);
}

#[test]
fn the_parameters_narrow_the_list() {
    let server = server(Registration::Open).unwrap();
    let ana = signed(&server, HER).unwrap();
    ana.recorded().unwrap();
    let both = [INCOME, EXPENSE];
    let cases = [
        ("from=2026-02-02".to_owned(), vec![INCOME]),
        ("to=2026-02-01".to_owned(), vec![EXPENSE]),
        (format!("tagId={TAG}&tagId={OTHER_TAG}"), both.to_vec()),
        (format!("tagId={TAG}"), vec![EXPENSE]),
        (
            format!("accountId={ACCOUNT}&accountId={PLACE}"),
            both.to_vec(),
        ),
        (format!("accountId={PLACE}"), Vec::new()),
        ("kind=expense".to_owned(), vec![EXPENSE]),
        ("state=voided".to_owned(), Vec::new()),
        ("state=all".to_owned(), both.to_vec()),
        ("search=PAO".to_owned(), vec![EXPENSE]),
        ("search=salario".to_owned(), vec![INCOME]),
        ("search=%20".to_owned(), both.to_vec()),
    ];
    for (query, wanted) in cases {
        let listed = ana.listed(&format!("/entries?{query}")).unwrap();
        assert_eq!(listed, wanted, "{query}");
    }
}

#[test]
fn the_method_narrows_the_list() {
    let server = server(Registration::Open).unwrap();
    let ana = signed(&server, HER).unwrap();
    ana.recorded().unwrap();
    let cases = [
        ("method=cash", vec![EXPENSE]),
        ("method=cash&method=pix", vec![INCOME, EXPENSE]),
        ("method=none", Vec::new()),
        ("method=pix&kind=expense", Vec::new()),
    ];
    for (query, wanted) in cases {
        let listed = ana.listed(&format!("/entries?{query}")).unwrap();
        assert_eq!(listed, wanted, "{query}");
    }
}

#[test]
fn a_cursor_continues_the_list() {
    let server = server(Registration::Open).unwrap();
    let ana = signed(&server, HER).unwrap();
    ana.recorded().unwrap();
    let first = ana.get("/entries?limit=1").unwrap().body;
    let next = first["next"].as_str().unwrap();
    let rest = ana
        .get(&format!("/entries?limit=1&cursor={next}"))
        .unwrap()
        .body;
    assert_eq!(rest["items"][0]["id"], EXPENSE);
    assert_eq!(rest["next"], Value::Null);
}

#[test]
fn a_query_that_cannot_be_read_names_its_parameter() {
    let server = server(Registration::Open).unwrap();
    let ana = signed(&server, HER).unwrap();
    let cases = [
        ("/entries?sort=date", "sort"),
        ("/entries?from=2026-2-1", "from"),
        ("/entries?from=2026-02-02&to=2026-02-01", "from"),
        ("/entries?accountId=x", "accountId"),
        ("/entries?tagId=x", "tagId"),
        ("/entries?kind=transfer", "kind"),
        ("/entries?method=credit", "method"),
        ("/entries?state=deleted", "state"),
        ("/entries?limit=0", "limit"),
        ("/entries?limit=101", "limit"),
        ("/entries?cursor=x", "cursor"),
        ("/entries?search=a&search=b", "search"),
        ("/entries?q=a", "q"),
    ];
    for (path, field) in cases {
        let answer = ana.get(path).unwrap();
        assert_eq!(answer.status, StatusCode::BAD_REQUEST, "{path}");
        assert_eq!(answer.body["params"]["field"], field, "{path}");
    }
}

#[test]
fn an_account_lists_its_entries_to_its_owner_only() {
    let server = server(Registration::Open).unwrap();
    let ana = signed(&server, HER).unwrap();
    let bia = signed(&server, HIM).unwrap();
    ana.recorded().unwrap();
    let nested = format!("/accounts/{ACCOUNT}/entries");
    assert_eq!(ana.listed(&nested).unwrap(), [INCOME, EXPENSE]);
    assert_eq!(bia.listed("/entries").unwrap(), Vec::<String>::new());
    for path in [nested.clone(), format!("/accounts/{PLACE}/entries")] {
        assert_eq!(bia.get(&path).unwrap().status, StatusCode::NOT_FOUND);
    }
    let refused = ana.get(&format!("{nested}?accountId={ACCOUNT}")).unwrap();
    assert_eq!(refused.status, StatusCode::BAD_REQUEST);
    let archive = format!("PUT /accounts/{ACCOUNT}/archived");
    ana.change((&archive, 1), Value::Null).unwrap();
    assert_eq!(ana.listed(&nested).unwrap(), [INCOME, EXPENSE]);
}

#[test]
fn the_list_needs_a_session() {
    let server = server(Registration::Open).unwrap();
    let sent = Sent {
        line: "GET /entries",
        body: Value::Null,
        cookie: String::new(),
        csrf: String::new(),
    };
    let answer = send(&server.app, sent).unwrap();
    assert_eq!(answer.status, StatusCode::UNAUTHORIZED);
}
