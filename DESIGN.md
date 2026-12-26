---
name: Muninn
description: A calm ledger for personal money
colors:
  bg-page: "#f5f5f3"
  bg-page-dark: "#101012"
  bg-surface: "#ffffff"
  bg-surface-dark: "#1b1b1f"
  bg-subtle: "#ececea"
  bg-subtle-dark: "#29292d"
  bg-inverse: "#1b1b1f"
  bg-inverse-dark: "#ececea"
  text-primary: "#1b1b1f"
  text-primary-dark: "#f5f5f3"
  text-secondary: "#55555a"
  text-secondary-dark: "#c6c6c3"
  text-inverse: "#ffffff"
  text-inverse-dark: "#1b1b1f"
  border-default: "#e2e2de"
  border-default-dark: "#29292d"
  border-control: "#737378"
  border-control-dark: "#8d8d91"
  accent-solid: "#f2b322"
  accent-solid-dark: "#f5bd3d"
  accent-hover: "#e0a11a"
  accent-hover-dark: "#f9d072"
  accent-on: "#101012"
  accent-on-dark: "#101012"
  accent-text: "#7a5200"
  accent-text-dark: "#f5bd3d"
  accent-subtle: "#fdf0cf"
  accent-subtle-dark: "#3a2c0c"
  accent-graphic: "#b57c00"
  accent-graphic-dark: "#f5bd3d"
  money-income: "#17713b"
  money-income-dark: "#5cd68a"
  money-expense: "#1b1b1f"
  money-expense-dark: "#f5f5f3"
  success-subtle: "#def4e5"
  success-subtle-dark: "#10321f"
  danger-solid: "#b3261e"
  danger-solid-dark: "#f58a8a"
  danger-hover: "#8f1d17"
  danger-hover-dark: "#f9b0b0"
  danger-on: "#ffffff"
  danger-on-dark: "#101012"
  danger-subtle: "#fce5e5"
  danger-subtle-dark: "#3d1716"
  theme-light-bg: "#ffffff"
  theme-light-bg-dark: "#29292d"
  theme-light-border: "#737378"
  theme-light-border-dark: "#29292d"
  theme-light-text: "#1b1b1f"
  theme-light-text-dark: "#c6c6c3"
  theme-dark-bg: "#ececea"
  theme-dark-bg-dark: "#1b1b1f"
  theme-dark-border: "#ececea"
  theme-dark-border-dark: "#8d8d91"
  theme-dark-text: "#55555a"
  theme-dark-text-dark: "#f5f5f3"
  overlay: "#10101280"
  overlay-dark: "#000000b2"
  tint-red-bg: "#fbdcd3"
  tint-red-bg-dark: "#431c12"
  tint-red-fg: "#9a3216"
  tint-red-fg-dark: "#ff9d84"
  tint-orange-bg: "#ffe3c2"
  tint-orange-bg-dark: "#3d2405"
  tint-orange-fg: "#864700"
  tint-orange-fg-dark: "#ffb266"
  tint-amber-bg: "#f3edb0"
  tint-amber-bg-dark: "#332f05"
  tint-amber-fg: "#625800"
  tint-amber-fg-dark: "#e3d35a"
  tint-green-bg: "#e2efbf"
  tint-green-bg-dark: "#233209"
  tint-green-fg: "#446208"
  tint-green-fg-dark: "#b3d96b"
  tint-teal-bg: "#cdf0ec"
  tint-teal-bg-dark: "#06322f"
  tint-teal-fg: "#0b5e58"
  tint-teal-fg-dark: "#5fd6cb"
  tint-blue-bg: "#dbe9fd"
  tint-blue-bg-dark: "#102a4d"
  tint-blue-fg: "#1c529f"
  tint-blue-fg-dark: "#8fbcff"
  tint-purple-bg: "#eadffc"
  tint-purple-bg-dark: "#2a1b4a"
  tint-purple-fg: "#5f31a3"
  tint-purple-fg-dark: "#c2a5ff"
  tint-pink-bg: "#fcdfee"
  tint-pink-bg-dark: "#43122e"
  tint-pink-fg: "#951d63"
  tint-pink-fg-dark: "#ff96c8"
