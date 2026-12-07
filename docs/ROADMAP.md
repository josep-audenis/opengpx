# Roadmap

Work proceeds **one milestone at a time**. Each milestone has dependencies, a scope and
**acceptance criteria (AC)** that must all be demonstrably true before the next one
starts. Each criterion is a command, a test or an observable behaviour. A milestone is
closed by updating its status here, with links to the evidence (PR, check output, benchmark
file).

Status legend: ⬜ not started · 🟨 in progress · ✅ done

**Current milestone: M1.3**

## Open decisions (maintainer)

| # | Decision | Needed before | Recommendation |
|---|---|---|---|
| D2 | Run a **Valhalla-WASM comparison spike** (self-built Valhalla tiles for the PoC bbox, RouteWasm MIT SDK or own Emscripten build) against our own tiles: bytes per route, init time, latency, profile quality? Evidence: RESEARCH §1.1 | M1.3 | Yes, time-boxed (≤ 2 days), results in `benchmarks/`; ADR-0002 is only revisited if Valhalla wins clearly on size *and* quality |

```
M0 ─► M1.1 ─► M1.2 ─► M1.3 ─┬─► M1.4 ──┐
                            └─► M1.5 ──┴─► M1.6 ─► Phase 2 (M2.1 … M2.8) ─► Phase 3 ─► Phase 4 ─► Phase 5
```

---

## Phase 0: Research and architecture ✅

### M0: Research, architecture, documentation ✅
- **Deliverables:**
  - [VISION](VISION.md), [RESEARCH](RESEARCH.md), [ARCHITECTURE](ARCHITECTURE.md)
  - [INFRASTRUCTURE](INFRASTRUCTURE.md), [LICENSING](LICENSING.md)
  - ADRs [0001–0008](decisions/)
  - This roadmap
  - Folder skeleton and `CLAUDE.md`
- **AC:**
  - Every recommendation cites evidence or is marked as an estimate or assumption.
  - The three routing approaches and eight dataset strategies are compared (ADR-0002, ADR-0003).
  - The €0 deployment is defined (ADR-0005), and the biggest risks are listed (below).

---

## Phase 1: Technical proof of concept

**Goal:** the smallest system that proves the core bet. A real OSM-derived graph is served
as static files. A route is computed **on the user's device**, in the browser (WASM) and
natively (CLI), from the same Rust code, and exported as valid GPX. Scope is limited to a
small area: the **Collserola / Barcelona hinterland** bbox (≈ 2.00–2.25° E, 41.35–41.50° N),
which has dense urban streets, forest tracks and trails, so the hard cases show up early.

What is **not** in Phase 1:

- multiple profiles (one generic "foot" profile only)
- elevation
- waypoint editing beyond two points
- persistence
- design polish

### M1.1: Workspace and quality gates ✅
- **Depends on:** M0
- **Scope:**
  - `Cargo.toml` workspace with `crates/core` as an empty library and one smoke test
  - `rust-toolchain.toml` (stable)
  - `cargo fmt`, `clippy -D warnings` and `cargo deny` (license allow-list from LICENSING.md §1)
  - ~~GitHub Actions CI~~ replaced by a local pre-push hook, `.githooks/pre-push` ([ADR-0011](decisions/0011-local-pre-push-checks.md))
- **AC:**
  - `cargo test --workspace` passes, and the pre-push hook runs it.
  - `cargo build -p opengpx-core --target wasm32-unknown-unknown` passes, and the pre-push hook runs it.
  - The pre-push hook blocks a push that fails any check.
  - `cargo deny check licenses` passes and fails on a GPL test dependency (checked once, by hand).
  - Re-verify GitHub Actions' free terms for public repos and record the result in INFRASTRUCTURE.md.
