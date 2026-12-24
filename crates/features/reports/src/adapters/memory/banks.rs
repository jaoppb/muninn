//! The banks, as their events left them, and the cards that name them.

use muninn_banks::events::{BankEvent, BankId as SavedBankId};
use muninn_core::Uuid;
use muninn_core::calendar::Instant;

use super::{Held, Stream};
use crate::domain::{Bank, BankId, Label, Standing, Title};

/// The label of a bank after `event`.
fn relabelled(label: Label, event: &BankEvent, happened: Instant) -> Label {
    match event {
        BankEvent::Created(_) => label,
        BankEvent::Renamed(name) => label.renamed(Title::new(name.as_str())),
        BankEvent::IconChanged(icon) => label.drawn(*icon),
        BankEvent::ColorChanged(color) => label.tinted(*color),
        BankEvent::Archived => label.standing_as(Standing::Archived(happened)),
        BankEvent::Unarchived => label.standing_as(Standing::Active),
    }
}

fn bank_id(stream: Stream<SavedBankId>) -> BankId {
    BankId::from(Uuid::from(stream.id_in_slice))
}

fn label_of(held: &Held, stream: Stream<SavedBankId>, event: &BankEvent) -> Option<Label> {
    if let BankEvent::Created(details) = event {
        let title = Title::new(details.label().name().as_str());
        let label = Label::new(title, Standing::Active);
        let label = label.drawn(details.label().icon());
        return Some(label.tinted(details.label().color()));
    }
    let found = held.moves.banks.get(&bank_id(stream))?;
    Some(relabelled(found.label().clone(), event, stream.happened))
}

pub(super) fn take_bank(held: &mut Held, stream: Stream<SavedBankId>, event: &BankEvent) {
    let bank_id = bank_id(stream);
    let Some(label) = label_of(held, stream, event) else {
        return;
    };
    let bank = Bank::new(bank_id, label);
    held.moves.cards.rebank(&bank);
    held.moves.banks.insert(bank_id, bank);
}
