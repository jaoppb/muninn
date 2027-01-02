# Self-hosting Muninn

This guide runs Muninn on one Linux host with Docker Compose, behind [Caddy](https://caddyserver.com), which gets and renews the TLS certificate. Read [Security](#security) before you let anybody else use it.

## What you need

- A Linux host with systemd, x86_64 or aarch64, with [Docker Engine and the Compose plugin](https://docs.docker.com/engine/install/).
- git, for the Compose files in `deploy/`.
- A domain name that points at the host, with ports 80 and 443 reachable.

## Get Muninn

```bash
git clone https://github.com/jaoppb/muninn.git
cd muninn
```

Each [release](https://github.com/jaoppb/muninn/releases) publishes the image `ghcr.io/jaoppb/muninn` for x86_64 and aarch64, so there is one from the first release on. Choose a version and pin it:

```bash
echo 'MUNINN_IMAGE=ghcr.io/jaoppb/muninn:0.1.0' >> deploy/.env   # the version you chose
```

A release is tagged with its version (`0.1.0`), its minor line (`0.1`) and `latest`; a release candidate only with its own (`0.1.0-rc.1`). Without `MUNINN_IMAGE`, Compose runs `latest`.

### Check where the image came from

Every published image carries a build provenance attestation. With the [GitHub CLI](https://cli.github.com), signed in:

```bash
gh attestation verify oci://ghcr.io/jaoppb/muninn:0.1.0 --repo jaoppb/muninn
```

### Or build the image yourself

This needs [Nix](https://nixos.org/download/) instead of a release:

```bash
nix --extra-experimental-features 'nix-command flakes' build
docker load < result
echo 'MUNINN_IMAGE=muninn:latest' >> deploy/.env
```

The image holds one static `muninn` binary with the web app in it. The first build takes several minutes.

## Keep logs for 30 days at most

The logs hold client addresses and user ids, which are personal data. The Compose file sends them to the systemd journal; tell the journal to delete what is older than 30 days:

```bash
sudo mkdir -p /etc/systemd/journald.conf.d
printf '[Journal]\nMaxRetentionSec=30day\nMaxFileSec=1day\n' |
    sudo tee /etc/systemd/journald.conf.d/muninn.conf
sudo systemctl restart systemd-journald
```

This applies to the whole journal of the host, not only to Muninn. Only root and the members of the `systemd-journal` and `docker` groups can read these logs: keep those groups small.

## Start

```bash
cd deploy
echo 'MUNINN_DOMAIN=muninn.example.org' >> .env   # your domain
docker compose up -d
curl https://muninn.example.org/api/v1/health/ready
```

The last command answers `{"status":"ok"}`. Run every `docker compose` command of this guide in `deploy/`.

## Back up the master key now

The first start creates the database and the master key, a file of 32 random bytes. **Without that file no event can be read and no password works, and nothing can recover it.** Copy it now, store it somewhere other than your database backups, and keep it secret:

```bash
(umask 077 && docker run --rm -v muninn_key:/from:ro alpine:3 tar -C /from -cf - . > muninn-key.tar)
```

Move `muninn-key.tar` off the host. It changes only if you start over with an empty database.

## Create the first user

While no user exists, each start prints a setup token. Read it, then open `https://muninn.example.org` and enter it with your email and password:

```bash
docker compose logs muninn | grep 'setup token'
```

A restart before the first registration prints a new token, and only the newest one works. After the first user it is useless.

Registration is then `closed`: only you create users. To let anybody who reaches the server register, add `MUNINN_REGISTRATION=open` to `deploy/.env` and run `docker compose up -d`.

## Operator commands

Both print a generated password once. Muninn has no password change yet (#55), so the person keeps that password.

```bash
docker compose exec muninn muninn users create ana@example.org --locale pt-BR
docker compose exec muninn muninn users reset-password ana@example.org
```

A reset also ends every session of the user.

## Configuration

Muninn reads `MUNINN_*` environment variables and refuses to start when one is invalid. To change one that `deploy/.env` does not cover, add it under `environment` in `deploy/compose.yaml`.

| Variable | Set here to | Meaning |
|----------|-------------|---------|
| `MUNINN_PUBLIC_URL` | `https://$MUNINN_DOMAIN`, by Compose | The origin people use; requests from another origin are refused |
| `MUNINN_DATABASE_PATH` | `/var/lib/muninn/data/muninn.db`, by the image | The database file |
| `MUNINN_MASTER_KEY_FILE` | `/var/lib/muninn/key/master.key`, by the image | The master key; created for an empty database only. A wrong or missing key stops the start |
| `MUNINN_LISTEN_ADDR` | `0.0.0.0:8080`, by the image | IP address and port |
| `MUNINN_TIME_ZONE` | `UTC`, by Compose; set it in `deploy/.env` | The [time zone](#time-zone) of people who chose none: an IANA name, such as `America/Sao_Paulo`. An unknown one stops the start |
| `MUNINN_TRUSTED_PROXIES` | Caddy's address, by Compose | Addresses or CIDR ranges of the reverse proxies whose `X-Forwarded-For` is believed |
| `MUNINN_REGISTRATION` | `closed`, by Compose | `closed` or `open` |
| `MUNINN_LOG_FORMAT` | default `human` | `human` or `json` |
| `MUNINN_LOG` | default `info` | A `tracing` filter, such as `info,muninn=debug` |
| `MUNINN_REQUEST_ID` | default `generate` | `generate` a request id, or `accept` a UUID sent in `x-request-id` |

## Time zone

A card statement closes at midnight at the start of its closing date, in the time zone of the person whose card it is. A person chooses a zone through the API (`PUT /api/v1/preferences/time-zone`; `GET /api/v1/time-zones` lists the names) or follows the server's `MUNINN_TIME_ZONE`.

Muninn remembers every choice and every default, and a person's today never goes back. This is what a change does to the statements, whether the person changes their own zone or you change the default for those who follow it:

| Change | Last closed statement | Open statement |
|--------|-----------------------|----------------|
| To a zone ahead (east) | Stays closed | Closes at once if its closing date has come in the new zone, and at the new zone's midnight otherwise |
| To a zone behind (west) | Stays closed: nothing reopens | Stays open longer: today stands still until the new zone reaches it, and the statement closes at a midnight of the new zone |

Clearing a choice is a change to the server's default. A new default does not touch people who chose a zone. No stored date changes. A new default applies from the start that first reads it.

## Volumes

| Volume | Holds | Back it up |
|--------|-------|------------|
| `muninn_data` | The database | Regularly |
| `muninn_key` | The master key | Once, apart from the database |
| `muninn_caddy-data`, `muninn_caddy-config` | Certificates and Caddy state | Not needed: Caddy gets new ones |

The server runs as user 65532 and owns both of its volumes. `docker compose down` keeps the volumes; `docker compose down --volumes` **deletes your data and your key**.

## Another reverse proxy

To use your own proxy instead of Caddy, it must:

- terminate TLS and serve `MUNINN_PUBLIC_URL`, which must be `https`;
- forward every path to port 8080 of `muninn`, leaving the `Origin` header as it is;
- append the client address to `X-Forwarded-For`;
- connect from an address listed in `MUNINN_TRUSTED_PROXIES`, and be the only thing that can reach port 8080.

It need not compress anything: Muninn already sends pages, assets and API answers with brotli or gzip to a browser that accepts them. Pass `Accept-Encoding` to it unchanged.

A proxy that is not listed still works, but every visitor then counts as one address for the sign-in limits.

## Back up the database

A backup is a copy of the database files, taken with the server stopped so that no write is half done:

```bash
docker compose stop muninn
(umask 077 && docker run --rm -v muninn_data:/from:ro alpine:3 tar -C /from -cf - . > "muninn-data-$(date +%F).tar")
docker compose start muninn
```

The backup holds every record in the clear: encrypt it, restrict who reads it, and delete old ones on a schedule.

### Restore

This replaces the database with the backup. `muninn-key.tar` must be the key of that database.

```bash
docker compose down
docker volume rm muninn_data muninn_key   # deletes the current data
docker compose create
docker run --rm -i -v muninn_data:/to alpine:3 tar -C /to -xpf - < muninn-data-2026-01-31.tar
docker run --rm -i -v muninn_key:/to alpine:3 tar -C /to -xpf - < muninn-key.tar
docker compose up -d
```

## Upgrade

Muninn takes no backup before it migrates the database, so [back it up](#back-up-the-database) first. Read the [changelog](../CHANGELOG.md), note the version you run, set the new one in `MUNINN_IMAGE` in `deploy/.env`, then:

```bash
git pull
cd deploy && docker compose pull muninn && docker compose up -d
```

If you build the image yourself, keep the old one and build the new one instead:

```bash
git pull
nix --extra-experimental-features 'nix-command flakes' build
docker tag muninn:latest muninn:previous
docker load < result
cd deploy && docker compose up -d
```

When an upgrade changes a read model, the server refuses to start and `docker compose logs muninn` says so. Rebuild them, then start again:

```bash
docker compose stop muninn
docker compose run --rm muninn read-models rebuild --all
docker compose up -d
```

To go back, set the old version in `MUNINN_IMAGE` (your own build: `docker tag muninn:previous muninn:latest`), and restore the backup taken before the upgrade: an older version may not read a migrated database.

## Security

The [threat model](threat-model.md) is the full account. What matters to you as the operator:

- **You can read everything.** Whoever has a shell on the host can read every user's data. Your users have to trust you, and should know it.
- **Payload encryption is not encryption at rest.** Events are encrypted, but the read models in the same database are plaintext. A stolen disk or backup exposes every user's records and email, with or without the master key. Encrypting the disk and the backups is your job.
- **The master key is backed up at creation and kept apart** from the database and from its backups. Losing it loses every event; storing it with the database takes away what it protects.
- **Logs hold personal data**: client addresses and user ids. Keep them at most 30 days and restrict who reads them.
- **If you modify Muninn** and let others use it over a network, the [AGPL-3.0](../LICENSE) (section 13) requires you to offer those users the Corresponding Source of your modified version. The web app shows no source link, so you have to provide it. Running an unmodified version needs nothing beyond the upstream repository.
