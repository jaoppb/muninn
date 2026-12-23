# 0016. Preset icons from a closed catalogue, picked instead of typed

- Status: Accepted
- Date: 2026-12-23

ADRs are immutable once accepted. To change a decision, write a new ADR that
supersedes this one and update only the status line here.

## Context

Bank accounts, credit cards, places, sources and tags are told apart only by a free-text name, and the entry form creates a place, source or tag as soon as a typed name is picked. The web app guesses a brand logo from the name and otherwise draws a letter. The person wants each of them to carry a chosen icon, and entry forms to pick what exists. The choice becomes part of events, which are never changed (ADR [0002](0002-event-sourcing.md)), and of the HTTP API.

The detail is in the [design note](../design/icons.md).

## Decision

**A closed catalogue.** `Icon` is a value object in `crates/core` over a fixed set of Muninn's own keys, validated by the domain. It is never a URL, an upload or an emoji. One catalogue serves every kind. A released key is never removed or renamed; it may be retired from the picker, and its drawing may change.

**Drawn by the web app.** The glyphs come from Lucide, pinned and self-hosted, and brand logos are Muninn-held files. This is the one community library among components otherwise built from scratch.

**Optional.** No icon is `null` in the API and absent in events, and the web app draws the default of the kind.

**New event versions.** Creation events get a version 2 carrying the icon, and a later change is its own event and named action (ADR [0011](0011-http-api-conventions.md)). Version 1 upcasts to the brand whose frozen alias matches the stored name, else to no icon, so an upgrade writes no event. The credit card registration event is unreleased and takes the icon in place.

**Picked, not typed.** Entry forms pick existing items. A new one is made only through an explicit create action with its own dialog.

**Colour** follows the same model: an optional key from a closed palette, never a hex value. The palette is decided with its own issue.

**Payment methods** have fixed icons in the web app only, outside the catalogue and the API.

Rejected:

- Uploaded images or URLs: storage, moderation and remote content the content security policy refuses (ADR [0014](0014-client-rendered-app-served-by-the-server.md)).
- A free string validated only by the web app: a stored key nothing can draw, kept forever.
- A backfill that appends `…IconChanged` events at upgrade: writes to every history for a change the person never made.
- A separate catalogue per kind: it refuses reasonable choices and adds rules to every slice.
- Matching the name at display time: a rename would change the icon.

## Consequences

- Every client draws the same icon for an item, and the OpenAPI document lists the keys.
- Adding a key is a change to `core`, the web drawing map and both message catalogs, and it can never be undone.
- The brand alias table of the upcasters is frozen in two slices forever.
- A binary older than a stored key or version refuses to read it (`docs/event-store.md`).
- Nothing is created by a slip of typing, at the cost of one more step for a new item.
- The card event and the colour have to land before v0.2.0 is released, or they need new versions.
