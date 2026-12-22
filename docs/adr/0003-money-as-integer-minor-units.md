# 0003. Money as integer minor units with a currency

- Status: Accepted
- Date: 2026-12-22

## Context

Amounts must add up exactly, and floating point does not. The first users hold accounts in BRL, but nothing makes that permanent.

## Decision

`Money` is a signed 64-bit count of minor units (centavos) plus an ISO 4217 currency. Arithmetic is checked and only defined between equal currencies. A bank account and a credit card have one currency, BRL by default. Muninn never converts between currencies.

Splitting an amount into installments gives the remainder to the first installment, so the parts always sum to the whole.

## Consequences

- Totals are exact and the float-arithmetic lint can stay forbidden.
- A report over accounts in different currencies shows one total per currency.
- Formatting for display is the web app's job, through `Intl`.
