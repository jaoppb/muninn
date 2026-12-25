//! Visiting every schema inside another.

use utoipa::openapi::{RefOr, Schema};

/// The schemas directly inside `schema`.
pub(super) fn inside(schema: &mut Schema) -> Vec<&mut RefOr<Schema>> {
    match schema {
        Schema::Object(object) => object.properties.values_mut().collect(),
        Schema::Array(array) => items_of(array),
        Schema::OneOf(one_of) => one_of.items.iter_mut().collect(),
        Schema::AllOf(all_of) => all_of.items.iter_mut().collect(),
        _ => Vec::new(),
    }
}

fn items_of(array: &mut utoipa::openapi::schema::Array) -> Vec<&mut RefOr<Schema>> {
    match &mut array.items {
        utoipa::openapi::schema::ArrayItems::RefOrSchema(items) => vec![&mut **items],
        utoipa::openapi::schema::ArrayItems::False => Vec::new(),
    }
}
