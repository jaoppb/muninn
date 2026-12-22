//! argon2id with the parameters of the threat model, peppered, off the async threads.

use std::fmt;
use std::sync::Arc;

use argon2::password_hash::phc::PasswordHash as Phc;
use argon2::{Algorithm, Argon2, Params, PasswordHasher as _, PasswordVerifier as _, Version};
use muninn_core::event_store::Cause;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use crate::application::{Hasher, Pepper, PortError, Verdict};
use crate::domain::{Password, PasswordHash};

/// Memory in KiB (64 MiB), iterations and lanes. Constants, so no operator can weaken them.
const MEMORY: u32 = 64 * 1024;
const ITERATIONS: u32 = 3;
const LANES: u32 = 1;

/// How many hashes run at once: each holds 64 MiB. Further ones wait.
const CONCURRENT: usize = 2;

const SALT_BYTES: usize = 16;

fn failed(error: impl fmt::Display) -> PortError {
    PortError::Failed(Cause::from(error.to_string()))
}

/// The argon2id adapter of [`Hasher`]. Clones share the pepper and the cap.
#[derive(Clone)]
pub struct Argon2Hasher {
    pepper: Arc<dyn Pepper>,
    slots: Arc<Semaphore>,
}

impl fmt::Debug for Argon2Hasher {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Argon2Hasher")
    }
}

fn argon2(pepper: &[u8]) -> Result<Argon2<'_>, PortError> {
    let params = Params::new(MEMORY, ITERATIONS, LANES, None).map_err(failed)?;
    Argon2::new_with_secret(pepper, Algorithm::Argon2id, Version::V0x13, params).map_err(failed)
}

fn hashed(pepper: &[u8], password: &Password) -> Result<PasswordHash, PortError> {
    let mut salt = [0; SALT_BYTES];
    getrandom::fill(&mut salt).map_err(failed)?;
    let hash = argon2(pepper)?.hash_password_with_salt(password.expose().as_bytes(), &salt);
    Ok(PasswordHash::new(hash.map_err(failed)?.to_string()))
}

/// Whether the parameters recorded in `hash` are below the current ones.
fn is_weaker(hash: &Phc) -> bool {
    let Ok(params) = Params::try_from(hash) else {
        return true;
    };
    let argon2id = hash.algorithm.as_str() == Algorithm::Argon2id.as_str();
    !argon2id || params.m_cost() < MEMORY || params.t_cost() < ITERATIONS
}

fn verified(pepper: &[u8], password: &Password, hash: &PasswordHash) -> Result<Verdict, PortError> {
    let parsed = Phc::new(hash.phc()).map_err(failed)?;
    let outcome = argon2(pepper)?.verify_password(password.expose().as_bytes(), &parsed);
    Ok(match outcome {
        Ok(()) if is_weaker(&parsed) => Verdict::Outdated,
        Ok(()) => Verdict::Match,
        Err(argon2::password_hash::Error::PasswordInvalid) => Verdict::Mismatch,
        Err(error) => return Err(failed(error)),
    })
}

/// Runs `job`, keeping the slot until it ends.
fn holding<T>(slot: OwnedSemaphorePermit, job: impl FnOnce() -> T) -> T {
    let outcome = job();
    drop(slot);
    outcome
}

impl Argon2Hasher {
    /// A hasher that mixes `pepper` into every hash.
    #[must_use]
    pub fn new(pepper: impl Pepper) -> Self {
        Self {
            pepper: Arc::new(pepper),
            slots: Arc::new(Semaphore::new(CONCURRENT)),
        }
    }

    /// Runs `job` on a blocking thread once a slot is free. The slot travels with the job, so an
    /// abandoned request still counts until its hash ends.
    async fn run<T: Send + 'static>(
        &self,
        job: impl FnOnce(&[u8]) -> Result<T, PortError> + Send + 'static,
    ) -> Result<T, PortError> {
        let slot = Arc::clone(&self.slots).acquire_owned().await;
        let slot = slot.map_err(failed)?;
        let pepper = Arc::clone(&self.pepper);
        let done = tokio::task::spawn_blocking(move || holding(slot, || job(pepper.bytes())));
        done.await.map_err(failed)?
    }
}

impl Hasher for Argon2Hasher {
    async fn hash(&self, password: Password) -> Result<PasswordHash, PortError> {
        self.run(move |pepper| hashed(pepper, &password)).await
    }

    async fn verify(&self, password: Password, hash: PasswordHash) -> Result<Verdict, PortError> {
        self.run(move |pepper| verified(pepper, &password, &hash))
            .await
    }
}
