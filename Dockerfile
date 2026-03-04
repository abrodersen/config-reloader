# Copyright (c) 2024 Aaron Brodersen. All rights reserved.
# Licensed under the MIT license. See LICENSE file for details.

# Stage 1: Build the Rust binary
FROM docker.io/library/rust:1.89-trixie AS builder

WORKDIR /app

COPY . .

RUN cargo build --release

# Stage 2: Create minimal runtime image
FROM docker.io/library/debian:13-slim

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

RUN groupadd --system --gid 986 config-reloader && \
    useradd --system --uid 986 --gid config-reloader config-reloader

COPY --from=builder --chown=config-reloader:config-reloader /app/target/release/config-reloader /usr/local/bin/config-reloader

USER config-reloader

ENTRYPOINT ["config-reloader"]
