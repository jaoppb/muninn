# Threat model

What Muninn protects, from whom, and how. It was written before any authentication code exists, so it states what the issues named here must build. The authentication decisions are recorded in ADR [0010](adr/0010-authentication-refined-by-the-threat-model.md); the event store and payload encryption in [`event-store.md`](event-store.md) and ADR [0009](adr/0009-per-user-payload-encryption.md).

Setting names such as `MUNINN_REGISTRATION` are illustrative. The issue that adds a setting fixes its name.

## 1. Assets and trust boundaries

**Assets:**

- each user's financial records, as events and read models: amounts, dates, places, sources, tags, bank account names and balances;
- credentials: email and password hash;
- sessions: token hashes and CSRF tokens;
- the master key file and the wrapped per-user keys (ADR 0009);
- the database file and its copies;
- the server configuration;
- the logs.

**Actors:** an anonymous attacker on the network; an authenticated user attacking another user; someone holding a stolen copy of the database or the disk; a malicious website open in the user's browser; a compromised dependency; the operator.

**Trust boundaries:**

- browser to reverse proxy (TLS ends at the proxy);
- reverse proxy to `muninn` (same host or private network);
- `muninn` to the database file;
- the host to its backups.

**The operator is trusted.** The operator, meaning whoever has shell access to the host, can read the database file and therefore every user's data. This is an accepted risk in v0.1.0, stated here and in the self-hosting guide (#31): a person must trust whoever hosts them.

No design in a web app served by the operator can stop an operator who alters the binary or the JavaScript. Only a passive operator, one who reads the file or a backup, could be defended against, with keys derived from each password. That was judged too costly for v0.1.0: read models could no longer be plain SQL tables, and a forgotten password would lose the data.

The door stays open. ADR 0009 gives each user their own data key, wrapped by the master key, with a `wrapping` column naming the scheme. A password-derived wrapping would be a new scheme that re-wraps one key per user, without rewriting events. It would not be enough alone: read models are plaintext tables holding the same data, so they would have to change too. The Backlog spike #74 evaluates both.

**Tamper evidence is a non-goal.** "History is never rewritten" is a guarantee against the application and its bugs, through the triggers of the event store. It is not a guarantee against someone who can write the database file, who can drop the triggers and alter events undetected. Only the operator or someone who compromised the host can do that, and both are out of scope. The spike #74 also evaluates a hash chain or signed checkpoints.

## 2. Credential storage

- argon2id, version `0x13`, memory 64 MiB (65536 KiB), 3 iterations, parallelism 1, 32-byte output, and a 16-byte random salt per password from the operating system's generator.
- The parameters are compiled-in constants, not settings, so an operator cannot weaken them.
- The hash is stored as a PHC string, which carries its parameters. A successful sign-in re-hashes the password when the stored parameters are weaker than the current constants.
- Concurrent hash computations are capped at a small fixed number, so a flood of sign-ins cannot exhaust memory. Requests over the cap wait or are refused as throttled.
- **Pepper.** The argon2id secret parameter is a subkey derived from the master key with HKDF-SHA-256 and the label `muninn-password-pepper-v1`. No extra file or setting exists for it. A database copy stolen without the master key file then allows no offline guessing. The `identity` slice receives the subkey through a port wired in `crates/server` and never sees the master key. Losing the master key invalidates every password; the operator reset repairs that, and in that case the events are lost anyway.
- **Password rules:** 12 to 128 characters, no composition rules, different from the email, and no breached-password lookup (it would need the network). The upper bound keeps the hashing cost bounded.
- **Email:** trimmed and lowercased, unique in that form, never verified. It is only a sign-in name: Muninn sends no email in v0.1.0.
- Hashes live in an ordinary table of the `identity` slice, never in an event or a log.

## 3. Enumeration

- **Sign-in** answers with one error code for an unknown email and a wrong password. An unknown email still runs a dummy argon2id verification with the current parameters, so the response time matches.
- Throttling is keyed by the submitted email whether or not it exists, so the throttled answer reveals nothing either.
- **Registration** may answer "email already taken". This is an accepted risk: without email there is no way to hide it without making sign-up confusing. It is limited by registration being closed by default and by the registration rate limit.
- **Records:** a record owned by another user and a record that does not exist give the same 404 answer.

