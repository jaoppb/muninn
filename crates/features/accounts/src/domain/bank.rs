//! The bank an account is held at, as this slice knows it. The bank itself is another slice's.

use muninn_core::calendar::Instant;
use std::fmt;

use muninn_core::typed_id;

use super::Institution;

typed_id! {
    /// The id of a bank.
    BankId
}

/// What an account says about its bank.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccountBank {
    /// A bank the person has saved.
    Saved(BankId),
    /// What an opening from before banks was typed with. The read adopts it as a bank.
    Institution(Institution),
}

/// The name of a bank, as its owner shows it. It never prints in `Debug`, because it is
/// personal data.
#[derive(Clone, PartialEq, Eq)]
pub struct BankTitle(String);

impl BankTitle {
    /// `name`, as the slice that owns the bank validated it.
    #[must_use]
    pub const fn new(name: String) -> Self {
        Self(name)
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for BankTitle {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("BankTitle(redacted)")
    }
}

/// Whether a bank takes new accounts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BankState {
    /// It does.
    Active,
    /// It only stays on the accounts that already use it, and has since this instant.
    Archived(Instant),
}
