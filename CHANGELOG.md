# Changelog

All notable changes to this project are documented in this file. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project follows [Semantic Versioning](https://semver.org/).

Every pull request that changes behaviour, the HTTP API, the web app or the CI workflows adds an entry under `Unreleased` (one bullet, ending `(#issue, #PR)`), or carries the `skip-changelog` label. `just release-bump` moves `Unreleased` under the new version heading.

## [Unreleased]

### Added

- The web app loads each page and the entry dialog on first use, so the first load is smaller, with a loading state and a "Try again" when one fails. A new Settings screen chooses, for each device, when pages are fetched ahead, and repeats language and theme (#277, #291)
- Occurrences of a recurrence through the API: list them with `GET /api/v1/recurrences/{id}/occurrences` and what is left to settle, overdue ones first, with `GET /api/v1/occurrences?days=N`; confirm one as an entry with `PUT …/occurrences/{period}/confirmed` and the entry's id, adjust its value and date, skip it or undo the skip, and skip all the overdue ones of a recurrence. Voiding the entry returns its occurrence to pending. Declaring takes `occurrencesFrom` (`start` or `today`, the default). The entry and its occurrence are written in one transaction over both streams (ADR 0022), which now also guards the account, card, place and tags of an entry, the paying account of a statement payment and a refund against its statement: a record that changed meanwhile answers its own refusal or 409. **Breaking:** pausing or ending a recurrence that has overdue occurrences needs `{"overdue": "skip"}` or `"keep"`, else 422 `overdue_choice_required`. No read model rebuild is needed (#45, #293)
- A person's language and theme are kept on the server, through `GET /api/v1/preferences` and `PUT /api/v1/preferences/locale` and `/theme`, and follow them to every device. The sign-in and current-session answers carry them, and a `preferences-version` header on signed-in answers says when to read them again (#89, #288)
- Recurrences, through `/api/v1/recurrences`: declare, edit, pause, resume, end and list expenses and incomes that come back every N weeks on a weekday or every N months on a day, optionally until a date or a number of times, and list the dates one gives. Confirming them and screens come later. After the upgrade, run `muninn read-models rebuild --all`: the server refuses to start until the new read model is built (#44, #284)
- The server compresses pages, assets and API answers with brotli or gzip for a browser that accepts it, so a reverse proxy need not. **Breaking for API clients that change anything:** the CSRF token is now answered masked, 128 characters and different in every answer, and only that form is accepted; a tab left open across the upgrade has to reload once (#276, #283)
- A time zone for each person, through `GET`, `PUT` and `DELETE /api/v1/preferences/time-zone` and `GET /api/v1/time-zones`, and a server default, `MUNINN_TIME_ZONE` (`UTC` when unset; an unknown name stops the start). Card statements now close at midnight of the person's day, not of the UTC day, and a change of zone reopens no closed statement ([self-hosting](docs/self-hosting.md#time-zone)). The `time` crate is replaced by `jiff`. After the upgrade, run `muninn read-models rebuild --all`: the server refuses to start until the new read model is built (#257, #274)

### Changed

- In the web app, the number of installments is typed on a numeric keyboard or stepped with minus and plus buttons and the arrow keys, in place of a list, and a number outside 1 to 24 is explained and not saved (#226, #292)
- A card limit of 100,000 or more is shortened on the card face (`R$150K`, `R$ 150 mil`); the whole amount is read by screen readers, shown on hover or keyboard focus, and stays on the statement (#227, #292)
- One select everywhere in the web app, in place of the browser's own: a list of more than ten options is searched by name or code, ignoring case and accents, the filters for several choices too, and typing on a closed select opens it. A month, on the Month page and in the Entries filters, is also reached from a panel of years and months that its name opens (#225, #290)
- `jaoppb/tools` is `v0.8.2`, and CI audits the repository with its shared `audit-repo.yml` workflow: merge settings and rulesets are read only on pushes to `main`, with a GitHub App token from the `repo-audit` environment (#68, #272)

### Fixed

- The repository audit on pushes to `main` no longer fails with empty App secrets: `ci.yml` passes `AUDIT_APP_CLIENT_ID` and `AUDIT_APP_PRIVATE_KEY` by name to the shared workflow of `jaoppb/tools` `v0.8.2` (#281, #289)

## [0.2.0] - 2026-12-26

### Added

- More card products for the known banks: C6 Bank Black and Graphene, Santander Free, XP Legacy and One, BTG Pactual Ultrablue, Caixa Infinite and Ícone, Banco do Brasil Altus and Itaú Platinum. Caixa and BTG Pactual no longer offer the same list (#208, #209)
- In the web app, early payment (antecipação): pay the open statement in full or in part with "Pay early", see what was paid early, what is left or what went over, and be warned when voiding a payment takes back a credit already passed to the next statement (#187, #205)
- In the web app, card refunds (estorno): refund a card purchase wholly or in part from its statement, the Entries list or the amend dialog, amend and void the refund while its statement is open, see the refunds and a carried credit on the statement and what was refunded on each purchase, and set a card's default for refunds of installment purchases (#186, #204)
- A card purchase answers how much of it was refunded: `refunded` and `refundable` (`value` less `refunded`, zero once voided) on every answer of a card expense, the entries lists included, and on the purchase lines of a statement, always of the whole purchase. An expense paid from an account answers both as `null`. No read model rebuild is needed (#198, #201)
- In the web app, credit cards: a Cards section to add, edit and archive them; an expense on a card in 1 to 24 installments, amended and voided from its statement or the entries; statements viewed, paid in full or in part, with their due date changed and a payment voided; and a month view with the statements due, totals by card and by method, what was spent or left the accounts, and the transfers. In Portuguese, voiding now reads *anular* (#42, #194)
- Early payment (antecipação) through the API: `POST /api/v1/cards/{id}/statements/{closingDate}/pay` now also pays the statement open today, up to what is outstanding, dated from its first day to today. It frees the limit at once, lowers what is due and is not an expense; if a purchase is then voided, lowered or refunded, the statement closes below zero and the difference is a credit on the next one. A closed statement also takes a payment dated inside its own period. The error code `payment_before_closing` is replaced by `payment_date_outside_statement` and `carry_before_closing`. No read model rebuild is needed (#161, #193)
- Card refunds (estorno) through the API: register, amend, void and get them under `/api/v1/refunds`, wholly or in part of one card purchase. A refund goes on the open statement, frees the limit, corrects the month of the purchase, and follows an `installmentRefund` rule that a card holds (`POST /cards/{id}/change-installment-refund`) and a refund may override. A statement below zero passes its credit to the next. Statements answer `refunds` and `carriedCredit`, and new error codes are `unknown_expense`, `expense_voided`, `not_a_card_purchase`, `expense_refunded`, `refund_before_purchase`, `refund_exceeds_purchase` and `refund_voided`. Upgrading needs `muninn read-models rebuild --all` (#157, #191)
- Preset colours for tags, places, sources, bank accounts, credit cards and banks: an optional `color` of a closed palette of eight keys, picked in the icon picker, which tints non-brand icons and tag chips. The API takes and answers `color` wherever it has `icon`, adds `POST /{collection}/{id}/change-color` and the error code `unknown_color`. Upgrading needs `muninn read-models rebuild --all`. (#147, #184)
- Cards pick a saved bank. **Breaking:** `POST /cards` and `/cards/{id}/edit` take `bankId` in place of `issuer`, with an optional card `product` of that bank and `lastFour` digits, and every card answers `bank`, `product` and `lastFour`. A card name holding a card number is refused, new error codes are `unknown_card_product` and `invalid_last_four`, and the month view's card rows answer `bank`. Upgrading needs `muninn read-models rebuild --all`; a development database that already holds cards has to be deleted and created again (#156, #183)
- The month view reads two ways, spent and left the accounts, with totals by card and by payment method, the statements due, the transfers, and the interest carried on a statement under a `Juros` or `Interest` tag. Upgrading needs `muninn read-models rebuild --all`. (#40, #178)
- In the web app the open account dialog picks a saved bank, with its icon, and creates a new one with its name and icon. An account's icon is chosen when opening it and changed or cleared in the rename dialog, the brand of its bank is suggested, and an account without one shows its bank's icon wherever it is listed or chosen (#146, #176)
- Preset icons on credit cards in the API: an optional `icon` on registration and in every card answer, and `POST /cards/{id}/change-icon`. Every card row of the month view answers `id` (`cardId` on a statement due), `name`, `icon` and `archived`. Upgrading needs `muninn read-models rebuild --all` (#143, #180)
- Installments on card expenses through the API: `paidFrom.installments` splits a purchase over 1 to 24 consecutive statements, the first taking the remainder. The whole purchase uses the limit at once, each statement shows its installment as number and total, and the month view adds `cardDue`, the installments on statements due that month by card and tag, next to the unchanged totals. Voiding a purchase keeps the installments on closed statements (`cancelledAfter`) and removes the others. Upgrading needs `muninn read-models rebuild --all` (#38, #173)
- Card statements through the API: list and read them under `/api/v1/cards/{id}/statements` with their purchases, pay a closed one from a bank account in full or in part, optionally carrying the rest with its interest to the next statement, void a payment and change a statement's due date. A payment lowers the account's balance, also in the month view, frees the card's limit and is not an expense again. A due date falls on a Brazilian banking day. Upgrading needs `muninn read-models rebuild --all` (#39, #165)
- Logos for the other fifteen known banks: Caixa, Santander, C6 Bank, BTG Pactual, XP, Mercado Pago, PicPay, Neon, Sicoob, Sicredi, Banrisul, Safra, PagBank, Banco Pan and Wise. Fifteen `brand-*` icon keys join the API's catalogue, those banks are seeded with them, and the icon picker suggests them by name. A bank already seeded keeps no icon until you change it (#160, #169)
- Banks through the API: list, search, get, create, rename, change the icon, archive and unarchive them under `/api/v1/banks`, with the error codes `bank_already_archived` and `bank_not_archived`. Each person gets twenty known Brazilian banks on first use, with their card products; five have a logo. Upgrading needs `muninn read-models rebuild --all` (#154, #163)
- `GET /tags`, `/places` and `/sources` take `?search=`, matching part of the name and ignoring case, accents and extra spaces (#141, #164)
- Expenses on a credit card through the API. **Breaking:** an expense names what paid it in `paidFrom` (`account` with `accountId`, or `credit_card` with `cardId`) instead of `accountId`, and `method` is only for an account. A card expense moves no balance, counts in the month's expenses, lands on the statement closing after its date (`statementClosingDate`) and uses the card's `availableLimit`; a closed statement refuses changes to its amount, date or card (`statement_closed`). `/entries` filters by `cardId`. The web app shows card expenses and can void them. Upgrading needs `muninn read-models rebuild --all` (#37, #158)
- Preset icons on bank accounts in the API: an optional `icon` on opening and in every account answer, and `POST /accounts/{id}/change-icon`. Accounts from before get the logo of a known institution, else none. The month view answers `icon` on its account and tag rows. Upgrading needs `muninn read-models rebuild --all` (#142, #153)
- Eight item tint colours in the theme tokens, for the colour of accounts, cards, places, sources and tags; nothing shows them yet (#129, #152)
- Transfers between bank accounts: register, amend, void, get and list them under `/api/v1/transfers` and `/api/v1/accounts/{id}/transfers`, with a note and tags. Account and month balances follow them, and month income and expense totals do not count them. After upgrading a database that already has events, run `muninn read-models rebuild --all` (#34, #148)
- Credit cards through the API: register, edit, archive, read and list them under `/api/v1/cards`, each with a limit in its currency and nominal closing and due days, and the error codes `card_archived` and `invalid_day` (#36, #139)
- The approved visual identity in the web app: the gold palette, Familjen Grotesk for titles and money, the raven logo and favicon, the new sign up and sign in screens, brand logos or initials before accounts and entries, a primary Try again button and a branded server-unreachable screen, and short transitions that respect reduced motion (#127, #131)
- An animated loading screen in which the raven drops its coin and fetches it back, still under reduced motion (#132, #136)
- Payment methods on expenses and incomes: Pix, boleto (with an optional due date), debit (expenses only), cash and TED. **Breaking:** registering and amending an entry now require `method`, and the web app records new entries as Pix until it can ask. Entries can be filtered by method, `none` for those without one. Upgrading needs `muninn read-models rebuild --all` (#35, #137)
- Preset icons on tags, places and sources in the API: an optional `icon` from a closed catalogue on creation and in every answer, and `POST /{collection}/{id}/change-icon`. Items from before get the logo of a known brand name, else none. Upgrading needs `muninn read-models rebuild --all` (#140, #151)
- An Organize section in the web app (`/organize/tags`, from the sidebar, or the user menu on narrow screens) to create, rename, archive, unarchive and change the icon of tags (#71, #172)
- Places and Sources tabs in the Organize section (`/organize/places`, `/organize/sources`) to create, rename, archive, unarchive and change the icon of places and sources (#117, #177)
- The entry form pickers draw places, sources and tags with their icon and search all of them on the server, showing the 20 newest before anything is typed. The `Create "name"` row now opens a dialog with the name and icon instead of creating at once, and when an archived item holds the name, that dialog and Organize's "New tag" offer to restore it (#145, #179)
- Icons in the web app: entry rows, tag chips, account cards and the month's tags and accounts show the chosen icon, or the default of their kind, instead of a first letter. Lucide (ISC licence, served at `/licenses/lucide.txt`) draws them, and an icon picker and payment method icons are ready for the screens to come (#144, #162)
- Transfers and payment methods in the web app: Transfer in Add entry, a Transfers tab in Entries with amend and void, the payment method of an expense or income picked before the account (with an optional due date for a boleto), and a method filter. `/transfers` and `/accounts/{id}/transfers` take `state=all`. The app no longer records new entries as Pix on its own (#41, #166)

### Changed

- **Breaking:** the shape of the request and answer bodies says what they mean (ADR 0018). Every union is tagged `type` and declared with a `discriminator` (entry lists said `kind`), related fields are objects, a record shown inside another has one shape, and a field of another variant is refused with the new code `field_not_accepted`, whose `params.field` is its path. Other errors about a field that moved name its new path too, such as `paidFrom.cardId`, `issuer.bankId`, `cycle.dueDay` and `look.icon`. Stored events do not change. Upgrading needs `muninn read-models rebuild --all` (#199, #203)

  | Where | Before | After |
  |-------|--------|-------|
  | Named records | `icon`, `color` | `look: {icon, color}` |
  | Card, and card requests | `bank` (`bankId`), `product`, `lastFour` | `issuer: {bank (bankId), product, lastFour}` |
  | Card, and card requests | `closingDay`, `dueDay` | `cycle: {closingDay, dueDay}` |
  | Expense, account | `method` beside `paidFrom` | `paidFrom: {type: "account", accountId, method}` |
  | Expense, card | `statementClosingDate`, `statementMonth`, `refunded`, `refundable`, `paidFrom.installments`, `paidFrom.cancelledAfter` | `paidFrom: {type: "credit_card", cardId, installments: {count, cancelledAfter}, statement: {closingDate, month}, refunds: {refunded, refundable}}` |
  | Expense requests | `paidFrom.installments: 3` | `paidFrom.installments: {count: 3}` |
  | Expense, income, transfer, refund | `voided: true` | `voidedAt`: the instant, `null` while it counts |
  | Entry lists | `kind` | `type` |
  | Refund | `statementClosingDate`, `statementMonth` | `statement: {closingDate, month}` |
  | Statement | `closingDate` | `period: {firstDay, closingDate}`, `firstDay` being new |
  | Statement | `total`, `paid`, `outstanding` | `amounts: {total, paid, outstanding}` |
  | Statement | `carried`, `carriedCredit`, `previousMonth`, `nextMonth` | `carried: {line, credit}`, `neighbours: {previousMonth, nextMonth}` |
  | Statement purchase | `refunded`, `refundable` | `refunds: {refunded, refundable}` |
  | Month | `income`, `expenses`, `net`; `tags`, `untagged`, `tagsOverlap` | `totals: {income, expenses, net}`; `byTag: {tags, untagged, overlap}`, in `cardDue` and `leftAccounts` too |
  | Month rows | the account's, card's or tag's fields beside the amounts | `{account, totals, balances: {start, end}}`, `{card, amount}`, `{tag, totals}` or `{tag, amount}` |
  | Month statement due | `cardId`, `name`, `icon`, ... | `{card, period, dueDate, month, status, amounts}` |
  | Month transfer | `from`, `to`, `amount` | `source`, `destination`, `value` |

- **Breaking:** every change of the HTTP API has its own address instead of a verb path, and there are no aliases (ADR 0017). A change names the version it saw in `If-Match` only: the body field `version` is gone, a stale version answers 412 (was 409 `version_conflict`) and a missing one 428. No stored event changes and nothing has to be rebuilt. Paths below are under `/api/v1`; `…` is `/cards/{id}/statements/{closingDate}` (#150, #202)

  | Before | After |
  |--------|-------|
  | `POST /{accounts,banks,tags,places,sources}/{id}/rename` | `PUT /{accounts,banks,tags,places,sources}/{id}/name` |
  | `POST /{accounts,banks,cards,tags,places,sources}/{id}/change-icon` | `PUT /{…}/{id}/icon` |
  | `POST /{accounts,banks,cards,tags,places,sources}/{id}/change-color` | `PUT /{…}/{id}/color` |
  | `POST /cards/{id}/change-installment-refund` | `PUT /cards/{id}/installment-refund` |
  | `POST /cards/{id}/edit` | `PUT /cards/{id}/details` |
  | `POST /accounts/{id}/correct-opening` | `PUT /accounts/{id}/opening` |
  | `POST /{accounts,banks,cards,tags,places,sources}/{id}/archive` | `PUT /{…}/{id}/archived` |
  | `POST /{banks,tags,places,sources}/{id}/unarchive` | `DELETE /{…}/{id}/archived` |
  | `POST /{expenses,incomes,transfers,refunds}/{id}/amend` | `PUT /{…}/{id}` |
  | `POST /{expenses,incomes,transfers,refunds}/{id}/void` | `PUT /{…}/{id}/voided` |
  | `POST …/pay` (200) | `POST …/payments` (201, `Location` names the payment) |
  | `POST …/void-payment` with `paymentId` in the body | `PUT …/payments/{paymentId}/voided` |
  | `POST …/change-due-date` | `PUT …/due-date` |
  | `POST /sessions/current/sign-out` | `DELETE /sessions/current` |

  New: `GET …/payments/{paymentId}` answers one payment; an unknown or voided one is 404. The bullets below name the paths as they were when each change landed

- **Breaking:** bank accounts, banks, credit cards, places, sources and tags answer `archivedAt`, the time they were archived (RFC 3339 in UTC with milliseconds) or `null`, in place of the `archived` boolean, nested answers and the month view included. The `?archived=` filters are unchanged. Nubank cards may also be Croma, Inter cards Prime or Win, and Bradesco cards Prime or Black. Upgrading needs `muninn read-models rebuild --all`. (#185, #188)

- On narrow screens every dialog of the web app is a bottom sheet over the dimmed page, as tall as its content, with its actions across the bottom, and a notification over it shows at the top (#189, #190)

- **Breaking:** a bank account is held at a saved bank instead of a typed institution: `POST /accounts` takes `bankId` and every account answers `bank` (`id`, `name`, `icon`, `archived`) instead of `institution`, with the error codes `unknown_bank` and `archived_bank`. An account from before keeps its institution as a bank, made the first time it is read, and a name longer than 50 characters is cut. In the web app the typed institution picks the bank of that name, or creates it (#155, #167)

- The Entries filters fit on one line on a 1440 wide screen. The period shows the short month, and an unused account, tag or method filter reads "All" (#168, #174)

- **Breaking:** the text search of `/entries`, `/transfers` and their `/accounts/{id}/` forms is called `search` instead of `q`, which is now refused. The entries page keeps it in its address as `?search=`, so an old link with `?q=` opens without its text (#141, #164)

### Fixed

- A closed card statement keeps its month when the card's closing or due day changes. The card's statements, one statement and the month view's statements due answer `month` (`YYYY-MM`), one statement also `previousMonth` and `nextMonth`, and expenses and refunds `statementMonth`; the web app shows these instead of working them out from the card's current days. After a change of days a month may name two statements, or none. No read model rebuild is needed (#195, #200)
- While an entry saves or its lists load, the tag field dims as a whole and each selected tag keeps a disabled remove button, so the chips no longer change width (#133, #135)
- In the web app, the options of the select lists show which one the pointer is on, and a method or account list marks the chosen one; the arrow of the bank, place, source and tag fields opens and closes their list, and the list follows the arrow keys (#222, #235)
- In the web app, the icon grid fills the popover, the Change icon dialog and the phone sheet, with as many columns as fit, and the up and down arrow keys follow those rows (#230, #233)
- In the web app, the card no longer shows through the letters of the Itaú mark on the orange Itaú card and its thumbnail, and the Personnalité card has the thin orange line under its mark (#224, #234)
- In the web app, the sidebar's Add button stands apart from the navigation below it (#214, #218)
- In the web app, menus, the calendar and lists lie over the page or dialog instead of being cut off by it or making it grow and scroll, and on narrow screens the calendar, row menu, select and multiple choice open as bottom sheets (#212, #221)
- An income can be saved without knowing how it was paid: `method` is optional on `POST` and `PUT /incomes`, and the web app starts every new income on "Not informed". Incomes can also be paid by **Payroll** ("Folha de pagamento", `method.type` `payroll`), which expenses refuse. **Upgrading needs `muninn read-models rebuild --all`**, and v0.2.0-rc.1 cannot read the data afterwards: back up first, since going back means restoring that backup (#213, #220)
- In the web app, the account and card forms offer the currencies the server knows instead of the browser's, so none of them is refused: 155 codes of ISO 4217, without withdrawn codes, metals, funds and testing codes. The API still accepts every code it did (#223, #232)

## [0.1.0] - 2026-12-23

### Added

- Repository bootstrap: Nix flake devShell, justfile, Lefthook, strict lints, cargo-deny, arch-lint, `tools.toml`, CI workflows, the rulebook and the founding docs and ADRs (#1, #66)
- The `main` ruleset in `tools.toml`, and a repository audit in CI that reads the live settings with `REPO_AUDIT_TOKEN` (#2, #67)
- Muninn is licensed under `AGPL-3.0-only`, with the text in `LICENSE` (#3, #70)
- The `muninn` server: configuration from `MUNINN_*` variables, human or JSON logs with request ids, liveness and readiness under `/api/v1/health`, uniform error bodies and graceful shutdown (#9, #73)
- The shared kernel: exact `Money` in ISO 4217 currencies, typed ids, calendar dates and instants, and the event-sourcing contracts every feature slice builds on (#6, #76)
- The SQLite event store: append-only with checksummed migrations, payloads encrypted per user under the master key, and a matching in-memory adapter. The server now opens the database at start, requires `MUNINN_MASTER_KEY_FILE`, and `/api/v1/health/ready` answers 503 when the database does not (#7, #81)
- The OpenAPI document of the API, committed as `docs/openapi/v1.json` and checked in CI for staleness and breaking changes, and the HTTP API conventions in ADR 0011 (#10, #82)
- Read models applied in the append transaction and checked at start, rebuilt with `muninn read-models rebuild <name>` or `--all`; the server refuses to start while one is behind (#8, #84)
- The web app scaffold in `web/`: a Preact shell with routing and an error boundary, a Tailwind theme generated from the Figma variables in light and dark, `just web-check` and `just web-audit` in the checks and CI, and Dependabot updates for Cargo, pnpm and GitHub Actions (#21, #85)
- Users: register, sign in, read who is signed in and sign out under `/api/v1/users` and `/api/v1/sessions`, with argon2id passwords and server-side sessions. The first registration needs a setup token printed at start, `MUNINN_REGISTRATION` opens it to others, and `muninn users create` and `reset-password` serve the operator (#11, #88)
- TypeScript types of the API generated from the OpenAPI document (`just api-types`, checked by `just web-check`), and the web app's typed client with the CSRF header and errors as values (#22, #90)
- Localization in the web app: typed `en` and `pt-BR` catalogs with a message for every API error code, a language choice saved in the browser, `Intl` formatting of money, numbers and dates, exact parsing of typed money, and `just web-i18n-check` for missing keys and altered never-translated terms (#23, #91)
- The web components of the Figma component page, usable by keyboard, in `en` and `pt-BR` and both themes: buttons, fields, money and date inputs, tag, place and source pickers, entry rows, cards, navigation, dialogs, toasts, empty and error states, and a theme choice saved in the browser (#25, #93)
- Request authentication: every route that is not public needs a session, state-changing requests need the session's `X-CSRF-Token`, an `Origin` of the app and a JSON content type, sign-in and registration are throttled, and responses carry security headers, with a 64 KiB body limit and a 30 second time limit. Behind a reverse proxy, set `MUNINN_TRUSTED_PROXIES`. Existing sessions end on upgrade (#12, #94)
- The server serves the web app, embedded in the binary by the cargo feature `web`: deep links reload, hashed assets are cached for a year, every response carries a strict content security policy, and the Vite dev server proxies `/api` (#24, #97)
- Tags under `/api/v1/tags`: create, get, rename, archive, unarchive and list, with names unique per person ignoring case, accents and extra spaces. It is the first part of the new `entries` slice (#14, #98)
- Sign-up, sign-in and sign-out in the web app, with the first-run setup token, the signed-in navigation and a return to sign-in when the session ends. A public `GET /api/v1/registration` says whether the server waits for setup, is open or is closed (#26, #99)
- Bank accounts under `/api/v1/accounts`: open, get, list, rename, correct the opening balance and date, and archive, with a balance derived from the opening balance and, once they exist, the expenses and incomes from the opening date on. It is the new `accounts` slice (#13, #100)
- Places and sources: create, rename, archive, unarchive, get and list under `/api/v1/places` and `/api/v1/sources`, behaving like tags and sharing their code (#79, #102)
- A container image with a static `muninn` and the web app, built by `nix build` and checked on x86_64 and aarch64 in CI, a Compose setup with Caddy in `deploy/`, and the self-hosting guide in `docs/self-hosting.md` (#31, #107)
- Bank accounts in the web app: the list with balances, the first-run state that leads to the first account, and open, rename and archive in English and Brazilian Portuguese. Success toasts sit at the bottom right from 768px up (#27, #106)
- Expenses through the API: register, amend, void and get one, paid from a bank account at one of the person's places with an optional note and tags; account balances now follow them (#15, #108)
- A release pipeline: merging the pull request of `just release-bump` tags the version, publishes the multi-arch image `ghcr.io/jaoppb/muninn` with a build provenance attestation and creates the GitHub release from the changelog; the self-hosting guide now pulls that image (#32, #110)
- Incomes through the API: register, amend, void and get one, received into a bank account from one of the person's sources with an optional note and tags; account balances follow them. **Upgrade note** (pre-release, development databases only): the `entries` migration 3 changed in place, so a database that already applied it refuses to start; delete the database file (#16, #112)
- The month view, `GET /months/{YYYY-MM}`: income, expenses, net, totals by tag and by bank account with balances at the start and end of the month, one section per currency, from the new read-only `reports` slice. An existing database must be rebuilt once with `muninn read-models rebuild reports.months` before the server starts (#18, #116)
- `GET /entries` and `GET /accounts/{id}/entries` list expenses and incomes together, filtered by period, account, tag, kind, state and text in the place, source or note, newest date first with cursor paging. An existing database must run `muninn read-models rebuild --all` once after upgrading, or the server refuses to start (#17, #118)
- Registering expenses and incomes in the web app: the Add entry dialog behind the Add button, with an Expense/Income toggle, places, sources and tags created by typing their name, the last used bank account preselected, and "Save and add another" (#28, #119)
- The month view as the home screen of the web app: income, expenses and balance per currency, totals by tag and by bank account with balances at the start and end of the month, previous and next months kept in the address, and links from each total to its entries (#30, #121)
- The entries list in the web app: search and filters by period, accounts, kind and tags kept in the address, pages loaded on demand, voided entries on request, and amending or voiding an entry from its row (#29, #126)

### Changed

- The API's base path is defined once in the server's code; no request or response changes (#95, #105)
- The OpenAPI document states the API base once, in a `servers` entry `/api/v1`, with every path relative to it; request URLs are unchanged, but a client generated from the document has to take the base from that entry (#96, #109)

[Unreleased]: https://github.com/jaoppb/muninn/compare/v0.2.0...HEAD
[0.2.0]: https://github.com/jaoppb/muninn/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/jaoppb/muninn/compare/v0.0.0...v0.1.0
