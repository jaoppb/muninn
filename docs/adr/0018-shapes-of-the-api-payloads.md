# 0018. Shapes of the HTTP API payloads

- Status: Accepted
- Date: 2026-12-25

## Context

ADR [0017](0017-every-change-has-its-own-address.md) settles the routes, the wire format and the statuses, but not the shape of a body. Answers grew flat: fields that only a card purchase has are `null` on an account expense, the unions declare no `discriminator`, the same record has a different shape in the month view, and the parts a struct is split into show in the document as `allOf` schemas with names that mean nothing to a client. This ADR extends ADR 0017, which still holds.

## Decision

**Grouping.** Fields become an object when they change together or mean nothing alone, such as a statement's `amounts`, a card's `cycle` and `issuer`, or a `statement` reference. `icon` and `color` are always `look`. Anything else stays flat. A group is never made to fit a limit of the code: Rust may split a struct and flatten it, and the document shows one flat object.

**Variants.** A field that exists for only one variant lives inside that variant. Every union of objects is tagged `type`, each variant is a named schema, and the union declares a `discriminator` that maps every value. What paid an expense is `paidFrom`: an account holds `method`; a card holds `installments`, `statement` and `refunds`.

**States.** A state is a union only when fields depend on it. Otherwise it is a value: an enum such as a statement's `status`, or the instant it happened, `null` while it has not: `archivedAt`, `voidedAt`.

**One shape.** A record shown inside another is its own object, never fields beside the other's, and has one shape wherever it appears: `bank`, `card`, `account` and `tag` are `{id, name, look, archivedAt}`, and a card adds `bank`. A request uses the names and nesting of the answer, without what the server computes.

**Absent and `null`.** An answer holds every field of its shape, with `null` when there is no value. A request may leave an optional field out, and `null` means the same, except where a route states that the field must be there, as clearing an icon or a color does.

**Refusals.** A field of another variant in a request answers 400 `field_not_accepted`, and `params.field` is its path, such as `paidFrom.method`. A field the API does not know stays `invalid_request`.

**Check.** A test reads the OpenAPI document and fails when:

- a schema uses `allOf` or `anyOf`;
- a `oneOf` other than a value or `null` has no `discriminator` on `type` that maps each of its variants;
- a property of an answer is not in `required`;
- a property is named `voided` or `kind`, or `icon` or `color` outside `look` and the bodies that set one of them;
- `bank`, `card`, `account` or `tag` in an answer is not the shape above.

Whether a group earns its place is left to review.

**No aliases.** The old shapes are gone. Stored events do not change.

## Consequences

- An impossible combination cannot be written in the schema, and generated clients narrow by `type` without casts.
- Clients break once more, in the release that already moves the routes.
- Read models that kept `voided` as a flag keep its instant, so upgrading needs a rebuild.
- The document generator gains a step that merges flattened parts, which the check guards.
- A state that later needs fields of its own becomes a union, which is a breaking change.
