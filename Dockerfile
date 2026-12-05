FROM rust:1-slim AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
COPY api ./api
RUN cargo build --release --bin index

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY --from=builder /app/target/release/index /usr/local/bin/index
ENV PORT=3000 HOST=0.0.0.0
EXPOSE 3000
CMD ["index"]
