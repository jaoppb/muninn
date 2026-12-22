# 0004. SQLite through rusqlite, behind ports

- Status: Accepted
- Date: 2026-12-22

## Context

Muninn is self-hosted for a handful of users. SQLite needs no server and its single writer suits synchronous read models (ADR 0002). Turso is a candidate for later, for its pure-Rust engine and replication.

## Decision

Persistence is SQLite through `rusqlite` with the bundled library, in WAL mode with foreign keys on. Every use of it sits behind a port with a contract suite that also runs against an in-memory fake. Each slice owns append-only migrations, recorded with a checksum; an edited or unknown migration stops the server.

A time-boxed spike evaluates Turso by running the same contract suites against it.

## Consequences

- One file to back up, no database to operate.
- `rusqlite` is blocking, so adapters run it off the async runtime's worker threads.
- The contract suites make an engine change a matter of a new adapter.
