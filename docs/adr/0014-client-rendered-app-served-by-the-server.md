# 0014. A client-rendered web app, embedded in the server

- Status: Superseded by [0019](0019-server-rendered-pages.md)
- Date: 2026-12-22

## Context

The web app (ADR [0008](0008-figma-before-code.md)) has to reach the browser from the same origin as the API (ADR [0013](0013-request-protection.md)), with a content security policy, and a self-hoster should not have to assemble it. That raises where the pages are rendered and where their files live.

## Decision

**Client-side rendering.** The web app stays a single-page app rendered in the browser, with no server-side rendering. Every screen is behind sign-in, so there is no search or link preview to serve; the server stays one Rust binary serving static files and `/api/v1`; and the CSRF token kept in memory and the policy below assume it.

**Embedded files.** The built app is compiled into the binary by the build script of `crates/server`, behind the cargo feature `web`. Without the feature the binary serves only the API; with it, a missing `web/dist` fails the build. There is no setting for a directory of files.

**Serving.** A `GET` or `HEAD` that no route matches answers the file of that path, and otherwise `index.html`, so a deep link reloads. A path under `/api` or `/assets` never answers the page: it is a 404. These files are outside the gate, and the public list of routes does not change.

**Caching.** Files under `/assets/`, named after their content, are `public, max-age=31536000, immutable`. Every other file is `no-cache`. API answers stay `no-store`.

**Content security policy.** Every response carries `default-src 'none'; script-src 'self'; style-src 'self'; font-src 'self'; img-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'`.

**Development.** Vite serves the app and proxies `/api` to the server without changing headers, so the server runs with `MUNINN_PUBLIC_URL=http://localhost:5173`.

Rejected:

- Server-side rendering with Preact: a second JavaScript runtime next to the binary.
- HTML rendered in Rust: it would replace the web app built so far, and reopen ADR [0007](0007-localization.md) and ADR 0008.
- A directory of files read at run time: one more setting, and a binary and app that can disagree.

## Consequences

- One file is a whole Muninn, and the app always matches its API.
- Changing the app needs a new binary, and building one needs Node and pnpm.
- Anything the app loads from elsewhere, or inline, needs a change to the policy.
- The Vite server does not send the policy, so a violation shows only in the built binary.
- Files are sent uncompressed and without `ETag`; a reverse proxy can compress.
