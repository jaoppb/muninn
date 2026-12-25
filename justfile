set shell := ["bash", "-euo", "pipefail", "-c"]

eager _devshell := if env("MUNINN_DEVSHELL", "") == "" { error("run just inside the flake devShell: 'nix develop -c just <recipe>', or enter it with 'nix develop' or 'direnv allow'") } else { "" }

# Show the available recipes.
default:
    @just --list

# Install the git hooks.
setup:
    lefthook install

# Format Rust and Markdown in place.
fmt:
    cargo fmt --all
    rumdl fmt .

# Fail if Rust or Markdown is not formatted.
fmt-check:
    cargo fmt --all --check
    rumdl check .

# Lint the workspace with Clippy; warnings are errors. All features embed the built web app.
lint: web-build
    cargo clippy --workspace --all-targets --all-features -- -D warnings

# Write the OpenAPI document generated from the server's routes.
openapi: _openapi-generate
    mkdir -p docs/openapi
    cp target/openapi.json docs/openapi/v1.json

# Fail if the committed OpenAPI document differs from the routes.
openapi-check: _openapi-generate
    diff -u docs/openapi/v1.json target/openapi.json || { echo "docs/openapi/v1.json is stale: run 'just openapi'" >&2; exit 1; }

_openapi-generate:
    mkdir -p target
    cargo run --quiet -p muninn --example openapi > target/openapi.json

# Fail when the OpenAPI document breaks the one at the merge base, unless labelled `api-breaking`.
api-breaking base labels="":
    #!/usr/bin/env bash
    export BASE={{ quote(base) }} LABELS={{ quote(labels) }}
    set -euo pipefail
    document=docs/openapi/v1.json
    merge_base="$(git merge-base "$BASE" HEAD)"
    if [[ -z "$(git ls-tree --name-only "$merge_base" -- "$document")" ]]; then
        echo "no $document at the merge base: nothing to compare"
        exit 0
    fi
    mkdir -p target
    git show "$merge_base:$document" > target/openapi-base.json
    fail=(--fail-on WARN)
    if [[ ",$LABELS," == *,api-breaking,* ]]; then
        echo "labelled api-breaking: findings are reported and do not fail"
        fail=()
    fi
    oasdiff breaking "${fail[@]}" target/openapi-base.json "$document"

# Run the workspace tests with nextest. All features embed the built web app.
test: web-build
    cargo nextest run --workspace --all-features --no-tests=pass

# Enforce the layering rules of arch-lint.toml.
arch-check:
    cargo test -p muninn-architecture-tests

# Enforce the structural rules of [architecture] in tools.toml (struct shape, file size, no lint exceptions).
structure-check:
    tools architecture check

# Check dependency bans, licences and sources (offline).
deny:
    cargo deny check bans licenses sources

# Check dependencies against the RustSec advisory database (network).
deny-advisories:
    cargo deny check advisories

