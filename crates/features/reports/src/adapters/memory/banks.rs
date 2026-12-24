//! The banks, as their events left them, and the cards that name them.

use muninn_banks::events::{BankEvent, BankId as SavedBankId};
use muninn_core::Uuid;

use super::{Held, Stream};
use crate::domain::{Bank, BankId, Label, Standing, Title};

/// The label of a bank after `event`.
fn relabelled(label: Label, event: &BankEvent) -> Label {
    match event {
        BankEvent::Created(_) => label,
        BankEvent::Renamed(name) => label.renamed(Title::new(name.as_str())),
        BankEvent::IconChanged(icon) => label.drawn(*icon),
        BankEvent::ColorChanged(color) => label.tinted(*color),
        BankEvent::Archived => label.standing_as(Standing::Archived),
        BankEvent::Unarchived => label.standing_as(Standing::Active),
    }
}

fn label_of(held: &Held, bank_id: BankId, event: &BankEvent) -> Option<Label> {
    if let BankEvent::Created(details) = event {
        let title = Title::new(details.label().name().as_str());
        let label = Label::new(title, Standing::Active);
        let label = label.drawn(details.label().icon());
        return Some(label.tinted(details.label().color()));
    }
    let found = held.moves.banks.get(&bank_id)?;
    Some(relabelled(found.label().clone(), event))
}

pub(super) fn take_bank(held: &mut Held, stream: Stream<SavedBankId>, event: &BankEvent) {
    let bank_id = BankId::from(Uuid::from(stream.id_in_slice));
    let Some(label) = label_of(held, bank_id, event) else {
        return;
    };
    let bank = Bank::new(bank_id, label);
    held.moves.cards.rebank(&bank);
    held.moves.banks.insert(bank_id, bank);
}