## 4. Rate limiting

Muninn throttles and never locks an account: a hard lock would let anyone who knows an email lock its owner out.

| Attempt | Limit |
|---------|-------|
| Failed sign-in, per client address | 10 per 15 minutes |
| Failed sign-in, per submitted email | 5 per 15 minutes, then a wait that doubles with each further failure, up to 15 minutes |
| Registration, per client address | 5 per hour |

- During an email's wait even a correct password is refused, with the throttled answer and a `Retry-After` header. A successful sign-in clears the email's counter. The implementer (#12) chooses the first wait.
- Counters are in memory and bounded in size. They reset on restart.
- **Client address.** The forwarded header (`Forwarded` or `X-Forwarded-For`) is used only when the connecting peer is listed in a trusted-proxies setting, for example `MUNINN_TRUSTED_PROXIES`. Otherwise the socket address is used. The default is no trusted proxy.

## 5. Sessions and cookies

- The session token is 256 bits from the operating system's generator. The server stores only its SHA-256, in an ordinary table.
- Cookie: `__Host-muninn_session`, `HttpOnly`, `Secure`, `SameSite=Lax`, `Path=/`, no `Domain`.
- Lifetimes are fixed constants: 14 days idle, 90 days absolute.
- Every sign-in issues a new token, so there is no session fixation. Sign-out deletes the session on the server and clears the cookie.
- An operator password reset, and later a password change (#55), ends every session of that user.
- The public URL must be `https`, except a loopback address for development. Otherwise the server refuses to start with a message naming the setting. `Strict-Transport-Security` is sent when the public URL is `https`.
- API responses carry `Cache-Control: no-store`.
- v0.1.0 has no session list and no "sign out everywhere" (#55).

## 6. CSRF and CORS

- Each session has a random CSRF token. It is returned in the body of the sign-in response and of the "who am I" endpoint, kept by the web app in memory only (never in `localStorage`), and sent in an `X-CSRF-Token` header on every `POST`, `PUT`, `PATCH` and `DELETE`. The server compares it in constant time.
- The server compresses its answers, and over TLS the length of a compressed answer can leak a secret that sits next to text an attacker controls (BREACH). The session CSRF token is the only such secret, so every answer that carries it masks it anew: 32 fresh random bytes, then those bytes XOR the token, as 128 hexadecimal characters. The server accepts only this form, so a tab left open across the upgrade has to reload once. The session token travels in a header, which is not part of the compressed body.
- Every state-changing request, sign-in and registration included (they have no session yet), must also carry an `Origin` header equal to the configured public URL, or `Sec-Fetch-Site: same-origin` when `Origin` is absent, and a JSON content type. Anything else is refused. This covers sign-in CSRF.
- `GET` and `HEAD` never change state.
- No CORS headers are ever sent. The app and the API share one origin (#24); cross-origin use of the API is unsupported.
- None of this needs a server secret.

## 7. Isolation between users

- ADR 0006 stands: every command and query carries the acting user, ownership is checked in the application layer, and each slice runs the reusable isolation contract test against its memory and SQLite adapters.
- Every read model query filters by the owning user; no query takes an id alone.
- Another user's record answers the same 404 as a missing one. Nothing relies on ids being unguessable.
- A cross-slice ownership question (does this account belong to this user?) goes through a port implemented in `crates/server`, never a direct read.
- A route without the acting-user extractor is public on purpose and listed in the router test.
- SQL is always parameterised; no statement is built from request text.

## 8. Registration policy

- One setting, for example `MUNINN_REGISTRATION`, takes `closed` (default) or `open`.
- **First user.** While no user exists, registration is allowed in both modes but needs a one-time setup token. The server generates it at start, prints it once on standard error, keeps it only in memory and discards it after the first successful registration. A restart before that prints a new one. This stops a stranger from claiming a freshly exposed server.
- **`closed`:** after the first user, the registration endpoint refuses. The operator creates further users with a command of the `muninn` binary.
- **`open`:** anyone who reaches the server can register, under the registration rate limit.
- **Status.** Anyone can read whether the server is waiting to be set up, open or closed, so the web app shows the right screen (ADR [0015](adr/0015-public-registration-status.md)). A registration attempt reveals the same.
- **Forgotten password.** The operator runs a reset command that sets a one-time temporary password and ends that user's sessions. There is no email reset.
- Invitations (single-use, expiring links, as a third mode) come in v0.5.0 (#55).

## 9. Secrets and configuration

- v0.1.0 has exactly one long-lived secret: the master key file named by `MUNINN_MASTER_KEY_FILE` (32 random bytes, required, no default). Session and CSRF tokens are random per session, the setup token lives in memory, and the password pepper is derived from the master key.
- **Master key handling.** [`event-store.md`](event-store.md#master-key) says when the server creates the file (mode `0600`, only for an empty database) and when it refuses to start. In addition, the server warns at start when the key file is readable by other users of the host or sits in the same directory as the database. The key is never logged; only its path is, once, at creation.
- **The master key is a single point of total loss.** Without it every event is unreadable and every password invalid. There is no rotation command in v0.1.0. The self-hosting guide says to back it up at creation.
- **Stored together, it protects nothing.** A key file on the same disk or in the same backup as the database falls with it, so the two backups go in different places.
- Any other secret added later is read from a file path or an environment variable, never from a command-line argument, and is never logged. Configuration printed at start redacts secret values.
- Configuration is validated at start, and a bad value stops the server with a message naming the variable.
- The setup token appears once on standard error and nowhere else; it does not go through the structured log.

## 10. The database at rest and in backups

- The server creates the database file and its WAL and shared-memory files with mode `0600`, in a directory of mode `0700`, and warns at start when the file is readable by other users of the host.
- Disk encryption is the operator's responsibility.
- **The payload encryption of ADR 0009 is not encryption at rest and is never counted as one.** Its purpose is deletion by destroying a key. Read models hold the same data in plaintext in the same file. A stolen database file or backup, even without the master key, exposes every user's financial records and emails through the read models, and activity metadata through the envelope columns.
- What the master key does protect in a stolen copy: the password hashes (through the pepper) and the event payloads of users whose read-model rows were already deleted.
- Session token hashes in a stolen copy cannot be turned back into cookies.
- Until #57, a backup is a copy of the file. The guide says to store it encrypted with restricted access, to copy it consistently (not while a write is in flight), and to back up the master key file separately.
- **Backups defeat deletion until they expire.** A backup taken before an account deletion still holds that user's read-model rows and wrapped key. Nothing in v0.1.0 deletes accounts; #57 and #58 must state a retention period and say that deletion is complete only when older backups have expired.
- `secure_delete = ON` means deleted session rows do not linger in free pages.
- v0.5.0 adds consistent, optionally encrypted backups (#57) and account deletion (#58).

## 11. Logging of personal and financial data

- **Never logged:** the master key, email, password, password hash, session token, CSRF token, setup token (outside its one print), cookies, amounts, places, sources, tags, account and card names, request and response bodies, and event payloads.
- **Allowed:** request id, method, route template (not the raw path with its query string), status, duration, error code, client address and user id.
- **Client address** is logged in full on every request line. It is the TCP peer, so behind a reverse proxy it is the proxy. It is not truncated or hashed: that would weaken abuse investigation, and the proxy's own log holds the full address anyway. Security events (failed sign-in, throttling, refused CSRF or `Origin` check) log the address resolved through the trusted-proxies setting.
- **User id** is logged on every authenticated request. It is an opaque UUID, never the email or a name. A failed sign-in never logs the submitted email.
- **What this means.** The address is personal data. The logs record which user id called which route template, from which address, and when. They never record amounts, names or other content. Whoever can read both the logs and the database can attribute activity to a person.
- **Retention.** Muninn writes logs to standard output and keeps nothing itself; the operator stores them. The self-hosting guide says the logs hold personal data, recommends keeping them at most 30 days and restricting who reads them. After an account deletion, older log lines keep a now meaningless user id until they expire.
- Error bodies returned to clients are a code plus parameters and never echo secrets or internal detail.
- **Envelope columns are a permanent log.** The event store's envelope is plaintext and survives a key destruction, so no personal data may ever be put in a stream type, an event type or any other envelope column. Stream and event types are compile-time constants of the form `<slice>.<name>`, never built from request data; a test rejects any other shape, and every pull request adding an event is reviewed for it. What remains after a deletion is that some user id had an event of a given type at a given instant (ADR 0009).

## 12. Dependencies

- **Rust:** `cargo-deny` checks bans, licences, sources and advisories on push and in CI; versions are pinned with `=x.y.z` and `Cargo.lock` is committed; a pull request lists every new crate and why. SQLite is bundled through `rusqlite`, so SQLite fixes arrive by bumping it.
- **GitHub Actions** are pinned by commit SHA (`just actions-check`).
- **Web:** a committed pnpm lockfile, an audit of the web dependencies in CI and scheduled dependency updates (#21).
- The Nix flake lock pins the toolchain.

## Threats

The issue column names the issue that implements the mitigation.

| Id | Threat | Mitigation | Issue |
|----|--------|------------|-------|
| T1 | Password guessing online | Throttling per address and per email, password rules, uniform answer | #12, #11 |
| T2 | Offline cracking of a stolen credentials table | argon2id 64 MiB, t=3, p=1, per-password salt, pepper derived from the master key; re-hash on sign-in | #11, #7 |
| T3 | Memory exhaustion through many sign-ins | Cap on concurrent hashes, password length limit, rate limits | #11, #12 |
| T4 | Discovering which emails have accounts at sign-in | One error code, dummy hash, throttling keyed by submitted email | #11, #12 |
| T5 | Discovering which emails have accounts at registration | Accepted risk; closed by default, registration rate limit | #11, #12 |
| T6 | A stranger claims a fresh server | One-time setup token for the first registration | #11, #26, #31 |
| T7 | Unwanted sign-ups | Registration `closed` by default; the operator creates users | #11 |
| T8 | Session cookie theft by script | `HttpOnly` cookie, content security policy, no inline script | #11, #24 |
| T9 | Session cookie theft on the network | `Secure`, `__Host-` prefix, `https` public URL enforced, HSTS | #11, #9, #12, #31 |
| T10 | Session fixation | New token at every sign-in | #11 |
| T11 | A stolen session stays valid | 14-day idle and 90-day absolute expiry; sessions ended by sign-out and by operator reset; session list later | #11, #55 |
| T12 | Session tokens read from the database | Only the SHA-256 of the token is stored | #11 |
| T13 | Cross-site request forgery | Per-session token in `X-CSRF-Token`, `Origin` check, JSON only, `SameSite=Lax` | #12 |
| T14 | Sign-in CSRF | `Origin` check on sign-in and registration | #12 |
| T15 | Cross-origin reading of the API | No CORS headers; one origin | #12, #24 |
| T16 | Clickjacking and content sniffing | `frame-ancestors 'none'`, `X-Content-Type-Options: nosniff`, referrer policy | #12, #24 |
| T17 | Cross-site scripting in the web app | Preact escaping, no raw HTML insertion, content security policy | #24, #25 |
| T18 | One user reads or changes another's data | Ownership check per command and query, isolation contract test per slice, same 404 | #12, #13, #14, #15, #16, #17, #18 |
| T19 | A route left unauthenticated by mistake | Router-walking test; public routes listed on purpose | #12 |
| T20 | SQL injection | Parameterised statements only | #7, #8 and every slice |
| T21 | History rewritten by the application | Append-only store, triggers reject `UPDATE` and `DELETE` | #7 |
| T22 | Forgotten password with no email | Operator reset command, sessions ended | #11 |
| T23 | Spoofed client address defeats rate limiting | Forwarded headers honoured only from trusted proxies | #12 |
| T24 | Other host users read the database file | Modes `0600` and `0700`, warning at start | #7 |
| T25 | A stolen disk or backup exposes all records through plaintext read models | Operator disk encryption and encrypted backups (guide); encrypted backup command later. Payload encryption does not help here; partly an accepted risk in v0.1.0 | #31, #57 |
| T26 | Personal or financial data in logs | Field deny-list, route templates, no bodies; only an opaque user id and the client address identify anyone; 30-day retention recommended (guide) | #9, #11, #12, #31 |
| T27 | Secrets leaked through configuration or logs | One secret, in a file; file or environment only; redaction; key never logged | #9, #7 |
| T28 | Oversized or slow requests | Body size limit and request timeout | #12 |
| T29 | Vulnerable or malicious dependency | `cargo-deny`, exact pins, lockfiles, pinned actions, web audit | #1 (done), #21 |
| T30 | The operator reads users' data | Accepted risk, documented; per-user keys can be re-wrapped (ADR 0009); Backlog spike | #31, #5, #74 |
| T31 | Single factor only | Accepted for v0.1.0; TOTP and recovery codes, then passkeys | #54, #64 |
| T32 | Personal data cannot be deleted from an append-only store | Per-user payload keys destroyed on deletion (ADR 0009), read-model rows deleted | #7, #58 |
| T33 | Master key file lost: every event unreadable, every password invalid | Refusal to start with a missing or wrong key; backup at creation, apart from the database (guide); the backup command accounts for the key file | #7, #31, #57 |
| T34 | Master key file stolen together with the database | Mode `0600`, warning when readable by others or stored beside the database; separate backup locations (guide) | #7, #31 |
| T35 | A backup taken before a deletion still reads the deleted user's data | Retention period stated; deletion complete only when older backups expire | #57, #58 |
| T36 | Personal data in a plaintext envelope column, which can never be removed | Types are compile-time constants, a shape test, review of every new event | #7 and every slice |
| T37 | Someone with write access to the file alters history | Non-goal (trusted operator, host compromise out of scope); triggers stop bugs only; hash chain evaluated in the Backlog spike | #7, #74 |
| T38 | A payload moved or replayed onto another event row | Associated data binds each ciphertext to its envelope (ADR 0009) | #7 |
| T39 | The CSRF token guessed from the size of compressed answers (BREACH) | Token masked anew in every answer that carries it, section 6 | #276 |

## Accepted risks

- The operator can read everything; a user has no technical protection from their host.
- Registration reveals that an email is taken.
- Rate-limit counters reset on restart, and an attacker can slow a known email's sign-in, for at most 15 minutes at a time.
- A stolen cookie stays usable while it keeps being used, for up to 90 days or until the operator resets the password. The user cannot revoke it before v0.5.0.
- A plain file copy is the only backup until v0.5.0, and it holds every record in plaintext read models.
- The master key file is a single point of total loss, guarded only by documentation and the refusal to start.
- An operator who keeps the key file next to the database, or in the same backup, gets none of its protection.
- Old backups keep a deleted user's data readable until they expire.

## Non-goals

- Defending against a malicious operator or a compromised host.
- Malware, or a hostile extension, on the person's own device.
- Denial of service beyond the sign-in and registration limits and the request size and time limits.
- Email of any kind, including address verification and reset links.
- Invitations, a second factor, session management and encrypted backups in v0.1.0 (#55, #54 and #57).
- Encryption at rest by Muninn itself.
- Tamper evidence against someone who can write the database file.
- Master key rotation.

## Open questions

- **How the one-time temporary password is replaced.** The operator reset sets a temporary password that must be replaced, but v0.1.0 has no password-change endpoint or screen (#55). The refinement of #11 chooses between a minimal forced change at the next sign-in (one endpoint and one screen, which needs a Figma frame) and a generated password that stays until #55, which leaves the operator knowing it. The operator is trusted, so the second is acceptable but weaker.
- **Password-derived keys and tamper evidence**, in the Backlog spike #74.
