# 0020. A day for each person, derived from their time zones

- Status: Accepted
- Date: 2027-01-01

ADRs are immutable once accepted. To change a decision, write a new ADR that
supersedes this one and update only the status line here.

## Context

Statements closed by the UTC day, so a person far from UTC saw them close hours before or after their own midnight. A zone can be changed, by the person or by the operator, and a plain "today in the current zone" would then go back a day and reopen a closed statement. Closings could be recorded as events when they happen, which needs a scheduler or a write on read, or be derived from what is already stored.

## Decision

- A new event-sourced slice, `preferences`, keeps the zone each person chose. It also keeps every default the server has had (`MUNINN_TIME_ZONE`, UTC when unset), in a table of its own because the default is configuration, not an event of a person.
- A person's today is the latest day they have reached under any zone that has applied to them.
- Whether a statement is closed is derived from the card's history and the person's today. No event closes a statement and nothing is scheduled.
- A change of a card's closing day stores the day it was made.
- `cards`, `entries` and `reports` declare their own port for a person's today, answered by `crates/server`.
- `jiff`, with the IANA database bundled, replaces the `time` crate. The binary does not depend on the host's zone files.

## Consequences

- A closed statement never reopens, and no process has to run at midnight.
- After a move west, a person's today stands still until the new zone catches up.
- The history of defaults is not derived from events: it must survive a read model rebuild and be in every backup. A restore to before a change loses that change.
- A new time zone database arrives with an upgrade of Muninn.
- The rule is read on each use, from a history that grows with each change of zone.
