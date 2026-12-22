//! One module per use case, and the ports they need. No IO.

mod current;
mod error;
mod operator;
mod ports;
mod register;
mod requests;
mod service;
mod sign_in;
mod status;
mod throttle;

pub use current::Live;
pub use error::{Busy, IdentityError, PortError, RegisterError};
pub use ports::{Hasher, Pepper, Secrets, Sessions, Users, Verdict};
pub use register::{Credentials, Origin, Registration, RegistrationMode};
pub use requests::{NewUser, PasswordChange, Rehash, Verified};
pub use service::{Identity, Settings, Tools};
pub use sign_in::{Attempt, SignedIn};
pub use status::RegistrationStatus;
pub use throttle::{Keys, Throttle};
