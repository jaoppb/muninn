//! The stored form of the language and theme events.

use muninn_core::event_store::Cause;
use muninn_core::locale::Locale;
use muninn_shared::store::events::{EncodedEvent, EventCodec, RecordedEvent};
use serde::{Deserialize, Serialize};

use crate::domain::{DisplayEvent, Theme};

const LOCALE: &str = "preferences.LocaleChosen";
const THEME: &str = "preferences.ThemeChosen";

/// Every `<slice>.<EventName>` of the language and the theme.
pub const DISPLAY_EVENT_TYPES: [&str; 2] = [LOCALE, THEME];

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LocaleChosenV1 {
    locale: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ThemeChosenV1 {
    theme: String,
}

fn locale_chosen(json: &[u8]) -> Result<DisplayEvent, Cause> {
    let record: LocaleChosenV1 = serde_json::from_slice(json)?;
    let locale = Locale::from_tag(&record.locale).ok_or("unknown locale")?;
    Ok(DisplayEvent::LocaleChosen(locale))
}

fn theme_chosen(json: &[u8]) -> Result<DisplayEvent, Cause> {
    let record: ThemeChosenV1 = serde_json::from_slice(json)?;
    let theme = Theme::from_name(&record.theme).ok_or("unknown theme")?;
    Ok(DisplayEvent::ThemeChosen(theme))
}

fn encoded(event: DisplayEvent) -> Result<(&'static str, Vec<u8>), Cause> {
    Ok(match event {
        DisplayEvent::LocaleChosen(locale) => {
            let locale = locale.tag().to_owned();
            (LOCALE, serde_json::to_vec(&LocaleChosenV1 { locale })?)
        }
        DisplayEvent::ThemeChosen(theme) => {
            let theme = theme.name().to_owned();
            (THEME, serde_json::to_vec(&ThemeChosenV1 { theme })?)
        }
    })
}

/// The codec of [`DisplayEvent`].
#[derive(Debug, Clone, Copy, Default)]
pub struct DisplayCodec;

impl EventCodec<DisplayEvent> for DisplayCodec {
    fn encode(&self, event: &DisplayEvent) -> Result<EncodedEvent, Cause> {
        let (event_type, json) = encoded(*event)?;
        Ok(EncodedEvent::new(event_type, 1, json))
    }

    fn decode(&self, record: RecordedEvent<'_>) -> Result<DisplayEvent, Cause> {
        let json = record.json();
        match (record.event_type(), record.schema_version()) {
            (LOCALE, 1) => locale_chosen(json),
            (THEME, 1) => theme_chosen(json),
            _ => Err("unknown preference event".into()),
        }
    }
}
