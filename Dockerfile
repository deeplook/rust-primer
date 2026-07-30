FROM rust:1.97-bookworm AS builder
WORKDIR /app
COPY Cargo.toml Cargo.lock rust-toolchain.toml ./
COPY src ./src
RUN cargo build --locked --release --bins

FROM debian:bookworm-slim
WORKDIR /app
COPY --from=builder /app/target/release/lesson_* /app/
ENTRYPOINT ["/bin/sh", "-c", "lesson=\"$1\"; shift; exec \"/app/$lesson\" \"$@\"", "--"]
CMD ["lesson_01_toolchain"]
