//! The newest card products of the known banks, saved on a card.

use serde_json::{Value, json};

use super::{Outcome, Signed, registration, signed, with};
use muninn_shared::config::Registration;

use crate::support::server::{HER, frozen};

/// A known bank, one of its new products and the name it answers.
const NEW: [(&str, &str, &str); 10] = [
    ("c6", "black", "Black"),
    ("c6", "graphene", "Graphene"),
    ("santander", "free", "Free"),
    ("xp", "legacy", "Legacy"),
    ("xp", "one", "One"),
    ("btg-pactual", "ultrablue", "Ultrablue"),
    ("caixa", "infinite", "Infinite"),
    ("caixa", "icone", "Ícone"),
    ("banco-do-brasil", "altus", "Altus"),
    ("itau", "platinum", "Platinum"),
];

/// The id of the person's bank made from the known bank `known`.
fn bank_of(ana: &Signed<'_>, known: &str) -> Outcome<Value> {
    let listed = ana.ask("GET /banks?limit=100".to_owned(), Value::Null)?;
    let items = listed.body.get("items").and_then(Value::as_array);
    let found = items
        .ok_or("no items")?
        .iter()
        .find(|bank| bank["known"] == known);
    Ok(found.ok_or("no such bank")?["id"].clone())
}

/// Registers the card number `number` as `product` of `known`, and reads its product back.
fn saved(ana: &Signed<'_>, number: usize, asked: (&str, &str)) -> Outcome<Value> {
    let (known, product) = asked;
    let card = format!("0198c0de-0000-7000-8000-0000000001{number:02}");
    let body = with(registration(&card), "issuer.bankId", bank_of(ana, known)?);
    let body = with(body, "issuer.product", json!(product));
    ana.register_card(body)?;
    let read = ana.get(&format!("/{card}"))?;
    let found = read.body.pointer("/issuer/product");
    Ok(found.ok_or("no card")?.clone())
}

#[test]
fn a_card_is_saved_with_each_new_product() {
    let server = frozen(Registration::Closed).unwrap();
    let ana = signed(&server, HER).unwrap();
    for (number, (known, key, name)) in NEW.into_iter().enumerate() {
        let product = saved(&ana, number, (known, key)).unwrap();
        assert_eq!(product, json!({"key": key, "name": name}), "{known}");
    }
}
