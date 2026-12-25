//! The rules of ADR 0018 that a machine can check, over the generated `OpenAPI` document.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;

use muninn::openapi::document;
use serde_json::Value;

type Outcome<T> = Result<T, Box<dyn Error>>;

/// The properties that hold a record shown inside another, with the fields of each shape.
const RECORDS: [(&str, &[&str]); 4] = [
    ("account", &["archivedAt", "id", "look", "name"]),
    ("bank", &["archivedAt", "id", "look", "name"]),
    ("card", &["archivedAt", "bank", "id", "look", "name"]),
    ("tag", &["archivedAt", "id", "look", "name"]),
];

fn generated() -> Outcome<Value> {
    Ok(serde_json::from_str(&document()?)?)
}

fn schemas(document: &Value) -> BTreeMap<&str, &Value> {
    let all = document["components"]["schemas"].as_object();
    let each = all.into_iter().flatten();
    each.map(|(name, schema)| (name.as_str(), schema)).collect()
}

/// Every value inside `value`, itself included.
fn walk(value: &Value) -> Vec<&Value> {
    let inside: Vec<&Value> = match value {
        Value::Object(map) => map.values().collect(),
        Value::Array(items) => items.iter().collect(),
        _ => Vec::new(),
    };
    let mut found = vec![value];
    found.extend(inside.into_iter().flat_map(walk));
    found
}

fn target(value: &Value) -> Option<&str> {
    value["$ref"].as_str()?.rsplit('/').next()
}

/// The names of the schemas that `roots` hold, directly or through others.
fn reached<'a>(document: &'a Value, roots: Vec<&'a Value>) -> BTreeSet<&'a str> {
    let all = schemas(document);
    let mut found = BTreeSet::new();
    let mut waiting = roots;
    while let Some(next) = waiting.pop() {
        for name in walk(next).into_iter().filter_map(target) {
            if found.insert(name) {
                waiting.extend(all.get(name));
            }
        }
    }
    found
}

/// The schemas some answer holds.
fn answered(document: &Value) -> BTreeSet<&str> {
    let operations = walk(&document["paths"]).into_iter();
    let responses = operations.filter_map(|value| value.get("responses"));
    reached(document, responses.collect())
}

fn is_null(schema: &Value) -> bool {
    schema["type"] == "null"
}

#[test]
fn no_schema_is_made_of_parts() {
    let document = generated().unwrap();
    for (name, schema) in schemas(&document) {
        let parts = walk(schema)
            .into_iter()
            .any(|value| value.get("allOf").is_some() || value.get("anyOf").is_some());
        assert!(!parts, "{name} uses allOf or anyOf");
    }
}

#[test]
fn every_union_is_discriminated_by_type() {
    let document = generated().unwrap();
    for value in walk(&document) {
        let Some(variants) = value.get("oneOf").and_then(Value::as_array) else {
            continue;
        };
        if variants.len() == 2 && variants.iter().any(is_null) {
            continue;
        }
        assert_eq!(value["discriminator"]["propertyName"], "type", "{value}");
        let mapped = value["discriminator"]["mapping"].as_object().unwrap();
        let mapped: BTreeSet<_> = mapped.values().filter_map(Value::as_str).collect();
        let listed: BTreeSet<_> = variants
            .iter()
            .filter_map(|one| one["$ref"].as_str())
            .collect();
        assert_eq!(
            listed.len(),
            variants.len(),
            "a variant is not named: {value}"
        );
        assert_eq!(mapped, listed, "{value}");
    }
}

#[test]
fn an_answer_holds_every_field_of_its_shape() {
    let document = generated().unwrap();
    let all = schemas(&document);
    for name in answered(&document) {
        for value in walk(all[name]) {
            let Some(properties) = value.get("properties").and_then(Value::as_object) else {
                continue;
            };
            let required = value["required"].as_array().cloned().unwrap_or_default();
            for property in properties.keys() {
                let listed = required.iter().any(|one| one == property);
                assert!(listed, "{name}.{property} may be absent");
            }
        }
    }
}

/// The bodies whose one field is the icon or the color they set.
fn may_hold_a_look(name: &str) -> bool {
    let setting =
        name.starts_with("Change") && (name.ends_with("IconBody") || name.ends_with("ColorBody"));
    setting || name.starts_with("Look")
}

#[test]
fn a_look_and_a_state_have_one_name() {
    let document = generated().unwrap();
    for (name, schema) in schemas(&document) {
        let properties = walk(schema)
            .into_iter()
            .filter_map(|value| value.get("properties")?.as_object());
        for property in properties.flat_map(serde_json::Map::keys) {
            assert!(
                !["voided", "kind"].contains(&property.as_str()),
                "{name}.{property}"
            );
            let look = ["icon", "color"].contains(&property.as_str());
            assert!(
                !look || may_hold_a_look(name),
                "{name}.{property} is outside look"
            );
        }
    }
}

/// The fields of the object `schema` names.
fn fields_of<'a>(all: &BTreeMap<&str, &'a Value>, schema: &'a Value) -> Option<Vec<&'a str>> {
    let named = target(schema).and_then(|name| all.get(name).copied());
    let properties = named.unwrap_or(schema)["properties"].as_object()?;
    let mut fields: Vec<_> = properties.keys().map(String::as_str).collect();
    fields.sort_unstable();
    Some(fields)
}

#[test]
fn a_record_shown_inside_another_has_one_shape() {
    let document = generated().unwrap();
    let all = schemas(&document);
    for name in answered(&document) {
        for (property, shape) in RECORDS {
            let held = walk(all[name])
                .into_iter()
                .filter_map(|value| value.get("properties")?.get(property));
            for schema in held {
                let fields = fields_of(&all, schema);
                assert_eq!(fields.as_deref(), Some(shape), "{name}.{property}");
            }
        }
    }
}
