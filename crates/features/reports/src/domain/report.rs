//! The month view, one section per currency. Amounts of different currencies are never combined
//! (ADR 0003).

use std::cmp::Reverse;
use std::collections::BTreeSet;

use muninn_core::money::{Currency, MoneyError};

use super::detail::currencies;
use super::payments::interest;
use super::rows::added;
use super::{AccountRow, ByTag, Detail, Due, Month, MonthFacts, Totals};

/// The accounts of one currency, newest first.
#[derive(Debug, Clone, PartialEq, Eq)]
struct AccountRows(Vec<AccountRow>);

/// The month in one currency.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    totals: Totals,
    by_tag: ByTag,
    accounts: AccountRows,
    blocks: Blocks,
}

/// What a section says beside its totals.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Blocks {
    detail: Detail,
    due: Due,
}

impl Section {
    fn listing(month: Month, facts: &MonthFacts, currency: Currency) -> Result<Self, MoneyError> {
        let rows = listed(month, facts)?;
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
            blocks: Blocks {
                detail: Detail::computed(month, facts, currency)?,
                due: Due::summed(currency, facts.due())?,
            },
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
        &self.blocks.due
    }

    /// The blocks by card, by method, of what left the accounts, due and moved.
    #[must_use]
    pub const fn detail(&self) -> &Detail {
        &self.blocks.detail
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

/// `facts` with the interest charged in `month` counted as spent.
fn with_interest(month: Month, facts: &MonthFacts) -> Result<MonthFacts, MoneyError> {
    let charged = interest(month, facts.details());
    let mut charged = charged.iter();
    charged.try_fold(facts.clone(), |facts, charge| {
        facts.charging(charge.share())
    })
}

/// The currencies with something to show.
fn shown(month: Month, facts: &MonthFacts) -> Result<BTreeSet<Currency>, MoneyError> {
    let rows = listed(month, facts)?;
    let held = rows.iter().map(|row| row.account().currency());
    let due = facts.due().iter().map(|charge| charge.amount().currency());
    let held = held.chain(facts.cards().currencies()).chain(due);
    Ok(held.chain(currencies(month, facts)?).collect())
}

impl MonthReport {
    /// The view of `month`, from what is known of it: one section per currency with an account to
    /// list, a purchase on a card or a card charge due.
    ///
    /// # Errors
    ///
    /// [`MoneyError`] when a sum is out of range.
    pub fn summed(month: Month, facts: &MonthFacts) -> Result<Self, MoneyError> {
        let facts = with_interest(month, facts)?;
        let found = shown(month, &facts)?.into_iter();
        let sections = found.map(|currency| Section::listing(month, &facts, currency));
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
