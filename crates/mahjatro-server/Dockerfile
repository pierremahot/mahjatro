# Multi-stage minimal image for mahjatro-server (~20 MB runtime, non-root)
FROM rust:1.91-slim-bookworm AS builder

WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
# Dummy root src so Cargo workspace resolves without building macroquad
RUN mkdir -p src && echo "fn main() {}" > src/main.rs

RUN cargo build --release -p mahjatro-server

FROM gcr.io/distroless/cc-debian12:nonroot

COPY --from=builder /app/target/release/mahjatro-server /usr/local/bin/mahjatro-server

ENV BIND_ADDR=0.0.0.0:8081
EXPOSE 8081

ENTRYPOINT ["/usr/local/bin/mahjatro-server"]
