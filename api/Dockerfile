# Builds the Creneau API with the SQL adaptor (Postgres/MySQL)

FROM rust:1.77-bookworm AS builder
WORKDIR /usr/src/app
COPY . .
ARG ADAPTOR=sql-adaptor
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/usr/src/app/target \
    cargo build --release --features ${ADAPTOR} \
    && cp target/release/crabfit-api /usr/local/bin/creneau-api

FROM debian:bookworm-slim
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates libssl3 \
    && rm -rf /var/lib/apt/lists/*
RUN useradd --create-home app
USER app
COPY --from=builder /usr/local/bin/creneau-api /usr/local/bin/creneau-api
EXPOSE 3000
CMD ["creneau-api"]
