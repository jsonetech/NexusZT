# SPDX-License-Identifier: Apache-2.0
FROM rust:1.100-bookworm AS builder

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        build-essential \
        clang \
        cmake \
        libclang-dev \
        pkg-config \
        libprotobuf-dev \
        protobuf-compiler \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY crates ./crates
COPY libs ./libs
COPY xtask ./xtask
COPY ui ./ui
COPY config ./config

RUN cargo build --locked --release -p nexus-gateway --bin nexus-gateway

FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        ca-certificates \
        curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --home-dir /var/lib/nexus-zt --shell /usr/sbin/nologin nexuszt

WORKDIR /var/lib/nexus-zt
COPY --from=builder /app/target/release/nexus-gateway /usr/local/bin/nexus-gateway
COPY config/nexus-zt.sazn-sidecar.toml /etc/nexus-zt/nexus-zt.toml

RUN chown -R nexuszt:nexuszt /var/lib/nexus-zt /etc/nexus-zt
USER nexuszt

ENV NEXUS_ZT_CONFIG=/etc/nexus-zt/nexus-zt.toml \
    NEXUS_ACP_STATE_DIR=/var/lib/nexus-zt

EXPOSE 3002

HEALTHCHECK --interval=15s --timeout=5s --start-period=15s --retries=3 \
    CMD curl -sf http://127.0.0.1:3002/health || exit 1

ENTRYPOINT ["/usr/local/bin/nexus-gateway"]