- **Evidence (2026-12-07):**
  - Local (Windows, stable 1.99.1): fmt, clippy `-D warnings`, `cargo test` (1 passed),
    wasm32 build and `cargo deny check` all pass.
  - GPL probe: temporarily setting `opengpx-core` to `GPL-3.0-only` made
    `cargo deny check licenses` fail ("rejected: license is not explicitly allowed",
    exit 4). Reverted.
  - The clippy `unwrap_used` deny fires on a probe `unwrap()`. Reverted.
  - Actions terms verified and recorded (repo is public).
  - The pre-push hook passes on a clean tree. It blocked a `git push --dry-run` with a
    deliberate formatting error ("Diff in …lib.rs", "failed to push some refs"). Reverted.
  - Only Windows is covered; Linux and macOS are not tested (ADR-0011 consequence).

### M1.2: Core graph model and A\* on synthetic graphs ✅
- **Depends on:** M1.1
- **Scope:**
  - `geo`: validated `LatLon` and haversine.
  - An in-memory CSR graph: nodes, directed edges, edge length and a tag-set id.
  - A minimal profile: tag set → access and cost factor.
  - Dijkstra (test oracle) and A\*.
  - Nearest-edge snapping.
  - Geometry reconstruction.
- **AC:**
  - Unit tests cover:
    - trivial paths, start equal to end, a disconnected graph (→ `NoRoute`) and a oneway in each direction
    - a forbidden-access edge that is avoided or causes `NoRoute`
    - invalid coordinates rejected (NaN, |lat|>90)
    - snapping to the middle of an edge (projected point, not nearest node)
  - Property test: on ≥ 1,000 random graphs, A\* cost equals Dijkstra cost.
  - No `unwrap`/`panic` reachable from public API inputs (clippy lints + review).
  - Builds for wasm32.
- **Evidence (2026-12-07):**
  - Modules `geo`, `graph`, `profile` and `route` live in `opengpx-core`. ADR-0012 covers `libm`
    for deterministic trigonometry, and undirected segments whose direction is decided by
    the profile.
  - 20 tests pass: 8 unit tests and 12 integration tests in `crates/core/tests/route.rs`.
    They cover every listed case, plus same-segment oneway detours, via-point order on
    reverse travel and no-snap cases.
  - Property test: 1,000 random graphs × 5 queries. A\* cost is **exactly** equal to an
    independent O(V²) Dijkstra. At least 25 % of queries must be reachable (asserted).
  - Mutation check: an inadmissible heuristic (×3), ignoring the travel direction, and
    stopping at the first target *push* each make the property test or unit tests fail.
    All three were reverted.
  - Clippy `unwrap_used`/`expect_used`/`panic` are denied in library code, and the remaining
    slice indexing relies on builder-enforced invariants. The pre-push gate passes, including
    the wasm32 build.
  - Known shortcut: snapping scans all segments, O(E). A spatial index comes in M1.3.

### M1.3: Tile format v0 and dataset builder for the PoC bbox ⬜
- **Depends on:** M1.2
- **Scope:**
  - `docs/DATASET_FORMAT.md` and an ADR fixing the byte layout, compression and tile size.
  - A profile file format ADR, plus `profiles/foot.toml`.
  - `opengpx-core::tile` writer and reader.
  - `tools/dataset-builder`: `.osm.pbf` + bbox → tiles + `manifest.json`.
  - Cross-tile stitching and `NeedsTiles`.
  - Routing confined to the loaded tile set, with boundary contact reported (ADR-0009).
  - Single-file region archive format (tiles + manifest + licence files) specified alongside
    the tile format (ADR-0010). The builder is a library plus a binary.
- **AC:**
  - Builds the PoC bbox from a Geofabrik Catalonia extract downloaded **once** and cached
    locally, per Geofabrik's policy.
  - **Deterministic:** two builds from the same input produce byte-identical outputs
    (compared by SHA-256).
  - Reader rejects truncated, corrupted and wrong-version files with errors, never panics.
    A fuzz test runs ≥ 1 min locally.
  - Multi-tile synthetic test: a route across 3 tiles equals the single-graph result.
  - A **measurement** is recorded in `benchmarks/`:
    - bytes per tile (raw and gz) for 0.125°, 0.25° and 0.5° over the bbox
    - total bytes
    - build time
    - number of tiles a 5 km, 20 km and 40 km route touches
  - A tile size is chosen from this data and recorded in the ADR.
  - Tags kept per edge are documented. Unknown or absent access tags are handled
    conservatively and documented.

