# FrONTERA · Institute Viewport Laboratory

> The frontier is where human vision meets open intelligence.

**Tiny by design. Global by compatibility. Human by authority.**

FrONTERA is an open-source experimental laboratory for human-first, mobile-first agent engineering. The smallest viewport sits nearest human perception; its purpose is to make tools, evidence, and bounded execution legible to the person who remains in control.

## Constitutional invariants

- Many agents. One principal.
- Context may propagate; authority does not.
- The human remains HUMAN://ROOT.
- Measured, not declared. Compatibility is demonstrated by reproducible tests, not branding.
- Agents propose; a trusted authority gate approves consequential actions.
- No network access, credentials, or paid execution hidden in the local fleet simulator.

## Compatibility ladder

1. Browser: 320px wide, no server required, keyboard accessible; local JavaScript simulator.
2. Rust native: `cargo test` and deterministic policy results.
3. Rust WASM: `wasm32-unknown-unknown` reproducible build, compare policy transitions with native.
4. Hugging Face: source plus Docker build recipe at https://huggingface.co/spaces/Teologia/frontera-rust-wasm; actual compiler availability depends on enabled Docker runtime.
5. Offline / hosted: same test vectors, exports and bounded state model.

**Status:** Browser demo source and Rust source present; do not describe compiled WASM or actual agent fleet launches until verified.
