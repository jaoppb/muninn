# 0019. Pages rendered on the server by a Node child of Muninn

- Status: Accepted
- Date: 2027-01-02

## Context

ADR [0014](0014-client-rendered-app-served-by-the-server.md) rendered every screen in the browser: an empty page, then the app, then the session, then the data. Issue #238 reopened that to get a faster first screen and faster page switches. The measurements, and how to repeat them, are in [`rendering-measurements.md`](../rendering-measurements.md).

The bar for a second runtime was a gain of at least 500 ms and 25% on the first useful screen, or 300 ms and 25% on a page switch, over the best browser-rendered version, on a mid-range phone on slow 4G. Server rendering gained 490 to 499 ms (37%) on the first visit, about 150 ms on a repeat visit and nothing on page switches. It is at the bar, not clearly above it; the person accepted it as meeting the bar.

## Decision

This replaces ADR 0014.

**Server rendering.** The server renders the first load of a signed-in page with Preact, the same components the browser runs. Signed-out screens stay rendered in the browser. Page switches stay in the browser.

**Muninn in front, Node as its child.** Muninn stays the only thing that listens for browsers. It runs Node as a child process in the same container, over a channel only Muninn can reach. Node only renders: it receives the data of the page, never the session cookie or the CSRF token, and calls nothing.

**Data with the page.** Muninn gathers the session and the first data of the page for the signed-in person and sends them inside the page, as a `<script type="application/json">` block with `<` escaped. Such a page is `no-store`.

**Script after the first paint.** A page that carries markup asks for the app only after it has painted. A page without markup loads the app at once, since it would never paint.

**Without Node.** When Node is missing, fails or is too slow, Muninn sends the page with its data and no markup, and the browser renders it. The site never depends on Node to answer.

**Smaller steps.** Responses are compressed, the app is split by page, and data is kept in memory between pages. By default a page switch shows the last data and refreshes it behind; a change the person makes drops it. A setting kept on the device lets the person ask for always up-to-date data instead. Nothing financial is stored on the device.

**Kept from ADR 0014.** The built app is compiled into the binary behind the cargo feature `web`. Deep links answer the page, `/api` and `/assets` never do, and these routes stay outside the gate. Files under `/assets/` are immutable for a year, other files `no-cache`, API answers `no-store`. The content security policy does not change: a JSON data block is not executed, and every script is a file of the same origin.

Rejected:

- Rendering only in the browser, with the smaller steps: the simpler option, 490 ms slower to the first screen but 700 ms sooner to respond to a tap.
- Node in front of Muninn: 832 ms against 841 ms, but Node would receive the session cookie, the security headers would move into it, and the site would go down with it.
- Node in its own container: as fast as a child process, but self-hosters would run and update two things.
- Data saved on the device: once the data comes with the page it made loading no faster, and it would leave finance data on the phone.
- React Server Components: Preact has none, so it means a rewrite in React. Not measured; with data kept in memory, page switches are already mostly render time.
- HTML rendered in Rust, or a JavaScript engine inside the binary: not measured. The first would rewrite every screen.

## Consequences

- The first screen of a signed-in person shows sooner, and answers taps later: the app starts about 700 ms after it would in the browser-rendered version, and a tap before then does nothing unless it is a link.
- The binary alone still serves Muninn, rendered in the browser. The container adds Node (about 185 MiB).
- Node uses about 150 MB of memory idle and grew to 1.2 GB under sustained load. Capping its heap at 64 or 128 MB held it at 190 to 300 MB, at about four times the processor time per page.
- Code that runs on both sides must not read `location` or device storage when a module loads, and must keep no state between renders: one Node process renders for every user.
- The server needs the person's language and theme to render a page (#89). The browser keeps the device's choice for signed-out screens.
- The CSRF token now arrives inside a page as well as from the API. Other origins cannot read it, and script on the page could already read it.
- The server needs the data of each page it renders, so a new screen adds its data to what the server gathers.
