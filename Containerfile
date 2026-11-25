FROM docker.io/library/rust:1-bookworm AS builder

WORKDIR /build

COPY Cargo.toml Cargo.lock VERSION ./
COPY assets ./assets
COPY frontend ./frontend
COPY src ./src

RUN cargo build --release --locked 2>/dev/null || cargo build --release

FROM docker.io/library/debian:bookworm-slim

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd -r -u 1000 -m -d /data solarhub \
    && mkdir -p /config /data \
    && chown -R solarhub:solarhub /data

COPY --from=builder /build/target/release/solar-hub /usr/local/bin/solar-hub

USER solarhub
WORKDIR /data

ENV SOLAR_HUB_CONFIG=/config/config.yml \
    SOLAR_HUB_HOST=0.0.0.0 \
    SOLAR_HUB_PORT=8000

EXPOSE 8000

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
  CMD curl -fsS http://127.0.0.1:8000/api/health || exit 1

ENTRYPOINT ["/usr/local/bin/solar-hub"]
CMD ["serve"]
