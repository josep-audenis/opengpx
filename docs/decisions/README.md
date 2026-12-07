# Architecture Decision Records

Process: [ADR-0001](0001-record-architecture-decisions.md). Template: [0000-template.md](0000-template.md).

| ADR | Title | Status |
|---|---|---|
| [0001](0001-record-architecture-decisions.md) | Record architecture decisions | Accepted |
| [0002](0002-hybrid-custom-rust-engine.md) | Custom Rust routing core; existing engines as references / validation oracles | Accepted |
| [0003](0003-routing-dataset-distribution.md) | Fixed-grid static routing tiles, lazily loaded and cached | Accepted (size/layout finalized M1.3; loading refined by 0009) |
| [0004](0004-routing-algorithm.md) | Query-time profile costs with A\*; no CH yet | Accepted |
| [0005](0005-hosting.md) | GitHub Pages for app and datasets; no billable services | Accepted |
| [0006](0006-basemap.md) | MapLibre + OpenFreeMap behind configurable style URL | Accepted |
| [0007](0007-elevation.md) | Build-time Copernicus GLO-30 sampling into separate sidecars | Accepted (calibration M2.2) |
| [0008](0008-crate-layout.md) | Three crates plus one tool | Accepted (amended by 0010) |
| [0009](0009-planning-area.md) | Area-first data loading (planning area) | Accepted |
| [0010](0010-local-first-distribution.md) | Local-first distribution: download / build / serve locally | Accepted |
| [0011](0011-local-pre-push-checks.md) | Quality checks in a local pre-push hook, not GitHub CI | Accepted |
| [0012](0012-deterministic-geometry.md) | `libm` for deterministic trig; undirected segments, profile decides direction | Accepted |

Planned: profile file format (M1.3), dataset binary format (M1.3), browser storage
strategy (M2.1), elevation gain algorithm parameters (M2.2).
