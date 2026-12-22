#!/usr/bin/env bash
# Records in nix/pnpm-deps.json the hash `nix build` fetches the web dependencies with, taken from
# web/pnpm-lock.yaml. Needs network.
set -euo pipefail

record=nix/pnpm-deps.json
system="$(nix eval --impure --raw --expr builtins.currentSystem)"
lockfile="$(sha256sum web/pnpm-lock.yaml | cut -d ' ' -f 1)"
previous="$(cat "$record")"
# A fake hash makes Nix fetch again: a known hash would be answered from the store, whatever the
# lockfile says.
fake="sha256-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="

write() {
    printf '{\n  "lockfile": "%s",\n  "hash": "%s"\n}\n' "$lockfile" "$1" > "$record"
}

write "$fake"
output="$(nix build --no-link ".#packages.$system.web.pnpmDeps" 2>&1 || true)"
hash="$(sed -n 's/^ *got: *//p' <<< "$output")"
if [[ -z "$hash" ]]; then
    printf '%s\n' "$previous" > "$record"
    printf '%s\ncould not take the hash of the web dependencies\n' "$output" >&2
    exit 1
fi
write "$hash"
echo "$record updated: commit it"
