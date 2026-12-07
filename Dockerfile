FROM rust:1-bookworm AS builder

WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends pkg-config \
    && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock proa.config.rs proa.lock.json ./
COPY data ./data
COPY public ./public
COPY src ./src

RUN cargo build --release --locked

FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd -r -s /usr/sbin/nologin appuser

WORKDIR /app

COPY --from=builder /app/target/release/doc-template-engine-demo /app/doc-template-engine-demo
COPY --from=builder /app/public /app/public

ENV PROA_HOST=0.0.0.0
ENV PORT=3000
ENV RUST_LOG=info

USER appuser
EXPOSE 3000

CMD ["./doc-template-engine-demo"]
