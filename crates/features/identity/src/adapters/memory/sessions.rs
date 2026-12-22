//! [`Sessions`] in a map.

use std::future::{Future, ready};

use muninn_core::calendar::Instant;

use super::MemoryIdentity;
use crate::application::{PortError, Sessions, Verified};
use crate::domain::{Session, TokenDigest};

impl Sessions for MemoryIdentity {
    fn open(&self, verified: Verified) -> impl Future<Output = Result<bool, PortError>> + Send {
        ready(Ok(self.tables().open(&verified)))
    }

    fn find(
        &self,
        digest: TokenDigest,
    ) -> impl Future<Output = Result<Option<Session>, PortError>> + Send {
        ready(Ok(self.tables().sessions.get(&digest).copied()))
    }

    fn touch(
        &self,
        digest: TokenDigest,
        seen: Instant,
    ) -> impl Future<Output = Result<(), PortError>> + Send {
        self.tables().touch(digest, seen);
        ready(Ok(()))
    }

    fn end(&self, digest: TokenDigest) -> impl Future<Output = Result<(), PortError>> + Send {
        self.tables().sessions.remove(&digest);
        ready(Ok(()))
    }
}
