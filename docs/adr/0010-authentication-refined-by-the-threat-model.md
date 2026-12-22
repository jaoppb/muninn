# 0010. Built-in authentication, refined by the threat model

- Status: Accepted
- Date: 2026-12-22

## Context

Muninn holds financial data for several users. It must work on its own, without requiring an identity provider, on a server its operator controls. ADR 0005 chose built-in authentication before there was a threat model. [`threat-model.md`](../threat-model.md) now exists, and it changes or makes precise several of those choices. This ADR supersedes ADR 0005 and restates the whole decision, so that it stands alone.

## Decision

**Credentials.** Users sign in with an email and a password. Muninn sends no email: the address is a sign-in name, never verified. Passwords are 12 to 128 characters, with no composition rules, differ from the email, and are hashed with argon2id (64 MiB, 3 iterations, parallelism 1) with a pepper derived from the master key.

**Sessions.** A session is a random token, stored hashed on the server and carried by the cookie `__Host-muninn_session` (`HttpOnly`, `Secure`, `SameSite=Lax`). It expires after 14 days idle or 90 days in total. Every sign-in issues a new one.

**CSRF and CORS.** State-changing requests carry a per-session CSRF token. Every state-changing request, sign-in and registration included, also passes an `Origin` check against the public URL. Muninn sends no CORS headers.

**Guessing and enumeration.** Sign-in is throttled per client address and per email, never locked, and its answer does not reveal whether an email exists. Registration may say that an email is taken.

**Registration and recovery.** Registration is `closed` (default) or `open`. The first registration needs a one-time setup token printed by the server. The operator creates users and resets forgotten passwords with commands of the `muninn` binary.

**Secrets and events.** User lifecycle is event-sourced like everything else, but events carry no secret: password hashes and session tokens live in ordinary tables, where they can be rotated and deleted.

**Derived subkeys.** The master key of ADR 0009 is also the root of derived subkeys. A subkey is derived from it with HKDF-SHA-256 and a fixed label per purpose, and only the subkey leaves the store's key handling; a slice never receives the master key. The first is the password pepper, label `muninn-password-pepper-v1`, used by the `identity` slice. Wrapping scheme 1 of ADR 0009 uses the master key directly, and the pepper is an HKDF output of the same key under a distinct label, so the two uses are independent and ADR 0009 is unchanged.

**Trust.** The operator is trusted. That whoever controls the host can read every user's data is an accepted risk.

**Later.** A second factor (TOTP, then passkeys) and invitation links come in v0.5.0 or after. An external OIDC provider can be added as another way to open the same session.

## Consequences

- No external dependency is needed to run Muninn.
- Muninn carries the full responsibility for credential handling, so issues in this area carry the `security` label.
- The operator needs the command line to add users and reset passwords.
- "Email taken" is visible at registration.
- Password hashing depends on the master key, so losing it invalidates every password. An operator reset repairs one.
- Password-derived keys remain possible later without rewriting events.
