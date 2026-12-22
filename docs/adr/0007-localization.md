# 0007. Localization in the web app, codes from the API

- Status: Accepted
- Date: 2026-12-22

## Context

Muninn ships in English and Brazilian Portuguese. Some domain words (boleto, Pix) are names of Brazilian instruments and must read the same in both.

## Decision

- The API never returns prose: errors and enumerations are stable codes with parameters.
- The web app holds one typed message catalog per language. A check fails when a key is missing in a language or when a term from the never-translated list in `docs/glossary.md` is altered.
- Numbers, money and dates are formatted with `Intl` from the person's locale, stored on the user and defaulting to the browser's.
- The domain language in code is English, except the never-translated terms, which keep their spelling everywhere.

## Consequences

- Adding a language is a new catalog; the API does not change.
- Text sent outside the web app (email, exports) will need catalogs on the server when those features arrive.
