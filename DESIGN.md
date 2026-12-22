---
name: Muninn
description: A calm ledger for personal money
colors:
  bg-page: "#f8f9fb"
  bg-page-dark: "#0f121a"
  bg-surface: "#ffffff"
  bg-surface-dark: "#181c27"
  bg-subtle: "#f1f2f6"
  bg-subtle-dark: "#252a37"
  bg-inverse: "#181c27"
  bg-inverse-dark: "#f1f2f6"
  text-primary: "#181c27"
  text-primary-dark: "#f8f9fb"
  text-secondary: "#505666"
  text-secondary-dark: "#c5c9d4"
  text-inverse: "#ffffff"
  text-inverse-dark: "#181c27"
  border-default: "#e2e4eb"
  border-default-dark: "#252a37"
  border-control: "#6b7180"
  border-control-dark: "#8b91a1"
  accent-solid: "#3b3699"
  accent-solid-dark: "#a9b0f8"
  accent-hover: "#2e2a7e"
  accent-hover-dark: "#c7ccfb"
  accent-on: "#ffffff"
  accent-on-dark: "#0f121a"
  accent-text: "#2e2a7e"
  accent-text-dark: "#a9b0f8"
  accent-subtle: "#eef0ff"
  accent-subtle-dark: "#1c1b45"
  money-income: "#17713b"
  money-income-dark: "#5cd68a"
  money-expense: "#b3261e"
  money-expense-dark: "#f58a8a"
  success-subtle: "#def4e5"
  success-subtle-dark: "#10321f"
  danger-solid: "#b3261e"
  danger-solid-dark: "#f58a8a"
  danger-on: "#ffffff"
  danger-on-dark: "#0f121a"
  danger-subtle: "#fce5e5"
  danger-subtle-dark: "#3d1716"
  theme-light-bg: "#ffffff"
  theme-light-bg-dark: "#252a37"
  theme-light-border: "#6b7180"
  theme-light-border-dark: "#252a37"
  theme-light-text: "#181c27"
  theme-light-text-dark: "#c5c9d4"
  theme-dark-bg: "#f1f2f6"
  theme-dark-bg-dark: "#181c27"
  theme-dark-border: "#f1f2f6"
  theme-dark-border-dark: "#8b91a1"
  theme-dark-text: "#505666"
  theme-dark-text-dark: "#f8f9fb"
  overlay: "#0f121a80"
  overlay-dark: "#000000b2"
typography:
  display:
    fontFamily: "Inter"
    fontSize: "32px"
    fontWeight: 600
    lineHeight: "40px"
    letterSpacing: "0em"
  title:
    fontFamily: "Inter"
    fontSize: "20px"
    fontWeight: 600
    lineHeight: "28px"
    letterSpacing: "0em"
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
    fontFamily: "Inter"
    fontSize: "14px"
    fontWeight: 500
    lineHeight: "20px"
    letterSpacing: "0em"
    fontFeature: "tnum"
  amount-large:
    fontFamily: "Inter"
    fontSize: "28px"
    fontWeight: 600
    lineHeight: "36px"
    letterSpacing: "0em"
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

Pages: Cover `0:1`, Foundations `7:70`, Components `7:71`, Access `7:72`, Bank accounts `7:73`, Add entry `7:74`, Entries `7:75`, Month `7:76`.

Screen frames, each state as `1440` then `390` wide:

