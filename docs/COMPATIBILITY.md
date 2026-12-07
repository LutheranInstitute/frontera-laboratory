# FrONTERA Compatibility Contract v0.1

| Surface | Minimal acceptance | Current state |
|---|---|---|
| Browser | File-open interface, 12 slots, <=3 simulated workers, Witness JSON | Source committed; interactive browser QA pending |
| Rust native | cargo test passes gating and concurrency cap | Source committed; CI run pending |
| wasm32 | wasm32-unknown-unknown build, wasm metadata and SHA256 | Build recipe committed; unbuilt |
| Cross-target | test vectors reproduced identically on native, WASM and JS | Proposed, not yet verified |
| Hugging Face | Same source/toolchain and immutable build evidence | Static companion running; Docker billing gated |
| Offline | No external network needed for local policy execution | Source design; runtime audit pending |

Approval in the browser is an illustrative state, not a server-side authorization. Real fleets require authenticated principal, scoped grants, immutable payload identifiers and server-side gate enforcement. Keep the Rust kernel deterministic and I/O free.
