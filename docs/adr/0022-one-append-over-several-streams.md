# 0022. One append over several streams, and occurrences settled in their recurrence's stream

- Status: Accepted
- Date: 2027-01-02

ADRs are immutable once accepted. To change a decision, write a new ADR that
supersedes this one and update only the status line here.

## Context

Confirming an occurrence registers an entry and marks the occurrence, and voiding that entry returns the occurrence to pending. The entry is a stream of `entries` and the occurrence belongs to `recurrences`. The store wrote one stream per append, so two appends could be cut in half by a crash or a refusal, leaving an entry without its occurrence or the reverse, and a repair step would have had to find and finish them.

The same gap was already in the code as check-then-write: an entry was written after its account, card, place and tags were read, a statement payment after its paying account, a refund after its statement was seen open. A record archived or a statement closed between the check and the write went unnoticed.

## Decision

- The event store gains one operation, `AtomicAppend`, that writes **several streams in one transaction**: every part is written, or none is. Each part is the write of one stream, staged by that stream's `EventStream` with its own expected version, and a stream appears in at most one part. Read models of every part are applied in the same transaction.
- The operation also takes **guards**: streams it does not write, each with the version it must still have at the commit. A guard that moved, or that belongs to someone else, refuses the whole append.
- A part and a guard are plain values of `muninn-core`. A slice can hand them through a port to the slice that writes, so a write-side slice still never depends on another: `crates/server` passes them along.
- The store never retries. When a guard moved, the use case reads the guarded record once more and answers the domain refusal if there is one, otherwise HTTP 409.
- The existing check-then-write cases use it: the account, card, place and tags of an entry, the paying account of a statement payment, and a refund against its statement, guarded on the card's stream.
- The events of an occurrence live in the **stream of its recurrence** and name the period: `OccurrenceConfirmed`, `OccurrenceEntryVoided`, `OccurrenceAdjusted`, `OccurrenceAdjustmentRemoved`, `OccurrencesSkipped` and `OccurrenceSkipUndone`. A change of an occurrence names the recurrence's version in `If-Match`.
- Confirming appends the entry and `OccurrenceConfirmed` in one atomic append. The client sends the entry's id, so the same request again changes nothing. Voiding the entry appends its void and `OccurrenceEntryVoided` together: `entries` declares the port that asks for the other part, and `crates/server` answers it from `recurrences`.
- The rules of an occurrence (pending, confirmed, skipped, overdue, and what each takes) are a pure module of `muninn-core`, so that the payments of a loan can follow them.
- `GET /occurrences` lists what is left to settle **oldest first**: every overdue occurrence, then the pending ones of the next days. This departs from ADR 0017, whose lists are newest first, because the oldest one is the one to act on.
- `RecurrenceDeclared` has schema version 2, which says whether the dates before the day of the declaration are occurrences. Version 1 reads as not.

## Consequences

- No state exists in which an entry and its occurrence disagree, so there is no repair step and no intent to store.
- Slices stay isolated in code, but one transaction now spans their streams: an atomic append needs every stream in the same store, which a split of the database by slice would have to undo.
- A guard makes a write fail when an unrelated change moved the guarded stream, such as a renamed account: the use case checks once more and the client sees a 409 only when the record is still acceptable and the second write also loses.
- A recurrence's version moves with every occurrence settled, so two changes of different occurrences of one recurrence can conflict.
- Voiding an entry looks for the recurrence that confirmed it among the person's recurrences, with no read model of its own.
