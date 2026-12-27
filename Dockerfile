# Multi-stage Dockerfile for linux/arm64 (Armbian STB) & linux/amd64
FROM rust:1.92-slim-bookworm AS builder

RUN apt-get update && \
    apt-get install -y --no-install-recommends pkg-config libssl-dev && \
    rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Cache dependencies first
COPY Cargo.toml Cargo.lock* ./
RUN mkdir -p src/bin && \
    echo "fn main() {}" > src/main.rs && \
    echo "fn main() {}" > src/bin/seed.rs && \
    echo "fn main() {}" > src/bin/restore_backup.rs && \
    cargo build --release --bin backend-ledger-rs && \
    rm -rf src

# Build actual source
COPY src ./src
COPY migrations ./migrations
RUN touch src/main.rs && \
    cargo build --release --bin backend-ledger-rs

FROM debian:bookworm-slim AS runtime

RUN apt-get update && \
    apt-get install -y --no-install-recommends ca-certificates tzdata libssl3 && \
    rm -rf /var/lib/apt/lists/*

RUN useradd -m -u 10001 appuser
WORKDIR /app

COPY --from=builder /app/target/release/backend-ledger-rs /usr/local/bin/backend-ledger-rs

ENV PORT=5000
EXPOSE 5000

USER appuser
CMD ["backend-ledger-rs"]
