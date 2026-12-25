# 0017. HTTP API conventions: every change has its own address

- Status: Accepted
- Date: 2026-12-25

## Context

ADR [0011](0011-http-api-conventions.md) made every change to a record a named action, `POST /{collection}/{id}/{verb}`. Paths such as `/expenses/{id}/amend` and `/tags/{id}/change-icon` read as commands. The domain is still shaped as commands, one event each, writes are guarded by a stream version, and a lost response must not record an expense twice. This ADR replaces ADR 0011 as a whole, so that the conventions are read in one place.

Two other styles were considered and rejected. One `PATCH` per record would let one route record several different events. `DELETE` for voiding and archiving suggests the record is gone, while it still answers and is listed.

## Decision

**Style.** Everything a client changes has its own address, so that one route is still one command and one event. The method says what happens to what is at that address. There is no `PATCH`.

| Change | Route |
|--------|-------|
| Set one attribute | `PUT /{collection}/{id}/{attribute}`: `name`, `icon`, `color`, `installment-refund` |
| Replace a record's values (amend) | `PUT /{collection}/{id}` |
| Replace a part of a record | `PUT /cards/{id}/details`, `PUT /accounts/{id}/opening`, `PUT /cards/{id}/statements/{closingDate}/due-date` |
| Archive, unarchive | `PUT`, `DELETE /{collection}/{id}/archived` |
| Void, for good | `PUT /{collection}/{id}/voided` |
| Pay a statement | `POST /cards/{id}/statements/{closingDate}/payments` |
| Sign out | `DELETE /sessions/current` |

A new change follows the same rules: its path names a thing or a state, never an action. A collection without an unarchive or an unvoid has no `DELETE` on that state.

**URLs.** Everything is under `/api/v1`. Collections are plural kebab-case nouns, ids are UUID v7, and each record has one canonical URL (`/expenses/{id}`). What belongs to another record is addressed below it, as a card's statements and their payments are (`…/statements/{closingDate}/payments/{paymentId}`). A nested `GET`, one level deep, may shortcut a filtered list (`/accounts/{id}/entries` for `/entries?accountId=`) and answers the same shape.

**JSON.** Fields and query parameters are camelCase. Enum values and error codes are snake_case strings. Money is `{"minorUnits": 1234, "currency": "BRL"}` (ADR 0003), a calendar date is `"YYYY-MM-DD"`, an instant is RFC 3339 in UTC, always with milliseconds (`"2026-03-10T12:30:05.007Z"`), which the OpenAPI document declares as `date-time`. Unknown fields are rejected. This is the wire format of the API only; stored events keep their own (`event-store.md`).

**Success.** A creation answers 201 with `Location` and the new resource. A `PUT` or a `DELETE` answers 200 with the updated resource, also when the value sent was already there. A change the record's state refuses keeps its error code. Two answers differ:

- Paying a statement answers 201, `Location` names the new payment, and the body is the whole statement, which the payment changed.
- Signing out answers 200 with the session that ended. A session is not a record: it has no version and nothing is left of it to show.

**Idempotent creation.** The client chooses the new record's UUID v7 and sends it as `id`. Repeating the request answers 409 `already_exists`. There is no `Idempotency-Key`.

**Concurrency.** A resource carries its `version`, and a response holding one resource sends `ETag: "<version>"`. A request that changes a record names the version it saw in `If-Match`, and nowhere else. A payment and everything on a statement use the statement's version.

| Request | Answer |
|---------|--------|
| no `If-Match` | 428 `precondition_required` |
| `If-Match` that is not one quoted version | 400 `invalid_request` |
| stale `If-Match` | 412 `precondition_failed` |

Creations send no `If-Match`, except paying a statement, which changes it. Signing out sends none.

**Lists.** Every list answers `{"items": [...], "next": <cursor or null>}` and takes `limit` and `cursor`. The order is fixed, newest first, with no sort parameter. A filter with several values repeats its key (`tagId=a&tagId=b`).

**Errors.** The body is always `{"code": "...", "params": {...}}`, never prose; `params` names the field at fault.

| Status | When |
|--------|------|
| 400 | The request cannot be read: bad JSON, wrong type, unknown field |
| 404 | No such record. Another user's record answers exactly the same, and so does a voided payment |
| 409 | Conflict with existing state: duplicate name, `already_exists`, a change to what is voided (and a payment with a later one that depends on it), or `version_conflict` when a creation lost a race to another write |
| 412 | The record moved on since the version in `If-Match` |
| 422 | The request was read and a domain rule refused it |
| 428 | A change without `If-Match` |
| 500 | `internal_error`: every other server failure |
| 503 | `unavailable`: a likely temporary cause, such as a busy or unreachable database, on any route. The client may retry |

The statuses of authentication (ADR [0012](0012-authentication-status-codes.md)) and request protection (ADR [0013](0013-request-protection.md)) still hold. A `PUT` or a `DELETE` without a body still says `Content-Type: application/json`.

**Document.** The OpenAPI document is generated from the routes and committed as `docs/openapi/v1.json`. Error codes are listed under `x-extensible-enum`, so a new code is not a breaking change and a client must handle one it does not know. CI compares the document with the one at the merge base and fails on a breaking or possibly breaking change unless the pull request is labelled `api-breaking`.

**No aliases.** The old paths answer 404 or 405. Stored events do not change.

## Consequences

- Paths read as things and states, and one route still maps to one command and one event.
- Editing several attributes takes several requests, each with the version the one before answered.
- State words such as `voided` and `archived` are addresses that hold no body and cannot be read with `GET`.
- There is one way to state a version and one status when it is stale.
- Every list carries paging from the start, including short ones.
- Clients must generate UUID v7 ids.
- Generated types see an error code as a plain string unless the generator reads `x-extensible-enum`.
- A route registered without `routes!` is neither documented nor checked for breaking changes.
