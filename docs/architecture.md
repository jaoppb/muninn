# Architecture

Muninn is one Rust workspace (the API) and one web app. The decisions summarised here are recorded in [`docs/adr/`](adr/README.md); when they disagree, the ADR wins and this file is corrected.

## Workspace layout

```text
crates/
  core/                  muninn-core: pure value objects (Money, ids, time) and the event-sourcing contracts
  shared/                muninn-shared: SQLite connection, event store, migration runner, config, tracing
  features/<slice>/      one crate per feature slice
  server/                muninn: the composition root (HTTP router, OpenAPI document, wiring)
tests/architecture/      the arch-lint test
web/                     the Preact app
docs/                    architecture, ADRs, glossary, the OpenAPI document
```

A crate is created by the first issue that needs it. Only `crates/core` exists at bootstrap.

The server reads its configuration from the environment and refuses to start when any variable is invalid; `README.md` lists them.

Dependencies point one way: `core <- shared <- features/* <- server`.

### Feature slices

| Slice | Owns |
|-------|------|
| `identity` | Users, credentials, sessions |
| `preferences` | The language, theme and time zone each person chose, and the server's default time zone |
| `accounts` | Bank accounts, opening balances, transfers |
| `banks` | Banks and the catalogue of the known ones, with their card products |
| `cards` | Credit cards, statements, installments |
| `entries` | Expenses, incomes, tags, places and sources |
| `recurrences` | Recurrence rules and their occurrences |
| `reports` | Month views, reports, projections and exports (read side only) |

Each slice has the same three modules:

```text
crates/features/<slice>/src/
  domain/         aggregates, value objects, events, errors. Pure.
  application/    one module per use case (command or query), plus the ports it needs
  adapters/
    sqlite/       event codec, read models, the slice's own migrations
    memory/       in-memory fake of the same ports
    http/         axum handlers and the wire types (serde, utoipa)
tests/
  contract/       one suite per port, run against both the memory and the sqlite adapter
```

Rules, enforced by `arch-lint.toml` (`just arch-check`):

- `domain` imports only `muninn-core` and `std`. No IO, runtime, HTTP, SQL, serialization or logging.
- `application` depends on `domain` and declares ports as traits. It does no IO.
- `adapters` implement the ports.
- A write-side slice never depends on another slice. When it needs a fact owned by another slice (does this account exist and belong to this user?), it declares a port and `crates/server` implements it over the other slice's read model.
- `reports` is the only slice that reads other slices' events, and only through each slice's public `events` module.

`reports` keeps its own read model, `reports.months`: the accounts and tags, the banks, the cards with their days and statement payments, one row per entry and monthly totals of the entries by account and by tag, so that an amendment or a void corrects past months. Balances follow the rule of `accounts`: the opening balance plus the entries, transfers and statement payments dated on or after the opening date. Transfers and statement payments enter no total. A purchase on a card has no account: it counts in the month's expenses of its currency and in its tags, and in no balance. Its refunds come off the month of the purchase, its tags and its card; on the statements, and in the charges due, they follow the refund's rule, a credit counting below zero. The interest a partial payment carried counts as an expense on the payment's day, on its card and in the person's interest tag. The month view also gives, computed on each read, the totals by card and by method, what left the accounts (account expenses and statement payments, a payment divided over the tags of what it paid), the statements due in the month, by the rules of the `cards` slice (through its `events` module), and the transfers.

The interest tag is a tag of the person's, made or adopted once: `entries` records which one (`entries.InterestTagChosen`), and `crates/server` asks it to before a person's tags or months are read, so that a read can write, as with the known banks. Its name follows the language of their user.

A bank account's balance is never stored. `accounts` keeps the opening balance and its date, and asks its `Movements` port, on each read, for what entered and left the account from that date on. `crates/server` answers it with the sum of the incomes on the account minus the expenses, leaving voided ones out. What statement payments took from the account is subtracted too, which `crates/server` answers from `cards`. Transfers belong to `accounts` itself: each one that is not voided, dated on or after an account's opening date, leaves the source and enters the destination. A tag on a transfer is checked through the `TagStandings` port, which `crates/server` answers from `entries`. Transfers are never income or expense.

