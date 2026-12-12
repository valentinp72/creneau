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

```sh
git clone https://github.com/valentinp72/creneau.git
cd creneau
cp .env.example .env
```

Fill in `.env`:

- `POSTGRES_PASSWORD`: letters and digits only.
- `CRON_KEY`: any long random string, e.g. from `openssl rand -hex 32`.
- `ACCESS_CODE`: the code people need to create events.
- `MAILJET_*`: your Mailjet keys and a sender address validated in Mailjet. Leave empty to disable email notifications.

## 2. Start

```sh
docker compose up -d --build
```

The first build takes a while (the API is compiled from source). The website is then available on the NAS at `http://<nas-ip>:8080` (change with `WEB_PORT`).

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

```sh
git pull
docker compose up -d --build
```

Database migrations run automatically when the API starts.

## Backups

```sh
docker compose exec db pg_dump -U creneau creneau > creneau-backup.sql
```

## Sharing the access code

Send people `https://creneau.vpelloin.eu/?code=<ACCESS_CODE>` once; their browser remembers it. Changing `ACCESS_CODE` (then `docker compose up -d`) asks everyone for the new code.
