# Crab Fit API

This is the API for Crab Fit, written in Rust. It uses the [axum](https://crates.io/crates/axum) framework to run a HTTP server, and supports multiple storage adaptors.

## API docs

OpenAPI compatible API docs are generated using [utoipa](https://crates.io/crates/utoipa). You can visit them at [https://api.crab.fit/docs](https://api.crab.fit/docs).

## Storage adaptors

| Adaptor | Works with |
| ------- | ---------- |
| `memory-adaptor` | Stores data in memory |
| `sql-adaptor` | Postgres, MySQL, SQLite |
| `datastore-adaptor` | Google Datastore |

To choose an adaptor, specify it in the `features` when compiling, e.g. `cargo run --features sql-adaptor`.

Some adaptors require environment variables to be set. You can specify them in a `.env` file and they'll be loaded in using [dotenvy](https://crates.io/crates/dotenvy). See a specific adaptor's readme for more information.

> **Note**
> `memory-adaptor` is the default if no features are specified. Ensure you specify a different adaptor when deploying.

### Adding an adaptor

See [adding an adaptor](adaptors/README.md#adding-an-adaptor) in the adaptors readme.

## Environment

### CORS

In release mode, a `FRONTEND_URL` environment variable is required to correctly restrict cross-origin requests to the frontend.

### Access code

Set `ACCESS_CODE` to require a shared code to create events. Viewing and answering an event stays open to anyone with its link. The frontend asks for the code once and remembers it in the browser; you can also share a link like `https://your-site/?code=<ACCESS_CODE>` that saves it automatically. Changing `ACCESS_CODE` invalidates the code saved in everyone's browser.

### Rate limiting

Requests are rate limited per visitor IP (bursts of 20, then 2 per second). The visitor IP is read from the `X-Real-IP` header, which your reverse proxy must set to the visitor's address, overwriting any value sent by the visitor (nginx: `proxy_set_header X-Real-IP $remote_addr;`). Without the header, the connection's IP is used. Only expose the API through that reverse proxy, or visitors could set the header themselves to get around the limit.

### Port

The API listens on port 3000 by default. Set `PORT` to change it.

### Email notifications

When creating an event, people can optionally enter an email address. Each time someone adds or changes their availability, that address receives an email with the current answers (best times and each person's availability, in the event's timezone). The email is written in French if the event was created with the site in French, and in English otherwise. Emails are sent with [Mailjet](https://www.mailjet.com/), and the feature is disabled unless these variables are set:

| Variable | Description |
| --- | --- |
| `MAILJET_API_KEY` | Mailjet API key |
| `MAILJET_SECRET_KEY` | Mailjet secret key |
| `MAILJET_SENDER_EMAIL` | From address, must be a validated sender in your Mailjet account |
| `MAILJET_SENDER_NAME` | Optional, defaults to `Creneau` |
| `NOTIFICATION_DELAY_SECONDS` | Optional, defaults to `120`. The frontend saves on every click, so an email is only sent once nobody has changed their availability in that event for this long |
| `MAILJET_API_URL` | Optional, overrides the Mailjet send endpoint (useful for testing against a mock) |

The link in the email uses `FRONTEND_URL` (defaults to `http://localhost:1234`). The notification address is never returned by the API. Pending notifications are kept in memory, so they're lost if the API restarts during the delay.

### Cleanup task

By default, anyone can run the cleanup task at `/tasks/cleanup`. This is usually not an issue, as it's based on when the events were last visited, and not when it's run, but if you'd prefer to restrict runs of the cleanup task (as it can be intensive), set a `CRON_KEY` environment variable in `.env`. This will require sending an `X-Cron-Key` header to the route with a value that matches `CRON_KEY`, or the route will return a 401 Unauthorized error.