### M1.4: CLI `route plan` ⬜
- **Depends on:** M1.3
- **Scope:**
  - `crates/cli`, binary `route`.
  - `route plan --from LAT,LON --to LAT,LON --data DIR [--output FILE|-] [--format gpx|geojson|json]`.
  - GPX 1.1 writer in `opengpx-core::formats` with OSM attribution metadata.
- **AC:**
  - The produced GPX validates against the official GPX 1.1 XSD (`xmllint` added to the pre-push checks).
  - It also opens correctly in at least one third-party tool (gpx.studio import, checked by hand; screenshot in the PR).
  - Exit codes are documented and tested:
    - 0: ok
    - 2: usage
    - 3: no route
    - 4: data missing or corrupt
    - 5: point outside coverage
  - `--format json` output is stable, with a documented schema and a snapshot test.
  - **Validation against BRouter:** for 10 fixed origin/destination pairs in the bbox, route length and
    BRouter's `hiking`-like profile route length are recorded side by side. Every pair
    with more than 25 % deviation is explained in the PR. This step informs the work; it does not gate.

### M1.5: WASM bindings, worker and minimal web app ⬜
- **Depends on:** M1.3. Can run in parallel with M1.4.
- **Scope:**
  - `crates/wasm`, built with `wasm-bindgen`.
  - `apps/web`: Vite, React, TS and MapLibre showing the OpenFreeMap `liberty` style with attribution.
  - Click to set start and end.
  - A worker fetches the needed tiles, routes and returns GeoJSON.
  - Draw the route and show its distance.
  - Export GPX, generated by the core.
- **AC:**
  - **Native/WASM parity:** for the 10 M1.4 pairs, the GeoJSON from CLI and WASM is byte-identical (automated test).
  - The DevTools network log during routing shows **only** tile and manifest requests to the data host.
    No request contains route coordinates. Checked by an automated E2E test (Playwright) asserting on request URLs.
  - The main thread is never blocked: routing runs in the worker, and the UI stays interactive during a route.
  - A new route request cancels or ignores an in-flight one.
  - Basemap failure (blocked style URL) still allows routing and export.
  - Baseline numbers are recorded in `benchmarks/`:
    - WASM size (raw and gz)
    - WASM init time
    - route latency on the 10 pairs, native vs WASM, with hardware and browser noted

### M1.6: Static deployment (PoC live) ⬜
- **Depends on:** M1.4, M1.5
- **Scope:**
  - Pages deploy workflow for the app.
  - The `opengpx-data` repo with its Pages site, holding the PoC tiles. They are uploaded as an artifact and not committed.
  - CLI binaries attached to a GitHub Release.
- **AC:**
  - **The success criterion from VISION §22, for the PoC area.** On a fresh browser profile at `https://<user>.github.io/opengpx/`:
    - Create a route locally, with no account.
    - Export GPX.
    - Leave.
    - It costs nothing.
  - The per-file size limit for artifact-deployed Pages is verified and recorded in RESEARCH.md.
  - INFRASTRUCTURE.md matches reality: every request seen in the network log has a row.

---

## Phase 2: Functional MVP (Catalonia)

### M2.1: Full Catalonia dataset, lazy loading and caching ⬜
- **Depends on:** M1.6
- **Scope:**
  - Builder on the full Catalonia extract.
  - A periodic dataset build, monthly to start. Where it runs (locally or in Actions) is decided here (ADR-0011).
  - A versioned manifest with mirrors.
  - Worker tile cache (Cache API or OPFS) with LRU eviction.
  - Coverage outline on the map.
  - Planning area (ADR-0009) with an implicit default, an outline and size status,
    a "Select area" tool, auto-extend and a memory cap (ADR-0009).
  - Import a region archive file into browser storage (ADR-0010).
  - ADR on browser storage.
