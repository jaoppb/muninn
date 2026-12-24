//! The stored JSON of a change of color.

use muninn_core::color::Color;
use muninn_core::event_store::Cause;
use serde::{Deserialize, Serialize};

use crate::domain::CardEvent;

/// Nothing in it means no color.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ColorChangedV1 {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    color: Option<String>,
}

pub(super) fn read_color(color: Option<String>) -> Result<Option<Color>, Cause> {
    Ok(color.map(|key| Color::parse(&key)).transpose()?)
}

pub(super) fn decode_tinted(json: &[u8]) -> Result<CardEvent, Cause> {
    let record: ColorChangedV1 = serde_json::from_slice(json)?;
    read_color(record.color).map(CardEvent::ColorChanged)
}

pub(super) fn tinted(color: Option<Color>) -> Result<Vec<u8>, serde_json::Error> {
    let color = color.map(|color| color.key().to_owned());
    serde_json::to_vec(&ColorChangedV1 { color })
}
