# Architecture decision records

An ADR records a decision whose reversal would cross a boundary: a crate, the event schema, the HTTP API, the security model or the toolchain. ADRs are immutable once accepted; a new one supersedes an old one, whose status line is the only thing that changes.

Copy `TEMPLATE.md` to `NNNN-slug.md` with the next number.

| ADR | Decision |
|-----|----------|
| [0001](0001-feature-sliced-workspace.md) | Feature-sliced workspace with domain-driven layers |
| [0002](0002-event-sourcing.md) | Event sourcing as the source of truth |
| [0003](0003-money-as-integer-minor-units.md) | Money as integer minor units with a currency |
| [0004](0004-sqlite-through-rusqlite.md) | SQLite through rusqlite, behind ports |
| [0005](0005-built-in-authentication.md) | Built-in authentication with server-side sessions |
| [0006](0006-user-owned-streams.md) | Records belong to a user |
| [0007](0007-localization.md) | Localization in the web app, codes from the API |
| [0008](0008-figma-before-code.md) | Figma is the design source of truth, before impeccable and before code |
| [0009](0009-per-user-payload-encryption.md) | Event payloads encrypted per user, so deleting an account destroys a key |
| [0010](0010-authentication-refined-by-the-threat-model.md) | Built-in authentication, refined by the threat model |
| [0011](0011-http-api-conventions.md) | HTTP API conventions |
| [0012](0012-authentication-status-codes.md) | Authentication status codes |
| [0013](0013-request-protection.md) | Request protection |
| [0014](0014-client-rendered-app-served-by-the-server.md) | A client-rendered web app, embedded in the server |
| [0015](0015-public-registration-status.md) | A public registration status |
| [0016](0016-preset-icons-picked-not-typed.md) | Preset icons from a closed catalogue, picked instead of typed |
| [0017](0017-every-change-has-its-own-address.md) | HTTP API conventions: every change has its own address |
| [0018](0018-shapes-of-the-api-payloads.md) | Shapes of the HTTP API payloads |
| [0019](0019-server-rendered-pages.md) | Pages rendered on the server by a Node child of Muninn |
| [0020](0020-a-day-for-each-person.md) | A day for each person, derived from their time zones |
| [0021](0021-recurrences-give-dates-from-versioned-rules.md) | Recurrences give dates from versioned rules, and an occurrence is a week or a month |
| [0022](0022-one-append-over-several-streams.md) | One append over several streams, and occurrences settled in their recurrence's stream |
