# 0015. A public registration status

- Status: Accepted
- Date: 2026-12-22

## Context

The sign-up screen differs on a server with no user (it asks for the setup token), on a server with open registration and on one with closed registration. The web app could only tell them apart by submitting a registration and reading the refusal, so the first person would type an email and a password before being asked for the token, and each attempt would count toward the registration limit (ADR [0013](0013-request-protection.md)).

## Decision

This ADR extends ADR 0013 and supersedes none of it. `GET /registration` joins the public routes. It answers `{"status": "setup" | "open" | "closed"}`: `setup` while no user exists, then the value of `MUNINN_REGISTRATION`. It changes nothing and is not rate limited.

## Consequences

- The web app shows the right screen on load, and sends every visitor of a fresh server to set it up.
- Anyone who reaches the server can read whether it has a user and whether registration is open. A registration attempt already revealed both.
