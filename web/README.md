# Muninn web app

Run everything through `just` from the repository root (`AGENTS.md` section 3). `just web-check` is the gate.

## Running against the server

`pnpm dev` serves the app on `http://localhost:5173` and proxies `/api` to `127.0.0.1:8080`, headers unchanged. The server refuses a state-changing request from another origin, so run it with the dev server's:

```bash
MUNINN_PUBLIC_URL=http://localhost:5173 cargo run -p muninn
```

The other settings are in the root `README.md`. The server's content security policy applies only to the built app: check it with a binary built with `--features web`.

## Design tokens

`design/figma-tokens.json` is the committed export of the Figma variables and text styles. `just web-tokens` writes `src/styles/tokens.css` from it, and `just web-tokens-check` fails when the export, that CSS and the `DESIGN.md` frontmatter disagree. CI cannot read Figma, so export again whenever a variable or a text style changes, then regenerate `DESIGN.md` with `impeccable document`.

The export holds, from the file in `fileKey`:

- `primitives`: the `Primitives` collection, name to hex.
- `color`: the `Color` collection, name to `{light, dark}`, each a primitive, another colour variable or a hex literal with alpha.
- `size`: the `Size` collection, in pixels.
- `text`: the local text styles: `family`, numeric `weight`, `size` and `lineHeight` in pixels, `letterSpacing` in em, and `tabular` for the `amount` styles, which Figma does not report.

## Components

`src/components/{atoms,molecules,organisms}` mirrors the Figma component page; `shared/` holds behaviour used by several (the combobox, popup dismissal, typed text). Data types callers pass are in `components/types.ts`.

- Fixed text of a component comes from the catalogs; anything a screen decides (labels of fields, titles, messages) is a prop.
- Narrow and wide layouts switch at 768px (`md:`), with no prop.
- Pickers get the choosable items as props and only offer what they are given: pass the active ones.
- `atoms/item-icon.tsx` draws an item's chosen icon, or the default of its kind; `shared/icon-catalogue.ts` maps each catalogue key of the API to a Lucide icon or a logo of `public/brands`, and `shared/brand-aliases.ts` suggests a logo for a name. `organisms/icon-field.tsx` is the button that opens the picker. A new key needs its drawing there and its name and search words in `i18n/catalogs/icons-*.ts`, which `just web-i18n-check` enforces. The logos and the Pix mark are trademarks and keep their own colours; they are not theme tokens.

`pnpm dev`, then open `/gallery.html`, to see every component in every variant. The page is not part of the build. jsdom computes no layout or colour: `tests/contrast.test.ts` checks the token pairs, and focus outlines and widths are checked in the gallery.

## Screens and session

`src/session/` holds who is signed in: it asks the server on load, keeps the CSRF token in the API client and turns any `unauthenticated` answer into a return to sign-in. `destination.ts` decides where an address leads. `src/screens/` has the signed-out screens and the signed-in shell; a new section gets its page inside `Shell` (the bank accounts page is `screens/accounts/`). A management screen of the Organize section is a `Collection` (its calls and messages) given to `screens/organize/items-page.tsx`. Every page, the signed-out screens and the entry dialog are fetched on first use: they are listed in `screens/modules.ts`, nothing else imports them but as types, and `scripts/split/plugin.ts` fails the build when one is back in the first load. Screens call the server with `useApi()` (`src/api/context.ts`), the client that holds the session's CSRF token.

In development the app and the API must share one origin, and `MUNINN_PUBLIC_URL` must be the address the browser shows.

## Messages

No text outside `src/i18n/catalogs/`. Add each key to `en.ts` and `pt-br.ts`, or to the `organize-*.ts` pair for the Organize section (no catalog file passes 300 lines); `tsc` and `just web-i18n-check` fail otherwise. Components read text with `useI18n().t` (`src/i18n/context.ts`), with `{name}` parameters and, for a `{one, other}` message, `count`. Money, numbers and dates go through `src/i18n/money.ts` and `format.ts`, never `toLocaleString`.

## Theme

The system theme applies. `data-theme="light"` or `data-theme="dark"` on `<html>` overrides it; `ThemeProvider` (`src/theme/`) sets it from the saved choice.

## API

`just api-types` writes `src/api/v1.d.ts`, and `src/api/server.ts` with the API base of the `servers` entry, from `docs/openapi/v1.json`; run `just openapi` first when the routes changed. `just api-types-check`, part of `just web-check`, fails when either is stale. The generator is its own pnpm project, `tools/api-types`, because `openapi-typescript` needs the JavaScript compiler API, which TypeScript 7 lacks.

`src/api/client.ts` is the only way the app calls the server. `createApi()` gives `send`, which makes one request typed by the document and never throws: a failure is `api` (status, `code`, `params`), `unreachable` or `invalid`. A `code` may be one this build does not know. After sign-in or "who am I", hand the CSRF token to `setCsrfToken`.

## Audit

`just web-audit` fails on any known vulnerability. An advisory with no fix is ignored by its id under `auditConfig.ignoreGhsas` in `pnpm-workspace.yaml`, with the reason in a comment.
