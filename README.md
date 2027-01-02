# Muninn

A personal finance tracker: tagged expenses and incomes, bank accounts and credit cards, recurring bills and salaries, month views, reports and projections. Every change is kept as an event, so the history of your money is never rewritten.

Muninn is a Rust API (domain-driven, feature-sliced, event-sourced on SQLite) with a Preact web app, in English and Brazilian Portuguese.

- [`PRODUCT.md`](PRODUCT.md): what Muninn is, for whom, and what the MVP holds.
- [`docs/architecture.md`](docs/architecture.md): workspace layout, layers and the event-sourcing model.
- [`docs/adr/`](docs/adr/README.md): the decisions behind them.
- [`docs/glossary.md`](docs/glossary.md): the domain language, including the terms that are never translated.
- [Figma file](https://www.figma.com/design/7j1ggkeZY1LmCKRiBYrmq1): the design source of truth (cover only for now).
- [`AGENTS.md`](AGENTS.md): the rulebook for contributors, human or agent.

## Self-hosting

[`docs/self-hosting.md`](docs/self-hosting.md) runs the container image behind a reverse proxy with TLS, with backups, upgrades and what an operator must know about security.

## Configuration

The server reads its settings from the environment and names every invalid one before it refuses to start.

| Variable | Default | Value |
|----------|---------|-------|
| `MUNINN_DATABASE_PATH` | required | The database file. A missing last directory is created, inside one that exists |
| `MUNINN_MASTER_KEY_FILE` | required | A file of exactly 32 random bytes. Created for a new database when missing; keep it apart from the database |
| `MUNINN_PUBLIC_URL` | required | The origin people use, such as `https://muninn.example.org`; `http` only for localhost or a loopback address |
| `MUNINN_REGISTRATION` | `closed` | `closed` or `open`: whether people other than the first may register |
| `MUNINN_TIME_ZONE` | `UTC` | The IANA time zone, such as `America/Sao_Paulo`, of people who chose none ([effects of a change](docs/self-hosting.md#time-zone)) |
| `MUNINN_TRUSTED_PROXIES` | none | Comma-separated IP addresses or CIDR ranges of the reverse proxies whose `X-Forwarded-For` is believed |
| `MUNINN_LISTEN_ADDR` | `127.0.0.1:8080` | IP address and port |
| `MUNINN_LOG_FORMAT` | `human` | `human` or `json` |
| `MUNINN_LOG` | `info` | A `tracing` filter, such as `info,muninn=debug` |
| `MUNINN_REQUEST_ID` | `generate` | `generate` a new request id, or `accept` a UUID sent in `x-request-id` |

At start the server opens the database, applies pending migrations and checks the master key, and refuses to start if either fails. **Losing the master key file loses every event:** back it up, apart from the database. The server creates the database and the key readable by their owner only, and warns when they are readable by others or kept side by side. It takes no backup before migrating, so copy the database before an upgrade.

Read models are tables derived from the events. When an upgrade changes one, the server refuses to start and names the command: stop the server, then run `muninn read-models rebuild <name>` or `muninn read-models rebuild --all` with the same environment.

Health is at `/api/v1/health/live` and `/api/v1/health/ready`; `ready` answers 503 when the database does not.

## Users

While no user exists, the server prints a setup token on standard error at each start; the first registration needs it, in either registration mode. The operator can also manage users on the server's host, with the same environment and with the server running or not:

```bash
muninn users create ana@example.org --locale pt-BR
muninn users reset-password ana@example.org
```

Both print a generated password once; a reset also ends every session of the user. Muninn has no password change yet (#55), so the person keeps that password.

## Web app

The server serves the web app on the same origin as the API when it is built with the feature `web`, which embeds `web/dist` in the binary:

```bash
nix develop -c just web-build
nix develop -c cargo build --release -p muninn --features web
```

Without the feature the binary serves only the API. An upgrade of the app is a new binary.

## Development

The Nix flake devShell is the only supported toolchain.

```bash
nix develop        # or `direnv allow`
just setup         # install the git hooks
just check         # every check CI runs
```

The web app lives in `web/`; see [`web/README.md`](web/README.md).

The roadmap lives in the [milestones](https://github.com/jaoppb/muninn/milestones).

## Licence

Copyright (C) 2026 jaoppb. Muninn is licensed under the GNU Affero General Public License, version 3 only (`AGPL-3.0-only`): see [`LICENSE`](LICENSE).
