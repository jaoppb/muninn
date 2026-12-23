#!/usr/bin/env bash
# Publishes the images of one release as one multi-arch image. Each archive is pushed by digest, so
# no per-architecture tag appears, and the manifest list gets the tags `tools release image tags`
# derives from the release tag. Needs a `docker login` to the registry.
set -euo pipefail

usage="usage: image-publish.sh <repository> <release tag> <image archive>..."
repository="${1:?$usage}"
release_tag="${2:?$usage}"
shift 2
: "${1:?$usage}"

tags="$(tools release image tags "$release_tag")"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

sources=()
for archive in "$@"; do
    layout="$work/${#sources[@]}"
    skopeo --insecure-policy copy "docker-archive:$archive" "oci:$layout:image"
    digest="sha256:$(skopeo inspect --raw "oci:$layout:image" | sha256sum | cut -d ' ' -f 1)"
    skopeo --insecure-policy copy --preserve-digests "oci:$layout:image" \
        "docker://$repository@$digest"
    sources+=("$repository@$digest")
done

targets=()
while IFS= read -r tag; do
    targets+=(--tag "$repository:$tag")
done <<< "$tags"
docker buildx imagetools create "${targets[@]}" "${sources[@]}"

digest="$(docker buildx imagetools inspect "${targets[1]}" --format '{{json .Manifest}}' |
    jq -r .digest)"
echo "published ${tags//$'\n'/ } as $repository@$digest"
if [[ -n "${GITHUB_OUTPUT:-}" ]]; then
    echo "digest=$digest" >> "$GITHUB_OUTPUT"
fi
