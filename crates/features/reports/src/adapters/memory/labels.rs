//! What a later event of an account or a tag changes in the fake.

use muninn_accounts::events::AccountEvent;
use muninn_core::calendar::Instant;
use muninn_entries::events::ItemEvent;

use super::HeldAccount;
use crate::adapters::changes::opening;
use crate::domain::{Label, Standing, Title};

fn renamed(label: &Label, name: &str) -> Label {
    label.clone().renamed(Title::new(name))
}

fn standing(label: &Label, standing: Standing) -> Label {
    label.clone().standing_as(standing)
}

/// Takes any event of an open account but its opening.
pub(super) fn changed(account: &mut HeldAccount, event: &AccountEvent, happened: Instant) {
    match event {
        AccountEvent::Renamed(name) => account.label = renamed(&account.label, name.as_str()),
        AccountEvent::OpeningCorrected(found) => account.opening = opening(*found),
        AccountEvent::Archived => {
            account.label = standing(&account.label, Standing::Archived(happened));
        }
        AccountEvent::IconChanged(icon) => account.label = account.label.clone().drawn(*icon),
        AccountEvent::ColorChanged(color) => {
            account.label = account.label.clone().tinted(*color);
        }
        AccountEvent::Opened(_) => {}
    }
}

pub(super) fn relabelled(label: &Label, event: &ItemEvent, happened: Instant) -> Label {
    match event {
        ItemEvent::Renamed(name) => renamed(label, name.as_str()),
        ItemEvent::Archived => standing(label, Standing::Archived(happened)),
        ItemEvent::Unarchived => standing(label, Standing::Active),
        ItemEvent::IconChanged(icon) => label.clone().drawn(*icon),
        ItemEvent::ColorChanged(color) => label.clone().tinted(*color),
        ItemEvent::Created(_) => label.clone(),
    }
}
