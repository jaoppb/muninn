# Muninn agent rules

Muninn is a personal finance tracker: a Rust API (domain-driven, feature-sliced, event-sourced on SQLite) and a Preact web app. This file is the canonical rulebook for humans and agents. `CLAUDE.md` is a symlink to it, so every harness reads the same rules.

Read `PRODUCT.md` for what Muninn is, `docs/architecture.md` for how it is built, `docs/adr/` for why, and `docs/glossary.md` for the words to use.

## 1. Issue workflow

- **Hierarchy.** Standalone issues under release milestones. Native GitHub sub-issues may break a task into steps.
- **MVP driven.** A milestone is a usable release. An issue delivers the simplest version that works end to end; refinements are later issues, not scope added to the current one.
- **Milestones.** Every open issue belongs to a milestone declared in `tools.toml` `[github.milestones]`, the single source of truth. Docs and templates do not list milestones.
- **Labels.** `tools.toml` `[github.labels]` is the single source of truth, and `[github.issue_templates]` maps each template in `.github/ISSUE_TEMPLATE/` to its label and title prefix. `just repo-check` fails when the templates or the list below drift from `tools.toml`. Every issue carries exactly one `type:` label and at least one `area:` label. `security` and `accessibility` mark issues that need that review. `skip-changelog` and `api-breaking` are pull request labels, never issue labels.
<!-- labels:start -->
- `type:feat`
- `type:fix`
- `type:chore`
- `type:docs`
- `type:refactor`
- `type:spike`
- `area:platform`
- `area:identity`
- `area:accounts`
- `area:cards`
- `area:entries`
- `area:recurrences`
- `area:reports`
- `area:web`
- `area:design`
- `area:i18n`
- `area:tooling`
- `area:docs`
- `security`
- `accessibility`
- `skip-changelog`
- `api-breaking`
<!-- labels:end -->
- **Creation and triage.** File issues from the matching template (it applies the `type:` label and title prefix), set the `area:` label(s), assign the milestone, and link dependencies with native GitHub blocked-by links (also listed in the template's `Dependencies` field). An issue never blocks an issue of an earlier release.
- **Body.** `### Description`, `### Dependencies` and `### Definition of Done`, the last one as observable, checkable outcomes.

## 2. Branches, commits and pull requests

- Branch: `<type>/<issue>` (`feat/7`, `docs/3`).
- Commit and pull request title: `type: subject (#issue)`, where `type` is one of the `type:` labels. No scopes. The one exception is a Dependabot pull request (`.github/dependabot.yml`), whose title and commits name no issue.
- Close with `Closes #issue` in the pull request body and the branch's final commit; use `Refs #issue` on intermediate commits.
- Fill in `.github/pull_request_template.md`.
- Merge method: **merge commit only**. Squash and rebase are disabled and merged branches are deleted (`tools.toml` `[github.repository.settings]`). Rebase your own branch on `origin/main` before the pull request, never rewrite it afterwards.
- **Changelog.** `CHANGELOG.md` (Keep a Changelog, `Unreleased` on top) is the single place for what changed per release. A pull request that touches `crates/`, `web/`, `.github/actions/` or `.github/workflows/` adds one `Unreleased` bullet ending `(#issue, #PR)`, or carries the `skip-changelog` label; `just changelog-check` fails otherwise.
- **Releases.** See below.

### Releases

1. File or pick the release issue, then on an up-to-date `main` with a clean tree run `just release-bump <target> --issue <n>`. The target is `0.1.0-rc.1` (or `minor --rc`) for a first candidate, `rc` for the next one, `final` for the release of the current candidate, or `major`, `minor`, `patch` or `X.Y.Z`. `--dry-run` previews. It runs `just check` and `just issues-check`, bumps `[workspace.package].version`, rotates the changelog and opens the pull request. The branch is `chore/<n>`, so no branch of that name may exist. A final release also closes its milestone in `tools.toml`, and is refused while the milestone has open items.
2. The person merges the pull request. That is the release: `.github/workflows/release.yml` tags `vX.Y.Z`, builds and smoke-tests the image on x86_64 and aarch64, publishes it to `ghcr.io/jaoppb/muninn` with a build provenance attestation, creates the GitHub release from the changelog section and, for a final release, runs `just milestones-sync`.
3. Image tags: a final release gets `X.Y.Z`, `X.Y` and `latest`; a candidate only `X.Y.Z-rc.N`, and its GitHub release is a pre-release.
4. After the first publication only, the person makes the `muninn` package public in its settings on GitHub.

The tag `v0.0.0` on the initial commit is not a release: it was made by hand as the base of the first changelog compare links and must stay. A tag is never moved: fix a broken release with the next version. If the workflow fails, re-run its failed jobs. To release a tag again, or a bump that was not tagged, run the workflow by hand from `main` with the tag. That run moves `X.Y` and `latest` to that tag, so use it for the newest release only, and it does not sync the milestones: run `just milestones-sync` yourself.

## 3. Developer setup and Git hooks

- **Nix devShell (mandatory).** The `flake.nix` devShell (Rust, Node and pnpm), pinned by `flake.lock` and `rust-toolchain.toml`, is the only supported toolchain. Enter it with `nix develop` (or `direnv allow`), or run one recipe with `nix develop -c just <recipe>`. The justfile's `_devshell` guard makes every recipe fail outside it; only `just --list` works anywhere.

- **just is the only entry point.** Hooks and CI call `just` recipes. Do not duplicate check logic in a workflow or a hook: add a recipe and call it.

- **Setup.** `just setup` installs the Lefthook hooks.

- **`pre-commit`**: `just fmt-check`, `just lint` and, for changes under `web/`, `just web-lint`.

- **`pre-push`**: `just check-offline`, `just actions-check`, `just deny-advisories`, `just web-audit` and `just repo-check`. All but the first need network; `actions-check` and `repo-check` also need `gh` authentication. Offline, skip only those: `LEFTHOOK_EXCLUDE=actions-check,deny-advisories,web-audit,repo-check git push`. The first `just web-check` needs network to fill the pnpm store.

- **Recipes.**

  | Recipe | Does |
  |--------|------|
  | `just fmt` / `fmt-check` | Format, or check the format of, Rust (rustfmt) and Markdown (rumdl) |
  | `just lint` | Build the web app, then Clippy over the workspace, warnings are errors |
  | `just test` | Build the web app, then `cargo nextest` over the workspace |
  | `just openapi` / `openapi-check` | Write `docs/openapi/v1.json` from the routes / fail when it is stale |
  | `just api-breaking <base> [labels]` | `oasdiff` against the document at the merge base; breaking or possibly breaking changes fail unless labelled `api-breaking` |
  | `just arch-check` | The layering rules of `arch-lint.toml` |
  | `just structure-check` | The structural rules of `[architecture]` in `tools.toml` |
  | `just deny` / `deny-advisories` | `cargo-deny`: bans, licences and sources (offline) / advisories (network) |
  | `just workflows-check` | `actionlint` and `shellcheck` |
  | `just api-types` / `api-types-check` | Write `web/src/api/v1.d.ts`, `server.ts` and `currencies.ts` from `docs/openapi/v1.json` / fail when they are stale |
  | `just web-check` | The web app: locked install, Biome, `tsc`, design tokens, API types, message catalogs, Vitest and build |
  | `just web-fmt` / `web-tokens` | Format and fix the web app / write its Tailwind theme from the token snapshot |
  | `just web-i18n-check` | The message catalogs: same keys and parameters in `en` and `pt-BR`, a message for every API error code, never-translated terms unaltered |
  | `just web-audit` | `pnpm audit`: a web dependency with a known vulnerability of any severity fails (network) |
  | `just check-offline` | All of the above except `web-audit` |
  | `just check` | `check-offline` plus `actions-check`, `deny-advisories`, `web-audit` and `release-check` |
  | `just image` / `image-smoke` | Build the container image into `./result` / also load it into Docker and check that it runs |
  | `just image-publish <repository> <tag> <archive>...` | Publish a release's image archives as one multi-arch image (the release workflow; network) |
  | `just release-tag-push` / `release-tag-dispatch` / `release-publish` | Tag a release and create its GitHub release (the release workflow) |
  | `just pnpm-hash` | Record the hash of the web dependencies in `nix/pnpm-deps.json` (network) |
  | `just issues-check` / `repo-check` | Audit the issues / the repository against `tools.toml` |

- **Container image.** `nix build` builds it (`docs/self-hosting.md`, `flake.nix`, `nix/`). It fetches the web dependencies against a fixed hash, so **every change of `web/pnpm-lock.yaml` updates that hash**: run `just pnpm-hash` and commit `nix/pnpm-deps.json` with the lockfile. Otherwise the `Image` checks fail and name the recipe. A Dependabot pull request for the web app gets it as a follow-up commit on its branch (`chore: update the web dependencies hash`).

- **Ruleset and audit token.** `[github.rulesets]` in `tools.toml` protects `main`: pull request, merge commit only, no deletion or force push, and the `Workspace Check & Test`, `Changelog Entry`, `API Compatibility`, `Image (x86_64)` and `Image (aarch64)` checks, so those CI job names are frozen. CI audits the repository with the shared `jaoppb/tools` `audit-repo.yml` workflow. Only a push to `main` reads the merge settings and rulesets, with a short-lived token of a GitHub App (Administration: read and write, which GitHub requires to return the ruleset's bypass actors, and Metadata: read) whose `AUDIT_APP_CLIENT_ID` and `AUDIT_APP_PRIVATE_KEY` are secrets of the `main`-only `repo-audit` environment. `ci.yml` passes both to the shared workflow by name, never with `secrets: inherit`, or it receives them empty. A pull request audits the rest and skips those two with a notice, so a change of them in `tools.toml` is only audited after the merge.

- **Repository sync.** `just repo-sync` and `just milestones-sync` write `tools.toml` to the live repository. Run them only from an up-to-date `main`, after the person asks. The one exception is the release workflow, which runs `just milestones-sync` after a final release (Releases, section 2).

## 4. Architecture

`docs/architecture.md` is the reference. The rules that are enforced:

- Dependencies point one way: `core <- shared <- features/* <- server`.
- Inside a slice: `domain <- application <- adapters`. `domain` is pure (no IO, runtime, HTTP, SQL, serialization, logging). `application` declares ports and does no IO. `adapters` implement them.
- A write-side slice never depends on another slice. A cross-slice need is a port declared by the consumer and implemented in `crates/server`.
- Events are the source of truth. No use case updates a read model except by applying an event, and no code updates or deletes a stored event.
- A crate is created by the first issue that needs it, and adds its scope and isolation rule to `arch-lint.toml` and its layer paths to `tools.toml` in the same pull request.

Changing a rule means editing `arch-lint.toml` or `[architecture]` in a pull request that explains why, with an ADR when the reversal would cross a boundary.

## 5. Code and test conventions

- **Lints.** The policy in `Cargo.toml` (`[workspace.lints]`) and `clippy.toml` is strict: Clippy `all`, `pedantic`, `nursery` and `cargo` are denied, and `unsafe`, `unwrap`/`expect`/`panic`, indexing, `as` conversions, float and unchecked arithmetic, printing, `todo!` and `dbg!` are forbidden outside tests, as are missing docs and `unreachable_pub`. Every crate opts in with `[lints] workspace = true`.
- **No `#[allow]`.** Do not suppress a lint or an architecture rule; fix the code.
- **Small things.** Functions of at most 25 lines and 3 parameters; structs of at most 4 fields, no primitive fields in multi-field structs of `domain` and `application` (wrap them in value objects), no `pub` fields, no tuples in signatures; files of at most 250 lines.
- **HTTP API.** Endpoints follow ADR 0017. Register each with `routes!`, never a bare `.route()`, so it is in the OpenAPI document, and commit the output of `just openapi` with the change.
- **Errors.** One `thiserror` enum per layer boundary. `anyhow` is banned.
- **Async.** `tokio`. Ports are traits with native `fn -> impl Future + Send`; `async-trait` is banned.
- **Money.** Always the `Money` value object, never a bare integer and never a float.
- **Events.** Named in the past tense in the domain language (`ExpenseRegistered`). A released event is never changed: add a new version and an upcaster.
- **Ownership.** Every command and query takes the acting user, and every slice has a contract test proving one user cannot read or change another's data.
- **Dependencies.** `[workspace.dependencies]` only, exact `=x.y.z` pins, `default-features = false` with the features named. `deny.toml` gains a licence or a `skip` only in the pull request that needs it, with the reason. A pull request lists each new crate and why.
- **Tests.** `just test`. Test names are behaviour sentences. In-memory fakes, no mocking crates; one contract suite per port, run against the fake and the real adapter. A bug fix starts with a failing test.
- **Language.** Code, comments, commits and documentation are in English and use the words of `docs/glossary.md`. The never-translated terms keep their spelling everywhere.
- **Web.** TypeScript in `web/`. Biome runs every rule group; a rule is turned off in `web/biome.jsonc` with its reason, never suppressed inline. Dependencies use exact versions and the pnpm lockfile is committed. Colours, type, radii and spacing come from the generated theme (`web/README.md`).
- **Localization.** No user-facing text outside the web app's message catalogs. Every key exists in `en` and `pt-BR` in the pull request that adds it.
- **Design.** No screen is built without an approved Figma frame (ADR 0008).
- **impeccable.** Use the vendored skill (`.agents/skills/impeccable`, linked from `.claude/skills`) when designing, building or reviewing UI: Figma frames or `web/`. Figma wins and impeccable never overrides an approved frame. `DESIGN.md` mirrors Figma and is regenerated with `impeccable document`, never edited by hand. Do not edit or update the vendored copy in place: upgrading is a fresh copy of an upstream release tag (plus its `LICENSE` and `NOTICE.md`) and an update of `skills-lock.json`, whose `computedHash` is the SHA-256 of every file's relative path and bytes, in path order.
- **Formatting.** `rustfmt.toml` and `.rumdl.toml` are authoritative; run `just fmt`.

## 6. Repository memory

`.ai-memory.toml` opts this repository into ai-memory. Durable project rules belong in this file; decisions belong in `docs/adr/`.
