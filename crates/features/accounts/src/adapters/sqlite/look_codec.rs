//! The stored JSON of how an account looks: the look of an opening and the changes of it.

use muninn_core::color::Color;
use muninn_core::event_store::Cause;
use muninn_core::icon::Icon;
use serde::{Deserialize, Serialize};

use crate::domain::AccountEvent;

/// The `icon` and `color` of an opening, both absent when not picked.
#[derive(Serialize, Deserialize)]
pub(super) struct LookV2 {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) icon: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) color: Option<String>,
}

/// Nothing in it means no icon.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct BankAccountIconChangedV1 {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    icon: Option<String>,
}

/// Nothing in it means no color.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct BankAccountColorChangedV1 {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    color: Option<String>,
}

pub(super) fn read_color(color: Option<String>) -> Result<Option<Color>, Cause> {
    Ok(color.map(|key| Color::parse(&key)).transpose()?)
}

pub(super) fn decode_tinted(json: &[u8]) -> Result<AccountEvent, Cause> {
    let record: BankAccountColorChangedV1 = serde_json::from_slice(json)?;
    read_color(record.color).map(AccountEvent::ColorChanged)
}

pub(super) fn tinted(color: Option<Color>) -> Result<Vec<u8>, serde_json::Error> {
    let color = color.map(|color| color.key().to_owned());
    serde_json::to_vec(&BankAccountColorChangedV1 { color })
}

pub(super) fn owned(icon: Icon) -> String {
    icon.key().to_owned()
}

pub(super) fn read(icon: Option<String>) -> Result<Option<Icon>, Cause> {
    Ok(icon.map(|key| Icon::parse(&key)).transpose()?)
}

pub(super) fn decode_redrawn(json: &[u8]) -> Result<AccountEvent, Cause> {
    let record: BankAccountIconChangedV1 = serde_json::from_slice(json)?;
    read(record.icon).map(AccountEvent::IconChanged)
}

pub(super) fn redrawn(icon: Option<Icon>) -> Result<Vec<u8>, serde_json::Error> {
    serde_json::to_vec(&BankAccountIconChangedV1 {
        icon: icon.map(owned),
    })
}
