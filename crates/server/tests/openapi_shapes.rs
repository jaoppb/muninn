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
    let all = document
        .pointer("/components/schemas")
        .and_then(Value::as_object);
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
    value.get("$ref")?.as_str()?.rsplit('/').next()
}

/// The names of the schemas that `roots` hold, directly or through others.
fn reached<'a>(document: &'a Value, roots: Vec<&'a Value>) -> BTreeSet<&'a str> {
    let all = schemas(document);
    let mut found = BTreeSet::new();
    let mut waiting = roots;
    while let Some(next) = waiting.pop() {
        let names = walk(next).into_iter().filter_map(target);
        let new: Vec<_> = names.filter(|name| found.insert(*name)).collect();
        waiting.extend(new.into_iter().filter_map(|name| all.get(name)));
    }
    found
}

/// The schemas some answer holds.
fn answered(document: &Value) -> BTreeSet<&str> {
    let operations = document.get("paths").into_iter().flat_map(walk);
    let responses = operations.filter_map(|value| value.get("responses"));
    reached(document, responses.collect())
}

fn is_null(schema: &Value) -> bool {
    schema.get("type").is_some_and(|kind| kind == "null")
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

/// The unions of `document`, which leaves out a value or `null`.
fn unions(document: &Value) -> Vec<(&Value, &Vec<Value>)> {
    let each = walk(document).into_iter();
    let unions = each.filter_map(|value| Some((value, value.get("oneOf")?.as_array()?)));
    let nullable = |variants: &[Value]| variants.len() == 2 && variants.iter().any(is_null);
    unions.filter(|(_, variants)| !nullable(variants)).collect()
}

#[test]
fn every_union_is_discriminated_by_type() {
    let document = generated().unwrap();
    for (value, variants) in unions(&document) {
        assert_eq!(value["discriminator"]["propertyName"], "type", "{value}");
        let mapped = value["discriminator"]["mapping"].as_object().unwrap();
        let mapped: BTreeSet<_> = mapped.values().filter_map(Value::as_str).collect();
        let listed = variants.iter().filter_map(|one| one["$ref"].as_str());
        let listed: BTreeSet<_> = listed.collect();
        assert_eq!(
            listed.len(),
            variants.len(),
            "a variant is not named: {value}"
        );
        assert_eq!(mapped, listed, "{value}");
    }
}

/// The properties of every object inside `schema` that are not in its `required`.
fn optional(schema: &Value) -> Vec<&str> {
    let objects = walk(schema).into_iter();
    let objects = objects.filter_map(|value| Some((value, value.get("properties")?.as_object()?)));
    let optional = objects.flat_map(|(value, properties)| {
        let required = value
            .get("required")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let names = properties.keys().map(String::as_str);
        names.filter(move |name| !required.iter().any(|one| one == name))
    });
    optional.collect()
}

#[test]
fn an_answer_holds_every_field_of_its_shape() {
    let document = generated().unwrap();
    let all = schemas(&document);
    for name in answered(&document) {
        assert_eq!(
            optional(all[name]),
            Vec::<&str>::new(),
            "{name} may leave fields out"
        );
    }
}

/// The bodies whose one field is the icon or the color they set.
fn may_hold_a_look(name: &str) -> bool {
    let setting =
        name.starts_with("Change") && (name.ends_with("IconBody") || name.ends_with("ColorBody"));
    setting || name.starts_with("Look")
}

/// The names of the properties of every object inside `schema`.
fn properties(schema: &Value) -> Vec<&str> {
    let objects = walk(schema).into_iter();
    let objects = objects.filter_map(|value| value.get("properties")?.as_object());
    let names = objects.flat_map(serde_json::Map::keys);
    names.map(String::as_str).collect()
}

fn is_misnamed(name: &str, property: &str) -> bool {
    let look = ["icon", "color"].contains(&property) && !may_hold_a_look(name);
    look || ["voided", "kind"].contains(&property)
}

#[test]
fn a_look_and_a_state_have_one_name() {
    let document = generated().unwrap();
    for (name, schema) in schemas(&document) {
        let named = properties(schema).into_iter();
        let misnamed: Vec<_> = named.filter(|one| is_misnamed(name, one)).collect();
        assert_eq!(misnamed, Vec::<&str>::new(), "{name}");
    }
}

/// The fields of the object `schema` names.
fn fields_of<'a>(all: &BTreeMap<&str, &'a Value>, schema: &'a Value) -> Option<Vec<&'a str>> {
    let named = target(schema).and_then(|name| all.get(name).copied());
    let properties = named.unwrap_or(schema).get("properties")?.as_object()?;
    let mut fields: Vec<_> = properties.keys().map(String::as_str).collect();
    fields.sort_unstable();
    Some(fields)
}

/// The properties inside `schema` that show a record in another shape than its own.
fn misshapen<'a>(all: &BTreeMap<&str, &Value>, schema: &'a Value) -> Vec<&'a str> {
    let wrong = RECORDS.iter().filter(|(property, shape)| {
        let mut held = walk(schema)
            .into_iter()
            .filter_map(|value| value.get("properties")?.get(property));
        held.any(|found| fields_of(all, found).as_deref() != Some(*shape))
    });
    wrong.map(|(property, _)| *property).collect()
}

#[test]
fn a_record_shown_inside_another_has_one_shape() {
    let document = generated().unwrap();
    let all = schemas(&document);
    for name in answered(&document) {
        let wrong: Vec<_> = misshapen(&all, all[name]);
        assert_eq!(wrong, Vec::<&str>::new(), "{name}");
    }
}
