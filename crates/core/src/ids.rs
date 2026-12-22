//! Typed ids and the port that creates new ones.

use crate::Uuid;

/// Declares typed ids: each wraps a [`Uuid`] and is not interchangeable with the others.
///
/// ```
/// muninn_core::typed_id! {
///     /// The id of a bank account.
///     BankAccountId
/// }
/// ```
#[macro_export]
macro_rules! typed_id {
    ($($(#[$meta:meta])+ $name:ident)+) => {$(
        $(#[$meta])+
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name($crate::Uuid);

        impl ::core::convert::From<$crate::Uuid> for $name {
            fn from(uuid: $crate::Uuid) -> Self {
                Self(uuid)
            }
        }

        impl ::core::convert::From<$name> for $crate::Uuid {
            fn from(typed: $name) -> Self {
                typed.0
            }
        }

        impl ::core::fmt::Display for $name {
            fn fmt(&self, formatter: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                ::core::fmt::Display::fmt(&self.0, formatter)
            }
        }
    )+};
}

typed_id! {
    /// The id of a user: the owner of streams and the actor of commands.
    UserId
    /// The id of one stored event.
    EventId
    /// The id of the request or job that led to events.
    CorrelationId
}

/// Creates new ids. The implementation reads the clock and a random source, so it lives outside
/// this crate.
pub trait IdGenerator: Send + Sync {
    /// A new UUID v7.
    fn next_uuid(&self) -> Uuid;

    /// A new typed id.
    fn generate<T: From<Uuid>>(&self) -> T
    where
        Self: Sized,
    {
        T::from(self.next_uuid())
    }
}
