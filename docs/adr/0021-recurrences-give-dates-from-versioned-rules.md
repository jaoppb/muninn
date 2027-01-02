# 0021. Recurrences give dates from versioned rules, and an occurrence is a week or a month

- Status: Accepted
- Date: 2027-01-02

ADRs are immutable once accepted. To change a decision, write a new ADR that
supersedes this one and update only the status line here.

## Context

A recurrence says that an expense or an income comes back every N weeks or months. Confirming, adjusting and skipping its occurrences, automatic confirmation and loans build on its events, so what identifies an occurrence and what an edit changes cannot be revised once they are stored. A date is not an identity: editing the day of a monthly rent moves every date after it, and what was confirmed for March must stay the rent of March.

## Decision

- A new event-sourced slice, `recurrences`, stores only what the person declared: `RecurrenceDeclared`, `RecurrenceEdited`, `RecurrencePaused`, `RecurrenceResumed` and `RecurrenceEnded`. Dates are derived on each read. No occurrence is stored and nothing is scheduled.
- An occurrence is identified by its recurrence and its **period**: the month (`2027-03`) for a monthly rule, the ISO week (`2027-W10`) for a weekly one. A recurrence gives at most one date in a period, whatever was edited.
- A rule is every N weeks on a weekday or every N months on a day, N from 1 to 99. A day a month lacks falls on its last day. It starts on a day and may stop after an inclusive end date or after 1 to 999 dates. The first date is the first one the rule gives on or after the start, which may be in the past.
- An edit replaces the values and the rule from a chosen day on, which is any day since the start, and overrides the edits that applied from that day or later. A recurrence stays an expense or an income.
- When the old and the new date of a period are on opposite sides of the chosen day, the person chooses which one the period keeps: the old one, by default, or the new one.
- The person chooses whether every N keeps counting from where it did or restarts at the edit. It keeps by default when N and the unit stay the same. It cannot be kept between weeks and months.
- Pause, resume and end apply from the person's today (ADR 0020). Today's date is dropped by a pause and an end, and a resume on that day brings it back. Ending is final: an ended recurrence takes no change, and a paused one can be edited.
- A date lost to a pause does not use up a count, and an edit does not reset the count.
- Like an entry, an expense names a place and an account with a method, or a credit card, always in one installment. An income names a source and a receiving account. Both take tags and a note. An unknown or archived record is refused when it is named. A boleto carries no due date.
- The slice declares its own ports for the records it names and for the person's today, answered by `crates/server`.

## Consequences

- Confirmations and skips can refer to an occurrence that keeps its identity through any edit. They are not changed by an edit, and pending dates are.
- A period already past can gain or move a date by an edit dated before it, until it is confirmed or skipped.
- A rule that needs two dates in one period, such as twice a month, is two recurrences.
- Yearly rules would need a new period and a new decision.
- Dates are computed from the history on every read, so a request for them is bounded to 1830 days.
