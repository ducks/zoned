FROM rust:1.100.1-bookworm AS builder
WORKDIR /src
COPY . .
RUN cargo build --locked --release
FROM debian:bookworm-slim
COPY --from=builder /src/target/release/zoned /usr/local/bin/
WORKDIR /project
USER 65534:65534
ENTRYPOINT ["zoned"]
