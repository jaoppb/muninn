# 0009. Event payloads encrypted per user, so deleting an account destroys a key

- Status: Accepted
- Date: 2026-12-22

## Context

Events are the source of truth and are never updated or deleted (ADR 0002), yet a person must be able to delete their account and have their data become unreadable (v0.5.0). Every field of a finance tracker is personal: amounts, places, sources, names, an email. Whatever makes deletion possible must exist from the first stored event, because adding it later means rewriting history.

Three ways were considered. Deleting the user's rows through a sanctioned bypass of the triggers breaks the one rule the store is built on and gets hard once a stream holds several people's events. Keeping personal fields in a mutable side table leaves amounts and dates behind and stops the history view from reading a stream alone. Encrypting each user's payloads keeps the store append-only.

## Decision

Every event payload is encrypted from the first event with a key that belongs to the stream's owner. Deleting an account destroys that key; no event row changes.

- One random 256-bit key per user, created with the first event of a stream they own. Payloads use XChaCha20-Poly1305 with a random nonce, and the associated data binds each ciphertext to its event id, stream, version, event type, schema version and owner.
- The envelope stays in the clear: sequence, ids, stream and event types, versions, instants. No personal data may be put in any of those.
- User keys live in an ordinary table of the same database, each wrapped by a server master key read from the file named by `MUNINN_MASTER_KEY_FILE`. The server creates that file only for an empty database, and a stored check value makes it refuse to start with a missing or wrong key.
- Destroying a key leaves a tombstone. Loading or appending to that user's streams fails, and a replay skips their events on purpose; a missing key without a tombstone is an error.
- A `payload_scheme` column on each event and a `wrapping` column on each key name the scheme used, so a cipher can be replaced for new rows without touching old ones.

`docs/event-store.md` holds the schema and the exact formats.

## Consequences

- Account deletion is a key destruction plus the deletion of the user's read-model rows. History stays append-only and the triggers stay absolute.
- This buys deletion, not secrecy at rest. Read models hold the same data in the clear in the same file; protecting the file is the threat model's subject.
- Losing the master key file loses every event. It must be backed up, and apart from the database. A backup that holds a wrapped key and the master key can read a deleted user's data until it expires.
- Payloads are opaque to the `sqlite3` CLI and to SQL: debugging and reporting go through the codecs.
- The store depends on an AEAD crate and a random source, and every read pays for a decryption.
- What remains after a deletion is activity metadata without content: that some unknown user had an event of a given type at a given instant.
- Shared accounts will have to decide whose key protects a shared stream. Under this ADR it is the owner's.
