# Muninn

A personal finance tracker: tagged expenses and incomes, bank accounts and credit cards, recurring bills and salaries, month views, reports and projections. Every change is kept as an event, so the history of your money is never rewritten.

Muninn is a Rust API (domain-driven, feature-sliced, event-sourced on SQLite) with a Preact web app, in English and Brazilian Portuguese.

- [`PRODUCT.md`](PRODUCT.md): what Muninn is, for whom, and what the MVP holds.
- [`docs/architecture.md`](docs/architecture.md): workspace layout, layers and the event-sourcing model.
- [`docs/adr/`](docs/adr/README.md): the decisions behind them.
- [`docs/glossary.md`](docs/glossary.md): the domain language, including the terms that are never translated.
- [Figma file](https://www.figma.com/design/7j1ggkeZY1LmCKRiBYrmq1): the design source of truth (cover only for now).
- [`AGENTS.md`](AGENTS.md): the rulebook for contributors, human or agent.

## Development

The Nix flake devShell is the only supported toolchain.

```bash
nix develop        # or `direnv allow`
just setup         # install the git hooks
just check         # every check CI runs
```

The roadmap lives in the [milestones](https://github.com/jaoppb/muninn/milestones).

## Licence

Copyright (C) 2026 jaoppb. Muninn is licensed under the GNU Affero General Public License, version 3 only (`AGPL-3.0-only`): see [`LICENSE`](LICENSE).
