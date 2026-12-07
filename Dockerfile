# This recipe installs Rust in a builder stage; Docker Space needs billing enabled.
FROM rust:1.85.1-bookworm AS builder
WORKDIR /src
RUN rustup target add wasm32-unknown-unknown
COPY Cargo.toml ./
COPY src ./src
RUN cargo test
RUN cargo build --release --target wasm32-unknown-unknown
RUN sha256sum target/wasm32-unknown-unknown/release/frontera_kernel.wasm > /tmp/wasm.sha256
FROM python:3.12-slim
WORKDIR /app
COPY index.html ./
COPY --from=builder /src/target/wasm32-unknown-unknown/release/frontera_kernel.wasm ./
COPY --from=builder /tmp/wasm.sha256 ./
RUN useradd -u 1000 -m user && chown -R user:user /app
USER user
EXPOSE 7860
CMD ["python","-m","http.server","7860","--bind","0.0.0.0"]
