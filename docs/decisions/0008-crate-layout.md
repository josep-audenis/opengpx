# ADR-0008: Minimal workspace with three crates plus one tool

- **Status:** Accepted; amended by [ADR-0010](0010-local-first-distribution.md) (builder is also a library used by `route build`)
- **Date:** 2026-12-07
- **Milestone:** M0

## Context

VISION §14 suggests ~10 crates (geo-core, graph, osm, routing, elevation, optimizer,
formats, dataset, wasm, cli). It also warns against premature structure: the project
must stay maintainable by a solo developer.

The only hard reason to split crates here is **targets and dependencies**:
- wasm32 code must not pull in native-only dependencies (mmap, rayon, GeoTIFF/PBF readers).
- The CLI must not pull in `wasm-bindgen`.

## Decision

| Member | Kind | Targets | Why separate |
|---|---|---|---|
| `crates/core` → `opengpx-core` | lib | native + wasm32 | the shared engine; modules inside: `geo`, `tile`, `profile`, `route`, `analysis`, `formats` |
| `crates/wasm` → `opengpx-wasm` | cdylib | wasm32 | `wasm-bindgen` boundary only |
| `crates/cli` → `opengpx-cli` (bin `route`) | bin | native | clap, filesystem, HTTP download |
| `tools/dataset-builder` → `opengpx-dataset-builder` | bin | native | heavy native-only deps (PBF, GeoTIFF) |

Shared tile-format code (writer + reader) lives in `opengpx-core::tile`. The builder uses
the core's writer, so the format exists in exactly one place.

A module moves into its own crate only when an ADR shows a concrete need, such as a
dependency that wasm cannot take, compile times, or an independent publication on
crates.io (e.g. the Phase 4 optimizer, Phase 5 developer libraries).

## Consequences

- Fewer `Cargo.toml` files and fewer version bumps; refactoring across modules stays cheap.
- Publishing fine-grained crates to crates.io would need a later split. That is acceptable.
