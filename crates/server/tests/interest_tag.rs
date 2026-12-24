//! The tag made for carried interest, named in the person's language.

use std::error::Error;

use muninn_shared::config::Registration;
use serde_json::{Value, json};

#[cfg(test)]
pub mod support;

use support::http::{Sent, send};
use support::server::{HER, PASSWORD, Server, body_of, server};

type Outcome<T> = Result<T, Box<dyn Error>>;

/// The names of the tags a person registered in `locale` has.
fn tags_in(server: &Server, locale: &str) -> Outcome<Vec<Value>> {
    let mut body = body_of(HER, server.setup.as_ref());
    let language = body.get_mut("locale").ok_or("no locale")?;
    *language = json!(locale);
    let registration = Sent {
        line: "POST /users",
        body,
        cookie: String::new(),
        csrf: String::new(),
    };
    send(&server.app, registration)?;
    let cookie = server.sign_in(HER.email, PASSWORD)?.cookie();
    let listed = server.with_cookie("GET /tags", &cookie)?.body;
    let items = listed.get("items").and_then(Value::as_array);
    let names = items
        .into_iter()
        .flatten()
        .filter_map(|item| item.get("name"));
    Ok(names.cloned().collect())
}

#[test]
fn the_tag_is_named_in_the_language_of_the_person() {
    let server = server(Registration::Open).unwrap();
    assert_eq!(tags_in(&server, "en").unwrap(), [json!("Interest")]);
}
