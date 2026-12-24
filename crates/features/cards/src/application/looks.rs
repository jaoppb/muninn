//! The settings a card takes one at a time: its icon, its color and its refund rule.

use muninn_core::color::Color;
use muninn_core::icon::Icon;
use muninn_core::money::InstallmentRefund;

use super::{CardBook, CardRefusal, Cards, Edit, Spending};
use crate::domain::CardProfile;

impl<R: Cards, S: Spending> CardBook<R, S> {
    /// Another icon, or none. The same one again changes nothing and records nothing.
    ///
    /// # Errors
    ///
    /// When there is no such card or it changed meanwhile.
    pub async fn change_icon(
        &self,
        edit: Edit,
        icon: Option<Icon>,
    ) -> Result<CardProfile, CardRefusal> {
        let current = self.current(edit).await?;
        match current.profile().card().change_icon(icon) {
            Some(event) => self.appended(current, event).await,
            None => Ok(current.into_profile()),
        }
    }

    /// Another color, or none. The same one again changes nothing and records nothing.
    ///
    /// # Errors
    ///
    /// When there is no such card or it changed meanwhile.
    pub async fn change_color(
        &self,
        edit: Edit,
        color: Option<Color>,
    ) -> Result<CardProfile, CardRefusal> {
        let current = self.current(edit).await?;
        match current.profile().card().change_color(color) {
            Some(event) => self.appended(current, event).await,
            None => Ok(current.into_profile()),
        }
    }

    /// Another installment refund rule. The same one again changes nothing and records nothing.
    ///
    /// # Errors
    ///
    /// When there is no such card, it changed meanwhile or is archived.
    pub async fn change_installment_refund(
        &self,
        edit: Edit,
        rule: InstallmentRefund,
    ) -> Result<CardProfile, CardRefusal> {
        let current = self.current(edit).await?;
        match current.profile().card().change_installment_refund(rule)? {
            Some(event) => self.appended(current, event).await,
            None => Ok(current.into_profile()),
        }
    }
}
