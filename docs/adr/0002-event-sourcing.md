# 0002. Event sourcing as the source of truth

- Status: Accepted
- Date: 2026-12-22

## Context

The product promises that history is never rewritten: every change to an account, card, entry or recurrence must stay explainable. Three models were considered: mutable tables with an audit log, a double-entry ledger, and event sourcing. The audit log cannot prove a balance, and double-entry forces tags, places and sources to become accounts, which fits a personal tracker badly.

## Decision

Events are the source of truth for every aggregate. All other tables are read models derived from them.

- One append-only event store in SQLite, with optimistic concurrency on `(stream, version)` and triggers that reject updates and deletes.
- Read models are updated in the same transaction as the append, and each can be rebuilt by replay.
- Domain events are pure types; the slice's adapter encodes them as versioned JSON and upcasts old versions on read.
- A correction is a new event (`Amended`, `Voided`), never an edit.

## Consequences

- The full history of every record is available without extra work, and reports can be added later by replaying.
- Every feature pays for an aggregate, events, a codec and at least one read model.
- Events are forever: a schema mistake is lived with through upcasters. Event names and payloads are reviewed as carefully as a public API.
- Personal data inside events cannot simply be deleted. Account deletion (v0.5.0) must be designed for an append-only store, for example by encrypting each user's payloads with a key that is destroyed.
- Synchronous read models rely on SQLite's single writer. Moving to a store with concurrent writers means revisiting this.