- **Sign up** (section `16:13`): setup token `16:14` `16:37`; setup token wrong `16:80` `16:103`; default `16:146` `16:164`; submitting `16:236` `16:257`; field errors `16:295` `16:313`; throttled `16:349` `16:372`; server error `16:414` `16:436`; registration closed `16:478` `16:486`.
- **Sign in** (section `16:508`): default `16:509` `16:527`; submitting `16:599` `16:619`; field errors `16:657` `16:675`; wrong credentials `16:711` `16:733`; throttled `16:775` `16:797`; server error `16:839` `16:861`; session ended `16:903` `16:926`.
- **Sign out** (section `16:968`): menu open `16:969` `16:1036`; signing out `16:1155` `16:1218`; failed `16:1297` `16:1361`; signed out `16:1443` `16:1465`.
- **Accounts list** (section `24:1406`): default `24:1407` `24:1477`; loading `24:1549` `24:1590`; empty `24:1629` `24:1661`; error `24:1691` `24:1723`; card menu `24:1753` `24:1824`; archived card menu `24:1901` `24:1972`; opened toast `24:2049` `24:2120`.
- **Open account** (section `24:2197`): pristine `24:2198` `24:2306`; submitting `24:2350` `24:2461`; field errors `24:2508` `24:2616`; server error `24:2660` `24:2772`.
- **Rename account** (section `24:2820`): pristine `24:2821` `24:2904`; submitting `24:2923` `24:3009`; field error `24:3031` `24:3114`; server error `24:3133` `24:3220`.
- **Archive account** (section `24:3243`): confirm `24:3244` `24:3324`; submitting `24:3340` `24:3422`; server error `24:3440` `24:3524`.
- **Add expense** (section `29:29`): pristine `29:30` `29:148`; filled `29:203` `29:328`; place create `31:2131` `31:2154`; tag create `29:392` `29:524`; date picker `29:595` `29:815`; loading `29:2546` `29:2660`; submitting `29:1102` `29:1223`; field errors `29:1289` `29:1396`; server error `29:1450` `29:1571`; saved and add another `29:1639` `29:1751`; no account `29:1810` `29:1878`.
- **Add income** (section `29:1894`): pristine `29:1895` `29:2001`; filled `29:2055` `29:2161`; source create `31:2463` `31:2486`; field errors `29:2215` `29:2321`; saved and add another `29:2375` `29:2486`.
- **Entries list** (section `33:2`): default `33:3` `33:135`; loading `33:234` `33:335`; empty `33:395` `33:466`; no matches `33:504` `33:573`; error `33:611` `33:682`; showing voided `33:720` `33:858`; row menu `33:961` `33:1085`; amended toast `33:1176` `33:1301`; voided toast `33:1392` `33:1531`.
- **Filters** (section `33:1636`): narrow sheet n/a `33:1637`.
- **Amend entry** (section `33:1682`): prefilled `33:1683` `33:1874`; submitting `33:1935` `33:2120`; field errors `33:2184` `33:2363`; server error `33:2424` `33:2607`.
- **Void entry** (section `33:2672`): confirm `33:2673` `33:2806`; submitting `33:2822` `33:2958`; server error `33:2976` `33:3113`.
- **Month** (section `35:155`): default `35:156` `35:267`; income by tag `35:399` `35:486`; previous month `35:594` `35:705`; two currencies `35:837` `35:963`; loading `35:1110` `35:1197`; empty month `35:1261` `35:1300`; no account yet `35:1342` `35:1381`; error `35:1423` `35:1462`.

## Overview

**Creative North Star: "Calm ledger"**

A quiet, legible record of money. Neutral greys carry the interface, one deep indigo marks what can be acted on, and green and red colour income and expenses. Density is medium: tables and lists at the wide width, stacked rows and full-screen sheets at the narrow one.

**Key Characteristics:**

- Neutral surfaces with a single indigo accent.
- Inter throughout, with tabular figures for money.
- Flat: borders and tonal layers, no shadows.
- One component set in Light and Dark, `en` and `pt-BR`.

## Colors

Cool neutral greys with one indigo accent and semantic colours for money and feedback.

### Primary

- **Indigo** (`accent-solid`, `accent-hover`, `accent-on`): the primary button, focus outlines and breakdown bars.
- **Indigo text and tint** (`accent-text`, `accent-subtle`): links, ghost buttons, the current navigation item, selected tags and informational alerts.

### Neutral

- **Page, surface and subtle** (`bg-page`, `bg-surface`, `bg-subtle`): the page; cards, bars and dialogs; chips, table headers, tracks and disabled or archived surfaces.
- **Text** (`text-primary`, `text-secondary`): content and field labels; placeholders, column headings and supporting text.
- **Borders** (`border-default` for cards and dividers, `border-control` for inputs, secondary buttons and menus).
- **Inverse and overlay** (`bg-inverse`, `text-inverse`, `overlay`): toasts; the scrim behind dialogs.

