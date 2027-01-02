//! Every preference of a person at once.

use muninn_core::ids::UserId;
use muninn_core::locale::Locale;
use muninn_shared::http::{Failure, PreferencesResource};

use super::PreferenceService;
use super::refusal::port;
use super::wire::{locale_resource, theme_resource, zone_resource};

/// The language a person registered with, which the server's gate puts on the request.
#[derive(Debug, Clone, Copy)]
pub struct RegisteredLocale(Locale);

impl RegisteredLocale {
    /// They registered with `locale`.
    #[must_use]
    pub const fn new(locale: Locale) -> Self {
        Self(locale)
    }

    /// The language.
    #[must_use]
    pub const fn locale(self) -> Locale {
        self.0
    }
}

/// The preferences of `actor`, in the language they registered with until they choose one.
///
/// # Errors
///
/// When the store fails.
pub async fn snapshot(
    service: &PreferenceService,
    actor: UserId,
    registered: RegisteredLocale,
) -> Result<PreferencesResource, Failure> {
    let display = service.display(actor).await;
    let display = display.map_err(|error| port(&error))?;
    let zone = service.settings(actor).await;
    let zone = zone.map_err(|error| port(&error))?;
    Ok(PreferencesResource::new(
        locale_resource(display, registered.locale()),
        theme_resource(display),
        zone_resource(&zone),
    ))
}
