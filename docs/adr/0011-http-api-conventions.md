# 0011. HTTP API conventions

- Status: Superseded by [0017](0017-every-change-has-its-own-address.md)
- Date: 2026-12-22

## Context

The HTTP API is the contract between the server and the web app, and every feature slice adds to it. The domain is event-sourced and shaped as commands (amend, void, archive, rename), writes are guarded by a stream version, and a lost response must not record an expense twice. Without shared rules each slice would answer these differently, and changing them later breaks clients.

## Decision

**Style.** Reads and creation are REST resources. Every change to a record is a named action, `POST /{collection}/{id}/{verb}`, such as `/expenses/{id}/amend`, `/expenses/{id}/void` or `/accounts/{id}/rename`, so that one endpoint is one command. There is no `PUT`, `PATCH` or `DELETE`. Mapping commands to those methods, or to noun sub-resources (`/expenses/{id}/voiding`), was considered and rejected: verbs say what happens.

**URLs.** Everything is under `/api/v1`. Collections are plural kebab-case nouns, ids are UUID v7, and each record has one canonical flat URL (`/expenses/{id}`). Writes are flat. A nested `GET`, one level deep, may shortcut a filtered list (`/accounts/{id}/entries` for `/entries?accountId=`) and answers the same shape.

**JSON.** Fields and query parameters are camelCase. Enum values and error codes are snake_case strings. Money is `{"minorUnits": 1234, "currency": "BRL"}` (ADR 0003), a calendar date is `"YYYY-MM-DD"`, an instant is RFC 3339 in UTC, always with milliseconds (`"2026-03-10T12:30:05.007Z"`), which the OpenAPI document declares as `date-time`. Unknown fields are rejected. This is the wire format of the API only; stored events keep their own (`event-store.md`).

**Success.** A creation answers 201 with `Location` and the resource. An action answers 200 with the updated resource.

**Idempotent creation.** The client chooses the new record's UUID v7 and sends it as `id`. Repeating the request answers 409 `already_exists`. There is no `Idempotency-Key`.

**Concurrency.** A resource carries its `version`, and a response holding one resource sends `ETag: "<version>"`. An action names the version it saw in the body field `version`, in `If-Match`, or both:

| Request | Answer when it fails |
|---------|----------------------|
| stale `version` | 409 |
| stale `If-Match` | 412 |
| `version` and `If-Match` disagree | 400 |
| neither | 428 |

**Lists.** Every list answers `{"items": [...], "next": <cursor or null>}` and takes `limit` and `cursor`. The order is fixed, newest first, with no sort parameter. A filter with several values repeats its key (`tagId=a&tagId=b`).

**Errors.** The body is always `{"code": "...", "params": {...}}`, never prose; `params` names the field at fault.

| Status | When |
|--------|------|
| 400 | The request cannot be read: bad JSON, wrong type, unknown field |
| 404 | No such record. Another user's record answers exactly the same |
| 409 | Conflict with existing state: stale `version`, duplicate name, `already_exists` |
| 422 | The request was read and a domain rule refused it |
| 500 | `internal_error`: every other server failure |
| 503 | `unavailable`: a likely temporary cause, such as a busy or unreachable database, on any route. The client may retry |

**Document.** The OpenAPI document is generated from the routes and committed as `docs/openapi/v1.json`. Error codes are listed under `x-extensible-enum`, so a new code is not a breaking change and a client must handle one it does not know. CI compares the document with the one at the merge base and fails on a breaking or possibly breaking change unless the pull request is labelled `api-breaking`.

## Consequences

- A command, its event and its endpoint line up, and the web app gets the updated record without a second request.
- Verbs in paths depart from strict REST.
- Two ways to state a version means two failure statuses and more tests in every slice that has actions.
- Every list carries paging from the start, including short ones.
- Clients must generate UUID v7 ids.
- Generated types see an error code as a plain string unless the generator reads `x-extensible-enum`.
- A route registered without `routes!` is neither documented nor checked for breaking changes.
