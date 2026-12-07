# CLAUDE.md — instructions for coding agents

OpenGPX is a free, open-source, local-first outdoor route planner: a static web
app, a native CLI and a shared Rust routing engine (compiled to WebAssembly for
the browser).

## Source of truth

Read before any non-trivial change:

1. [`docs/VISION.md`](docs/VISION.md) — product intent and **non-negotiable
   constraints** (€0 recurring cost, no accounts, local-first, privacy).
2. [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md) — adopted architecture.
3. [`docs/decisions/`](docs/decisions/) — ADRs. Accepted ADRs are binding until
   superseded by a new ADR.
4. [`docs/ROADMAP.md`](docs/ROADMAP.md) — current milestone and its acceptance
   criteria. Work only on the current milestone unless told otherwise.
5. [`docs/INFRASTRUCTURE.md`](docs/INFRASTRUCTURE.md) — every external service,
   its limits and fallback.

## Working agreement

- **Step by step.** One roadmap milestone (or one task inside it) at a time.
  Do not scaffold future milestones "while you're there".
- **Decisions are explicit.** A change that contradicts an accepted ADR, adds a
  crate, adds an external service, or adds a non-trivial dependency needs a new
  or updated ADR first (`docs/decisions/NNNN-title.md`, see the template).
- **No paid or billable services, ever, silently.** Any new network request
  from the app or CLI must be listed in `docs/INFRASTRUCTURE.md` with its usage
  policy and failure mode.
- **Licensing hygiene.** Our code is MIT. Do not copy or link GPL/AGPL/LGPL code
  into the core crates. OSM-derived data is ODbL; DEM-derived data keeps its own
  license. See `docs/LICENSING.md`.
- **Never fabricate.** No invented route characteristics, benchmark numbers,
  dataset sizes or provider capabilities. Mark estimates as estimates.
- **Correctness before optimization.** Benchmark before claiming performance.
- **Tests with logic.** New routing / parsing / geometry logic lands with tests;
  algorithms are tested on small synthetic graphs first.
- **Keep it solo-maintainable.** Prefer fewer crates, fewer abstractions, fewer
  dependencies.

## Repository layout

See [`docs/ARCHITECTURE.md#repository-layout`](docs/ARCHITECTURE.md#repository-layout).
Directories that exist but are empty except for a README are **planned**; their
README says which milestone creates them.

## Conventions

- Rust: stable toolchain, `cargo fmt`, `cargo clippy -D warnings`, edition 2024.
- Quality gate: `.githooks/pre-push` (ADR-0011). Run it before claiming work is done.
  **Never** push with `--no-verify`.
- Web: pnpm, TypeScript strict, Vite.
- Coordinates in APIs and files: `lat,lon` order in human-facing text/CLI,
  `[lon, lat]` in GeoJSON (per RFC 7946). Be explicit at every boundary.
- Commit messages: imperative mood, reference the roadmap milestone (e.g.
  `M1.2: add CSR graph builder`).
