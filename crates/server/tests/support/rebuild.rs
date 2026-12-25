//! The rebuild command, run on a test database.

use std::error::Error;
use std::path::Path;
use std::process::Command;

/// Runs `muninn read-models rebuild --all` on the database in `directory`.
///
/// # Errors
///
/// When the command cannot run or refuses.
pub fn rebuild(directory: &Path) -> Result<(), Box<dyn Error>> {
    let done = Command::new(env!("CARGO_BIN_EXE_muninn"))
        .args(["read-models", "rebuild", "--all"])
        .env_clear()
        .env("MUNINN_DATABASE_PATH", directory.join("muninn.db"))
        .env("MUNINN_MASTER_KEY_FILE", directory.join("master.key"))
        .env("MUNINN_PUBLIC_URL", "http://localhost")
        .output()?;
    let success = done.status.success();
    Ok(success.then_some(()).ok_or_else(|| format!("{done:?}"))?)
}
