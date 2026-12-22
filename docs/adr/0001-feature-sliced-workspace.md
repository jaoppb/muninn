# 0001. Feature-sliced workspace with domain-driven layers

- Status: Accepted
- Date: 2026-12-22

## Context

Muninn has several areas (identity, accounts, cards, entries, recurrences, reports) that change for different reasons. The other Rust projects of this author use either one crate per layer or one crate per feature; the second kept changes local as the domain grew.

## Decision

The workspace has one crate per feature slice under `crates/features/`, with the layers `domain`, `application` and `adapters` as modules inside it. `muninn-core` holds the pure shared kernel, `muninn-shared` the infrastructure every slice uses, and `crates/server` is the only composition root.

A write-side slice never depends on another slice. A cross-slice need is a port declared by the consumer and implemented in `crates/server`. The read-side slice `reports` may read other slices' events through their public `events` module only.

`arch-lint.toml` enforces the layering and `[architecture]` in `tools.toml` the structural rules.

## Consequences

- A feature is one directory: its rules, use cases, storage and HTTP surface move together.
- Cross-slice behaviour needs a port and wiring, which is more ceremony than a direct call.
- Each new slice adds an isolation rule to `arch-lint.toml`.