`banks` keeps the read model `banks.banks`, one row per bank. Each known bank is a bank of the person's own, with its own `banks.BankCreated`: before a person's banks are used, the use case appends the known ones they are missing, so a read can write. The id of such a bank is derived from the person and the known key (a UUID v5), which makes doing it twice harmless, and one that was renamed or archived is not made again. A known bank whose name the person already uses is skipped. The card products are part of the catalogue, not of the events.

A bank account is held at one of the person's banks. `accounts` asks its `BankDirectory` port, which `crates/server` answers from `banks`: whether the bank is the person's and active, and its name and icon on every read. An opening from before banks holds the typed institution instead, and stays as stored: the first read adopts it as a bank, so here too a read can write. The institution is the known bank of that name or brand alias, else the person's bank of that name, else a new one, cut to 50 characters, whose id is derived from the person and the name, so that renaming it keeps the accounts on it.

`cards` keeps the read model `cards.credit_cards`, one row per card from the card's own events, and every closing day each card had. A card is of one of the person's banks, with an optional card product of that bank and the last 4 digits of its number, never the number. `cards` asks its `CardBanks` port, which `crates/server` answers from `banks`: whether the bank is the person's, takes new cards and offers the product, and its name and icon on every read. A card keeps a bank that was archived after it was chosen. A card's available limit is never stored: `cards` asks its `Spending` port what was charged and which purchases it is made of, which `crates/server` answers from `entries`.

A purchase on a card can be refunded. The refunds of one purchase are one stream of `entries`, `entries.refund`, so that together they never come to more than was bought, and a refunded purchase keeps its card, its date at or before its refunds and an amount at least what was refunded. A refund is posted on the day of its date, or on the day it was recorded when that is later, and goes on the statement of that day: a closed statement takes none, and a refund on a closed statement takes no change. Its rule says what it does to the installments of that statement and after: `credit` leaves them and credits the whole refund, `cancel_last`, `cancel_next` and `spread` take it off them, and what exceeds them is a credit. A card holds the rule a refund takes unless it says one. A statement that closes below zero, or with more paid on it than it adds up to, passes the difference to the next one, computed on each read and never stored. `cards` gets the refunds with the purchases through its `Spending` port. Answers of a card purchase hold what was refunded of it and what is left, summed on each read from the refunds read model, in one query for a page of entries.

What was paid on a card's statements is one stream per card, `cards.statements`: payments, their voids and due dates set by hand. One stream means that two payments cannot both pay the same rest. A statement is computed from it on each read, with the purchases and the card's history, and nothing of it is stored but `cards.statement_payments`, what each payment took from an account. A closed statement and the one open today take payments. A payment dated before the closing date is dated from the statement's first day up to the day it is recorded, and carries nothing. A later one may carry the rest, with its interest, as a line on the next statement. It is no expense: the purchases already were, and `cards` asks its `PayingAccounts` port, which `crates/server` answers from `accounts`, whether the account can pay. A statement is due on the first due day after it closes, moved past weekends and national banking holidays.

