//! The port to the person's banks, which another slice records.

use std::future::Future;

use muninn_core::color::Color;
use muninn_core::icon::Icon;
use muninn_core::look::Look;

use super::{Asking, PortError};
use crate::domain::{BankId, BankState, BankTitle, Institution};

/// A bank of the person, as an account shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkedBank {
    bank_id: BankId,
    title: BankTitle,
    look: Look,
    state: BankState,
}

impl LinkedBank {
    /// The active bank `bank_id` called `title`, with no icon or color.
    #[must_use]
    pub fn new(bank_id: BankId, title: BankTitle) -> Self {
        Self {
            bank_id,
            title,
            look: Look::default(),
            state: BankState::Active,
        }
    }

    /// The same bank drawn as `icon`.
    #[must_use]
    pub const fn drawn(mut self, icon: Option<Icon>) -> Self {
        self.look = self.look.drawn(icon);
        self
    }

    /// The same bank in `color`.
    #[must_use]
    pub const fn tinted(mut self, color: Option<Color>) -> Self {
        self.look = self.look.tinted(color);
        self
    }

    /// The same bank in `state`.
    #[must_use]
    pub const fn standing(mut self, state: BankState) -> Self {
        self.state = state;
        self
    }

    /// Its id.
    #[must_use]
    pub const fn bank_id(&self) -> BankId {
        self.bank_id
    }

    /// Its name.
    #[must_use]
    pub const fn title(&self) -> &BankTitle {
        &self.title
    }

    /// Its icon.
    #[must_use]
    pub const fn icon(&self) -> Option<Icon> {
        self.look.icon()
    }

    /// Its icon and color.
    #[must_use]
    pub const fn look(&self) -> Look {
        self.look
    }

    /// Whether it takes new accounts.
    #[must_use]
    pub const fn state(&self) -> BankState {
        self.state
    }
}

/// The banks of every person.
pub trait BankDirectory: Send + Sync + 'static {
    /// The bank `bank_id` of the person asking. Another person's is not found.
    fn find(
        &self,
        asking: Asking,
        bank_id: BankId,
    ) -> impl Future<Output = Result<Option<LinkedBank>, PortError>> + Send;

    /// The bank of the person that stands for `institution`, made on first use and found
    /// again after it is renamed.
    fn adopt(
        &self,
        asking: Asking,
        institution: &Institution,
    ) -> impl Future<Output = Result<LinkedBank, PortError>> + Send;
}
