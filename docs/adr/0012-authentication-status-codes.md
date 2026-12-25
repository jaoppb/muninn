# 0012. Authentication status codes

- Status: Accepted; the sign-out path is superseded by [0017](0017-every-change-has-its-own-address.md)
- Date: 2026-12-22

## Context

The status table of ADR [0011](0011-http-api-conventions.md) has no answer for a caller who is not signed in or is not allowed to do something. The identity slice, the first to need one, has both cases. Sessions are also the first resource that is not a record: they have no stream and no version.

## Decision

This ADR extends ADR 0011 and supersedes none of it. Every slice uses these statuses with the error body of ADR 0011.

| Status | When | Codes |
|--------|------|-------|
| 401 | The request has no live session, or the credentials given to open one are wrong | `unauthenticated`, `invalid_credentials` |
| 403 | The server's policy refuses the request whoever asks again | `registration_closed`, `invalid_setup_token` |

A record another user owns is still 404, never 403.

A session is addressed as `/sessions/current` and carries no `version`, so `POST /sessions/current/sign-out` asks for none. It answers 200 with the session that ended.

## Consequences

- A client can tell "sign in again" (401) from "you may not do this" (403) without reading the code.
- A sign-in answers one code for an unknown email and a wrong password, so the status reveals nothing.
