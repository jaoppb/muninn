//! The month view, one section per currency. Amounts of different currencies are never combined
//! (ADR 0003).

use std::cmp::Reverse;
use std::collections::BTreeSet;

use muninn_core::money::{Currency, MoneyError};

use super::rows::added;
use super::{AccountRow, ByTag, Due, Month, MonthFacts, Totals};

/// The accounts of one currency, newest first.
#[derive(Debug, Clone, PartialEq, Eq)]
struct AccountRows(Vec<AccountRow>);

/// The month in one currency.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    totals: Totals,
    by_tag: ByTag,
    accounts: AccountRows,
    due: Due,
}

impl Section {
    fn listing(
        facts: &MonthFacts,
        rows: &[AccountRow],
        currency: Currency,
    ) -> Result<Self, MoneyError> {
        let held = rows
            .iter()
            .filter(|row| row.account().currency() == currency);
        let accounts: Vec<AccountRow> = held.cloned().collect();
        let charged = facts.cards().in_currency(currency);
        let held = accounts.iter().map(AccountRow::totals).chain(charged);
        let totals = added(currency, held)?;
        Ok(Self {
            totals,
            by_tag: ByTag::from_facts(facts, currency)?,
            accounts: AccountRows(accounts),
            due: Due::summed(currency, facts.due())?,
        })
    }

    /// Income and expenses, each entry once.
    #[must_use]
    pub const fn totals(&self) -> Totals {
        self.totals
    }

    /// The same by tag.
    #[must_use]
    pub const fn by_tag(&self) -> &ByTag {
        &self.by_tag
    }

    /// The card charges on statements due in the month. It is in no other total.
    #[must_use]
    pub const fn due(&self) -> &Due {
        &self.due
    }

    /// The accounts in this currency, newest first.
    #[must_use]
    pub fn accounts(&self) -> &[AccountRow] {
        &self.accounts.0
    }
}

/// The sections, by currency code.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Sections(Vec<Section>);

/// The month view of one person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthReport {
    month: Month,
    sections: Sections,
}

/// The accounts the view lists, newest first.
fn listed(month: Month, facts: &MonthFacts) -> Result<Vec<AccountRow>, MoneyError> {
    let listed = facts.accounts().iter();
    let listed = listed.map(|account| AccountRow::listed(account, month));
    let listed: Vec<Option<AccountRow>> = listed.collect::<Result<_, _>>()?;
    let mut rows: Vec<AccountRow> = listed.into_iter().flatten().collect();
    rows.sort_by_key(|row| Reverse(row.account().account_id()));
    Ok(rows)
}

impl MonthReport {
    /// The view of `month`, from what is known of it: one section per currency with an account to
    /// list, a purchase on a card or a card charge due.
    ///
    /// # Errors
    ///
    /// [`MoneyError`] when a sum is out of range.
    pub fn summed(month: Month, facts: &MonthFacts) -> Result<Self, MoneyError> {
        let rows = listed(month, facts)?;
        let currencies = rows.iter().map(|row| row.account().currency());
        let due = facts.due().iter().map(|charge| charge.amount().currency());
        let currencies = currencies.chain(facts.cards().currencies()).chain(due);
        let currencies: BTreeSet<Currency> = currencies.collect();
        let sections = currencies.into_iter();
        let sections = sections.map(|currency| Section::listing(facts, &rows, currency));
        Ok(Self {
            month,
            sections: Sections(sections.collect::<Result<_, _>>()?),
        })
    }

    /// The month.
    #[must_use]
    pub const fn month(&self) -> Month {
        self.month
    }

    /// The sections, by currency code.
    #[must_use]
    pub fn sections(&self) -> &[Section] {
        &self.sections.0
    }
}
