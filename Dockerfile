# Stage 1: build
FROM rust:1-slim-trixie AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY src ./src
RUN cargo build --release --locked

# Stage 2: runtime. Named "production": the CI builds with --target production
FROM gcr.io/distroless/cc-debian13:nonroot AS production
COPY --from=builder /app/target/release/kubevigie /usr/local/bin/kubevigie
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/kubevigie"]
