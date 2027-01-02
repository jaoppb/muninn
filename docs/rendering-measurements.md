# Rendering measurements (#238)

The measurements behind ADR [0019](adr/0019-server-rendered-pages.md), taken on 2027-01-01 with the release binary of 0.2.0 and throwaway prototypes that are not in the repository.

## Conditions

- Host: Xeon E5-2680 v4, 8 processors, 7.7 GiB, Linux; server, browser and network shaper on it.
- Browser: headless Chromium 159, driven over the DevTools protocol; viewport 390x844, pixel ratio 3, mobile.
- Mid-range phone on slow 4G (these decide): processor slowed 4x; a TCP proxy adding 150 ms round trip, 1.6 Mbps down and 750 kbps up, shared by all connections, and one extra round trip for each new connection.
- Not modelled: TCP slow start, TLS, HTTP/2, a real phone.
- Data: one user with test accounts and entries; the month page is the screen measured.

## Definitions

- **First visit**: empty cache, signed in. **Repeat visit**: the same browser again.
- **First useful screen**: the month page painted with its data. For server rendering, the first contentful paint.
- **Interactive**: the app has rendered or hydrated.
- **Switch**: click to the painted page with data.

## Results

Medians in ms, mid-range phone on slow 4G. "7" marks 7 runs; the rest are 21.

| Version | First visit | Interactive | Repeat visit | To accounts, first | Back to month | Accounts again |
|---|---|---|---|---|---|---|
| 0.2.0 as released (7) | 3592 | not measured | 1125 | 253 | 398 | 243 |
| Compressed (7) | 2132 | not measured | 925 | 249 | 381 | 241 |
| and data kept in memory (7) | 2215 | not measured | 933 | 246 | 153 | 38 |
| and data saved on the device (7) | 2199 | not measured | 695 | 252 | 152 | 37 |
| and session and data sent with the page (7) | 1480 | 1416 | 516 | 62 | 153 | 36 |
| and code split by page: best browser-rendered | 1331 | 1265 | 508 | 253 | 148 | 37 |
| Server-rendered, Node in front, script with the page (7) | 1100 to 1112 | 1446 to 1481 | 332 to 344 | 64 | 147 | 39 |
| Server-rendered, Node in front, script after paint | 832 | 1965 | 349 | 250 | 155 | 38 |
| Server-rendered, Muninn in front, script after paint | 841 | 1989 | 361 | 249 | 154 | 38 |
| Same, Node stopped (7) | 1324 | 1262 | 505 | 250 | 154 | 39 |
| Server-rendered with no script at all, the floor (7) | 688 | none | 356 | none | none | none |

- The first visit of 0.2.0 is four steps in a row: the page, then 330 KB of script and 50 KB of style, then the session, then the data.
- The first switch to a page costs its code once it is split, and nothing for data sent with the page.
- The runs after paint with Node in front fall in two groups, about 665 ms and about 840 ms.

## Server side

2000 requests of the signed-in month page, brotli, both layouts rendering the same markup.

| | Node in front | Muninn in front, Node child |
|---|---|---|
| Time per page, one at a time (median) | 19 ms | 21 ms |
| Pages per second, 10 at once | 47 | 80 |
| Processor time per page | about 20 ms | about 20 ms |
| Node memory, idle / under load | 150 MB / 1.1 GB | 143 MB / 1.2 GB |
| Muninn memory | 23 to 31 MB | 23 to 31 MB |
| Node stopped | no answer | page rendered in the browser |

- Heap capped at 64 / 128 MB: 190 / 300 MB after load, 42 to 43 pages per second one at a time, 68 to 70 at once, about four times the processor time.
- Node in a `node:24-slim` container (image 331 MB) on the host network, heap 128 MB: 43 and 71 pages per second, 235 MiB. A bridge network was not measured.
- Sizes: the binary 23 MB, the built web app 700 KB, the Node runtime alone (`nodejs-slim_24` closure) 185 MiB.

## How to repeat

1. Build the release binary with the feature `web`, run it with a scratch database, and create one user with a few accounts and this month's entries.
2. Put a TCP proxy in front that delays and rate-limits each direction as above, and set `MUNINN_PUBLIC_URL` to its address.
3. Start headless Chromium with a remote debugging port. For each run open a new browser context, set the viewport and `Emulation.setCPUThrottlingRate` to 4, and add the session cookie.
4. Before the page's scripts run, install a `MutationObserver` that, once the month title and a known account name are in `main` and no skeleton is left, takes `performance.now()` after two animation frames.
5. Navigate twice (first and repeat visit), then click through to accounts, back and again. Take the median of the runs.
