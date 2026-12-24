//! How an account looks: its icon and its color.

use muninn_core::color::Color;
use muninn_core::icon::Icon;

use super::{
    AccountBalance, AccountBook, AccountRefusal, Accounts, BankDirectory, Edit, Movements,
};

impl<R: Accounts, M: Movements, B: BankDirectory> AccountBook<R, M, B> {
    /// Another icon, or none. The same one again changes nothing and records nothing.
    ///
    /// # Errors
    ///
    /// When there is no such account or it changed meanwhile.
    pub async fn change_icon(
        &self,
        edit: Edit,
        icon: Option<Icon>,
    ) -> Result<AccountBalance, AccountRefusal> {
        let current = self.current(edit).await?;
        let event = current.profile().account().change_icon(icon);
        self.record(current, event).await
    }

    /// Another color, or none. The same one again changes nothing and records nothing.
    ///
    /// # Errors
    ///
    /// When there is no such account or it changed meanwhile.
    pub async fn change_color(
        &self,
        edit: Edit,
        color: Option<Color>,
    ) -> Result<AccountBalance, AccountRefusal> {
        let current = self.current(edit).await?;
        let event = current.profile().account().change_color(color);
        self.record(current, event).await
    }
}
