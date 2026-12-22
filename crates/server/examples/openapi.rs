//! Writes the `OpenAPI` document to standard output. Run it through `just openapi`.

use std::error::Error;
use std::io::{self, Write as _};

fn main() -> Result<(), Box<dyn Error>> {
    let document = muninn::openapi::document()?;
    writeln!(io::stdout(), "{document}")?;
    Ok(())
}
