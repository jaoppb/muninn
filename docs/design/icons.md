# Preset icons

The design note of #128: how bank accounts, credit cards, places, sources and tags get an icon, and how entry forms pick them. The decision is [ADR 0016](../adr/0016-preset-icons-picked-not-typed.md); this note holds the detail its follow-up issues build from: #140 (the catalogue, tags, places and sources), #141 (search), #142 (bank accounts), #143 (credit cards), #144 (web icon and picker), #145 (entry form), #146 (web accounts) and #147 (colour). The screens are drawn in Figma first (#129, ADR [0008](../adr/0008-figma-before-code.md)), and Figma wins on anything visual.

## 1. Icon set

**Set.** [Lucide](https://lucide.dev), ISC licence; the icons it derives from Feather are MIT. Its grid and rounded strokes match the app's own icons: at 20px with Lucide's stroke width of 2, the line is about 1.7px, against 1.6px for the `Icon/*` components of #127. Those interface icons stay as they are; Lucide draws only what this note lists.

**Shipping.** An npm dependency (`lucide-preact`, which accepts the Preact 11 in use) at an exact version, imported icon by icon, so the build keeps only the curated ones. Self-hosted, no CDN. Both licence notices ship with the app.

**Keys.** A catalogue key is Muninn's own kebab-case name, mapped to a Lucide icon in one web file, so a rename upstream never changes a stored key. The Lucide names below exist in version 1.96.0. One catalogue serves every kind: any key is valid on any kind, and the groups only order and filter the picker, the kind's own group first.

**Kind defaults.** An item with no icon draws the default of its kind:

| Kind | Default | Own group |
|------|---------|-----------|
| Bank account | `bank` | `money` |
| Credit card | `card` | `money` |
| Place | `store` | `places` |
| Source | `payer` | `people` |
| Tag | `tag` | `general` |

### `money`: Money and banks (15)

| Key | Lucide icon |
|-----|-------------|
| `bank` | `landmark` |
| `wallet` | `wallet` |
| `savings` | `piggy-bank` |
| `cash` | `banknote` |
| `coins` | `coins` |
| `payer` | `hand-coins` |
| `dollar` | `circle-dollar-sign` |
| `card` | `credit-card` |
| `vault` | `vault` |
| `investment` | `trending-up` |
| `chart` | `chart-line` |
| `receipt` | `receipt` |
| `percent` | `percent` |
| `crypto` | `bitcoin` |
| `exchange` | `arrow-left-right` |

### `places`: Shops and places (19)

| Key | Lucide icon |
|-----|-------------|
| `store` | `store` |
| `supermarket` | `shopping-cart` |
| `shopping` | `shopping-bag` |
| `restaurant` | `utensils` |
| `cafe` | `coffee` |
| `bakery` | `croissant` |
| `fast-food` | `hamburger` |
| `bar` | `beer` |
| `fuel` | `fuel` |
| `car` | `car` |
| `bus` | `bus` |
| `train` | `train-front` |
| `plane` | `plane` |
| `home` | `house` |
| `hospital` | `hospital` |
| `pharmacy` | `pill` |
| `gym` | `dumbbell` |
| `school` | `graduation-cap` |
| `hotel` | `bed` |

### `people`: People and payers (10)

| Key | Lucide icon |
|-----|-------------|
| `person` | `user` |
| `people` | `users` |
| `child` | `baby` |
| `family` | `house-heart` |
| `work` | `briefcase` |
| `company` | `building-2` |
| `industry` | `factory` |
| `partner` | `handshake` |
| `care` | `heart-handshake` |
| `government` | `university` |

### `general`: General (19)

| Key | Lucide icon |
|-----|-------------|
| `tag` | `tag` |
| `heart` | `heart` |
| `star` | `star` |
| `gift` | `gift` |
| `book` | `book-open` |
| `games` | `gamepad-2` |
| `music` | `music` |
| `movies` | `film` |
| `tv` | `tv` |
| `phone` | `smartphone` |
| `internet` | `wifi` |
| `energy` | `zap` |
| `water` | `droplet` |
| `gas` | `flame` |
| `repairs` | `wrench` |
| `clothing` | `shirt` |
| `pet` | `paw-print` |
| `travel` | `tree-palm` |
| `recurring` | `repeat` |

### `brands`: held logos (24)

Held by Muninn in `web/public/brands` and drawn in their own colours, on a rounded square tile. The first nine are the logos of v0.1.0; #160 added the other known banks of #154, each taken from the bank's own site. All are trademarks of their owners, shown only to identify them; their sources are recorded in the pull requests (#131, #160). The aliases are those of `web/src/components/shared/brand-aliases.ts`. The upcasters' copy (section 2) is frozen with the nine of v0.1.0.

| Key | Aliases, normalized |
|-----|---------------------|
| `brand-banco-do-brasil` | banco do brasil, bb |
| `brand-banco-pan` | pan, banco pan |
| `brand-banrisul` | banrisul |
| `brand-bradesco` | bradesco, banco bradesco |
| `brand-btg-pactual` | btg, btg pactual |
| `brand-c6` | c6, c6 bank |
| `brand-caixa` | caixa, caixa economica federal |
| `brand-flash` | flash |
| `brand-icloud` | icloud |
| `brand-inter` | inter, banco inter |
| `brand-itau` | itau, banco itau, itau unibanco |
| `brand-mercado-pago` | mercado pago |
| `brand-neon` | neon, banco neon |
| `brand-netflix` | netflix |
| `brand-nubank` | nubank, nu, nu bank |
| `brand-pagbank` | pagbank, pagseguro |
| `brand-picpay` | picpay |
| `brand-safra` | safra, banco safra |
| `brand-santander` | santander, banco santander |
| `brand-sicoob` | sicoob |
| `brand-sicredi` | sicredi |
| `brand-spotify` | spotify |
| `brand-wise` | wise, transferwise |
| `brand-xp` | xp, xp investimentos |

## 2. Model and events

**Value object.** `Icon` lives in `crates/core`, over the closed catalogue above. It is never a URL or an uploaded file. The domain validates it: an unknown key answers 422 `unknown_icon`, and the OpenAPI enum gives the web app its type.

**Optional.** Unset is `icon: null` in the API and absent in events. No name is matched at display time and there is no letter tile.

**Released keys are forever.** A key is never removed or renamed, and its drawing may change. A retired key is no longer offered by the picker but is still decoded and drawn. A brand taken down keeps its key and loses its drawing.

**Events.**

| Kind | Creation event | Change event |
|------|----------------|--------------|
| Tag | `entries.TagCreated` version 2 | `entries.TagIconChanged` |
| Place | `entries.PlaceCreated` version 2 | `entries.PlaceIconChanged` |
| Source | `entries.SourceCreated` version 2 | `entries.SourceIconChanged` |
| Bank account | `accounts.BankAccountOpened` version 2 | `accounts.BankAccountIconChanged` |
| Credit card | `cards.CreditCardRegistered` version 1, amended before its release | `cards.CreditCardIconChanged` |

The card event is not released yet, so it takes the optional icon in place, with no version 2 and no upcaster. That has to merge before v0.2.0 is released.

**Existing items.** No event is written at upgrade. The upcaster of a version 1 creation event gives the brand key whose alias matches the stored name (the institution, for a bank account), compared with the name normalization of #14, else no icon. Its copy of the alias table is frozen in the codec forever; `accounts` and `entries` are isolated from each other, so each is bound by it.

**Read models.** A SQL migration per slice adds the column. The `entries` item tables are filled by a replay, not by the migration: the upcaster matches the name an item was created with, which a renamed item no longer has in its table and SQL cannot read from the encrypted event. So the tag, place and source read models have a new revision, and upgrading needs `muninn read-models rebuild --all`. The bank account table is filled the same way (#142), with no SQL backfill: `lower()` in SQLite folds ASCII only, and a replay gives `Itaú` its brand. The month view answers the icons of its account, tag and card rows, so `reports.months` has a new revision too.

**Colour** sits beside the icon (#147): an optional `color`, a stable key of a closed palette in `crates/core`, never a hex value, on every kind above and on banks. The keys are `red`, `orange`, `amber`, `green`, `teal`, `blue`, `purple` and `pink`; a released key is never removed or renamed. It is carried by the same creation events, which were unreleased when it was added, and changed by `…ColorChanged` events (`banks.BankColorChanged` included) through `PUT /{collection}/{id}/color`, which takes `{color}` and the version seen in `If-Match`. An unknown key answers 422 `unknown_color`, and every answer that has `icon` has `color`.

It tints non-brand glyphs and tag chips only: a brand logo is never recoloured, though the chip of a tag with a brand icon is tinted. An account or card without its own icon shows its bank's, in its own colour or else the bank's. Upgrading needs `muninn read-models rebuild --all`.

## 3. Picking, not typing

**Entry form.** The pickers list the active items with icon and name, and search them. Nothing is created by typing alone: a typed name that matches nothing shows a `Create "name"` row, which opens a small dialog with the name filled in and the icon picker, then returns to the entry with the new item chosen.

**Brand suggestion.** When the name of a new item, or of an item with no icon being edited, matches a brand alias (the bank for an account, the bank for a card), the picker preselects that brand. The person can change it, and it never replaces a chosen icon. The web app's alias list may grow; only the upcasters' copy is frozen.

**API** (ADR [0017](../adr/0017-every-change-has-its-own-address.md)):

- `icon` is optional on creation and present, as a key or `null`, on every tag, place, source, bank account and credit card.
- `PUT /{collection}/{id}/icon` takes `{icon}` and the version seen in `If-Match`; `null` clears it. As with rename, the same icon answers 200 with no event, and an archived item can change its icon.
- `GET /tags`, `/places` and `/sources` take `?search=`, matching part of the normalized name, beside `archived`, `limit` and `cursor`.
- The entry API does not change: an entry already refers to its place, source and tags by id.

**Management screens.** An existing tag, place or source changes its icon in the screens of #71 and #117, which move to v0.2.0. Accounts and cards change it in their own dialogs.

**Names already stored** are the existing items. They keep their names and get the matched brand or the kind default.

## 4. Accessibility and localization

- An item's icon is decorative (`aria-hidden`). The name is always written beside it and is the accessible label (WCAG 2.2 AA).
- Every key has, in `en` and `pt-BR`, a name, which labels its picker option, and a list of search words. Search matches both in the current language, ignoring case and accents. Brand names are never translated.
- The picker is a searchable grid usable by keyboard, offers "Default" to clear the icon, and never shows the selection by colour alone.
- A check (`just web-i18n-check` or a recipe beside it) fails when a catalogue key lacks a drawing, a name or search words in either language.

## 5. Payment methods

A fixed icon per method, mapped in the web app only: no API field, no choice, and not part of the catalogue. The method's name is always written beside it.

| Method | Drawing |
|--------|---------|
| Pix | the official Pix symbol, a Muninn-held asset in `web/public/brands` |
| boleto | Lucide `barcode` |
| Debit | Lucide `wallet-cards` |
| Cash | Lucide `banknote` |
| TED | Lucide `arrow-left-right` |
| Payroll | Lucide `briefcase-business` |

The `credit_card` method that #37 adds is not decided here.

**The Pix mark** is a trademark of the Central Bank of Brazil. Its [brand manual](https://www.bcb.gov.br/content/estabilidadefinanceira/pix/Regulamento_Pix/I_manual_uso_marca_pix.pdf) (version 1.6, 14 May 2025) lets an interface that uses icons show the symbol alone, on these terms, which #129 and #144 keep:

- Use the files the Central Bank provides; never redraw it, and take the outline version only from those files.
- Draw it at 24px or more. The app's other icons are 20px, so a row of payment methods has to be drawn at 24px.
- Colour it Pix green (`#77B6A8`) or black, or white on a dark surface. The manual also allows an application's predominant hue in some placements; this note does not rely on it.
- No gradient, shadow, effect or distortion, and keep its clear area.
- Beside other payment brands, give it the same proportions.

## Risks

- A Lucide update can redraw an icon away from the approved frames. The exact pin and the review of each update are the guard.
- Brand logos and the Pix mark are trademarks of their owners.
