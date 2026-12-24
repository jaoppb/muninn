//! How a bank looks: its icon and its color.

use muninn_core::color::Color;
use muninn_core::icon::Icon;

use super::{BankBook, BankRefusal, Banks, Edit};
use crate::domain::{BankEvent, BankProfile};

impl<R: Banks> BankBook<R> {
    /// Another icon, or none. The same one again changes nothing and records nothing.
    ///
    /// # Errors
    ///
    /// When there is no such bank or it changed meanwhile.
    pub async fn change_icon(
        &self,
        edit: Edit,
        icon: Option<Icon>,
    ) -> Result<BankProfile, BankRefusal> {
        let current = self.current(edit).await?;
        let changed = (current.profile().icon() != icon).then_some(icon);
        match changed {
            Some(icon) => self.record(current, BankEvent::IconChanged(icon)).await,
            None => Ok(current.into_profile()),
        }
    }

    /// Another color, or none. The same one again changes nothing and records nothing.
    ///
    /// # Errors
    ///
    /// When there is no such bank or it changed meanwhile.
    pub async fn change_color(
        &self,
        edit: Edit,
        color: Option<Color>,
    ) -> Result<BankProfile, BankRefusal> {
        let current = self.current(edit).await?;
        let changed = (current.profile().color() != color).then_some(color);
        match changed {
            Some(color) => self.record(current, BankEvent::ColorChanged(color)).await,
            None => Ok(current.into_profile()),
        }
    }
}
