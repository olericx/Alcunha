# Etapa 1: Compilação do servidor Rust
FROM rust:1.85-slim-bookworm AS builder
WORKDIR /app

RUN apt-get update && apt-get install -y pkg-config libssl-dev && rm -rf /var/lib/apt/lists/*

COPY Cargo.toml Cargo.lock* ./
COPY shared ./shared
COPY server ./server
COPY desktop ./desktop

RUN cargo build --release --bin server

# Etapa 2: Imagem final enxuta para rodar na nuvem
FROM debian:bookworm-slim
WORKDIR /app

RUN apt-get update && apt-get install -y ca-certificates libssl3 && rm -rf /var/lib/apt/lists/*

COPY --from=builder /app/target/release/server /app/server

ENV SERVER_PORT=3000
EXPOSE 3000

CMD ["/app/server"]
