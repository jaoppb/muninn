# 0013. Request protection

- Status: Accepted
- Date: 2026-12-22

## Context

[`threat-model.md`](../threat-model.md) says what every request has to pass: a session, a CSRF token, an origin check, rate limits and size and time limits. ADR [0011](0011-http-api-conventions.md) and ADR [0012](0012-authentication-status-codes.md) give no status for those refusals, and every slice added later must get the protection without remembering to.

## Decision

This ADR extends ADR 0011 and ADR 0012 and supersedes neither.

**Deny by default.** A middleware of `crates/server` requires a live session on every route except those listed as public: `GET /health/live`, `GET /health/ready`, `POST /users` and `POST /sessions`. A handler names the acting user with the `Actor` extractor of `muninn-shared`. A path with no route stays 404.

**State-changing requests** are every method but `GET`, `HEAD` and `OPTIONS`. They need, in this order, an `Origin` equal to the public URL (`Sec-Fetch-Site: same-origin` when there is no `Origin`), `Content-Type: application/json` even without a body, and, unless the route is public, the session's `X-CSRF-Token`.

| Status | When | Code |
|--------|------|------|
| 403 | The request did not come from the app's origin | `origin_refused` |
| 403 | The CSRF token is missing or not the session's | `invalid_csrf_token` |
| 413 | The body is over 64 KiB | `payload_too_large` |
| 415 | A state-changing request is not JSON | `unsupported_media_type` |
| 429 | Too many sign-ins or registrations, with `Retry-After` in seconds | `too_many_requests` |
| 503 | The request took over 30 seconds | `unavailable` |

A write that was running when the time ran out may still finish. The client repeats it with the same id (ADR 0011).

**Rate limits** count an IPv4 address, or the /64 of an IPv6 address. The first wait of a slowed email is one minute, then 2, 4, 8 and 15. Every registration request from the app's origin counts, refused or not. Each limit keeps at most 10,000 keys; a full table forgets expired keys, then the least recently used key that is not waiting.

**Client address.** Only `X-Forwarded-For` is read, only from a peer in `MUNINN_TRUSTED_PROXIES`, taking the nearest address that is not itself trusted. `Forwarded` is ignored, so a proxy that passes a client's own `Forwarded` through cannot be used to fake an address.

**Limits are constants**, not settings.

## Consequences

- A new route is protected without doing anything; making one public is a visible change to the list and its test.
- A reverse proxy must set or append `X-Forwarded-For` and be listed, or everyone behind it shares one address limit.
- People behind one NAT or one IPv6 /64 share a limit.
- The server does not limit how slowly request headers arrive; the reverse proxy does.
- A flood of made-up emails can push a counter out of a full table; the per-address limit and the cost of argon2id still apply.
