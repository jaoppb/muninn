# 0006. Records belong to a user

- Status: Accepted
- Date: 2026-12-22

## Context

Shared family or house accounts are wanted, at very low priority. Scoping every record to a household from the first day would make sharing cheap later, at the cost of an extra concept in every MVP feature.

## Decision

Every stream belongs to exactly one user, recorded in the event metadata and in every read model. The application layer checks ownership on every command and query, and each slice proves it with an isolation contract test.

Sharing is designed when its issue is refined, not before.

## Consequences

- The MVP has one ownership rule and no membership model.
- Sharing will need new events that grant access and a migration of the authorization check from "owner" to "owner or member". Because ownership is checked in one place per slice, that change is contained, but it is real work.
