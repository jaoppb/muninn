# 0008. Figma is the design source of truth, before impeccable and before code

- Status: Accepted
- Date: 2026-12-22

## Context

The web app should be designed as a whole rather than screen by screen while coding.

## Decision

Every flow and screen of a release is mapped in Figma first: variables for colour, type, spacing and radius, components for the recurring pieces, and a frame per screen with its empty, loading and error states, at desktop and narrow widths, in both languages.

Only after the person approves the file are the impeccable skills set up and `DESIGN.md` written from it. `DESIGN.md` mirrors Figma: when they disagree, Figma wins and `DESIGN.md` is regenerated. Design tokens in the web app are generated from the Figma variables.

## Consequences

- No `web/` screen is built without an approved frame; a release's design issue blocks its web issues.
- Portuguese text is longer than English, and designing both from the start avoids layouts that only fit one.
- The Figma file needs upkeep whenever a screen changes.
