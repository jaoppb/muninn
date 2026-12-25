//! Where the API lives (ADR 0017). Each literal is written here and nowhere else.

macro_rules! root {
    () => {
        "/api"
    };
}

macro_rules! version {
    () => {
        "v1"
    };
}

/// Everything at or below this path is the API.
pub const API_ROOT: &str = root!();

/// The version of the API's contract.
pub const API_VERSION: &str = version!();

/// The path every route of the API is under.
pub const API_BASE: &str = concat!(root!(), "/", version!());
