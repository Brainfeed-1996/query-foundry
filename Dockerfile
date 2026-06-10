FROM rust:1.80-slim AS builder

WORKDIR /app

RUN apt-get update && apt-get install -y cmake pkg-config && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock ./
COPY query-foundry-core ./query-foundry-core
COPY query-foundry-parser ./query-foundry-parser
COPY query-foundry-optimizer ./query-foundry-optimizer
COPY query-foundry-execution ./query-foundry-execution
COPY query-foundry-columnar ./query-foundry-columnar
COPY query-foundry-benchmarks ./query-foundry-benchmarks
COPY query-foundry-server ./query-foundry-server
COPY query-foundry-cli ./query-foundry-cli

RUN cargo build --release -p query-foundry-server

FROM debian:bookworm-slim AS runtime

RUN apt-get update && apt-get install -y ca-certificates && rm -rf /var/lib/apt/lists/*

WORKDIR /app

COPY --from=builder /app/target/release/query-foundry-server ./server

EXPOSE 8080

CMD ["./server"]