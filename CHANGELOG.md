# Changelog

All notable changes to this project are documented in this file. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project follows [Semantic Versioning](https://semver.org/).

Every pull request that changes behaviour, the HTTP API, the web app or the CI workflows adds an entry under `Unreleased` (one bullet, ending `(#issue, #PR)`), or carries the `skip-changelog` label. `just release-bump` moves `Unreleased` under the new version heading.

## [Unreleased]

### Added

- Repository bootstrap: Nix flake devShell, justfile, Lefthook, strict lints, cargo-deny, arch-lint, `tools.toml`, CI workflows, the rulebook and the founding docs and ADRs (#1, #66)
