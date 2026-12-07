# FrONTERA Laboratory 📟

> **The frontier is where human vision meets open intelligence.**

**Tiny by design. Global by compatibility. Human by authority.**

An open-source human-first Rust/WASM policy laboratory for bounded agent fleets, initiated for the Latin American Lutheran Institute. The visible cockpit is a mobile-first experimental viewport—not a remote agent dispatcher.

## 🎞️ First Principles · A Film in 4D

[**Open the canonical 60-second mathematical film**](plaeyr/films/first-principles-4d.html) (download Raw HTML to play offline). A square 1080×1080, zero-dependency Canvas2D film drawing 0D → 4D geometry, six rotation planes, 4D slices and perspective shadows. Optional WebAudio, MediaRecorder export (browser-dependent), PNG and standalone HTML download. Mathematical frames are derived from timeline position; browser capture is not guaranteed frame-perfect.

## 🎬 PLÆYR · in-repository cinematic viewport

[Open the PLÆYR HTML source](plaeyr/index.html) or save its **Raw** contents and open locally in a browser. The self-contained 9:16 player has five original animated chapters, play/pause/scrub/fullscreen controls and playback for user-selected local video files. It performs no uploads, model inference, fleet dispatch, or external media fetching. GitHub's file viewer displays source rather than executing HTML; GitHub Pages is not claimed active.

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
