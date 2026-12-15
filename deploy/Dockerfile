FROM rust:1.86-slim-bookworm AS builder

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY assets ./assets
COPY src ./src

RUN cargo build --release --locked

FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd -r -u 10001 -m mbti \
    && mkdir -p /data \
    && chown -R mbti:mbti /data

COPY --from=builder /app/target/release/mbti /usr/local/bin/mbti

USER mbti
WORKDIR /data
VOLUME ["/data"]
EXPOSE 8080

ENV MBTI_SERVER_MODE=public \
    MBTI_ADDR=0.0.0.0:8080 \
    MBTI_DATA_DIR=/data

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
    CMD curl -fsS http://127.0.0.1:8080/healthz || exit 1

ENTRYPOINT ["/usr/local/bin/mbti", "serve", "--mode", "public", "--addr", "0.0.0.0:8080", "--data-dir", "/data"]
