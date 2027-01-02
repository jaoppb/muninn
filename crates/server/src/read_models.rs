//! Every slice's read models, in one registry.

use muninn_accounts::adapters::sqlite::{AccountsReadModel, TransfersReadModel};
use muninn_banks::adapters::sqlite::BanksReadModel;
use muninn_cards::adapters::sqlite::{CardsReadModel, PaymentsReadModel};
use muninn_entries::adapters::sqlite::{
    ExpensesReadModel, IncomesReadModel, PlacesReadModel, RefundsReadModel, SourcesReadModel,
    TagsReadModel,
};
use muninn_identity::adapters::sqlite::UsersReadModel;
use muninn_preferences::adapters::sqlite::{DisplayReadModel, PreferencesReadModel};
use muninn_recurrences::adapters::sqlite::RecurrencesReadModel;
use muninn_reports::adapters::sqlite::MonthsReadModel;
use muninn_shared::store::read_models::{DuplicateName, ReadModels};

/// The read models of this server.
///
/// # Errors
///
/// When two share a name.
pub fn registry() -> Result<ReadModels, DuplicateName> {
    ReadModels::default()
        .with(UsersReadModel)?
        .with(PreferencesReadModel)?
        .with(DisplayReadModel)?
        .with(TagsReadModel)?
        .with(AccountsReadModel)?
        .with(TransfersReadModel)?
        .with(CardsReadModel)?
        .with(PaymentsReadModel)?
        .with(BanksReadModel)?
        .with(PlacesReadModel)?
        .with(SourcesReadModel)?
        .with(ExpensesReadModel::default())?
        .with(IncomesReadModel::default())?
        .with(RefundsReadModel)?
        .with(RecurrencesReadModel)?
        .with(MonthsReadModel)
}
