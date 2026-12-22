# 0005. Built-in authentication with server-side sessions

- Status: Superseded by [0010](0010-authentication-refined-by-the-threat-model.md)
- Date: 2026-12-22

## Context

Muninn holds financial data for several users. It must work on its own, without requiring an identity provider.

## Decision

Users sign in with an email and a password hashed with argon2id. A session is a random token stored hashed on the server and carried by an `HttpOnly`, `Secure`, `SameSite=Lax` cookie, with an idle and an absolute expiry. State-changing requests carry a CSRF token. Sign-in is rate limited and its answer does not reveal whether an email exists.

User lifecycle is event-sourced like everything else, but the events carry no secret: password hashes and session tokens live in ordinary tables, where they can be rotated and deleted.

Whether registration is open, invite-only or first-user-only is a server setting, closed by default after the first user.

A second factor (TOTP, then passkeys) comes in v0.5.0.

## Consequences

- No external dependency to run Muninn.
- Muninn carries the full responsibility for credential handling, so this area gets a threat model and the `security` label on its issues.
- An external OIDC provider can be added later as another way to open the same session.
