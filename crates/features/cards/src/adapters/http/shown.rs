//! Adds to cards what they can still spend.

use muninn_shared::http::Failure;

use super::CardService;
use super::refusal::refusal;
use super::resources::Shown;
use crate::domain::CardProfile;

pub(super) async fn shown(service: &CardService, profile: CardProfile) -> Result<Shown, Failure> {
    let available = service.available(&profile).await;
    let available = available.map_err(|error| refusal(&error))?;
    Ok(Shown::new(profile, available))
}

pub(super) async fn each(
    service: &CardService,
    profiles: &[CardProfile],
) -> Result<Vec<Shown>, Failure> {
    let mut found = Vec::new();
    for profile in profiles {
        found.push(shown(service, profile.clone()).await?);
    }
    Ok(found)
}
