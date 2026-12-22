# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

- **The person tracking their own money**, in Brazil first: salário, boletos, Pix, credit card faturas and installments are first-class, not adaptations of a foreign model.
- **Later, a household**: people who share a home and want one shared account next to their private ones (low priority, see Scope).

## Product Purpose

Muninn is a personal finance tracker. A person records what they earn and spend, against the bank accounts and credit cards they really have, and Muninn shows where the month went, what recurs, and what the coming months look like.

It is self-hosted, multi-user and private by default: each person sees only their own data.

## Capabilities and Constraints

| Capability | What the person can do |
|------------|------------------------|
| Access | Create an account, sign in and out, and be the only one who can read their data |
| Bank accounts | Keep the accounts they hold, with an opening balance and a derived current balance |
| Credit cards | Keep cards with limit, closing day and due day; see each fatura and pay it from a bank account |
| Expenses | Record value, date, place, the account or card that paid, the payment method, installments and tags |
| Incomes | Record value, date, source, the receiving bank account and tags |
| Tags | Create, rename and archive tags; put any number on an expense or income |
| Transfers | Move money between their own accounts without it counting as income or expense |
| Recurrence | Declare weekly or monthly expenses and incomes (subscriptions, rent, salário) and confirm each occurrence |
| Month view | See a month's income, expenses and balance, in total and by tag, account and card |
| Reports | Slice any period by tag, place, source, account, card and payment method; export it |
| Projections | See the coming months from the registered recurrences, open installments and faturas |
| History | See every change ever made to a record, and who made it |
| Shared account | Share an account with other people so all of them record on it (low priority) |

### Scope by release

The milestones on GitHub are the source of truth; this is the intent behind them.

- **v0.1.0, MVP.** Sign in, keep bank accounts, register tagged expenses and incomes, see the month. English and Brazilian Portuguese from the first screen.
- **v0.2.0, credit cards.** Cards, faturas, installments, transfers and payment methods (Pix, boleto, debit, credit, cash).
- **v0.3.0, recurrence.** Weekly and monthly expenses and incomes, with upcoming occurrences.
- **v0.4.0, insight.** Fine-grained reports, projections and exports.
- **v0.5.0, trust.** Second factor, history view, backups and account deletion.
- **Backlog.** Shared household accounts, bank statement import, budgets, the Turso spike.

### Out of scope

- Connecting to banks (Open Finance), investments, tax filing and invoicing.
- Currency conversion: an account has one currency (BRL by default) and amounts are never converted.
- Native mobile apps: the web app is responsive.

### Open product questions

- Whether a shared account is a shared *bank account* inside personal data or a separate shared space with its own accounts, tags and reports. Decided when the shared-account issue is refined.

## Brand Commitments

- The product is named Muninn. It has no logo yet (#77).
- Visual direction: "calm ledger". The design source of truth is the [Figma file](https://www.figma.com/design/7j1ggkeZY1LmCKRiBYrmq1) (ADR 0008), mirrored in `DESIGN.md`.

## Product Principles

1. **MVP first.** Each release is usable on its own. The basic flow works end to end before anything is refined.
2. **History is never rewritten.** Every change is an event. A correction is a new event, so any past state can be explained.
3. **Real accounts, real numbers.** Money is exact (integer minor units), and a balance is always derived from what was recorded.
4. **Fast to record.** Registering an expense takes seconds; everything optional stays optional.
5. **Two languages, one domain.** English and Brazilian Portuguese are equal. Brazilian financial terms are never translated (see `docs/glossary.md`).
6. **Design before code.** Every screen exists in Figma before it exists in the web app.

## Accessibility & Inclusion

- Text and interface colour pairs meet WCAG 2.2 AA contrast.
- English and Brazilian Portuguese are both complete at every release (ADR 0007).
