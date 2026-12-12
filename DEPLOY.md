# Deploying Creneau with Docker

The stack (`docker-compose.yml`) runs:

| Service | Role |
| --- | --- |
| `frontend` | The website. It also forwards `/api/*` to the API, so it's the only thing to expose. |
| `api` | The API, only reachable inside the Docker network. |
| `db` | Postgres database, stored in the `db-data` volume. |
| `cleanup` | Deletes events not visited for 3 months, once a day. |
| `cloudflared` | Optional, the Cloudflare tunnel (only with `--profile tunnel`). |

```
Visitor → Cloudflare → tunnel → frontend ──/api/*──▶ api ──▶ db
```

## 1. Configure

Images for amd64 and arm64 (e.g. Raspberry Pi with a 64-bit OS) are built by GitHub Actions on every push to `main` and published to `ghcr.io/valentinp72/creneau-api` and `ghcr.io/valentinp72/creneau-frontend`, so the NAS only needs two files:

```sh
mkdir creneau && cd creneau
curl -fsSLO https://raw.githubusercontent.com/valentinp72/creneau/main/docker-compose.yml
curl -fsSL https://raw.githubusercontent.com/valentinp72/creneau/main/.env.example -o .env
```

The first time the workflow runs, GitHub creates the two packages as **private**. Either make them public (on GitHub: your profile → Packages → `creneau-api` / `creneau-frontend` → Package settings → Change visibility), or log in on the NAS with a personal access token that has the `read:packages` scope: `docker login ghcr.io -u valentinp72`.

Fill in `.env`:

- `POSTGRES_PASSWORD`: letters and digits only.
- `CRON_KEY`: any long random string, e.g. from `openssl rand -hex 32`.
- `ACCESS_CODE`: the code people need to create events.
- `MAILJET_*`: your Mailjet keys and a sender address validated in Mailjet. Leave empty to disable email notifications.

## 2. Start

```sh
docker compose pull
docker compose up -d
```

The website is then available on the NAS at `http://<nas-ip>:8080` (change with `WEB_PORT`).

To build from source instead (slow on a Raspberry Pi), clone the whole repository and run `docker compose up -d --build`.

## 3. Cloudflare tunnel

In the Cloudflare dashboard (Zero Trust → Networks → Tunnels), add a public hostname to your tunnel:

- **Hostname**: `creneau.vpelloin.eu`
- **Service**: `http://<nas-ip>:8080`, or `http://frontend:3000` if cloudflared runs in this stack

To run cloudflared in this stack, put the tunnel token in `TUNNEL_TOKEN` and start with:

```sh
docker compose --profile tunnel up -d --build
```

Only the website needs a hostname; the API is reached through it.

## Updating

After pushing changes to `main`, wait for the "Docker images" workflow to finish on GitHub, then on the NAS:

```sh
docker compose pull
docker compose up -d
```

To go back to an earlier version, set `CRENEAU_VERSION=sha-<commit>` in `.env` and run the same commands.

Database migrations run automatically when the API starts.

## Backups

```sh
docker compose exec db pg_dump -U creneau creneau > creneau-backup.sql
```

## Sharing the access code

Send people `https://creneau.vpelloin.eu/?code=<ACCESS_CODE>` once; their browser remembers it. Changing `ACCESS_CODE` (then `docker compose up -d`) asks everyone for the new code.
