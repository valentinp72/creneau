# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

Crab Fit is a scheduling tool for finding a time that works for everyone. It is a monorepo with three independent parts: a Rust API (`api/`), a Next.js frontend (`frontend/`), and a browser extension (`browser-extension/`). There is no root-level build. Run commands from inside the relevant folder.

## Commands

### API (`api/`, Rust, axum)
- `cargo run`: builds and starts the API at http://localhost:3000 with the in-memory adaptor (the default).
- `cargo run --features sql-adaptor` / `--features datastore-adaptor`: uses a different storage backend. The SQL adaptor needs `DATABASE_URL` set, either in the environment or in `api/.env` (loaded by dotenvy).
- `cargo clippy`: this is the only check CI runs. CI sets `RUSTFLAGS="-Dwarnings"`, so any warning fails the build. Run `RUSTFLAGS="-Dwarnings" cargo clippy` to match CI.
- `cargo test`: runs the unit tests (currently only in `src/notifications.rs`). Run a single test with `cargo test <name>`.

### Frontend (`frontend/`, Next.js 13 app router, TypeScript, SCSS modules)
- `yarn`, then `yarn dev`: starts the dev server at http://localhost:1234. The browser calls the API through the Next.js `/api/*` proxy (rewrites in `next.config.js`), and server components call it directly. Both use `API_URL` from `.env.local` (http://127.0.0.1:3000). Override values in a `.env` file.
- `yarn lint --max-warnings 0`: CI fails on any lint warning, including import-sort, indent and spacing warnings.
- `yarn tsc`: type check, also run in CI.
- `yarn build`: production build.

### Browser extension
The extension is just an iframe of `/create`. To test it, point the iframe `src` in `popup.html` at `http://localhost:1234/create`. Visiting `/create` directly outside an iframe redirects to the full create form.

## Architecture

### API
- `src/main.rs` wires up the axum router, CORS, rate limiting (tower_governor) and the Swagger UI at `/docs`. All handlers are generic over an `Adaptor` held in shared `ApiState` behind `Arc<Mutex<…>>`.
- Routes live in `src/routes/` (event, person, stats, tasks). Request and response types are in `src/payloads.rs`. OpenAPI docs come from utoipa annotations, so new routes or payloads must also be registered in `src/docs.rs`.
- **Storage adaptors**: `common/` defines the `Adaptor` trait and the `Event`, `Person` and `Stats` structs. Each backend is a separate workspace crate in `adaptors/{memory,sql,datastore}`. The backend is chosen at compile time through Cargo features in `src/adaptors.rs`, which has a `#[cfg(feature = …)]` version of `create_adaptor` for each feature. To add an adaptor:
  1. Add the crate and a feature of the same name to the root `Cargo.toml`.
  2. Add a `create_adaptor` version for the new feature.
  3. Add a matching `not(feature)` guard to the memory fallback.
  4. Document the adaptor in `api/README.md`.

  `adaptors/README.md` covers this in more detail. The project spells it "adaptor", not "adapter".
- The SQL adaptor uses SeaORM, with entities in `adaptors/sql/src/entity` and migrations in `adaptors/sql/src/migration`. Production (`Dockerfile`) builds with `datastore-adaptor`.
- Person passwords are bcrypt-hashed. The client sends them base64-encoded as an `Authorization: Bearer` header.
- **Email notifications** (`src/notifications.rs`): an event can have an optional `notification_email`, which must never be returned in `EventResponse`. `update_person` schedules a Mailjet email that is debounced per event in memory, because the frontend PATCHes on every drag. Configuration is in `api/README.md`. The Datastore adaptor stores the email in a separate `EventNotification` kind, because that library fails on entities that lack a property.
- The SQL adaptor's first migration panics on SQLite (it adds a foreign key to an existing table), so use Postgres or MySQL for a persistent local database.
- **Access code** (`src/access.rs`): if `ACCESS_CODE` is set, `POST /event` requires an `X-Access-Code` header. `GET /access` tells the frontend whether a code is required and whether the one sent is valid. The frontend's `CreateForm` shows `AccessGate` until a valid code is stored (`stores/accessStore.ts`, also accepted from a `?code=` link).
- In release builds, `FRONTEND_URL` must be set for CORS. In debug builds, CORS allows `http://localhost:1234`. If `CRON_KEY` is set, `/tasks/cleanup` requires a matching `X-Cron-Key` header.

### Frontend
- The pages are in `src/app/`: the home page, `create`, `[id]` (the event page), `how-to` and `privacy`. Reusable UI lives in `src/components/<Name>/`, each with its own `.module.scss`. Imports use the `/src/...` absolute path alias.
- `src/config/api.ts` is the API client. It holds hand-written zod schemas that mirror the Rust payloads, so keep the two in sync when changing the API.
- **Time representation**: events and availability are stored as arrays of UTC strings in one of two formats. Specific-date events use `HHmm-DDMMYYYY` (13 characters). Weekday events use `HHmm-d` (6 characters, d = 0 for Sunday through 6). Code tells the two apart by string length. See `utils/serializeTime.ts` and `utils/convertTimesToDates.ts`.
- All date math uses the Temporal API through `@js-temporal/polyfill`. The polyfill is slow, so Temporal work is kept to where it is necessary. The availability table is computed in a web worker (`src/workers/calculateTable.ts`, created in `app/[id]/EventAvailabilities.tsx`).
- Client state such as settings and recent events uses zustand stores in `src/stores/`.
- **i18n**: i18next, configured in `src/i18n/options.ts`, which holds the supported languages and each language's week start and 12h/24h time format. Add or change strings **only** in `src/i18n/locales/en/`. Transifex manages the other locales, so don't edit them by hand.
- **Lint style**: no semicolons, 2-space indent, `arrow-parens: as-needed`, `eqeqeq`, and imports sorted by simple-import-sort. The import groups are packages, then `/src/`, then relative imports.

## Deployment
`docker-compose.yml` at the root runs the frontend, the API (SQL adaptor), Postgres and a daily cleanup job. Only the frontend is published, and it proxies `/api/*` to the API. See `DEPLOY.md`. `.github/workflows/docker.yml` builds both images for amd64 and arm64 on native runners and publishes them to `ghcr.io/valentinp72/creneau-{api,frontend}` (`latest` and `sha-<commit>` tags); the production host is a Raspberry Pi (arm64). The upstream Fly/Vercel deploy workflows were removed.

## Contributing conventions
- Branch prefixes: `feat/`, `fix/`, `refactor/`, `chore/`, `docs/`. Don't commit directly to `main`.
- PR descriptions should start with the issue they close, e.g. `Closes #123`.
