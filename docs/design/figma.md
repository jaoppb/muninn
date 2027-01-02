# Muninn Figma file

The design source of truth (ADR 0008): [Muninn in Figma](https://www.figma.com/design/7j1ggkeZY1LmCKRiBYrmq1). When this page and Figma disagree, Figma wins.

To open a node, add `?node-id=` to the file link with the colon replaced by a hyphen (`16:14` becomes `16-14`).

## Language and theme

There is one frame per screen state and width. `en` / `pt-BR` and light / dark are variable modes: switch the `Strings` or `Color` collection mode on a page or on any frame.

## Pages

| Page | Node |
|------|------|
| Cover | `0:1` |
| Brand | `58:2` |
| Foundations | `7:70` |
| **Components** | `7:71` |
| Access | `7:72` |
| Bank accounts | `7:73` |
| Add entry | `7:74` |
| Entries | `7:75` |
| Month | `7:76`, untagged, archived and not opened |
| Cards | `100:15346` |
| Organize | `145:8` |
| Reports | `150:47810`, user menu |
| Security | `150:37542` |
| Settings | `292:51157` |
| Cards and due dates (draft) | `77:4464` |

## Foundations

| Collection | Modes | Holds |
|------------|-------|-------|
| `Primitives` | one | raw colours |
| `Color` | Light, Dark | semantic colours, aliased to primitives |
| `Size` | one | spacing and radius |
| `Strings` | en, pt-BR | screen copy, and the language highlight of the user menu |

`Color` holds the item tints as `color/tint/<name>/bg` and `color/tint/<name>/fg` for red, orange, amber, green, teal, blue, purple and pink, aliased to the `tint-<name>/*` primitives.

Type is Familjen Grotesk for `display`, `title`, `amount` and `amount-large`, and Inter for `body`, `body-strong` and `label`. The `amount` styles are meant to use tabular figures.

## Components

Grouped on the Components page in one section per Atomic Design layer: Atoms `13:89`, Molecules `13:90`, Organisms `13:91`.

| Component | Node |
|-----------|------|
| Button | `7:171` |
| Icon button | `23:100` |
| Checkbox | `30:168` |
| Tag chip | `7:312` |
| Skeleton row | `7:779` |
| Skeleton card | `26:116` |
| Field | `7:197` |
| Money input | `7:228` |
| Select | `7:264` |
| Date picker field | `7:300` |
| Segmented toggle | `7:325` |
| Stat card | `7:564` |
| Breakdown row | `35:1590` |
| Account card | `23:182` |
| Month switcher | `7:578` |
| Top bar | `7:699` |
| Toast | `7:756` |
| Alert | `15:150` |
| Tag picker | `7:462` |
| Calendar | `80:445` |
| Entity picker | `31:161` |
| Table header | `30:154` |
| Entry row | `7:534` |
| Sidebar | `7:645` |
| Bottom bar | `7:694` |
| User menu | `7:720` |
| Dialog | `7:745` |
| Dialog header | `22:132` |
| Dialog actions | `22:136` |
| Action menu | `22:127` |
| State panel | `7:773` |
| Item icon (was Place mark) | `65:1065` |
| Item glyphs | `130:829` |
| Icon option | `131:496` |
| Icon field | `131:515` |
| Tint swatch | `131:581` |
| Payment icon | `131:599` |
| Payment option | `131:627` |
| Tint preview (light and dark) | `131:2253` |
| Icon picker | `131:1656` |
| Item row | `131:1673` |
| Change icon dialog | `131:2252` |
| Credit card | `67:1239` |
| Card thumbnail | `69:1705` |
| Card option | `69:1719` |
| Card chip | `64:605` |
| Due day | `62:185` |
| Due row | `63:175` |
| Due calendar | `75:2734` |
| Statement status | `138:6589` |
| Statement dates | `138:6590` |
| Access panel | `85:871` |
| Security row | `110:4434` |
| Code digit | `159:2526` |
| Code field | `159:2602` |
| QR placeholder | `150:51540` |
| Recovery codes | `150:51542` |
| History change | `150:51456` |
| History step | `150:51539` |
| Account card, renewing | `150:48180` |
| Recurrence row | `150:48040` |
| Occurrence row | `150:48161` |
| Report row | `150:47928` |
| Projection row | `150:82450` |
| Source row | `150:82460` |
| Method icon 16 | `150:55002` |
| Help button | `269:3867` |
| Help popover | `269:3872` |
| Tooltip | `269:3874` |
| Required note | `269:3876` |
| Stepper field | `270:32343` |
| Option list | `270:32511` |
| Month panel | `271:2818` |
| Card short limit | `272:2777` |

For the Organize section (#71), `Sidebar` gained the Organize item and a `Current=Organize` variant (`144:16803`), `Bottom bar` a variant with nothing current (`144:16836`), `User menu` an optional Organize row (`144:16859`, `Show organize`), `Action menu` an optional Change icon item (`144:16919`, `Show change icon`), and `Icon/tag` (`144:16781`) is the navigation icon.

The item glyphs are Lucide 1.96.0 icons (ISC licence), named `Glyph/<key>` after the catalogue of [`icons.md`](icons.md); `Glyph/barcode` and `Glyph/wallet-cards` serve the payment methods only. The Pix symbol inside `Payment icon` is the vector of the Central Bank's [brand manual](https://www.bcb.gov.br/content/estabilidadefinanceira/pix/Regulamento_Pix/I_manual_uso_marca_pix.pdf) 1.6, page 6.

For v0.2.0, `Payment icon` and `Payment option` gained the credit card method (Lucide `credit-card`), `Segmented toggle` a Transfer segment (`Show transfer`, off by default), and `Entry row` the Transfer rows (wide and narrow) and the narrow Carried row of a statement.

For #214, every variant of `Sidebar` gained `add-space` below Add (`209:13434` to `209:13440`, 12px, `space/3`): with the 4px column gap on each side, Add and Month are 20px apart.

For income methods (#213), `Payment icon` and `Payment option` gained Payroll (`212:37221`, `212:37225`; Lucide `briefcase-business`, `Glyph/briefcase-business` `212:37220`), and `Strings` gained `payment/payroll` and `payment/not_informed`. The method of the Add income and amend income frames reads "Not informed" until the person chooses one. Its open list draws that option as a `Payment option` with its icon hidden.

For #230 only the horizontal gap of the grids in `Icon picker` (`131:1656`) changed, so the icons reach both edges: 9px in the popover variants and 10px in the sheet variants. In `Change icon dialog` (`131:2252`) the dialog (`131:1674`) holds 9 columns, and the grids of its sheet (`131:1963`, picker `131:1974`) use 10.33px to hold 7. The rows stay 8px apart.

For list options (#222), `Payment option` `131:627` gained a `State` property (`Default`, `Hover`: a `color/bg/subtle` fill, no outline) and `Show check`, the mark of the chosen option. `Entity picker` `31:161` and `Tag picker` `7:462` gained `State=Open hover` (`220:3697`, `220:3664`), and every `Tag picker` variant a chevron at the end of its control. The chosen option carries `Icon/check` in the open method and account lists (`140:11424`, `215:122981`, `212:38479`, `212:38655`, `105:5730`, `212:123607`); the hover is drawn at 1440 only (`140:11424`, `212:38479`, `105:5730`, and a row of the multiple choice in `51:2526`).

For the Itaú faces (#224), `Credit card` `67:1222` (Itaú, Personnalité) and its `Card thumbnail` `69:1591` gained a thin orange line under the mark (`218:7677`, 2px; `218:7678`, 1px), with clipping off on the frames around it (`67:1223`, `69:1423`, `69:1424`, `69:1635`). The white back of the Itaú mark (`69:1416`, `69:1645`) was widened past every letter. The web draws the line 1px under the mark, not 3px: its mark sits 2px lower on the card, and so the line also shows on a card behind another.

For v0.3.0 to v0.5.0, `Sidebar` gained the current item Reports, and a Reports item that is hidden on the other variants until v0.4.0; `User menu` has the same hidden item for the narrow screens. The charts of Reports and Projection are drawn in their frames and are not components.

For the shared form and amount changes (#256: #225, #226, #227, #229):

- `Field` `7:197`, `Money input` `7:228`, `Select` `7:264` and `Date picker field` `7:300` have the boolean properties `Required` (an asterisk in `color/danger/solid` after the label) and `Help` (a `Help button` beside it). `Code field` `159:2602` has `Required`. `Required note` is the line "* Required field" (`form/required/note`) under a form or dialog title. A field is marked when the current choices demand it, including on forms where every field is required. No label says "(optional)".
- `Help button` opens `Help popover` on press, hover or focus. Its target is 44px. It is on payment method, closing day, due day, last 4 digits, installments, opening balance and refunds on installments (`help/*` strings).
- `Stepper field` (`Required`, `Help`, `Label`, `State`) is the installment count: a 44px minus button, the typed number centred (`3×`) with the numeric keyboard, and a 44px plus button. Minus is disabled at 1 and plus at 24 (`entry/installments/range`). The preview stays below. Closing and due days remain typed number fields.
- `Option list` is the open list of a select or a multiple choice, as `Layout=Popover` or `Layout=Sheet`, single, multiple or empty (`list/empty`). A list of more than 10 options has a search field pinned on top, inside the open list; the closed control looks like any select. A currency row reads its code and name, and the chosen row ends with a check.
- `Month switcher` `271:2866` replaces the period `Select` of the Entries list, with `Arrows=Enabled` `7:578` and `Arrows=Disabled` `271:2857` (properties `Month` and `Opens panel`). The label opens `Month panel`: year arrows, a grid of the 12 months and All time, as `Layout=Popover` `271:2731` or `Layout=Sheet` `271:2772`. The arrows are disabled while all time or a date range shows, and the label still opens the panel. The arrows are drawn 32px; below 768px their touch area is 44px.
- `Card short limit` `272:2777` is the limit on a card face, and only there; statement headers keep full amounts. From 100,000 it has at most one decimal, rounded down (`R$100K`, `R$ 150 mil`; `cards/limit/short`). The full limit (`cards/limit/full`) shows in a `Tooltip` on hover and keyboard focus, and by touch in the statement header of the selected card. A screen reader always hears the full amount.
- Icons added: minus `269:2677` and help `269:2682`.

For loading on first use (#277), `Sidebar` gained the Settings item and a `Current=Settings` variant (`292:2838`), `User menu` an optional Settings row for the narrow screens (`292:2884`, `Show settings`), and `Icon/settings` (`292:2783`) is its navigation icon. The options of the Language and Theme tracks on the phone Settings frames are 44px high.

## States per screen

States are drawn where they can happen.

| Screen | States |
|--------|--------|
| Sign up | setup token, setup token wrong, default, submitting, field errors, throttled, server error, registration closed |
| Sign in | default, submitting, field errors, wrong credentials, throttled, server error, session ended |
| App start | loading, server unreachable |
| Load on first use | signed-out screen, load failed; page, load failed; entry dialog, loading and load failed |
| Settings | default, loading, prefetch menu |
| Sign out | menu open, signing out, failed, signed out |
| Accounts list | default, loading, empty, error, card menu, archived card without a menu, opened toast |
| Open account | pristine, submitting, field errors, server error, institution and date errors |
| Rename account | pristine, submitting, field error, server error, changed elsewhere |
| Archive account | confirm, submitting, server error, changed elsewhere |
| Add expense | pristine, filled, place create, tag create, date picker, loading, submitting, field errors, server error, saved and add another, no account, payment method open, paid with open, card in one payment, card in installments, no card, boleto with due date, load failed |
| Add transfer | pristine, filled, submitting, field errors, server error, two accounts needed |
| Add income | pristine, filled, source create, field errors, saved and add another, payment method open |
| Entries list | default, loading, empty, no matches, error, showing voided, row menu, amended toast, voided toast, account choices, all time, date range, loading more, load more failed, voided elsewhere |
| Filters | narrow sheet |
| Amend entry | prefilled, submitting, field errors, server error, changed elsewhere, load failed, income |
| Void entry | confirm, submitting, server error, changed elsewhere, already voided |
| Transfers list | default, loading, empty, error, row menu, voided toast, amend, amend field errors, amend server error, void confirm |
| Cards | default, loading, empty, error, empty statement, statement closed, partly paid, carried balance, archived card |
| Card dialogs | add, bank picker, new bank, edit, field error, archive confirm |
| Statement | pay, pay part, pay error, change due date |
| Statement payments | list, carried, row menu, void confirm, void with a carry, void submitting, void refused, voided toast |
| Refunds | statement with refunds, closed statement, credit statement, purchase and refund row menus, refund dialog (installments, one payment, loading, load failed, submitting, field errors, server error), amend, void (confirm, submitting, server error), recorded toast, refunded purchase amend and void, card default field, Entries row menu |
| Early payment | open statement with Pay early, paid in part, recorded toast, paid in full, paid over what is owed (open, closed); dialog, submitting, date out of range; void with a credit passed on, void with the next statement paid |
| Tags (Organize) | default, loading, empty, error, row menu, archived row menu, archived toast, action failed toast, user menu; new tag, rename and change icon dialogs |
| Places and Sources (Organize) | default, loading, empty, error, row menu, archived row menu, archived toast, action failed toast; new, rename and change icon dialogs |
| Month | default, income by tag, previous month, two currencies, loading, empty month, no account yet, error, one card selected, nothing due, no card yet, occurrences to confirm |
| Sign in with a passkey | default, waiting, failed |
| Sign in with a code | default, wrong code, signing in, throttled, recovery code, recovery code used |
| Renewing account | accounts list, renewing account, open account, renewing |
| Recurrences tab | recurrences, default, recurrences, loading, recurrences, empty, recurrences, error, recurrences, row menu, active, recurrences, row menu, paused, occurrences, nothing upcoming |
| Declare, edit and end a recurrence | new recurrence, pristine, new recurrence, monthly expense, new recurrence, weekly, 12 times, new recurrence, monthly income, last day, new recurrence, field errors, new recurrence, submitting, new recurrence, server error, edit recurrence, from a date, end recurrence, confirm, new recurrence, created toast |
| Confirm, adjust and skip an occurrence | confirming, confirmed toast, confirm failed, skipped toast, adjust, adjust, field error, skip |
| History of a record | row menu, voided row menu, entry registered, amended and voided, loading, error |
| Reports | by tag, by month, two groupings, two currencies, no entries, error, loading, grouping open, filters, user menu |
| Drill-down and CSV export | reports, entries behind a number, reports, export preparing, reports, export failed, reports, export done, entries, with export, entries, export preparing, entries, export failed, entries, export done |
| Projection | default, balance below zero, sources of a month, nothing to project, loading, error |
| Security | default, no passkey, passkeys not supported, loading, error, user menu, add passkey, add passkey, wrong password, add passkey, waiting, add passkey, failed, remove passkey, passkey added |
| Change password | default, wrong current password, too short, same as email, submitting, server error, changed |
| Sessions | end one, end one, server error, one ended, end the others, others ended |
| Two-step verification | active, turn on, password, turn on, wrong password, scan and confirm, wrong code, turning on, server error, recovery codes, turned on, turn off, turn off, wrong code, turning off, turned off |
| Your data and invitations | security with invitations and data, default, invitation, created, invitation, link copied, export data, preparing, export data, ready, export data, failed, delete account, consequences, delete account, password, delete account, wrong password, delete account, deleting, delete account, server error, delete account, deleted, invitation, used or expired, delete account, password and code, delete account, wrong code |

The language switch is the user menu (signed in, see Sign out, menu open) and the link under the card on the signed-out screens.

## Narrow dialogs

Every dialog at 390 is a bottom sheet over the dimmed page (#189). The frame is 844 high; it is taller when the content does not fit 48px below the top, to show everything the sheet scrolls.

## Phone sheets

Below 768px the calendar, the month panel, the row menu, and the open list of a select and of a multiple choice are bottom sheets over the dimmed page or dialog (#212). Every sheet has the header of a dialog sheet: a title (the row's name, or the field's label) and a 44px close button. Its targets are at least 44px high.

- `Action menu` `22:127` is a set (`215:2631`) with `Layout=Menu` and `Layout=Sheet` (`215:2614`). The 390 row menu frames use the sheet.
- `Calendar` `80:445` has `Layout=Popover` and `Layout=Sheet` (`215:2798`), with 44px days.
- `Month panel` `271:2818` has `Layout=Popover` and `Layout=Sheet`.
- `Option list` `270:32511` has `Layout=Popover` and `Layout=Sheet`. The icon select and the payment method lists with icons are still drawn in their frames: see `212:123607` and `215:122981`.

## Screen frames

- One section per screen or flow, with a plain name and no issue numbers, filled with dark blue `#252a37`.
- The sections of a page form one column, in the order a person meets them.
- A frame is named `<screen> / <state> / <width>`. The states of one screen sit together, four states per row in the order default, loading, empty, errors, menus, toasts, and the widths of one state side by side.
- Every state is drawn at 1440, 1024, 768 and 390, and a later issue draws each new state at all four, in the section of its screen. A new screen or flow gets a new section in that column.
- Only one issue at a time edits the Figma file.
- An obsolete frame is deleted, not archived, and its id is removed from this document and `DESIGN.md`. A named version of the file is saved first.

### Access (page `7:72`)

#### Sign up frames (section `16:13`)

| State | 1440 | 390 |
|-------|------|-----|
| setup token | `16:14` | `16:37` |
| setup token wrong | `16:80` | `16:103` |
| default | `16:146` | `16:164` |
| submitting | `16:236` | `16:257` |
| field errors | `16:295` | `16:313` |
| throttled | `16:349` | `16:372` |
| server error | `16:414` | `16:436` |
| registration closed | `16:478` | `16:486` |

#### Sign in frames (section `16:508`)

| State | 1440 | 390 |
|-------|------|-----|
| default | `16:509` | `16:527` |
| submitting | `16:599` | `16:619` |
| field errors | `16:657` | `16:675` |
| wrong credentials | `16:711` | `16:733` |
| throttled | `16:775` | `16:797` |
| server error | `16:839` | `16:861` |
| session ended | `16:903` | `16:926` |

#### Sign out frames (section `16:968`)

| State | 1440 | 390 |
|-------|------|-----|
| menu open | `16:969` | `16:1036` |
| signing out | `16:1155` | `16:1218` |
| failed | `16:1297` | `16:1361` |
| signed out | `16:1443` | `16:1465` |

#### Sign in with a passkey frames (section `90:1730`)

Passkeys (#64) have no release yet: the button is not on the sign in frames above.

| State | 1440 | 390 |
|-------|------|-----|
| default | `90:1731` | `90:1788` |
| waiting | `88:4649` | `88:4709` |
| failed | `88:4683` | `88:4742` |

#### Sign in with a code frames (section `150:56400`)

The second step of sign in when two-step verification is on (#54).

| State | 1440 | 390 |
|-------|------|-----|
| default | `150:56401` | `150:56440` |
| wrong code | `150:56479` | `150:56518` |
| signing in | `150:56557` | `150:56599` |
| throttled | `150:56641` | `150:56684` |
| recovery code | `150:56727` | `150:56766` |
| recovery code used | `150:56805` | `150:56844` |

#### App start frames (section `257:32105`)

| State | 1440 | 390 |
|-------|------|-----|
| app loading (animated) | `118:4298` | `118:4320` |
| server unreachable | `118:4342` | `118:4371` |

The app loading frames carry the keyframes of the 5.6s loop on their raven, coin, ripple and loader layers.

#### Load on first use frames (section `292:48013`)

The screens and the entry dialog are fetched when first used (#277, ADR 0019). A page loads under its own loading skeleton and a signed-out screen under the app loading frames.

| State | 1440 | 390 |
|-------|------|-----|
| signed-out screen, load failed | `292:48014` | `292:48063` |
| page, load failed | `292:48079` | `292:48281` |
| add entry, loading | `292:48330` | `292:48995` |
| add entry, load failed | `292:49701` | `292:50286` |

### Bank accounts (page `7:73`)

#### Accounts list frames (section `24:1406`)

| State | 1440 | 390 |
|-------|------|-----|
| default | `24:1407` | `24:1477` |
| loading | `24:1549` | `24:1590` |
| empty | `24:1629` | `24:1661` |
| error | `24:1691` | `24:1723` |
| card menu | `24:1753` | `24:1824` |
| archived card, no menu | `24:1901` | `24:1972` |
| opened toast | `24:2049` | `24:2120` |

#### Open account frames (section `24:2197`)

| State | 1440 | 390 |
|-------|------|-----|
| pristine | `24:2198` | `24:2306` |
| submitting | `24:2350` | `24:2461` |
| field errors | `24:2508` | `24:2616` |
| server error | `24:2660` | `24:2772` |
| institution and date errors | `118:6222` | `118:6375` |

#### Rename account frames (section `24:2820`)

| State | 1440 | 390 |
|-------|------|-----|
| pristine | `24:2821` | `24:2904` |
| submitting | `24:2923` | `24:3009` |
| field error | `24:3031` | `24:3114` |
| server error | `24:3133` | `24:3220` |
| changed elsewhere | `118:5958` | `118:6071` |

#### Archive account frames (section `24:3243`)

| State | 1440 | 390 |
|-------|------|-----|
| confirm | `24:3244` | `24:3324` |
| submitting | `24:3340` | `24:3422` |
| server error | `24:3440` | `24:3524` |
| changed elsewhere | `118:6094` | `118:6203` |

#### Renewing account frames (section `154:9`)

A benefit account whose balance goes back to a fixed amount every month. No issue covers it yet.

| State | 1440 | 390 |
|-------|------|-----|
| accounts list, renewing account | `150:48511` | `150:49060` |
| open account, renewing | `150:48713` | `150:49167` |

### Add entry (page `7:74`)

#### Add expense frames (section `29:29`)

| State | 1440 | 390 |
|-------|------|-----|
| pristine | `29:30` | `29:148` |
| filled | `29:203` | `29:328` |
| place create | `31:2131` | `31:2154` |
| tag create | `29:392` | `29:524` |
| date picker | `29:595` | `212:123877` |
| loading | `29:2546` | `29:2660` |
| submitting | `29:1102` | `29:1223` |
| field errors | `29:1289` | `29:1396` |
| server error | `29:1450` | `29:1571` |
| saved and add another | `29:1639` | `29:1751` |
| no account | `29:1810` | `29:1878` |
| payment method open | `140:11424` | `215:122981` |
| paid with open | `105:5730` | `212:123607` |
| card, one payment | `105:5967` | `105:6113` |
| card, 3 installments | `105:6185` | `105:6333` |
| no card | `140:10873` | `140:11009` |
| load failed | `118:11229` | `118:11381` |

#### Add transfer frames (section `29:29`)

| State | 1440 | 390 |
|-------|------|-----|
| pristine | `140:9730` | `140:9850` |
| filled | `140:9931` | `140:10074` |
| submitting | `140:10178` | `140:10321` |
| field errors | `140:10425` | `140:10541` |
| server error | `140:10618` | `140:10765` |

#### Add income frames (section `29:1894`)

| State | 1440 | 390 |
|-------|------|-----|
| pristine | `29:1895` | `29:2001` |
| filled | `29:2055` | `29:2161` |
| source create | `31:2463` | `31:2486` |
| field errors | `29:2215` | `29:2321` |
| saved and add another | `29:2375` | `29:2486` |
| payment method open | `212:38479` | `212:38655` |

#### Boleto due date and two accounts needed frames (section `154:8`, page `7:74`)

The optional due date a boleto shows in Add entry and Amend entry, and the Transfer segment of a person with no two accounts in one currency (#168).

| State | 1440 | 390 |
| ------- | ------ | ----- |
| add expense, boleto with due date | `150:48196` | `150:48873` |
| amend expense, boleto with due date | `171:34453` | `171:34722` |
| add transfer, two accounts needed | `150:48321` | `150:48953` |

### Entries (page `7:75`)

#### Entries list frames (section `33:2`)

At 1440 the filters are one line, in the Entries list and Transfers frames: the search is 190 wide and the filters share the rest (#168). A long value is cut off. The period is a `Month switcher` that reads the month in full, and on a narrower bar it takes a row of its own; an unused account, tag or method filter reads "All".

| State | 1440 | 390 |
|-------|------|-----|
| default | `33:3` | `33:135` |
| loading | `33:234` | `33:335` |
| empty | `33:395` | `33:466` |
| no matches | `33:504` | `33:573` |
| error | `33:611` | `33:682` |
| showing voided | `33:720` | `33:858` |
| row menu | `33:961` | `33:1085` |
| amended toast | `33:1176` | `33:1301` |
| voided toast | `33:1392` | `33:1531` |
| all time | n/a | `119:20467` |
| date range | n/a | `119:20510` |
| loading more | n/a | `119:20553` |
| load more failed | n/a | `119:20650` |

#### Filters frames (section `33:1636`)

| State | 1440 | 390 |
|-------|------|-----|
| narrow sheet | n/a | `33:1637` |

#### Amend entry frames (section `33:1682`)

| State | 1440 | 390 |
|-------|------|-----|
| prefilled | `33:1683` | `33:1874` |
| submitting | `33:1935` | `33:2120` |
| field errors | `33:2184` | `33:2363` |
| server error | `33:2424` | `33:2607` |
| load failed | n/a | `119:20120` |
| income, prefilled | n/a | `119:20188` |

#### Void entry frames (section `33:2672`)

| State | 1440 | 390 |
|-------|------|-----|
| confirm | `33:2673` | `33:2806` |
| submitting | `33:2822` | `33:2958` |
| server error | `33:2976` | `33:3113` |
| already voided, income | n/a | `119:20448` |

#### Entries additions frames

These frames sit in the Entries list, Filters, Amend entry and Void entry sections above.

| State | 1440 | 390 |
|-------|------|-----|
| account choices | `51:2526` | `51:2609` |
| all time | `51:2664` | n/a |
| date range | `53:3929` | n/a |
| loading more | `51:2733` | n/a |
| load more failed | `51:2856` | n/a |
| voided without menu | `51:3290` | `51:3424` |
| voided elsewhere | `53:3794` | `53:3837` |
| amend changed elsewhere | `51:2979` | `51:3037` |
| amend load failed | `51:3121` | n/a |
| amend income | `51:3213` | n/a |
| void changed elsewhere | `51:3056` | `51:3108` |
| void already voided, income | `53:3873` | n/a |

#### Create item and brand suggestion frames (section `134:33104`, page `7:74`)

The create dialog of the entry form (#128), over the Add expense frame at 1440 and as a sheet over that form at 390. "Name in use" is for an active item; an archived one is offered back in the restore frames below (#145).

| State | 1440 | 390 |
|-------|------|-----|
| default | `134:33105` | `134:33156` |
| picker open | `134:33183` | `134:33505` |
| brand suggested | `134:33804` | `134:33930` |
| tag with colour | `134:34033` | `134:34358` |
| name in use | `134:34660` | `134:34711` |
| submitting | `134:34738` | `134:34793` |

#### Restore and search failure frames (section `178:12440`, page `7:74`)

The offer to restore an archived place, source or tag in the create dialog, and a picker whose search failed (#145).

| State | 1440 | 390 |
|-------|------|-----|
| archived name, restore offered | `178:12441` | `178:12638` |
| place search failed | `178:12668` | `178:12837` |

Since #129 every screen draws accounts, cards, places, sources and tags with their icon, and the account and card dialogs have the icon button beside the name. The look v0.1.0 shipped is in the file's version history.

#### Transfers frames (section `140:20476`, page `7:75`)

The Entries list and its dialogs under the Transfers tab.

| State | 1440 | 390 |
|-------|------|-----|
| default | `140:20477` | `140:20735` |
| loading | `140:20947` | `140:21069` |
| empty | `140:21141` | `140:21233` |
| error | `140:21285` | `140:21376` |
| row menu | `140:21427` | `140:21685` |
| voided toast | `140:21897` | `140:22198` |
| amend | `140:22735` | `140:22865` |
| amend, field errors | `140:22946` | `140:23073` |
| amend, server error | `140:23151` | `140:23285` |
| void confirm | `140:23370` | `140:23434` |

#### Refund from Entries frames (section `198:56019`, page `7:75`)

A card purchase with a refund in the Entries list and its row menu (#186).

| State | 1440 | 390 |
|-------|------|-----|
| card purchase row menu | `198:56020` | `198:56182` |

#### Recurrences tab frames (section `150:51555`)

The third tab of Entries (#46): the occurrences to confirm, then the recurrences.

| State | 1440 | 390 |
|-------|------|-----|
| recurrences, default | `150:51556` | `150:52253` |
| recurrences, loading | `150:52000` | `150:52577` |
| recurrences, empty | `150:52098` | `150:52659` |
| recurrences, error | `150:52176` | `150:52721` |
| recurrences, row menu, active | `150:83438` | `150:84283` |
| recurrences, row menu, paused | `150:83847` | `150:84607` |
| occurrences, nothing upcoming | `150:85062` | `150:85870` |

#### Declare, edit and end a recurrence frames (section `150:75872`)

| State | 1440 | 390 |
|-------|------|-----|
| new recurrence, pristine | `150:75873` | `150:76115` |
| new recurrence, monthly expense | `150:76283` | `150:76556` |
| new recurrence, weekly, 12 times | `150:76755` | `150:77033` |
| new recurrence, monthly income, last day | `150:77237` | `150:77518` |
| new recurrence, field errors | `150:77725` | `150:77981` |
| new recurrence, submitting | `150:78163` | `150:78439` |
| new recurrence, server error | `150:78641` | `150:78918` |
| edit recurrence, from a date | `150:79121` | `150:79388` |
| end recurrence, confirm | `150:84957` | `150:85044` |
| new recurrence, created toast | `150:93296` | `150:93676` |

#### Confirm, adjust and skip an occurrence frames (section `150:86622`)

| State | 1440 | 390 |
|-------|------|-----|
| confirming | `150:86623` | `150:87896` |
| confirmed toast | `150:87020` | `150:88208` |
| confirm failed | `150:87419` | `150:88522` |
| skipped toast | `150:87497` | `150:88588` |
| adjust | `150:88902` | `150:89005` |
| adjust, field error | `150:89038` | `150:89141` |
| skip | `150:89174` | `150:89264` |

#### History of a record frames (section `150:60884`)

Opened from the row menu, also of a voided entry (#56).

| State | 1440 | 390 |
|-------|------|-----|
| row menu | `150:60885` | `150:60948` |
| voided row menu | `150:60994` | `150:61170` |
| entry registered, amended and voided | `150:61324` | `150:61441` |
| loading | `150:61536` | `150:61591` |
| error | `150:61624` | `150:61671` |

### Month (page `7:76`)

#### Month frames (section `35:155`)

| State | 1440 | 390 |
|-------|------|-----|
| default | `35:156` | `35:267` |
| income by tag | `35:399` | `35:486` |
| previous month | `35:594` | `35:705` |
| two currencies | `35:837` | `35:963` |
| loading | `35:1110` | `35:1197` |
| empty month | `35:1261` | `35:1300` |
| no account yet | `35:1342` | `35:1381` |
| error | `35:1423` | `35:1462` |
| Nubank selected | `100:14155` | `100:14479` |
| nothing due | `106:6369` | `106:6689` |
| no card yet | `106:7014` | `106:7323` |
| occurrences to confirm | `150:85285` | `150:86036` |
| untagged, archived and not opened | `241:15771` | `241:17449` |

The loading frames (`35:1110`, `35:1197`) hold a skeleton for the v0.2.0 blocks (#40): the `Spent or left` bar (`168:139` wide, `168:140` narrow) and the cards of by card, by method and transfers, a row of three in `150:48495` (wide) and three stacked in `150:49055` (narrow: `150:49056`, `168:141`, `168:145`).

### Cards (page `100:15346`)

#### Cards frames (section `93:4510`)

| State | 1440 | 390 |
|-------|------|-----|
| default | `93:4511` | `94:4846` |
| statement closed | `94:4632` | `94:4916` |
| pay statement | `95:5132` | `95:5228` |
| add card | `96:5799` | `95:5426` |
| empty | `95:5537` | `95:5620` |
| error | `95:5703` | `95:5785` |
| loading | `96:5824` | `96:5942` |
| empty statement | `104:4406` | `104:4912` |

#### Edit and archive card frames (section `108:1745`)

| State | 1440 | 390 |
|-------|------|-----|
| edit card | `104:5239` | `104:5411` |
| edit card, field error | `104:5486` | `104:5639` |
| archive confirm | `104:4742` | `104:5224` |
| archived card | `104:4572` | `104:5064` |

#### Statements and banks frames (section `140:28107`)

| State | 1440 | 390 |
|-------|------|-----|
| partly paid | `140:28108` | `140:28354` |
| carried balance | `140:28590` | `140:28858` |
| pay part | `140:29112` | `140:29231` |
| pay error | `140:29275` | `140:29375` |
| change due date | `140:29400` | `140:29513` |
| add card, bank picker | `140:30096` | `140:30267` |
| new bank | `140:30395` | `140:30583` |

#### Statement payments frames (section `187:34378`)

The payments of a statement, listed below its purchases, and voiding one (#42). A statement with no payment has no list (the statement closed frames); loading and error are the statement's own.

| State | 1440 | 390 |
|-------|------|-----|
| payments, partly paid | `187:34379` | `187:34767` |
| payments, carried | `187:35137` | `187:35525` |
| row menu | `187:35895` | `187:36291` |
| void confirm | `187:36669` | `187:37078` |
| void confirm, carried | `187:37095` | `187:37500` |
| void submitting | `187:37517` | `187:37926` |
| void refused, next statement paid | `187:37943` | `187:38356` |
| voided toast | `187:38377` | `187:38770` |

#### Refunds on a statement frames (section `198:12255`)

The refunds of a statement, listed between its purchases and its payments, and the credit of a statement below zero (#186). A statement with no refund has no list. A statement below zero shows as nothing to pay in Month, which has no frame of its own for it.

| State | 1440 | 390 |
|-------|------|-----|
| open, with refunds | `198:12256` | `198:12597` |
| closed | `198:12885` | `198:13222` |
| below zero, carried credit | `198:13510` | `198:13849` |

#### Refund dialogs frames (section `198:14240`)

| State | 1440 | 390 |
|-------|------|-----|
| refund, installment purchase | `198:14256` | `198:14426` |
| one payment | `198:14542` | `198:14675` |
| loading | `198:14768` | `198:14889` |
| load failed | `198:14973` | `198:15089` |
| submitting | `198:15166` | `198:15337` |
| field errors | `198:15469` | `198:15636` |
| server error | `198:15763` | `198:15920` |
| amend refund | `198:16041` | `198:16195` |
| void refund | `198:16312` | `198:16422` |
| void refund, submitting | `198:16494` | `198:16606` |
| void refund, server error | `198:16681` | `198:16794` |

#### Refund menus and toast frames (section `198:24869`)

| State | 1440 | 390 |
|-------|------|-----|
| purchase row menu | `198:24870` | `198:25138` |
| refund row menu | `198:25364` | `198:25659` |
| refund recorded toast | `198:25913` | `198:25970` |

#### Refunded purchase frames (section `198:26023`)

The amend and void dialogs of a purchase with a refund.

| State | 1440 | 390 |
|-------|------|-----|
| amend | `198:26114` | `198:26290` |
| void | `198:26360` | `198:26467` |

#### Card refund default frames (section `198:26517`)

The default for installment refunds in the card dialogs.

| State | 1440 | 390 |
|-------|------|-----|
| add card | `198:26518` | `198:26696` |
| edit card | `198:26817` | `198:26996` |
| edit card, submitting | `198:27118` | `198:27300` |
| edit card, server error | `198:27425` | `198:27607` |

#### Early payment on a statement frames (section `202:29349`)

Paying the open statement before it closes (#187). An open statement with nothing left has no Pay early button. The payment row menu and the voided toast are those of the statement payments frames.

| State | 1440 | 390 |
|-------|------|-----|
| open, pay early | `202:29351` | `202:29685` |
| paid early in part | `202:29995` | `202:30322` |
| early payment toast | `202:32521` | `202:32576` |
| paid early in full | `202:30631` | `202:30955` |
| open, paid over what is owed | `202:31261` | `202:31585` |
| closed, paid over what is owed | `202:31891` | `202:32215` |

#### Early payment dialogs frames (section `202:29350`)

An amount or server error is the pay error frame; a void that passed no credit on, and a void being sent, are the statement payments frames.

| State | 1440 | 390 |
|-------|------|-----|
| pay early | `202:32628` | `202:32721` |
| pay early, submitting | `202:32895` | `202:33009` |
| pay early, date out of range | `202:33206` | `202:33298` |
| void, credit passed on | `202:33481` | `202:33545` |
| void, next statement paid | `202:33701` | `202:33764` |

### Organize (page `145:8`)

The management screens, one tab each for tags, places and sources (#117). Created, renamed, icon changed and unarchived toasts look like the archived one, and "changed elsewhere" like the server error.

#### Tags list frames (section `145:11`)

| State | 1440 | 390 |
|-------|------|-----|
| default | `145:12` | `145:199` |
| loading | `145:334` | `145:465` |
| empty | `145:559` | `145:673` |
| error | `145:751` | `145:863` |
| row menu | `145:940` | `145:1097` |
| archived row menu | `145:1222` | `145:1379` |
| archived toast | `145:1504` | `145:1659` |
| action failed toast | `145:1781` | `145:1936` |
| user menu | `264:41657` | `145:2058` |

#### Tags dialogs frames (section `145:7717`)

| State | 1440 | 390 |
|-------|------|-----|
| new tag | `145:7718` | `145:7760` |
| new tag, name in use | `145:7787` | `145:7829` |
| new tag, submitting | `145:7856` | `145:7899` |
| new tag, server error | `145:7927` | `145:7973` |
| rename, pristine | `145:8004` | `145:8045` |
| rename, name in use | `145:8071` | `145:8112` |
| rename, submitting | `145:8138` | `145:8180` |
| rename, server error | `145:8207` | `145:8252` |
| change icon | `145:8282` | `145:8858` |
| change icon, submitting | `145:9419` | `145:9998` |
| change icon, server error | `145:10562` | `145:11430` |

#### Places list frames (section `176:6828`)

| State | 1440 | 390 |
|-------|------|-----|
| default | `176:6829` | `176:6937` |
| loading | `176:7029` | `176:7117` |
| empty | `176:7184` | `176:7252` |
| error | `176:7304` | `176:7371` |
| row menu | `176:7422` | `176:7537` |
| archived row menu | `176:7636` | `176:7751` |
| archived toast | `176:7850` | `176:7962` |
| action failed toast | `176:8058` | `176:8170` |

#### Places dialogs frames (section `176:8266`)

| State | 1440 | 390 |
|-------|------|-----|
| new place | `176:8267` | `176:8403` |
| new place, name in use | `176:8431` | `176:8567` |
| new place, submitting | `176:8595` | `176:8731` |
| new place, server error | `176:8759` | `176:8899` |
| rename, pristine | `176:8931` | `176:9061` |
| rename, name in use | `176:9083` | `176:9213` |
| rename, submitting | `176:9235` | `176:9365` |
| rename, server error | `176:9387` | `176:9521` |
| change icon | `176:9547` | `176:9947` |
| change icon, submitting | `176:10239` | `176:10639` |
| change icon, server error | `176:10931` | `176:11335` |

#### Sources list frames (section `176:11631`)

| State | 1440 | 390 |
|-------|------|-----|
| default | `176:11632` | `176:11741` |
| loading | `176:11834` | `176:11922` |
| empty | `176:11989` | `176:12057` |
| error | `176:12109` | `176:12176` |
| row menu | `176:12227` | `176:12343` |
| archived row menu | `176:12443` | `176:12559` |
| archived toast | `176:12659` | `176:12772` |
| action failed toast | `176:12869` | `176:12982` |

#### Sources dialogs frames (section `176:13079`)

| State | 1440 | 390 |
|-------|------|-----|
| new source | `176:13080` | `176:13217` |
| new source, name in use | `176:13245` | `176:13382` |
| new source, submitting | `176:13410` | `176:13547` |
| new source, server error | `176:13575` | `176:13716` |
| rename, pristine | `176:13748` | `176:13879` |
| rename, name in use | `176:13901` | `176:14032` |
| rename, submitting | `176:14054` | `176:14185` |
| rename, server error | `176:14207` | `176:14342` |
| change icon | `176:14368` | `176:14770` |
| change icon, submitting | `176:15063` | `176:15465` |
| change icon, server error | `176:15758` | `176:16164` |

### Reports (page `150:47810`)

#### Reports frames (section `150:49807`)

The first tab of Reports (#51).

| State | 1440 | 390 |
|-------|------|-----|
| by tag | `150:49825` | `150:50700` |
| by month | `150:49993` | `150:50819` |
| two groupings | `150:50213` | `150:50982` |
| two currencies | `150:50500` | `150:51220` |
| no entries | `150:59271` | `150:59864` |
| error | `150:59390` | `150:59941` |
| loading | `150:59477` | `150:60008` |
| grouping open | `150:59583` | `150:60095` |
| filters | `150:60295` | `150:60388` |
| user menu | `264:11942` | `150:60456` |

#### Drill-down and CSV export frames (section `150:69491`)

The entries behind a number and the CSV export of reports and entries (#50, #51).

| State | 1440 | 390 |
|-------|------|-----|
| reports, entries behind a number | `150:69495` | `150:70249` |
| reports, export preparing | `150:69830` | `150:70523` |
| reports, export failed | `150:69910` | `150:70584` |
| reports, export done | `150:69946` | `150:70632` |
| entries, with export | `150:69982` | `150:70680` |
| entries, export preparing | `150:70046` | `150:70721` |
| entries, export failed | `150:70113` | `150:70770` |
| entries, export done | `150:70181` | `150:70815` |

#### Projection frames (section `150:82468`)

The second tab of Reports (#52).

| State | 1440 | 390 |
|-------|------|-----|
| default | `150:82485` | `150:82940` |
| balance below zero | `150:82716` | `150:83185` |
| sources of a month | `150:91816` | `150:92536` |
| nothing to project | `150:91970` | `150:92618` |
| loading | `150:92083` | `150:92702` |
| error | `150:92212` | `150:92800` |

### Security (page `150:37542`)

#### Security frames (section `111:4413`)

The page and its passkeys. Passkeys (#64) have no release yet; the page itself comes with #59.

| State | 1440 | 390 |
|-------|------|-----|
| default | `111:4421` | `111:4920` |
| no passkey | `111:4536` | `111:5027` |
| passkeys not supported | `111:4628` | `111:5112` |
| loading | `111:4716` | `111:5193` |
| error | `111:4770` | `111:5240` |
| user menu | `111:4823` | `111:5276` |
| add passkey | `112:5066` | `112:5186` |
| add passkey, wrong password | `112:5214` | `112:5328` |
| add passkey, waiting | `112:5356` | `112:5472` |
| add passkey, failed | `112:5501` | `112:5619` |
| remove passkey | `112:5651` | `112:5701` |
| passkey added | `112:5716` | `112:5843` |

#### Change password frames (section `150:52782`)

A dialog over the Security page (#55).

| State | 1440 | 390 |
|-------|------|-----|
| default | `150:52783` | `150:52849` |
| wrong current password | `150:52880` | `150:52946` |
| too short | `150:52977` | `150:53043` |
| same as email | `150:53074` | `150:53140` |
| submitting | `150:53171` | `150:53237` |
| server error | `150:53268` | `150:53338` |
| changed | `150:53373` | `150:53471` |

#### Sessions frames (section `150:53557`)

Ending one session or all the others (#55).

| State | 1440 | 390 |
|-------|------|-----|
| end one | `150:53558` | `150:53610` |
| end one, server error | `150:53627` | `150:53683` |
| one ended | `150:53704` | `150:53802` |
| end the others | `150:53888` | `150:53940` |
| others ended | `150:53957` | `150:54055` |

#### Two-step verification frames (section `150:55059`)

Turning it on and off, with the recovery codes (#54).

| State | 1440 | 390 |
|-------|------|-----|
| active | `150:55060` | `150:55134` |
| turn on, password | `150:55197` | `150:55258` |
| turn on, wrong password | `150:55284` | `150:55345` |
| scan and confirm | `150:55371` | `150:55440` |
| wrong code | `150:55474` | `150:55543` |
| turning on | `150:55577` | `150:55646` |
| server error | `150:55680` | `150:55753` |
| recovery codes | `150:55791` | `150:55868` |
| turned on | `150:55910` | `150:55951` |
| turn off | `150:56015` | `150:56079` |
| turn off, wrong code | `150:56107` | `150:56171` |
| turning off | `150:56199` | `150:56266` |
| turned off | `150:56297` | `150:56337` |

#### Your data and invitations frames (section `150:72246`)

Invitations, data export and account deletion (#58).

| State | 1440 | 390 |
|-------|------|-----|
| security with invitations and data, default | `150:72247` | `150:72391` |
| invitation, created | `150:72636` | `150:72752` |
| invitation, link copied | `150:72857` | `150:72978` |
| export data, preparing | `150:73087` | `150:73185` |
| export data, ready | `150:73272` | `150:73404` |
| export data, failed | `150:73525` | `150:73623` |
| delete account, consequences | `150:73881` | `150:73971` |
| delete account, password | `150:74005` | `150:74084` |
| delete account, wrong password | `150:74107` | `150:74186` |
| delete account, deleting | `150:74209` | `150:74291` |
| delete account, server error | `150:74317` | `150:74400` |
| delete account, deleted | `150:74427` | `150:74452` |
| invitation, used or expired | `150:74477` | `150:74498` |
| delete account, password and code | `154:13560` | `154:13743` |
| delete account, wrong code | `154:13765` | `154:13957` |

### Settings (page `292:51157`)

#### Settings frames (section `292:51158`)

The preferences (#277): how pages are loaded ahead is kept on the device; Language and Theme follow the account and are also in the user menu.

| State | 1440 | 390 |
|-------|------|-----|
| default | `292:51160` | `292:51571` |
| prefetch menu | `292:51644` | `292:52055` |
| loading | `292:52128` | `292:52482` |

## Due dates and benefit account drafts

The page `Cards and due dates (draft)` (`77:4464`) keeps the section `Due dates and benefit account examples` (`261:58977`), examples that no screen is built from: `63:333`, `74:2986`, `75:3366`, `76:4089`, `76:2989` and `73:1761`.

## Widths between the frames

The app switches layout at 768 (`md`), 1024 (`lg`) and 1280 (`xl`). Every state is drawn at 1440, 1024, 768 and 390. The 1024 and 768 frames sit in the same row as the 1440 and 390 ones, named `<screen> / <state> / <width>`; the tables above list the 1440 and 390 ids only. Below 768 a dialog is a phone sheet, so the sheet states are drawn at 390 only.
