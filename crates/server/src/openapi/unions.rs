//! A union of objects tagged `type` names each variant as a schema and declares the
//! `discriminator`, so a generated client narrows by it (ADR 0018).

use std::collections::BTreeMap;

use utoipa::openapi::schema::{Discriminator, OneOf};
use utoipa::openapi::{Ref, RefOr, Schema};

use super::flat::Components;
use super::walk::inside;

const TAG: &str = "type";

/// Names the variants of every union inside `schema`, called `name`, into `named`.
pub(super) fn discriminated(schema: &mut RefOr<Schema>, name: &str, named: &mut Components) {
    let RefOr::T(found) = schema else { return };
    for (index, child) in inside(found).into_iter().enumerate() {
        discriminated(child, &format!("{name}{index}"), named);
    }
    if let Schema::OneOf(union) = found {
        discriminate(union, name, named);
    }
}

/// The value the tag of `variant` must have.
fn tag_of(variant: &RefOr<Schema>) -> Option<String> {
    let RefOr::T(Schema::Object(object)) = variant else {
        return None;
    };
    let RefOr::T(Schema::Object(tag)) = object.properties.get(TAG)? else {
        return None;
    };
    Some(tag.enum_values.as_ref()?.first()?.as_str()?.to_owned())
}

fn discriminate(union: &mut OneOf, name: &str, named: &mut Components) {
    let tags: Option<Vec<String>> = union.items.iter().map(tag_of).collect();
    let Some(tags) = tags else { return };
    let mut mapping = BTreeMap::new();
    for (variant, tag) in union.items.iter_mut().zip(tags) {
        let title = format!("{name}{}", pascal(&tag));
        let reference = Ref::from_schema_name(title.as_str());
        mapping.insert(tag, reference.ref_location.clone());
        named.insert(title, std::mem::replace(variant, reference.into()));
    }
    let mut discriminator = Discriminator::new(TAG);
    discriminator.mapping = mapping;
    union.discriminator = Some(discriminator);
}

/// `credit_card` as `CreditCard`.
fn pascal(tag: &str) -> String {
    let words = tag.split('_');
    words.map(capitalized).collect()
}

fn capitalized(word: &str) -> String {
    let mut letters = word.chars();
    let first = letters.next().map(|letter| letter.to_ascii_uppercase());
    first.into_iter().chain(letters).collect()
}
