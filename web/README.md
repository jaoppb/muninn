# Muninn web app

Run everything through `just` from the repository root (`AGENTS.md` section 3). `just web-check` is the gate.

## Design tokens

`design/figma-tokens.json` is the committed export of the Figma variables and text styles. `just web-tokens` writes `src/styles/tokens.css` from it, and `just web-tokens-check` fails when the export, that CSS and the `DESIGN.md` frontmatter disagree. CI cannot read Figma, so export again whenever a variable or a text style changes, then regenerate `DESIGN.md` with `impeccable document`.

The export holds, from the file in `fileKey`:

- `primitives`: the `Primitives` collection, name to hex.
- `color`: the `Color` collection, name to `{light, dark}`, each a primitive, another colour variable or a hex literal with alpha.
- `size`: the `Size` collection, in pixels.
- `text`: the local text styles: `family`, numeric `weight`, `size` and `lineHeight` in pixels, `letterSpacing` in em, and `tabular` for the `amount` styles, which Figma does not report.

## Messages

No text outside `src/i18n/catalogs/`. Add each key to `en.ts` and `pt-br.ts`; `tsc` and `just web-i18n-check` fail otherwise. Components read text with `useI18n().t` (`src/i18n/context.ts`), with `{name}` parameters and, for a `{one, other}` message, `count`. Money, numbers and dates go through `src/i18n/money.ts` and `format.ts`, never `toLocaleString`.

## Theme

The system theme applies. `data-theme="light"` or `data-theme="dark"` on `<html>` overrides it.

## Audit

`just web-audit` fails on any known vulnerability. An advisory with no fix is ignored by its id under `auditConfig.ignoreGhsas` in `pnpm-workspace.yaml`, with the reason in a comment.
