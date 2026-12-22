//! The commands the operator runs on the server's host, with or without the server running.

use muninn_identity::application::{IdentityError, PortError};
use muninn_identity::domain::{Email, InvalidEmail, Password, Registered};
use muninn_shared::config::{Config, Registration};

use crate::app::{AppState, state};
use crate::cli::UserCommand;
use crate::read_models::registry;
use crate::startup::{StartupError, store_of_existing};

/// Why an operator command failed.
#[derive(Debug, thiserror::Error)]
pub enum OperatorError {
    /// The store.
    #[error(transparent)]
    Startup(#[from] StartupError),
    /// The slice could not be wired.
    #[error("cannot set up identity")]
    Wiring(#[from] PortError),
    /// Not an address.
    #[error(transparent)]
    Email(#[from] InvalidEmail),
    /// The command was refused.
    #[error(transparent)]
    Identity(#[from] IdentityError),
}

async fn apply(app: &AppState, command: &UserCommand) -> Result<Password, OperatorError> {
    let identity = app.identity();
    let password = match command {
        UserCommand::Create { email, locale } => {
            let registered = Registered::new(Email::parse(email)?, *locale);
            identity.create_user(registered).await?
        }
        UserCommand::ResetPassword { email } => {
            identity.reset_password(&Email::parse(email)?).await?
        }
    };
    Ok(password)
}

/// Runs `command` and returns the generated password, to be shown once. It never creates a
/// database: a wrong path would add the user to an empty one.
///
/// # Errors
///
/// When there is no database, or the command is refused.
pub async fn run_user_command(
    config: &Config,
    command: &UserCommand,
) -> Result<Password, OperatorError> {
    let read_models = registry().map_err(StartupError::from)?;
    let store = store_of_existing(config.server(), read_models).await?;
    let app = state(store, Registration::Closed).await?;
    apply(&app, command).await
}
