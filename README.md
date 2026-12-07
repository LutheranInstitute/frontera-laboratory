# FrONTERA Laboratory 📟

> **The frontier is where human vision meets open intelligence.**

**Tiny by design. Global by compatibility. Human by authority.**

An open-source human-first Rust/WASM policy laboratory for bounded agent fleets, initiated for the Latin American Lutheran Institute. The visible cockpit is a mobile-first experimental viewport—not a remote agent dispatcher.

## Start here

Open `index.html` in a browser. Simulate twelve agent slots through **review → local approval → queue → tick → Witness export**. Only three simulated workers run at once. The browser uses JavaScript; Rust/WASM is source-only until compiled.

## Rust

```sh
cargo test
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown
sha256sum target/wasm32-unknown-unknown/release/frontera_kernel.wasm
```

The Rust crate implements pure state transitions: no network, filesystem or provider calls. `Dockerfile` preserves a pinned reusable build recipe. A build on Hugging Face Docker Spaces requires appropriate hosting activation; its static companion is [Teologia/frontera-rust-wasm](https://huggingface.co/spaces/Teologia/frontera-rust-wasm).

## Verification and safety

See [manifesto](docs/FRONTERA-MANIFESTO.md), [compatibility contract](docs/COMPATIBILITY.md), and [test vectors](tests/transition-vectors.json). The Rust compiler, WASM bundle and real fleet are **not claimed verified** by this initial repository commit.

MIT license. HUMAN://ROOT. Many agents. One principal.
