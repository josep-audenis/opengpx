# OpenGPX

**Free, open-source, local-first outdoor route planning.**
Plan, analyze and export hiking, running and cycling routes. Routes are computed **on
your own device**, in the browser via WebAssembly or natively via a CLI. There are no
accounts, no tracking and no paid infrastructure.

> **Status: Phase 1. M1.2 (routing core on synthetic graphs) done; next M1.3.**
> See [`docs/ROADMAP.md`](docs/ROADMAP.md).

## How it will work

- A maintainer-run **dataset builder** turns OpenStreetMap + Copernicus DEM data into
  small static routing tiles, starting with Catalonia.
- The **web app** is static and hosted on GitHub Pages. It downloads only the tiles near
  your route and computes the route in a Web Worker running the Rust core compiled to
  WebAssembly. The basemap is MapLibre GL JS + OpenFreeMap.
- The **CLI** (`route`) runs the same Rust core natively and offline.
- Your waypoints and routes never leave your device.

Details: [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md).

## Documentation

| Doc | Contents |
|---|---|
| [VISION](docs/VISION.md) | Goals and non-negotiable constraints (€0 cost, privacy, local-first) |
| [RESEARCH](docs/RESEARCH.md) | Verified findings on engines, data, hosting and licences |
| [ARCHITECTURE](docs/ARCHITECTURE.md) | Adopted architecture |
| [decisions/](docs/decisions/) | Architecture Decision Records |
| [ROADMAP](docs/ROADMAP.md) | Milestones, dependencies, acceptance criteria, risks |
| [INFRASTRUCTURE](docs/INFRASTRUCTURE.md) | Every external service, its limits and fallbacks |
| [LICENSING](docs/LICENSING.md) | Code vs. data licensing and attribution |

## Repository layout

```
crates/            Rust workspace members (core, wasm, cli)      – from M1.1
apps/web/          React + MapLibre static web app               – from M1.5
tools/             dataset-builder (OSM + DEM → routing tiles)   – from M1.3
profiles/          declarative activity profiles                 – from M1.3
tests/fixtures/    synthetic graphs, tiny extracts, GPX samples
benchmarks/        benchmark definitions and recorded results
docs/              documentation and ADRs
```

## Development

Requires stable Rust via [rustup](https://rustup.rs). `rust-toolchain.toml` installs the
components and the wasm target. You also need `cargo install cargo-deny --locked`.

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build -p opengpx-core --target wasm32-unknown-unknown
cargo deny check
```

The same checks run automatically before every `git push` (ADR-0011). Enable the hook
once per clone:

```sh
git config core.hooksPath .githooks
```

## Licence

- **Code:** MIT. See [LICENSE](LICENSE).
- **Routing data:** derived from © OpenStreetMap contributors under the
  [ODbL](https://opendatacommons.org/licenses/odbl/1-0/).
- **Elevation data:** Copernicus DEM terms.

See [`docs/LICENSING.md`](docs/LICENSING.md).

Routes are computed from community data and are **not guaranteed to be safe, legal or
passable**. Always use your own judgement on the ground.
