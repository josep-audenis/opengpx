# Architecture

- **Status:** Adopted for Phase 1 and Phase 2. Phase 0 output, 2026-12-07.
- **Evidence:** [`RESEARCH.md`](RESEARCH.md).
- **Decisions:** [`decisions/`](decisions/). This document summarizes them. The ADRs are authoritative.

Labels: **[E]** marks an estimate that a milestone must measure. **[U]** marks an unverified assumption.

---

## 1. One-paragraph summary

OpenGPX is a **static web app plus a native CLI**, both driven by one **Rust
routing core**. Offline, a maintainer-run **dataset builder** turns
OpenStreetMap extracts and a DEM into small **fixed-grid routing tiles**. These
are ODbL data files with a separate elevation sidecar per tile. They are
published as static files on **GitHub Pages**. The browser loads only the tiles
around the user's waypoints and caches them. It computes routes in a **Web
Worker** with the core compiled to **WebAssembly**. Costs are evaluated **at
query time** from a declarative activity profile. The visual basemap is a
separate concern: **MapLibre GL JS + OpenFreeMap** behind a configurable style
URL. No server of ours runs at request time, and no route coordinates leave the
device.

```
 ┌──────────────── offline (maintainer / GitHub Actions) ────────────────┐
 │  Geofabrik .osm.pbf ─┐                                                │
 │                      ├─► tools/dataset-builder ─► tiles/*.graph.bin.gz │
 │  Copernicus DEM ─────┘     (native Rust)          tiles/*.elev.bin.gz  │
 │                                                   manifest.json        │
 └───────────────────────────────────────┬───────────────────────────────┘
                                         │ static deploy (Pages artifact)
                                         ▼
                         data site (GitHub Pages, CORS *)
                          │                              │
            fetch tiles on demand                download region
                          │                              │
 ┌─────────── browser ────┴─────────┐       ┌──── terminal ┴───────────────┐
 │ React UI ── MapLibre ◄── OpenFreeMap     │ opengpx-cli (`route`)        │
 │    │ postMessage                  │       │   │                          │
 │ Web Worker                        │       │   │                          │
 │    └─ opengpx-wasm ─┐             │       │   │                          │
 │ Cache API / IndexedDB│             │       │ local tile dir               │
 └──────────────────────┼────────────┘       └───┼──────────────────────────┘
                        └──────► opengpx-core ◄───┘   (same Rust code)
```

## 2. Three separate data problems

| Problem | Solution (Phase 1–2) | Served from | License of data | ADR |
|---|---|---|---|---|
| Visual map | OpenFreeMap vector tiles, MapLibre style URL | tiles.openfreemap.org | ODbL Produced Work (OSM, OpenMapTiles) | [0006](decisions/0006-basemap.md) |
| Routing graph | Own fixed-grid binary tiles built from OSM | our data site | **ODbL** (Derivative Database) | [0003](decisions/0003-routing-dataset-distribution.md) |
| Elevation | DEM sampled at build time into per-tile sidecar files | our data site | Copernicus DEM terms (later maybe ICGC CC BY 4.0) | [0007](decisions/0007-elevation.md) |

Visual tiles are **never** used for routing. They are generalized, lack
access/oneway/surface detail and are an ODbL Produced Work.

## 3. Components

### 3.1 `opengpx-core` (Rust library, native + `wasm32-unknown-unknown`)

The single source of routing truth. It has no I/O beyond byte slices: callers hand it tile bytes. It has no threads and no global state, so the same code runs in a worker and in the CLI.

Modules, which are folders inside one crate rather than separate crates ([ADR-0008](decisions/0008-crate-layout.md)):

