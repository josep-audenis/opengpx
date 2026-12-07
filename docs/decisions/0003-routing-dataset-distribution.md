# ADR-0003: Routing data as fixed-grid static tiles, lazily loaded and cached

- **Status:** Accepted (tile size and byte layout are finalized in M1.3); loading policy refined by [ADR-0009](0009-planning-area.md)
- **Date:** 2026-12-07
- **Milestone:** M0

## Context

The hardest constraint is distributing routing data to many browsers for €0. A browser
should only download what a route needs (VISION §7). The facts below are verified
in RESEARCH §3–4:

- GitHub Pages: ≤ 1 GB per site, 100 GB/month soft bandwidth, ACAO `*`, Range supported.
- Git blocks files > 100 MiB. Cloudflare Pages caps files at 25 MiB. jsDelivr caps them at 20 MB.
- GitHub Releases cannot be fetched from browsers (no CORS).
- Catalonia PBF is ~263 MB. Overpass may not be used as a runtime data source.

## Options considered

| Strategy | Download for a 20 km route | Browser CPU/memory | Hosting fit | Verdict |
|---|---|---|---|---|
| 1. One regional graph file (all of Catalonia) | Whole region (est. 30–80 MB) | High, everything in memory | Fits 1 GB, risks 25/100 MiB file caps | Simple fallback for the CLI, bad default for the web |
| 2. **Fixed-grid tiles** (e.g. 0.25°) | 1–4 tiles (est. 0.3–1.5 MB each) | Proportional to route area | Many small files, mirror-friendly | **Chosen** |
| 3. Adaptive quadtree tiles (split dense areas) | Smallest | Same as 2 | Same as 2 | Later optimization if density varies too much (Barcelona vs Pyrenees) |
| 4. One file + HTTP Range reads (PMTiles-style directory) | Similar to 2 | Same as 2 | One big file, over the git/CF per-file limits for big regions | Elegant, but the file limits bite. Possible later on a host without per-file caps |
| 5. Reuse BRouter `.rd5` (5°) | ~121 MB | Large | Too big per file, no CORS on brouter.de | Rejected |
| 6. Browser downloads OSM extract and builds the graph | 263 MB PBF + minutes of CPU | Very high | Geofabrik "download responsibly" | Rejected for web; possible for CLI power users |
| 7. Query Overpass at runtime | Small | Low | Usage policy forbids general-audience apps | Rejected |
| 8. User-supplied tile archive | — | — | Zero hosting | Kept as the **fallback** when hosting is unavailable |

## Decision

- Routing data is published as **fixed-grid tiles** on a lat/lon grid. The tile size is
  a manifest parameter; we start at 0.25° and decide in M1.3 by measuring
  0.125/0.25/0.5° (bytes per tile, tiles per typical route, requests per route).
- Each tile has a **graph file** (ODbL) and an **elevation sidecar** (DEM terms), each
  gzip-compressed, each well under 20 MB. This keeps them compatible with GitHub Pages,
  Cloudflare Pages and jsDelivr as mirrors.
- Edges crossing tile borders are stored in their source node's tile, and the target is
  referenced by `(tile_id, local_index)`. The core stitches loaded tiles together and
  reports `NeedsTiles` when the search reaches unloaded ones.
- A `manifest.json` per dataset version carries: format version, grid, region outlines,
  per-tile size and SHA-256, source timestamps, attribution and mirrors.
- Tile URLs contain the dataset version, so they are immutable and cache forever. The
  browser caches tiles (Cache API). The CLI keeps them in a local directory.
- A user-importable archive (zip of tiles + manifest) is supported from Phase 2 as the
  no-hosting fallback.
- The detailed byte layout is specified in `docs/DATASET_FORMAT.md`, written in M1.3
  together with the builder.

## Consequences

- Datasets must be rebuilt and redeployed periodically (ADR-0005). Data freshness depends
  on that rebuild schedule, not on live OSM.
- Cross-tile stitching adds complexity to the core. It is tested explicitly with synthetic
  multi-tile graphs.
- Revisit if measured Catalonia tiles are so small that a single file is simpler, or so
  uneven that quadtree tiles become necessary.