### Semantic

- **Money** (`money-income`, `money-expense`): income and expense amounts.
- **Danger** (`danger-solid`, `danger-on`, `danger-subtle`): destructive buttons, field errors and error alerts.
- **Success tint** (`success-subtle`): defined in Figma and not used by any component yet.
- **Theme swatches** (`theme-light-*`, `theme-dark-*`): only the theme choice in the user menu.

### Named Rules

**The One Accent Rule.** Indigo is the only accent hue; do not add another.

**The Money Colour Rule.** Green means income. Red means an expense, an error or a destructive action.

## Typography

**Display, body and label font:** Inter, falling back to `system-ui, sans-serif`. The web app serves it itself.

### Hierarchy

- **Display** (600, 32px/40px): the largest headings.
- **Title** (600, 20px/28px): screen, dialog and card headings.
- **Body** (400, 14px/20px): content and field values.
- **Body strong** (500, 14px/20px): buttons, navigation and emphasised rows.
- **Label** (500, 12px/16px): field labels, column headings, chips.
- **Amount** (500, 14px/20px) and **Amount large** (600, 28px/36px): money in rows and in stat cards.

### Named Rules

**The Tabular Money Rule.** Every amount uses tabular figures (`tnum`).

## Layout

Frames are drawn at 1440px and 390px; Figma defines no intermediate breakpoint. The wide layout has a 232px sidebar with an always-visible Add button. The narrow layout has a top bar and a 64px bottom bar. Spacing uses the `4` to `48`px scale: 16px inside cards, 24px inside dialogs, 48px above and below the content of a state panel. Portuguese copy is longer than English, so layouts are checked in both.

## Elevation & Depth

No shadows. Depth comes from the page, surface and subtle tones, 1px borders, and the overlay behind dialogs.

## Shapes

Gently rounded: 6px for segments inside a control, 8px for buttons, inputs, the calendar, action menus, alerts and toasts, 12px for cards, panels, dialogs and the user menu, fully round for chips and bars. The narrow dialog is a full-screen sheet with square corners.

## Components

Components are built from scratch in Figma and grouped by Atomic Design layer: atoms `13:89`, molecules `13:90`, organisms `13:91`.

### Buttons

Primary, secondary, ghost and danger, 40px high. Each has default, hover, focus (2px `accent-solid` outline), disabled (45% opacity) and loading states. Icon buttons are 32px, or 44px for touch.

### Chips

Tag chips are 24px pills: default, removable and selected.

### Cards / Containers

Surface background, 1px `border-default`, 12px radius. Stat cards, account cards and skeletons (loading) have 16px padding; state panels (empty and error) have 48px by 24px. An archived account card uses `bg-subtle` and `text-secondary`.

### Inputs / Fields

A label above a 40px control with 12px side padding and a 1px `border-control` outline. Focus is a 2px `accent-solid` outline, error a 2px `danger-solid` outline with a message below, disabled a `bg-subtle` fill. Money input, select, date picker, tag picker and entity picker (place, source) share this anatomy. The tag and entity pickers search, and create a new item by typing its name.

### Navigation

Sidebar (wide) and bottom bar (narrow) with Month, Entries and Accounts. The current sidebar item has an `accent-subtle` fill. The user menu holds language, theme and sign-out.

### Dialogs and feedback

Dialogs are 480px wide, or a sheet on narrow, with a header and an action row. Add entry is one dialog with an Expense/Income segmented toggle, "Save" and "Save and add another". Toasts use the inverse colours; alerts are tinted (`danger-subtle` or `accent-subtle`).

### Entry rows

Table rows under a header when wide, stacked rows when narrow, each as expense, income or voided.

## Do's and Don'ts

### Do:

- **Do** build a screen only from an approved frame, with its loading, empty and error states.
- **Do** bind every colour, space and radius to a token above.
- **Do** check Light and Dark, `en` and `pt-BR`.
- **Do** keep text and interface colour pairs at WCAG 2.2 AA contrast.

### Don't:

- **Don't** add shadows or a second accent hue.
- **Don't** use green or red as decoration.
- **Don't** translate the terms of `docs/glossary.md` that are never translated.
