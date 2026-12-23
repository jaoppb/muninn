#!/usr/bin/env bash
# Creates the GitHub release of a tag, with its CHANGELOG.md section as the notes. A release
# candidate is a pre-release and never the "latest" release. Does nothing when the release exists,
# so a failed run can be repeated.
set -euo pipefail

tag="${1:?usage: release-publish.sh <release tag>}"

if gh release view "$tag" > /dev/null 2>&1; then
    echo "the release $tag exists already"
    exit 0
fi
notes="$(mktemp)"
trap 'rm -f "$notes"' EXIT
tools release notes "$tag" --output "$notes"
if [[ "$tag" == *-rc.* ]]; then
    channel=(--prerelease --latest=false)
else
    channel=(--latest)
fi
gh release create "$tag" --verify-tag --title "$tag" --notes-file "$notes" "${channel[@]}"