typography:
  display:
    fontFamily: "Familjen Grotesk"
    fontSize: "32px"
    fontWeight: 600
    lineHeight: "40px"
    letterSpacing: "-0.02em"
  title:
    fontFamily: "Familjen Grotesk"
    fontSize: "20px"
    fontWeight: 600
    lineHeight: "28px"
    letterSpacing: "-0.01em"
  body:
    fontFamily: "Inter"
    fontSize: "14px"
    fontWeight: 400
    lineHeight: "20px"
    letterSpacing: "0em"
  body-strong:
    fontFamily: "Inter"
    fontSize: "14px"
    fontWeight: 500
    lineHeight: "20px"
    letterSpacing: "0em"
  label:
    fontFamily: "Inter"
    fontSize: "12px"
    fontWeight: 500
    lineHeight: "16px"
    letterSpacing: "0em"
  amount:
    fontFamily: "Familjen Grotesk"
    fontSize: "15px"
    fontWeight: 500
    lineHeight: "20px"
    letterSpacing: "0em"
    fontFeature: "tnum"
  amount-large:
    fontFamily: "Familjen Grotesk"
    fontSize: "28px"
    fontWeight: 600
    lineHeight: "36px"
    letterSpacing: "-0.01em"
    fontFeature: "tnum"
rounded:
  sm: "6px"
  md: "8px"
  lg: "12px"
  full: "999px"
spacing:
  "1": "4px"
  "2": "8px"
  "3": "12px"
  "4": "16px"
  "6": "24px"
  "8": "32px"
  "12": "48px"
components:
  button-primary:
    backgroundColor: "{colors.accent-solid}"
    textColor: "{colors.accent-on}"
    rounded: "{rounded.md}"
    height: "40px"
    padding: "0 16px"
    typography: "{typography.body-strong}"
  button-primary-hover:
    backgroundColor: "{colors.accent-hover}"
  button-secondary:
    backgroundColor: "{colors.bg-surface}"
    textColor: "{colors.text-primary}"
    rounded: "{rounded.md}"
    height: "40px"
    padding: "0 16px"
    typography: "{typography.body-strong}"
  button-secondary-hover:
    backgroundColor: "{colors.bg-subtle}"
  button-ghost:
    textColor: "{colors.accent-text}"
    rounded: "{rounded.md}"
    height: "40px"
    padding: "0 16px"
    typography: "{typography.body-strong}"
  button-ghost-hover:
    backgroundColor: "{colors.accent-subtle}"
  button-danger:
    backgroundColor: "{colors.danger-solid}"
    textColor: "{colors.danger-on}"
    rounded: "{rounded.md}"
    height: "40px"
    padding: "0 16px"
    typography: "{typography.body-strong}"
  button-danger-hover:
    backgroundColor: "{colors.danger-hover}"
  input:
    backgroundColor: "{colors.bg-surface}"
    textColor: "{colors.text-primary}"
    rounded: "{rounded.md}"
    height: "40px"
    padding: "0 12px"
    typography: "{typography.body}"
  input-disabled:
    backgroundColor: "{colors.bg-subtle}"
  tag-chip:
    backgroundColor: "{colors.bg-subtle}"
    textColor: "{colors.text-primary}"
    rounded: "{rounded.full}"
    height: "24px"
    typography: "{typography.label}"
  tag-chip-selected:
    backgroundColor: "{colors.accent-subtle}"
    textColor: "{colors.accent-text}"
  card:
    backgroundColor: "{colors.bg-surface}"
    rounded: "{rounded.lg}"
    padding: "{spacing.4}"
  dialog:
    backgroundColor: "{colors.bg-surface}"
    rounded: "{rounded.lg}"
    padding: "{spacing.6}"
    width: "480px"
  toast:
    backgroundColor: "{colors.bg-inverse}"
    textColor: "{colors.text-inverse}"
    rounded: "{rounded.md}"
    padding: "12px 16px"
---

# Design System: Muninn

