# Stage 1: Builder
FROM rust:alpine as builder

# Instalar OpenSSL estático y dependencias necesarias
RUN apk add --no-cache openssl-dev openssl-libs-static musl-dev pkgconfig libssl-dev

WORKDIR /app

COPY Cargo.toml Cargo.lock ./
COPY src ./src

# Compilar con linking estático para OpenSSL
RUN RUSTFLAGS="-C target-feature=+crt-static" cargo build --release 2>&1 || cargo build --release

# Stage 2: Runtime
FROM alpine:latest

WORKDIR /app

RUN mkdir -p /app/logs

COPY --from=builder /app/target/release/BetterRoutePrice /usr/local/bin/better-route-price

CMD ["better-route-price"]
