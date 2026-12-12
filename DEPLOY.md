# Deploying Creneau with Docker

The stack (`docker-compose.yml`) runs:

| Service | Role |
| --- | --- |
| `frontend` | The website. It also forwards `/api/*` to the API, so it's the only thing to expose. |
| `api` | The API, only reachable inside the Docker network. |
| `db` | Postgres database, stored in the `db-data` volume. |
| `cleanup` | Deletes events not visited for 3 months, once a day. |

```
Visitor → reverse proxy (HTTPS) → frontend ──/api/*──▶ api ──▶ db
```

The examples below use `creneau.example.com`; replace it with your domain.

## 1. Configure

Images for amd64 and arm64 are built by GitHub Actions on every push to `main` and published to `ghcr.io/valentinp72/creneau-api` and `ghcr.io/valentinp72/creneau-frontend`, so the server only needs two files:

```sh
mkdir creneau && cd creneau
curl -fsSLO https://raw.githubusercontent.com/valentinp72/creneau/main/docker-compose.yml
curl -fsSL https://raw.githubusercontent.com/valentinp72/creneau/main/.env.example -o .env
```

If the packages are private, make them public in their package settings on GitHub, or log in with a personal access token that has the `read:packages` scope: `docker login ghcr.io`.

Fill in `.env`:

- `SITE_URL`: the public address of the site.
- `POSTGRES_PASSWORD`: letters and digits only.
- `CRON_KEY`: any long random string, e.g. from `openssl rand -hex 32`.
- `ACCESS_CODE`: the code people need to create events.
- `MAILJET_*`: your Mailjet keys and a sender address validated in Mailjet. Leave empty to disable email notifications.

## 2. Start

```sh
docker compose pull
docker compose up -d
```

The website then listens on `http://127.0.0.1:8080` (change with `WEB_BIND` and `WEB_PORT`), ready for your reverse proxy.

To build from source instead, clone the whole repository and run `docker compose up -d --build`.

## 3. Reverse proxy

Point a DNS record for your domain at the server, then put a reverse proxy with HTTPS in front of the website. With nginx and a Let's Encrypt certificate (e.g. `certbot --nginx -d creneau.example.com`):

```nginx
server {
    listen 443 ssl;
    listen [::]:443 ssl;
    server_name creneau.example.com;

    # Managed by certbot
    ssl_certificate     /etc/letsencrypt/live/creneau.example.com/fullchain.pem;
    ssl_certificate_key /etc/letsencrypt/live/creneau.example.com/privkey.pem;

    location / {
        proxy_pass http://127.0.0.1:8080;
        proxy_http_version 1.1;
        proxy_set_header Host $host;
        # Used by the API's rate limiting: must overwrite whatever the visitor sent
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $remote_addr;
        proxy_set_header X-Forwarded-Proto $scheme;
    }
}

server {
    listen 80;
    listen [::]:80;
    server_name creneau.example.com;
    return 301 https://$host$request_uri;
}
```

If the reverse proxy runs in Docker, set `WEB_BIND=0.0.0.0` in `.env` and point it at the server's address (or put both in the same Docker network and use `http://frontend:3000`). Either way, port 8080 must not be reachable from the internet: everything must go through the reverse proxy.

## Updating

After pushing changes to `main`, wait for the "Docker images" workflow to finish on GitHub, then on the server:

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

Send people `https://creneau.example.com/?code=<ACCESS_CODE>` once; their browser remembers it. Changing `ACCESS_CODE` (then `docker compose up -d`) asks everyone for the new code.