The design source of truth is [Muninn in Figma](https://www.figma.com/design/7j1ggkeZY1LmCKRiBYrmq1) (ADR 0008). This file mirrors it: when the two disagree, Figma wins and this file is regenerated with `impeccable document`, never edited by hand. The web app generates its Tailwind theme from the export of the Figma variables in [`web/design/figma-tokens.json`](web/design/figma-tokens.json), and `just web-check` fails when that export, the generated CSS and the frontmatter here disagree. [`docs/design/figma.md`](docs/design/figma.md) records the same nodes with the component list and the states of each screen.

Colour keys are the Figma `Color` variables without the `color/` prefix and with `/` written as `-`: `<name>` is the Light mode and `<name>-dark` is the Dark mode. A variable that aliases another resolves in the same mode. Spacing and radius keys are the `Size` variables `space/*` and `radius/*`. Screen copy lives in the `Strings` variables (`en`, `pt-BR`).

## Figma nodes

To open a node, add `?node-id=` to the file link with the colon replaced by a hyphen.

Pages: Cover `0:1`, Brand `58:2`, Foundations `7:70`, Components `7:71`, Access `7:72`, Bank accounts `7:73`, Add entry `7:74`, Entries `7:75`, Month `7:76`, Cards `100:15346`.

Screen frames, each state as `1440` then `390` wide:

- **Sign up** (section `16:13`): setup token `16:14` `16:37`; setup token wrong `16:80` `16:103`; default `16:146` `16:164`; submitting `16:236` `16:257`; field errors `16:295` `16:313`; throttled `16:349` `16:372`; server error `16:414` `16:436`; registration closed `16:478` `16:486`.
- **Sign in** (section `16:508`): default `16:509` `16:527`; submitting `16:599` `16:619`; field errors `16:657` `16:675`; wrong credentials `16:711` `16:733`; throttled `16:775` `16:797`; server error `16:839` `16:861`; session ended `16:903` `16:926`.
- **Sign out** (section `16:968`): menu open `16:969` `16:1036`; signing out `16:1155` `16:1218`; failed `16:1297` `16:1361`; signed out `16:1443` `16:1465`.
- **Accounts list** (section `24:1406`): default `24:1407` `24:1477`; loading `24:1549` `24:1590`; empty `24:1629` `24:1661`; error `24:1691` `24:1723`; card menu `24:1753` `24:1824`; archived card menu `24:1901` `24:1972`; opened toast `24:2049` `24:2120`.
- **Open account** (section `24:2197`): pristine `24:2198` `24:2306`; submitting `24:2350` `24:2461`; field errors `24:2508` `24:2616`; server error `24:2660` `24:2772`.
- **Rename account** (section `24:2820`): pristine `24:2821` `24:2904`; submitting `24:2923` `24:3009`; field error `24:3031` `24:3114`; server error `24:3133` `24:3220`.
- **Archive account** (section `24:3243`): confirm `24:3244` `24:3324`; submitting `24:3340` `24:3422`; server error `24:3440` `24:3524`.
- **Add expense** (section `29:29`): pristine `29:30` `29:148`; filled `29:203` `29:328`; place create `31:2131` `31:2154`; tag create `29:392` `29:524`; date picker `29:595` `212:123877`; loading `29:2546` `29:2660`; submitting `29:1102` `29:1223`; field errors `29:1289` `29:1396`; server error `29:1450` `29:1571`; saved and add another `29:1639` `29:1751`; no account `29:1810` `29:1878`; payment method open `140:11424` `215:122981`; paid with open `105:5730` `212:123607`; card, one payment `105:5967` `105:6113`; card, 3 installments `105:6185` `105:6333`; no card `140:10873` `140:11009`.
- **Add transfer** (section `29:29`): pristine `140:9730` `140:9850`; filled `140:9931` `140:10074`; submitting `140:10178` `140:10321`; field errors `140:10425` `140:10541`; server error `140:10618` `140:10765`.
- **Add income** (section `29:1894`): pristine `29:1895` `29:2001`; filled `29:2055` `29:2161`; source create `31:2463` `31:2486`; field errors `29:2215` `29:2321`; saved and add another `29:2375` `29:2486`; payment method open `212:38479` `212:38655`.
- **Entries list** (section `33:2`): default `33:3` `33:135`; loading `33:234` `33:335`; empty `33:395` `33:466`; no matches `33:504` `33:573`; error `33:611` `33:682`; showing voided `33:720` `33:858`; row menu `33:961` `33:1085`; amended toast `33:1176` `33:1301`; voided toast `33:1392` `33:1531`.
- **Filters** (section `33:1636`): narrow sheet n/a `33:1637`.
- **Amend entry** (section `33:1682`): prefilled `33:1683` `33:1874`; submitting `33:1935` `33:2120`; field errors `33:2184` `33:2363`; server error `33:2424` `33:2607`.
- **Void entry** (section `33:2672`): confirm `33:2673` `33:2806`; submitting `33:2822` `33:2958`; server error `33:2976` `33:3113`.
- **Create item and brand suggestion** (section `134:33104`, Add entry page): default `134:33105` `134:33156`; picker open `134:33183` `134:33505`; brand suggested `134:33804` `134:33930`; tag with colour `134:34033` `134:34358`; name in use `134:34660` `134:34711`; submitting `134:34738` `134:34793`.
- **Transfers** (section `140:20476`, Entries page): default `140:20477` `140:20735`; loading `140:20947` `140:21069`; empty `140:21141` `140:21233`; error `140:21285` `140:21376`; row menu `140:21427` `140:21685`; voided toast `140:21897` `140:22198`; amend `140:22735` `140:22865`; amend, field errors `140:22946` `140:23073`; amend, server error `140:23151` `140:23285`; void confirm `140:23370` `140:23434`.
- **Month** (section `35:155`): default `35:156` `35:267`; income by tag `35:399` `35:486`; previous month `35:594` `35:705`; two currencies `35:837` `35:963`; loading `35:1110` `35:1197`; empty month `35:1261` `35:1300`; no account yet `35:1342` `35:1381`; error `35:1423` `35:1462`; Nubank selected `100:14155` `100:14479`; nothing due `106:6369` `106:6689`; no card yet `106:7014` `106:7323`.
- **Cards** (section `93:4510`): default `93:4511` `94:4846`; statement closed `94:4632` `94:4916`; pay statement `95:5132` `95:5228`; add card `96:5799` `95:5426`; empty `95:5537` `95:5620`; error `95:5703` `95:5785`; loading `96:5824` `96:5942`; default, Light, en `96:6034` `96:6075`; empty statement `104:4406` `104:4912`.
- **Edit and archive card** (section `108:1745`): edit card `104:5239` `104:5411`; edit card, field error `104:5486` `104:5639`; archive confirm `104:4742` `104:5224`; archived card `104:4572` `104:5064`.
- **Statements and banks** (section `140:28107`, Cards page): partly paid `140:28108` `140:28354`; carried balance `140:28590` `140:28858`; pay part `140:29112` `140:29231`; pay error `140:29275` `140:29375`; change due date `140:29400` `140:29513`; add card, bank picker `140:30096` `140:30267`; new bank `140:30395` `140:30583`.
- **Statement payments** (section `187:34378`, Cards page): partly paid `187:34379` `187:34767`; carried `187:35137` `187:35525`; row menu `187:35895` `187:36291`; void confirm `187:36669` `187:37078`; void with a carry `187:37095` `187:37500`; void submitting `187:37517` `187:37926`; void refused `187:37943` `187:38356`; voided toast `187:38377` `187:38770`.

## Overview

**Creative North Star: "Calm ledger"**

A quiet, legible record of money, watched over by Muninn, Odin's raven of memory. Warm neutral greys carry the interface, one gold marks what can be acted on, green colours income and red is kept for trouble. Density is medium: tables and lists at the wide width, stacked rows and bottom sheets at the narrow one.

**Key Characteristics:**

- Neutral surfaces with a single gold accent.
- Familjen Grotesk for titles and money, Inter for the rest, with tabular figures for money.
- The raven: a mark with a gold coin, large and counterchanged on the signed-out screens.
- Flat: borders and tonal layers, no shadows.
- One component set in Light and Dark, `en` and `pt-BR`.

## Colors

Warm neutral greys with one gold accent and semantic colours for money and feedback.

### Primary

- **Gold** (`accent-solid`, `accent-hover`, `accent-on`): the primary button, the selected calendar day and the panel of the signed-out screens. Text on it is `accent-on`, near black, in both modes.
- **Graphic gold** (`accent-graphic`): what must be seen against a surface without text on it: focus outlines, breakdown bars, today in the calendar and the coin of the logo.
- **Gold text and tint** (`accent-text`, `accent-subtle`): links, ghost buttons, the current navigation item, selected tags and highlighted options.

### Neutral

- **Page, surface and subtle** (`bg-page`, `bg-surface`, `bg-subtle`): the page; cards, bars and dialogs; chips, letter marks, table headers, tracks, informational alerts and disabled or archived surfaces.
- **Text** (`text-primary`, `text-secondary`): content and field labels; placeholders, column headings and supporting text.
- **Borders** (`border-default` for cards and dividers, `border-control` for inputs, secondary buttons and menus).
- **Inverse** (`bg-inverse`, `text-inverse`): toasts.

### Item tints

Eight tints a person may give a bank, bank account, credit card, place, source or tag: red, orange, amber, green, teal, blue, purple and pink. Each is a soft fill (`tint-<name>-bg`) with a strong foreground (`tint-<name>-fg`) for the glyph and the chip text, deep fill and pale foreground in Dark. They tint item tiles, item glyphs and tag chips only, never a brand logo, a control, money or feedback; a selected chip stays gold. No tint is the default: a `bg-subtle` tile with a `text-primary` glyph. An account or card without its own icon shows its bank's, in its own tint or else the bank's.

### Money and feedback

- **Income** (`money-income`) is green. **Expense** (`money-expense`) is the primary text colour; the minus sign carries it.
- **Danger** (`danger-solid`, `danger-hover`, `danger-on`, `danger-subtle`): errors and destructive actions.
- `success-subtle` is defined for success surfaces.

### Theme previews

The `theme-light-*` and `theme-dark-*` colours paint the theme choices of the user menu.

### Named Rules

**The One Accent Rule.** Gold is the only accent hue; do not add another. The item tints are identity, not accent: a person chooses them for their own items, and nothing else in the interface uses them. Brand logos keep their own colours and are never used as interface colour.

**The Money Colour Rule.** Green means income. An expense is written in the text colour with its sign.

## Typography

**Display font:** Familjen Grotesk, falling back to `system-ui, sans-serif`, for `display`, `title`, `amount` and `amount-large`. **Body and label font:** Inter, with the same fallback, for `body`, `body-strong` and `label`. The web app serves both itself.

### Hierarchy

- **Display** (600, 32px/40px, -0.02em): the titles of the signed-out screens.
- **Title** (600, 20px/28px, -0.01em): page, dialog and card titles, the wordmark and letter marks.
- **Body** (400, 14px/20px) and **Body strong** (500): content, and buttons and names.
- **Label** (500, 12px/16px): field labels, hints and column headings.
- **Amount** (500, 15px/20px) and **Amount large** (600, 28px/36px, -0.01em): money.

### Named Rules

**The Tabular Money Rule.** Every amount uses tabular figures (`tnum`).

## Layout

Frames are drawn at 1440px and 390px; Figma defines no intermediate breakpoint. The wide layout has a 232px sidebar with an always-visible Add button. The narrow layout has a top bar and a 64px bottom bar. Spacing uses the `4` to `48`px scale: 16px inside cards, 24px inside dialogs (16px inside a sheet, except the item dialogs), 48px above and below the content of a state panel. Portuguese copy is longer than English, so layouts are checked in both.

## Elevation & Depth

No shadows. Depth comes from the page, surface and subtle tones, 1px borders, and the overlay behind dialogs.

## Shapes

Gently rounded: 6px for segments inside a control, 8px for buttons, inputs, the calendar, action menus, alerts and toasts, 12px for cards, panels, dialogs and the user menu, fully round for chips and bars. The narrow dialog is a bottom sheet: full width, 12px top corners, square bottom corners.

## Components

Components are built from scratch in Figma and grouped by Atomic Design layer: atoms `13:89`, molecules `13:90`, organisms `13:91`.

### Buttons

Primary, secondary, ghost and danger, 40px high. Try again is always primary, in state panels and inline. Each has default, hover, focus (2px `accent-graphic` outline), disabled (45% opacity) and loading states. Icon buttons are 32px, or 44px for touch.

### Popups

Menus, the calendar and the lists lie over the page or dialog, whole: they never change its height or its scrolling and are never cut off by it. A popup opens below its button, or above when only there does it fit; when neither fits, a list shrinks and scrolls, and the calendar and menus move inside the window. It follows its button on scroll and closes once the button is out of sight. Below 768px the calendar, the row menu (`Action menu` `Layout=Sheet`, `215:2614`) and the open list of an icon select (`212:123607`, `215:122981`) or of a multiple choice (`51:2609`) are bottom sheets, over a dialog's own sheet when opened from one. The search lists of places, sources and tags stay by their input. Each sheet has the header of a dialog sheet, a title (the row's name or the field's label) and a 44px close button, and targets at least 44px high; Escape and a press outside close it too.

List options are flat rows with small corners (6px). Under the pointer, an option or a whole multiple-choice row takes `bg-subtle` with no outline; a touch leaves none. The option the arrow keys reached has an `accent-subtle` fill and a 2px `accent-graphic` outline, keeps them under the pointer, and stays in view in a list that scrolls. The chosen option of a method or account select ends with a check, so it never rests on colour. The chevron of a search field (bank, place, source, tag) opens and closes its list and keeps the focus and the typed text.

### Chips

Tag chips are 24px pills with a 14px glyph before the name (`tag` when none is chosen): default, removable and selected. A tinted chip takes the tint fill and foreground, a brand logo in it keeping its own colours; a selected chip stays `accent-subtle` with `accent-text`.

### Cards / Containers

Surface background, 1px `border-default`, 12px radius. Stat cards, account cards and skeletons (loading) have 16px padding; state panels (empty and error) have 48px by 24px. An archived account card uses `bg-subtle` and `text-secondary`.

### Inputs / Fields

A label above a 40px control with 12px side padding and a 1px `border-control` outline. Focus is a 2px `accent-graphic` outline, error a 2px `danger-solid` outline with a message below, disabled a `bg-subtle` fill. Money input, select, date picker, tag picker and entity picker (place, source) share this anatomy. The tag and entity pickers search and pick existing items, each shown with its icon and name. A typed name that matches nothing shows a `Create "name"` row, which opens a create dialog with the name filled in and the icon picker; nothing is created by typing alone. An account or card chosen in a select shows its icon before the name. A bank account or card picks its bank in the same way as a place; a card may also pick its product, which paints the card face, and give its last 4 digits. An expense picks the payment method first, then the card or the bank account; a card purchase has an installments select with a preview.

### Navigation

Sidebar (wide) and bottom bar (narrow) with Month, Entries, Accounts and Cards. The sidebar also has Organize; on narrow it is reached from the user menu and the bottom bar highlights nothing. Entries has two tabs, Entries and Transfers, drawn with the segmented toggle, and Organize has Tags, drawn the same way. The current sidebar item has an `accent-subtle` fill. The user menu holds language, theme and sign-out, plus Organize on narrow.

Managed items (Organize) are 64px rows with the item icon, the name and a menu (Rename, Change icon, Archive or Unarchive), active ones A to Z and archived ones in their own section on `bg-subtle`.

### Dialogs and feedback

Dialogs are 480px wide with a header and an action row; the card dialogs are 816px, with the preview, bank and card picker in one column and the fields and action in the other. On narrow every dialog is a bottom sheet over the dimmed page: it is as tall as its content, so its actions are within reach of the thumb, and they span its width. A sheet stops 48px below the top of the screen; longer content scrolls inside it. A notification shown over a sheet is at the top, clear of the actions. Add entry is one dialog with an Expense/Income/Transfer segmented toggle, "Save" and "Save and add another". Toasts use the inverse colours; alerts are tinted (`danger-subtle` for errors, `bg-subtle` for information).

### Entry rows

Table rows under a header when wide, stacked rows when narrow, each as expense, income or voided, and as a transfer showing the source and destination accounts. A statement lists narrow rows at both widths, with the balance carried from the previous statement as its own row.

### Statements and month

A statement shows its status (`Statement status` `138:6589`: open, closed, partly paid, paid), then its dates with a "Change due date" link (`Statement dates` `138:6590`). Paying part of it asks for the amount carried to the next statement, with interest. Its payments are listed below the purchases, and only when it has one; each is voided from its row menu after a confirmation. The month view adds a Spent / Left the accounts toggle and blocks by card, by payment method and of transfers, beside the earlier ones.

### Logo and marks

The logo is the raven with a gold coin (Brand page `58:2`): a lockup with the wordmark in the sidebar, the mark alone on empty states and a gold tile as the favicon.

### Item icons

Every bank account, credit card, place, source and tag is shown with an icon and its written name; there is no letter tile. The `Item icon` tile (`65:1065`) is 40, 30, 20 or 16px: a Lucide glyph on `bg-subtle`, or a brand logo on its own colours for Nubank, Itaú, Inter, Banco do Brasil, Bradesco, Flash, Netflix, Spotify and iCloud. The glyphs are components on the Components page (`130:829`), grouped as money, places, people and general; with no icon chosen an account draws `bank`, a card `card`, a place `store`, a source `payer` and a tag `tag`. The icon is decorative: the name is the label. A card face stays as drawn, and the card's icon shows where the card is an icon and a name.

The interface icons (`Icon/*`) are a separate set and do not change.

### Icon picker

A 40px `Icon field` button (`131:515`) beside the name field, in the create, account and card dialogs, opens the `Icon picker` (`131:1656`): a popover at 1440, a sheet at 390. It holds a search field, the row of tint swatches (`131:581`, no tint first, a radio group under the label Colour), a Default option that clears the icon, and a scrolling grid in named groups, the kind's own group first. The selected glyph has a gold border and a check badge, the selected swatch a ring and a check: selection is never colour alone. A matching brand is preselected under Suggested. The change-icon dialog (`131:2252`) holds the same panel. In management screens an item is an `Item row` (`131:1673`): icon, name and action menu.

### Payment methods

A fixed icon per method, always beside its name (`Payment icon` `131:599`, `Payment option` `131:627`): the official Pix symbol, and Lucide `barcode` (boleto), `wallet-cards` (debit), `banknote` (cash), `arrow-left-right` (TED), `credit-card` and `briefcase-business` (payroll, incomes only), all 24px. An income's method reads "Not informed" until one is chosen: that option has no icon, and its name lines up with the others in the open list. The Pix symbol comes from the Central Bank's brand manual: never redraw it or add effects, keep it at 24px or more, in its own green, black or, on dark surfaces, white.

### Signed-out screens

A gold panel with the raven, beside the form from 768px up and above it below (`Access panel`). The raven is counterchanged at the seam: `accent-on` on gold in the panel, `accent-solid` on the page. Wide, the raven and its coin cross the seam; narrow, only the coin does. The art is decorative and hidden from assistive technology.

### Server unreachable

The logo mark (128px wide, 96px narrow) above the error state panel, with the large raven and coin at 5% `text-primary` bleeding off the bottom right (Access page `118:4342`, `118:4371`).

### Motion

The app loading screen is the one drawn loop (Access page `118:4298`, `118:4320`): the logo mark over the large raven and coin at 5% `text-primary`, with the loading status in `title` and `text-secondary` 32px below. Over 5.6s the raven drops its coin, the view zooms out to half, the raven hops over and pecks it up, a gold ripple spreads, and the view zooms back in. The mark is 192px from 768px up and 144px below, where the hop is shorter. Under reduced motion it is the still raven holding the coin.

The frames draw no other motion; the rest was agreed with the person (#127): about 150ms, colours ease on hover; dialogs, menus, toasts and alerts fade in while rising 4px; the month view fades when its content changes. The loading spinner turns and skeletons pulse. All motion is CSS only, and none runs under reduced motion.

## Do's and Don'ts

### Do:

- **Do** build a screen only from an approved frame, with its loading, empty and error states.
- **Do** bind every colour, space and radius to a token above.
- **Do** check Light and Dark, `en` and `pt-BR`.
- **Do** keep text and interface colour pairs at WCAG 2.2 AA contrast.

### Don't:

- **Don't** add shadows or a second accent hue.
- **Don't** add motion beyond what is listed under Motion.
- **Don't** use green or red as decoration.
- **Don't** translate the terms of `docs/glossary.md` that are never translated.
