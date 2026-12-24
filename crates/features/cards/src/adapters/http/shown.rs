//! Adds to cards what they can still spend and their bank.

use muninn_shared::http::Failure;

use super::CardService;
use super::extract::Caller;
use super::refusal::refusal;
use super::resources::Shown;
use crate::application::Request;
use crate::domain::CardProfile;

pub(super) async fn shown(
    service: &CardService,
    request: Request,
    profile: CardProfile,
) -> Result<Shown, Failure> {
    let bank = service.bank_of(request, &profile).await;
    let bank = bank.map_err(|error| refusal(&error))?;
    let available = service.available(&profile).await;
    let available = available.map_err(|error| refusal(&error))?;
    Ok(Shown::new(profile, available, bank))
}

pub(super) async fn each(
    service: &CardService,
    caller: &Caller,
    profiles: &[CardProfile],
) -> Result<Vec<Shown>, Failure> {
    let mut found = Vec::new();
    for profile in profiles {
        let request = caller.about(profile.key().card_id());
        found.push(shown(service, request, profile.clone()).await?);
    }
    Ok(found)
}
