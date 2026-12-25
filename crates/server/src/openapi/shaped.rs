//! The pass over the whole document that gives it the shapes of ADR 0018, then drops the
//! schemas nothing names any more.

use std::collections::BTreeSet;

use utoipa::openapi::OpenApi;
use utoipa::openapi::{RefOr, Schema};

use super::flat::{Components, flattened};
use super::unions::discriminated;

/// Flattens the parts of every schema, names the variants of every union and prunes.
pub(super) fn shape(openapi: &mut OpenApi) -> Result<(), serde_json::Error> {
    let Some(components) = openapi.components.as_mut() else {
        return Ok(());
    };
    let parts = components.schemas.clone();
    let mut named = Components::new();
    for (name, schema) in &mut components.schemas {
        flattened(schema, &parts);
        discriminated(schema, name, &mut named);
    }
    components.schemas.extend(named);
    prune(openapi)
}

/// The names the references in `value` point at.
fn references<T: serde::Serialize>(value: &T) -> Result<Vec<String>, serde_json::Error> {
    let text = serde_json::to_string(value)?;
    let after = text.split("\"#/components/schemas/").skip(1);
    let names = after.filter_map(|rest| rest.split('"').next());
    Ok(names.map(str::to_owned).collect())
}

/// The schemas the paths hold, directly or through others.
fn reached(
    mut waiting: Vec<String>,
    all: &Components,
) -> Result<BTreeSet<String>, serde_json::Error> {
    let mut found = BTreeSet::new();
    while let Some(name) = waiting.pop() {
        let new = !found.contains(&name);
        let schema: Option<&RefOr<Schema>> = all.get(&name).filter(|_| new);
        waiting.extend(schema.map(references).transpose()?.unwrap_or_default());
        found.insert(name);
    }
    Ok(found)
}

fn prune(openapi: &mut OpenApi) -> Result<(), serde_json::Error> {
    let roots = references(&openapi.paths)?;
    let Some(components) = openapi.components.as_mut() else {
        return Ok(());
    };
    let kept = reached(roots, &components.schemas)?;
    components.schemas.retain(|name, _| kept.contains(name));
    Ok(())
}