An expense says what paid it, an account or a card. `entries` asks its `CardStandings` port, which `crates/server` answers from `cards`, whether the card takes it and which statement it is on. A statement is named by its closing date and covers the closing date before it up to the day before; it is closed from that day on, by the [day of the person](#days-and-time-zones) whose card it is, and then nothing that moves money changes on it. The statement is derived from the card's history, not stored on the expense: a new closing day applies to the closing dates after the day it was set, which the change stores (a change stored before it did counts the UTC day of its instant).

A recurrence is one stream of `recurrences`, `recurrences.recurrence`, and holds what was declared, never its dates: they are derived from its versions, pauses and end on each read, each identified by its month or ISO week (ADR [0021](adr/0021-recurrences-give-dates-from-versioned-rules.md)). The records it names are checked through a port `crates/server` answers. Its read model, `recurrences.index`, lists each person's recurrences.

An occurrence is settled in the stream of its recurrence: confirmed, adjusted, skipped, or pending again after its entry was voided. Its rules are in `muninn_core::occurrence`, shared with what else comes due. Confirming stages the entry through a port `crates/server` answers with `entries`, and appends it with `OccurrenceConfirmed` in one atomic append; voiding the entry asks, through a port of `entries`, for the recurrence's part. Overdue is not stored: an occurrence is overdue when it is pending and its date, the adjusted one when there is one, is before the [day of the person](#days-and-time-zones). No read model holds occurrences.

## Event sourcing

Events are the source of truth for every aggregate (ADR 0002). [`event-store.md`](event-store.md) is the store's full contract.

- **Event store.** One append-only table in SQLite: a global sequence, the stream (aggregate type and id), the version within the stream, the event type and schema version, the JSON payload encrypted with a key of the stream's owner (ADR 0009), and metadata (the acting user, when it happened, when it was recorded, the request that caused it). `UNIQUE(stream, version)` gives optimistic concurrency. Triggers reject `UPDATE` and `DELETE`.
- **Port.** Use cases load and append streams through `EventStream`, which lives in `muninn-core` because a slice's `application` may not import `muninn-shared`. The adapters are in `muninn-shared`.
- **Several streams.** A change that spans streams, also of different slices, is one atomic append: every stream is written or none, and the streams it only relies on are guarded at the version it saw (ADR [0022](adr/0022-one-append-over-several-streams.md)). The slice that writes gets the other slice's part or guard through a port `crates/server` answers.
- **Aggregates.** A command loads a stream, folds its events into the aggregate, decides, and appends new events at the expected version. Aggregates are small: a bank account, a credit card, one entry, one recurrence, one user.
- **Corrections.** Nothing is edited. Amending or voiding an entry appends `ExpenseAmended` or `ExpenseVoided`; the history view reads the stream.
- **Read models.** Tables derived from events, updated in the same SQLite transaction as the append, so a read after a write is always consistent. Each read model records the last sequence it applied and can be dropped and rebuilt by replaying the store.
- **Event schema.** Domain events are plain Rust types. The slice's SQLite adapter encodes each one to a versioned JSON record; an older version is upcast on read. A stored event is never rewritten.
- **Ownership.** Every stream belongs to exactly one user. Commands and queries carry the acting user and the application layer refuses a stream owned by someone else (ADR 0006).
- **What is not an event.** Password hashes, session tokens and other secrets stay in ordinary tables, so they can be rotated and deleted (ADR 0010).

## Money and time

- Money is an integer number of minor units (centavos) with an ISO 4217 currency. No floating point anywhere: the workspace lints forbid float arithmetic.
- An entry has a calendar date (the day it counts for) separate from the instant it was recorded. Dates are stored without a time zone; instants are UTC.

### Days and time zones

ADR [0020](adr/0020-a-day-for-each-person.md) records why.

- Time is `jiff`, with the IANA database built into the binary.
- `preferences` keeps the zone each person chose (`preferences.TimeZoneChosen` and `preferences.TimeZoneCleared`) and every default the server has had, read from `MUNINN_TIME_ZONE` at start.
- A person's **today** is the latest day they have reached under any zone that has applied to them, so it never goes back. After a move west it stands still until the new zone catches up; after a move east it advances at once.
- `cards`, `entries`, `recurrences` and `reports` each declare their own port for it, which `crates/server` answers from `preferences`.
- Whether a statement is closed is derived from the history on each read. There is no scheduler and no closing event. Changing a zone changes no stored date.

## HTTP API

ADR [0017](adr/0017-every-change-has-its-own-address.md) is the full set of conventions every slice follows.

- `axum`, with handlers in each slice's `adapters/http`. `crates/server` mounts them under `/api/v1`.
- Reads and creation are REST resources at flat URLs; every change has its own address, such as `PUT /tags/{id}/name` or `PUT /expenses/{id}/voided`. A creation sends its own UUID v7 `id`.
- A change names the `version` it saw in `If-Match`. Lists answer `{items, next}` and page by cursor.
- JSON is camelCase. Money is `{minorUnits, currency}`, dates are `YYYY-MM-DD`, instants RFC 3339 UTC.
- Errors are a stable machine-readable `code` plus parameters, never translated text. The client translates.
- 401 means no live session or wrong credentials, 403 a request the server's policy refuses (ADR [0012](adr/0012-authentication-status-codes.md)).
- The OpenAPI document is generated from the routes (`utoipa`, registered with `utoipa-axum`'s `routes!`), committed as [`openapi/v1.json`](openapi/v1.json), and checked for staleness and for breaking changes in CI. Its paths are relative to its one `servers` entry, `/api/v1`.

## Security

[`threat-model.md`](threat-model.md) lists the threats and their mitigations; ADR 0010 records the authentication decisions.

- Passwords are hashed with argon2id, with a pepper derived from the master key. Sessions are server-side, carried by an `HttpOnly`, `Secure`, `SameSite=Lax` cookie.
- A route is closed unless listed as public: a middleware of `crates/server` authenticates and handlers take the `Actor` extractor (ADR [0013](adr/0013-request-protection.md)).
- State-changing requests need a CSRF token and pass an `Origin` check. Sign-in and registration have no session yet, so they rely on the `Origin` check alone. No CORS headers are sent.
- Ownership goes through `muninn_core::ownership`, and each slice runs `muninn_core::testing::isolation` (the `testing` feature) against its adapters.
- Sign-in is throttled and never reveals whether an email exists.
- Data isolation is tested per slice: a contract test proves that one user cannot read or change another user's streams.

## Web app

- Preact, Vite, Tailwind CSS, TypeScript, Biome and Vitest, managed with pnpm, in `web/`.
- The app renders in the browser and is embedded in the server, which serves it beside the API on one origin, with a strict content security policy (ADR [0014](adr/0014-client-rendered-app-served-by-the-server.md)).
- API types are generated from the OpenAPI document into `web/src/api/v1.d.ts`; the app never hand-writes a wire type. The generator is `openapi-typescript`, in its own pnpm project (`web/tools/api-types`), and it types the error codes as a union. The same run writes the API base of the `servers` entry to `web/src/api/server.ts`. The client (`web/src/api/client.ts`) wraps `openapi-fetch` and returns every failure as a value.
- Figma is the design source of truth (ADR 0008). The Figma variables and text styles are exported to `web/design/figma-tokens.json`, which generates the Tailwind theme; a check fails when the export, the generated CSS and `DESIGN.md` disagree. CI cannot read Figma, so the export is refreshed by hand (`web/README.md`).
- The components of the Figma component page live in `web/src/components/`, one folder per Atomic Design layer. They take data, links and callbacks as props and call no API; screens compose them. Behaviour is the platform's where it exists (`<dialog>`, form controls), with no component library.
- The theme follows the system until the person chooses one; a choice in the user menu sets `data-theme` on `<html>`, which overrides it. Routing is `preact-iso`, inside an error boundary. Inter is served by the app, not by a third party.

## Localization

English (`en`) and Brazilian Portuguese (`pt-BR`) are both complete at every release (ADR 0007).

- Messages live in typed catalogs in the web app (`web/src/i18n/catalogs/`). `just web-i18n-check` fails when a key is missing in one language or a documented API error code has no message.
- Numbers, currency and dates are formatted with the browser's `Intl` API from the person's locale. The choice kept on the device wins (signed in, it is the account's), then the browser's.
- The language and theme belong to the account (`preferences.LocaleChosen` and `preferences.ThemeChosen`) and are kept on the device too, which is what a signed-out screen uses. Signing in, the account's choice wins. A choice made on the device fills only one the account never made, and never one copied from another account.
- The sign-in and current-session answers carry the preferences, as `GET /preferences` does. A switch applies at once and is saved with `If-Match`. Every other answer to a signed-in person names the state of their preferences in a `preferences-version` header, and the web app reads them again only when it changes.
- Typed money is parsed strictly per locale into exact minor units (ISO 4217 digits); ambiguous text is refused.
- The terms listed in `docs/glossary.md` are never translated, and the same check fails when a message alters one.
- The API returns codes, not prose, so it has nothing to translate.

## Persistence

SQLite through `rusqlite` (bundled), in WAL mode, behind the event-store and read-model ports (ADR 0004). Each slice owns its migrations; they are append-only and recorded with a checksum, and an edited migration is refused. A spike will evaluate Turso against the same contract suites.