- **AC:**
  - Full Catalonia data site is < 1 GB and every file is < 20 MB.
  - A 20 km route downloads ≤ 4 tiles. Repeating it downloads 0 bytes (served from cache).
  - Interrupted download test: an aborted fetch leaves no corrupt cached tile (SHA check).
  - A route across the coverage boundary gives a clear "outside supported region" message.
  - Quota-exceeded storage is handled with a warning, and the app keeps working uncached.

### M2.2: Elevation ⬜
- **Depends on:** M2.1
- **Scope:**
  - GLO-30 sampling in the builder, written to elevation sidecars.
  - Gain, loss, min and max, with gradient.
  - Interactive elevation profile in the web app, linked to the map position on hover.
  - `route analyze` shows elevation stats.
  - An ADR or appendix documenting the smoothing parameters.
- **AC:**
  - On ≥ 5 reference tracks with barometric recordings (licence-clean, stored in fixtures or referenced), DEM gain is within ±15 % of barometric gain **[target, to confirm]**. Results are documented.
  - Gain and loss are deterministic: identical native and WASM.
  - Missing elevation → "no elevation data" in the UI and `null` in JSON, never 0.
  - DEM values are labelled "estimated"; imported values are labelled "recorded".

### M2.3: Route editing ⬜
- **Depends on:** M1.6 (can overlap M2.1/M2.2)
- **Scope:**
  - Multiple waypoints: add, drag, insert on line, delete and reorder.
  - Undo and redo.
  - Reverse.
  - Close loop (return to start).
  - Manual straight segments, toggled per leg and clearly styled.
  - Leg-level recompute, so only changed legs are re-routed.
- **AC:**
  - E2E tests cover each action, and undo/redo round-trips any sequence of 20 random edits.
  - Dragging a waypoint re-routes only the two adjacent legs (unit-tested in the state layer).
  - Manual segments are marked in the export: GPX `<type>` or an extension, documented.

### M2.4: Activity profiles v1 ⬜
- **Depends on:** M1.3 (profile format), M2.1
- **Scope:** profiles for road running, trail running, hiking, road cycling, gravel and MTB, with documented tag rules and a profile switcher.
- **AC:**
  - For each profile, a fixture test set of "must prefer / must avoid" cases on real tiles:
    - road cycling must not use `sac_scale ≥ T3` paths
    - trail running prefers an unpaved alternative within +15 % distance
  - Access: `access=private|no` is avoided for all profiles. `foot=no` and `bicycle=no` are respected per profile.
  - The BRouter comparison from M1.4 is repeated per profile, and the results are recorded.

### M2.5: GPX import/export, local persistence and sharing ⬜
- **Depends on:** M2.3
- **Scope:**
  - Robust GPX import (tracks, routes and waypoints), with size and point-count limits.
  - Editing imported routes.
  - Saved routes in IndexedDB.
  - Share links via the URL fragment.
  - GeoJSON export.
- **AC:**
  - Malformed, huge (e.g. 50 MB) and hostile XML (entity expansion) files are rejected gracefully. Tested with fuzz and fixture cases.
  - Export → import → export round-trip is stable for geometry, names and elevation.
  - Garmin compatibility: exported GPX loads on Garmin Connect / BaseCamp (checked by hand, documented).
  - A share link reproduces the route. The fragment never reaches the server (verified in the network log).

### M2.6: CLI v1 ⬜
- **Depends on:** M2.1, M2.2, M2.5
- **Scope:**
  - Commands: `regions list`, `download`, `plan` (multi-waypoint), `analyze`, `convert`, `validate`, `reverse` and `completions`.
  - `route build <extract.osm.pbf>` (any region, locally) and `route serve` (embedded web UI
    plus local tiles on 127.0.0.1) (ADR-0010).
  - Region archives published on GitHub Releases, with a Zenodo mirror.
  - A config file holding the data dir and default profile.
  - Stdin and stdout support.
