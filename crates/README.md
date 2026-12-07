# crates/

Rust workspace members. **Planned — created in milestone M1** (see `docs/ROADMAP.md`).

Adopted split ([ADR-0008](../docs/decisions/0008-crate-layout.md)):

| Crate | Purpose | Targets |
|---|---|---|
| `opengpx-core` | Geo types, graph format reader, routing, route analysis, elevation stats, GPX/GeoJSON I/O | native + wasm32 |
| `opengpx-wasm` | Thin `wasm-bindgen` façade over `opengpx-core` for the web worker | wasm32 |
| `opengpx-cli` | `route` command-line binary (Clap) | native |

New crates only via an ADR, when a module has a proven reason to stand alone
(e.g. an optimizer with heavy dependencies in Phase 4).
