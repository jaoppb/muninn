//! What an account is answered with besides its events: its balance and its bank.

use super::{
    AccountBalance, AccountBook, AccountRefusal, Accounts, Asking, BankDirectory, LinkedBank,
    MovementWindow, Movements, PortError,
};
use crate::domain::{AccountBank, AccountProfile};

impl<R: Accounts, M: Movements, B: BankDirectory> AccountBook<R, M, B> {
    /// The bank `bank` names, if the person has it. A typed institution is adopted.
    pub(super) async fn linked(
        &self,
        asking: Asking,
        bank: &AccountBank,
    ) -> Result<Option<LinkedBank>, PortError> {
        let banks = &self.neighbours().banks();
        match bank {
            AccountBank::Saved(bank_id) => banks.find(asking, *bank_id).await,
            AccountBank::Institution(typed) => banks.adopt(asking, typed).await.map(Some),
        }
    }

    pub(super) async fn answered(
        &self,
        asking: Asking,
        profile: AccountProfile,
    ) -> Result<AccountBalance, AccountRefusal> {
        let details = profile.account().details();
        let bank = self.linked(asking, details.bank()).await?;
        let bank = bank.ok_or_else(|| PortError::Failed("the bank is gone".into()))?;
        let opening = details.opening();
        let currency = opening.balance().currency();
        let window = MovementWindow::new(profile.key(), opening.date(), currency);
        let moved = self.neighbours().movements().net(window).await?;
        let balance = opening.balance().checked_add(moved);
        let balance = balance.map_err(|error| PortError::Failed(error.into()))?;
        Ok(AccountBalance::new(profile, balance, bank))
    }
}

pub(super) async fn all_answered<R: Accounts, M: Movements, B: BankDirectory>(
    book: &AccountBook<R, M, B>,
    asking: Asking,
    profiles: Vec<AccountProfile>,
) -> Result<Vec<AccountBalance>, AccountRefusal> {
    let mut items = Vec::with_capacity(profiles.len());
    for profile in profiles {
        items.push(book.answered(asking, profile).await?);
    }
    Ok(items)
}