- **AC:**
  - Every command has `--help`, JSON output and tested exit codes.
  - It works offline with downloaded data.
  - Release binaries build for Linux, macOS and Windows. How they are built (local cross-compilation or Actions) is decided here (ADR-0011).
  - `route analyze` output equals the web app's stats for the same GPX (shared code, tested).

### M2.7: Web polish, privacy and legal ⬜
- **Depends on:** M2.3–M2.5
- **Scope:**
  - Visual design pass: map-first and minimal.
  - Responsive and mobile-usable.
  - About page with licences, attribution, privacy statement and the "no safety guarantee" disclaimer.
  - Accessibility basics.
- **AC:**
  - Lighthouse accessibility ≥ 90.
  - Keyboard-operable core actions.
  - Attribution is visible without interaction.
  - The privacy page lists exactly the requests in INFRASTRUCTURE.md.

### M2.8: MVP release ⬜
- **Depends on:** M2.1–M2.7
- **AC:**
  - Tagged release with a changelog.
  - Benchmarks updated.
  - INFRASTRUCTURE review checklist completed.
  - Success criterion met for all of Catalonia.

---

## Phase 3: Routing quality (outline; milestones are detailed when Phase 2 closes)

- Turn restrictions.
- Refined access semantics (`permissive`, `destination`, seasonal and conditional tags).
- Surface breakdown in the UI.
- Surface-aware costs.
- `trail_visibility` and `sac_scale` difficulty.
- ICGC 5 m DTM evaluation (ADR).
- Optional browser DEM for imported GPX.
- Bidirectional A\* / ALT, **only if** the ADR-0004 trigger fires.
- TCX and CSV export.
- Cloudflare Pages mirror, once "no card" is verified.
- Dataset diffs and partial updates.
- Adaptive (quadtree) tiles if density is uneven.

## Phase 4: Intelligent route generation (outline)

- Loop generation for a target distance and elevation.
- Surface and gradient constraints.
- Overlap penalty.
- k diverse alternatives.
- An explanation of missed constraints.
- An algorithm benchmark suite comparing heuristic waypoints, beam search and simulated annealing.
- `route loop` in the CLI.
- Possibly an `opengpx-optimizer` crate (ADR).

## Phase 5: Ecosystem (outline)

- More regions, each with a hosting budget check first.
- Offline-first PWA.
- npm package for the WASM engine.
- Publish crates.
- A documented JSON API for agents.
- In-browser building from user-supplied extracts.
- Community profiles.

---

## Top risks (tracked; revisit at each milestone close)

| # | Risk | Likelihood / impact | Mitigation | Watch in |
|---|---|---|---|---|
| R1 | Dataset bandwidth exceeds the GitHub Pages soft limit, leading to throttling | Med / Med (lowered by ADR-0010) | Immutable cached tiles, small tiles, mirrors, local channels (download, build, serve, archive import), limited hosted coverage | M2.1, post-launch |
| R2 | Routing quality is noticeably worse than Komoot/BRouter, so the product isn't useful | High / High | BRouter oracle comparisons, per-profile fixture tests, Phase 3 dedicated to quality | M1.4, M2.4 |
| R3 | Tiles are bigger than estimated (30–80 MB for Catalonia **[E]**) | Med / Med | Measure in M1.3; prune tags; quantize; adjust tile size | M1.3 |
| R4 | OpenFreeMap disappears or changes terms | Low–Med / Med | Style URL config, PMTiles fallback, routing independent of basemap | ongoing |
| R5 | DEM noise or canopy bias inflates gain | High / Med | Hysteresis calibration, honest labelling, ICGC DTM evaluation | M2.2, Phase 3 |
| R6 | Browser memory or perf on mobile for long routes | Med / Med | Tile cap, benchmarks, CLI suggestion, algorithm upgrade trigger (ADR-0004) | M1.5, M2.1 |
| R7 | ODbL or Copernicus compliance mistakes | Low / High | LICENSING.md, separate sidecars, attribution checks in the M2.7 AC | M1.6, M2.7 |
| R8 | Scope creep for a solo maintainer | High / High | One milestone at a time, ACs, ADR gate for new crates and services | always |
