#!/usr/bin/env bash
# Loads the image into Docker, runs it from fresh volumes and checks that it serves the API and the
# web app and runs an operator command. Removes its container and volumes; the image stays loaded.
set -euo pipefail

archive="${1:?usage: image-smoke.sh <image archive>}"
name="muninn-smoke-$$"

cleanup() {
    status=$?
    if [[ "$status" != 0 ]]; then
        docker logs "$name" >&2 || true
    fi
    docker rm --force "$name" > /dev/null 2>&1 || true
    docker volume rm "$name-data" "$name-key" > /dev/null 2>&1 || true
}
trap cleanup EXIT

docker load --input "$archive"
docker run --detach --name "$name" --publish 127.0.0.1::8080 --read-only --tmpfs /tmp \
    --volume "$name-data:/var/lib/muninn/data" --volume "$name-key:/var/lib/muninn/key" \
    --env MUNINN_PUBLIC_URL=http://localhost:8080 muninn:latest > /dev/null

address="$(docker port "$name" 8080/tcp)"
curl --fail --silent --show-error --retry 30 --retry-delay 1 --retry-all-errors \
    "http://$address/api/v1/health/ready"
echo
page="$(curl --fail --silent --show-error "http://$address/")"
grep -qi '<!doctype html' <<< "$page"
docker exec "$name" muninn users create smoke@example.org | grep -q '^password: '
if docker logs "$name" 2>&1 | grep -q ' WARN '; then
    echo "the server warned at start" >&2
    exit 1
fi
echo "the image serves the API and the web app, and creates users"
