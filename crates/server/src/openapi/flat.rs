//! A struct Rust splits and flattens is one object on the wire, so the document shows one: the
//! `allOf` of its parts becomes their properties together (ADR 0018).

use std::collections::BTreeMap;

use utoipa::openapi::schema::{AllOf, Object};
use utoipa::openapi::{Ref, RefOr, Schema};

use super::walk::inside;

pub(super) type Components = BTreeMap<String, RefOr<Schema>>;

/// `schema` with no `allOf` in it, reading the parts it names from `all`.
pub(super) fn flattened(schema: &mut RefOr<Schema>, all: &Components) {
    let RefOr::T(found) = schema else { return };
    if let Schema::AllOf(parts) = found {
        *found = Schema::Object(merged(parts, all));
    }
    for child in inside(found) {
        flattened(child, all);
    }
}

fn merged(parts: &AllOf, all: &Components) -> Object {
    let mut object = Object::new();
    object.description.clone_from(&parts.description);
    add_all(&mut object, parts.items.clone(), all);
    object
}

fn add_all(object: &mut Object, parts: Vec<RefOr<Schema>>, all: &Components) {
    for part in parts {
        add(object, part, all);
    }
}

/// The schema `part` is, or names.
fn resolved(part: RefOr<Schema>, all: &Components) -> Option<Schema> {
    match part {
        RefOr::T(found) => Some(found),
        RefOr::Ref(reference) => named(&reference, all).and_then(|found| resolved(found, all)),
    }
}

fn named(reference: &Ref, all: &Components) -> Option<RefOr<Schema>> {
    let name = reference.ref_location.rsplit('/').next()?;
    all.get(name).cloned()
}

fn add(object: &mut Object, part: RefOr<Schema>, all: &Components) {
    match resolved(part, all) {
        Some(Schema::Object(found)) => {
            object.properties.extend(found.properties);
            object.required.extend(found.required);
        }
        Some(Schema::AllOf(nested)) => add_all(object, nested.items, all),
        _ => {}
    }
}
