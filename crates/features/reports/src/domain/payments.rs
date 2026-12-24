//! What a month's statement payments paid for, and the interest it was charged.

use muninn_core::money::{Money, MoneyError};

use super::{
    CardId, CardStatements, Charge, Details, Line, Month, Paid, Share, Sheet, TagId, divided,
};

/// The interest tags of a share: none until one was chosen.
fn interest_tags(interest: Option<TagId>) -> Vec<TagId> {
    interest.into_iter().collect()
}

/// A card whose statements are traced back, and the tag its interest counts in.
#[derive(Clone, Copy)]
struct Chain<'card> {
    card: &'card CardStatements,
    interest: Option<TagId>,
}

impl Chain<'_> {
    /// What a carried line is made of: its interest, and the rest as the older statement was.
    fn line(self, line: &Line) -> Result<Vec<Share>, MoneyError> {
        let carried = line.carried();
        let cost = carried.interest();
        let charged = cost.minor_units() > 0;
        let interest = charged.then(|| Share::new(interest_tags(self.interest), cost));
        let mut units: Vec<Share> = interest.into_iter().collect();
        let mut sheets = self.card.sheets().iter();
        let from = sheets.find(|sheet| sheet.closing() == line.from());
        let older = from.map_or_else(|| Ok(Vec::new()), |sheet| self.units(sheet))?;
        units.extend(divided(carried.covered(), &older)?);
        Ok(units)
    }

    /// What a statement is made of: its purchases, and its carried lines traced back.
    fn units(self, sheet: &Sheet) -> Result<Vec<Share>, MoneyError> {
        let carried = sheet.lines().iter().map(|line| self.line(line));
        let carried: Vec<Vec<Share>> = carried.collect::<Result<_, _>>()?;
        let bought = sheet.bought().iter().cloned();
        Ok(bought.chain(carried.into_iter().flatten()).collect())
    }
}

/// One payment of the month, divided over what it paid.
pub(super) struct Settled {
    amount: Money,
    card: CardId,
    parts: Parts,
}

/// The shares a payment was divided into.
struct Parts(Vec<Share>);

impl Settled {
    pub(super) const fn amount(&self) -> Money {
        self.amount
    }

    pub(super) const fn card(&self) -> CardId {
        self.card
    }

    pub(super) fn into_parts(self) -> Vec<Share> {
        self.parts.0
    }
}

fn paid_in(month: Month, sheet: &Sheet) -> impl Iterator<Item = &Paid> {
    let paid = sheet.paid().iter();
    paid.filter(move |paid| Month::containing(paid.date()) == month)
}

fn settled_on(chain: Chain<'_>, sheet: &Sheet, paid: &Paid) -> Result<Settled, MoneyError> {
    Ok(Settled {
        amount: paid.amount(),
        card: chain.card.card().card_id(),
        parts: Parts(divided(paid.amount(), &chain.units(sheet)?)?),
    })
}

fn of_card(chain: Chain<'_>, month: Month) -> Result<Vec<Settled>, MoneyError> {
    let sheets = chain.card.sheets().iter();
    let paid = sheets.flat_map(|sheet| paid_in(month, sheet).map(move |paid| (sheet, paid)));
    let settled = paid.map(|(sheet, paid)| settled_on(chain, sheet, paid));
    settled.collect()
}

/// The payments dated in `month`, of every card.
pub(super) fn settled(month: Month, details: &Details) -> Result<Vec<Settled>, MoneyError> {
    let chains = details.cards().iter().map(|card| Chain {
        card,
        interest: details.interest(),
    });
    let found = chains.map(|chain| of_card(chain, month));
    let found: Vec<Vec<Settled>> = found.collect::<Result<_, _>>()?;
    Ok(found.into_iter().flatten().collect())
}

fn charged(card: &CardStatements, paid: &Paid, interest: Option<TagId>) -> Option<Charge> {
    let cost = paid.carried()?.interest();
    let share = Share::new(interest_tags(interest), cost);
    (cost.minor_units() > 0).then(|| Charge::new(card.card().card_id(), share))
}

/// The interest charged in `month`, one purchase for each payment that carried at a cost.
pub(super) fn interest(month: Month, details: &Details) -> Vec<Charge> {
    let cards = details.cards().iter();
    let found = cards.flat_map(|card| {
        let paid = card
            .sheets()
            .iter()
            .flat_map(move |sheet| paid_in(month, sheet));
        paid.filter_map(move |paid| charged(card, paid, details.interest()))
    });
    found.collect()
}