# Lint the GitHub workflows and the scripts.
workflows-check:
    actionlint
    shellcheck scripts/*.sh

# Every check that needs no network.
check-offline: fmt-check lint workflows-check deny arch-check structure-check openapi-check test web-check

# Every check; the ones added here need network and gh authentication.
check: check-offline actions-check deny-advisories web-audit release-check

# Lint, types, design tokens, tests and build of the web app. Needs network only to fill the pnpm store.
web-check: web-install web-lint web-types web-tokens-check api-types-check web-i18n-check web-test web-build

# Install the web dependencies exactly as locked.
[working-directory('web')]
web-install:
    pnpm install --frozen-lockfile --prefer-offline

# Lint the web app and check its format with Biome; warnings are errors.
[working-directory('web')]
web-lint: web-install
    pnpm exec biome ci --error-on-warnings .

# Format the web app and apply Biome's safe fixes.
[working-directory('web')]
web-fmt: web-install
    pnpm exec biome check --write .

# Type-check the web app.
[working-directory('web')]
web-types: web-install
    pnpm exec tsc --noEmit

# Write the Tailwind theme from web/design/figma-tokens.json.
[working-directory('web')]
web-tokens: web-install
    node scripts/tokens/cli.ts write

# Fail when the token snapshot, the generated CSS and DESIGN.md disagree.
[working-directory('web')]
web-tokens-check: web-install
    node scripts/tokens/cli.ts check

# Fail when a catalog misses a key or an API error code, or alters a never-translated term.
[working-directory('web')]
web-i18n-check: web-install
    node scripts/i18n/cli.ts

# Run the web tests with Vitest.
[working-directory('web')]
web-test: web-install
    pnpm exec vitest run

# Build the web app into web/dist.
[working-directory('web')]
web-build: web-install
    pnpm exec vite build

# Install the API type generator, a pnpm project of its own, exactly as locked.
[working-directory('web/tools/api-types')]
api-types-install:
    pnpm install --frozen-lockfile --prefer-offline

# Write web/src/api/v1.d.ts (the API types), server.ts (its base) and currencies.ts from docs/openapi/v1.json.
[working-directory('web/tools/api-types')]
api-types: api-types-install
    node generate.ts ../../../docs/openapi/v1.json ../../src/api/v1.d.ts ../../src/api/server.ts ../../src/api/currencies.ts

# Fail when web/src/api/v1.d.ts, server.ts or currencies.ts is not what `just api-types` writes; also type-checks the generator.
[working-directory('web/tools/api-types')]
api-types-check: api-types-install
    #!/usr/bin/env bash
    set -euo pipefail
    pnpm exec tsc6 --noEmit --project .
    out="$(mktemp -d)"
    trap 'rm -rf "$out"' EXIT
    node generate.ts ../../../docs/openapi/v1.json "$out/v1.d.ts" "$out/server.ts" "$out/currencies.ts"
    for file in v1.d.ts server.ts currencies.ts; do
        diff -u "../../src/api/$file" "$out/$file" || { echo "web/src/api/$file is stale: run 'just api-types'" >&2; exit 1; }
    done

# Fail on a web dependency with a known vulnerability of any severity (network).
[working-directory('web')]
web-audit:
    pnpm audit
    pnpm --dir tools/api-types audit

# Build the container image into ./result (needs network for what the Nix store lacks).
image:
    nix build --print-build-logs || { echo "if the failure is a hash mismatch of the web dependencies, run 'just pnpm-hash' and commit nix/pnpm-deps.json" >&2; exit 1; }

# Build the image and check that it runs (needs Docker).
image-smoke: image
    scripts/image-smoke.sh result

# Record the hash of the web dependencies in nix/pnpm-deps.json, after web/pnpm-lock.yaml changes.
pnpm-hash:
    scripts/pnpm-hash.sh

# Audit the pinned `uses:` references of the workflows.
actions-check:
    tools actions check

# Audit the live repository (settings, labels, milestones, rulesets, templates) against tools.toml.
repo-check:
    tools repo check

# Apply tools.toml to the live repository. Run only from an up-to-date main, when the person asks.
repo-sync:
    tools repo sync

# Audit the open issues against the workflow rules.
issues-check:
    tools issues check

# Create, rename and close the live milestones to match tools.toml.
milestones-sync:
    tools repo milestones sync

# Open the pull request that bumps the version and rotates the changelog.
release-bump target *args:
    tools release bump {{ target }} {{ args }}

# Prove the [release] table of tools.toml loads.
release-check:
    tools release check

# Tag the pushed head when the push changed the version (the release workflow).
release-tag-push before after:
    tools release tag push {{ quote(before) }} {{ quote(after) }}

# Recovery: create the release tag at HEAD when missing, or release it as it is.
release-tag-dispatch tag:
    tools release tag dispatch {{ quote(tag) }}

# Push the image archives of a release as one multi-arch image (needs `docker login`).
image-publish repository tag +archives:
    scripts/image-publish.sh {{ quote(repository) }} {{ quote(tag) }} {{ archives }}

# Create the GitHub release of a tag from its CHANGELOG.md section.
release-publish tag:
    scripts/release-publish.sh {{ quote(tag) }}

# Fail when a pull request that touches the watched paths has no CHANGELOG.md entry.
changelog-check base labels="":
    #!/usr/bin/env bash
    export BASE={{ quote(base) }} LABELS={{ quote(labels) }}
    set -euo pipefail
    tools changelog check --base "$BASE" --labels "$LABELS" --skip-label skip-changelog --changelog CHANGELOG.md --watch crates/ --watch web/ --watch .github/actions/ --watch .github/workflows/