- **`geo`**: `LatLon` (validated, f64 at the API boundary, i32 micro-degrees in storage), haversine, bounding boxes, tile-id math.
- **`tile`**: parse and validate the tile binary format with a version check, length checks and no panics on malformed input. It stitches loaded tiles into one in-memory routing view.
- **`profile`**: declarative activity profiles ([§5](#5-profiles)).
- **`route`**: snapping, A\* (Dijkstra kept as a test oracle), multi-waypoint legs and geometry reconstruction.
- **`analysis`**: distance, elevation gain/loss with smoothing, gradients and surface breakdown.
- **`formats`**: GPX 1.1 read/write and GeoJSON write. TCX, CSV and FIT come later.

### 3.2 `opengpx-wasm` (thin façade)

`wasm-bindgen` exports: `load_tile(id, bytes)`, `route(request) → result | needs_tiles`, `analyze(gpx)`, `to_gpx(route)`. It holds **no logic**. Every function is a direct call into `opengpx-core`, which keeps native and browser results identical (byte-identical outputs are tested).

### 3.3 `opengpx-cli` (binary `route`)

Clap-based. It reads tiles from a local directory filled by `route download <region>` (plain HTTPS GET of the manifest and tiles). The Phase 2 command set is: `plan`, `analyze`, `convert`, `validate`, `reverse`, `regions list`, `download` and `completions`. It offers `--format json` for machines, documented exit codes and stdin/stdout support. `loop` arrives in Phase 4.

Per [ADR-0010](decisions/0010-local-first-distribution.md), the CLI is also the fully local
channel. `route build` turns any OSM extract into tiles using the dataset builder library.
`route serve` serves the embedded web UI plus local tiles on `127.0.0.1`. Region archives
are downloaded from GitHub Releases, which needs no CORS.

### 3.4 `tools/dataset-builder` (native binary, maintainer only)

`.osm.pbf` (via `osmpbf`) + DEM GeoTIFFs → tiles + manifest + region archive. It is a library plus a maintainer binary, and `opengpx-cli` uses the library for `route build` (ADR-0010). It is **deterministic**: the same inputs and builder version produce the same bytes and checksums. It runs periodically, either locally or in GitHub Actions; that is decided in M2.1 (ADR-0011). It is never shipped to browsers, so heavy dependencies are fine here.

### 3.5 `apps/web` (React + TS + Vite + MapLibre)

- **Main thread:** UI state, map, and route editing (waypoints, undo/redo as an immutable command stack).
- **Worker:** owns the WASM instance and the tile cache. It fetches missing tiles and is the only place routing runs. It supports cancellation by request id and drops stale results.
- **Storage:** the Cache API holds tile responses keyed by versioned URL. IndexedDB holds saved routes. Both are local only.
- **Sharing:** waypoints and profile are encoded in the URL **fragment** (`#…`), so the host never receives them.

## 4. Routing dataset design (summary of ADR-0003)

- **Grid:** fixed lat/lon grid. The tile size is a manifest parameter, with **0.25° as the starting point** (~28 km × 21 km at 41° N) **[E]**. M1.3 measures 0.125°, 0.25° and 0.5°.
- **Content of a graph tile:** nodes are junctions and endpoints owned by the tile. Each way segment is stored once, undirected; the profile decides which directions are usable ([ADR-0012](decisions/0012-deterministic-geometry.md)). A segment crossing a tile border is stored in one tile, with its far node referenced as `(tile_id, local_index)` (detailed in M1.3). Each edge carries an index into a per-tile **tag-set dictionary** (the routing-relevant OSM tags: highway, surface, tracktype, access family, oneway, sac_scale, trail_visibility, bicycle/foot, bridge/tunnel, …). Intermediate geometry points are delta-encoded.
- **Elevation sidecar:** a separate file per tile with elevation (decimetres) for every node and geometry point, in the same order. It stays a separate file for licensing ([§8](#8-licensing-boundaries)) and so tiles stay usable without elevation.
- **Compression:** gzip per file. It is decompressed in Rust with a pure-Rust inflater, so native and wasm share one path. **[U]**: the final crate choice is made in M1.3.
- **Manifest:** `manifest.json` lists region bboxes, grid size, format version, tile ids with byte sizes and SHA-256, source data timestamps, attribution strings and mirror base URLs.
- **Lazy loading:** before routing, the worker fetches the tiles covering the waypoint bbox plus a margin. If A\* reaches an edge into an unloaded tile, the core returns `NeedsTiles([...])`. The worker fetches them and re-runs (bounded retries). The synchronous Rust core never awaits I/O.
  **Refined by [ADR-0009](decisions/0009-planning-area.md):** the worker first loads a
  **planning area** (implicit around the first waypoint, or user-drawn) and routing is
  confined to it; `NeedsTiles` reports boundary contact as an "extend area?" hint
  instead of triggering mid-search fetches. Download size and memory are bounded up front.
- **Catalonia sizing [E]:** Geofabrik PBF ~263 MB (V). The routable subset after compression is estimated at 30–80 MB over roughly 60–90 land tiles of 0.25°, so typically 0.3–1.5 MB per tile. A 20 km route touches 1–4 tiles. **M1.3 replaces these numbers with measurements.**

## 5. Profiles

- They are **data, not code**: one file per activity in `profiles/` (TOML; format fixed by an ADR in M1.3).
- A profile maps tag sets to: access (allowed / forbidden / dismount), a **cost factor** (≥ 1.0, multiplies length), oneway handling, and optional elevation penalties (uphill/downhill cost per % grade).
- **Evaluated at query time**, cached per tag-set id when a tile loads. Users can therefore tweak profiles without rebuilding data. This is the reason we do **not** use contraction hierarchies ([ADR-0004](decisions/0004-routing-algorithm.md)).
- The design is inspired by BRouter `.brf` and GraphHopper custom models. No code is copied.

## 6. Routing algorithm

- A\* with an admissible heuristic: `haversine(n, target) × min_cost_factor(profile)`.
- Dijkstra lives in tests as a correctness oracle on synthetic and random graphs.
- Multi-waypoint routes are routed leg by leg. A circular route is a final leg back to the start.
- Bidirectional A\*, ALT landmarks or CH variants are added **only** if M2 benchmarks show a need ([ADR-0004](decisions/0004-routing-algorithm.md)).
- Snapping: nearest edge (projected point) within a radius, using a per-tile uniform grid index. No R-tree dependency unless measurements demand one.

## 7. Elevation (summary of ADR-0007)

- Build time: sample Copernicus GLO-30 bilinearly at every node and geometry point. Long edges are densified to ≤ 20 m spacing **[E]**.
- Gain/loss: resample along the route, then accumulate with a hysteresis threshold. The parameters are documented and fixed in code, with defaults to be calibrated in M2.2 against reference tracks.
- The UI labels this "estimated terrain elevation (DEM)". Elevation in imported GPX is labelled "recorded". The two are never mixed silently.
- GLO-30 is a DSM, so canopy bias under forest is a known limitation. ICGC 5 m bare-earth DTM is evaluated for Catalonia in Phase 3.

## 8. Licensing boundaries

See [`LICENSING.md`](LICENSING.md). In short:

- Code: MIT.
- Graph tiles: ODbL.
- Elevation sidecars: DEM licence terms.
- Basemap: OpenFreeMap/OpenMapTiles/OSM attribution.
- Exported GPX: OSM attribution in `<metadata>`.

## 9. Hosting and network requests (summary of ADR-0005, see INFRASTRUCTURE.md)

| Request | Who receives it | What it reveals |
|---|---|---|
| App assets | GitHub Pages | IP, visit |
| Basemap style/tiles | OpenFreeMap (Cloudflare) | IP, viewed map area |
| Routing/elevation tiles | GitHub Pages (data site) | IP, ~28 km area of interest |
| — | **nobody** | waypoints, routes, saved routes, imported files |

No analytics, no cookies, no accounts.

## 10. Failure modes

| Failure | Behaviour |
|---|---|
| Data site returns 429 / is down | Use cached tiles. Try mirrors from the manifest. Offer "import tiles from file" (a zip downloaded by other means). Show a clear message. |
| OpenFreeMap down | Fall back to an alternative style URL in config. Routing still works because the basemap and routing are independent. |
| Tile missing / outside coverage | Route fails with "outside supported region", and the coverage outline is shown on the map. |
| Corrupt tile (SHA mismatch / parse error) | Evict from cache, refetch once, then report. Never panic. |
| Browser storage full | Evict tiles LRU. Warn. Saved routes take priority over tiles. |
| Browser memory insufficient (huge route) | Cap on loaded tiles. Error suggests the CLI. |
| Unreachable destination | Explicit "no route", with the reason when known (disconnected component, access restriction). |

## 11. Repository layout

```
opengpx/
├── CLAUDE.md                 agent working agreement
├── Cargo.toml                workspace (from M1.1)
├── crates/
│   ├── core/                 opengpx-core   (M1.2)
│   ├── wasm/                 opengpx-wasm   (M1.5)
│   └── cli/                  opengpx-cli    (M1.4)
├── tools/dataset-builder/    (M1.3)
├── apps/web/                 (M1.5)
├── profiles/                 activity profiles (M1.3)
├── tests/fixtures/           synthetic graphs, tiny OSM extracts, GPX samples
├── benchmarks/               benchmark definitions + recorded results
├── docs/                     VISION, ARCHITECTURE, RESEARCH, INFRASTRUCTURE,
│                             LICENSING, ROADMAP, decisions/
├── .githooks/pre-push       local quality gate (ADR-0011)
└── .github/workflows/        only if deploy (M1.6) or dataset build (M2.1) end up using Actions
```

## 12. What we deliberately do not do (yet)

- No server, serverless functions or database.
- No contraction hierarchies or multi-level routing before benchmarks justify them.
- No in-browser PBF processing for user-supplied extracts (Phase 5 candidate).
- No turn restrictions in Phase 1. They are listed for Phase 3 because they matter less for foot and bike routing **[U]**.
- No geocoding. Coordinates only until a policy-compliant geocoder is chosen.
- No worldwide coverage. Catalonia only until sizes and bandwidth are measured.
