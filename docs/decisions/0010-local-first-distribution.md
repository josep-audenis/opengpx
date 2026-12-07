# ADR-0010: Local-first distribution — hosted site is a convenience, local use is first-class

- **Status:** Accepted (2026-12-07, maintainer)
- **Date:** 2026-12-07
- **Milestone:** M1.3 (archive format), M2.6 (CLI commands), M2.1 (web import)
- **Amends:** ADR-0008 (dataset builder also usable from the CLI)

## Context

Maintainer goal: *"the engine open source, and people able to download it and use it
locally easily."* Research (RESEARCH §3, §3.1) shows:

- Host **storage** is not scarce (many 1 GB Pages sites, Zenodo 50 GB/record,
  Source Cooperative). **Browser-facing egress with CORS and zero billing** is the scarce
  resource: GitHub Pages 100 GB/month soft; alternatives are gated (Source Cooperative),
  unverified (Cloudflare card), or small (Netlify ≈ 15 GB, Supabase 5 GB).
- Downloads **outside the browser are not subject to CORS**, and GitHub Releases states
  "no limit on… bandwidth usage" (2 GiB/file). Zenodo and Internet Archive add free,
  durable copies.
- Geofabrik extracts are available to anyone ("download responsibly"), so users can build
  any region themselves, which costs us no hosting at all.
- Browser RAM is a device limit, bounded by the planning area (ADR-0009), not a hosting
  limit.

## Options considered

1. **Hosted-only** (web app + data site). Simple, but every user costs bandwidth; coverage
   limited to what we host; useless offline.
2. **Hosted + paid/creative storage** (Supabase, Google Drive, YouTube, IPFS). Rejected:
   small quotas, no CORS, ToS violations or gateway sunsets (RESEARCH §3.1).
3. **Local-first ladder (proposed):** the same engine and data reachable through several
   channels, each less dependent on our hosting than the previous.

## Decision: option 3, four channels

| # | Channel | Needs our hosting? | Coverage |
|---|---|---|---|
| 1 | **Hosted web app** (GitHub Pages + data site, planning area) | Yes: browser egress | Catalonia (what we host) |
| 2 | **`route download <region>`**: versioned region archive from GitHub Releases (mirrors: Zenodo, later Source Cooperative) | Release storage only; no CORS, no stated bandwidth cap | What we publish |
| 3 | **`route build <extract.osm.pbf>`**: user builds tiles locally from a Geofabrik (or any) extract + DEM | **None** | **Anywhere** the user has an extract |
| 4 | **`route serve`**: the CLI serves the embedded web UI + local tiles on `127.0.0.1` | **None** | Whatever is local |

Plus: the hosted web app can **import a region archive file** (stored in browser storage),
so a downloaded archive also works in the browser without our data site.

Rules:

- **One region archive format** (single file: tiles + manifest + licence/attribution
  files) used by all channels; specified with the tile format in M1.3.
- The dataset builder becomes a **library** (`tools/dataset-builder`, native-only) used by
  both its own maintainer binary and `opengpx-cli` (`route build`). wasm stays free of
  native deps — ADR-0008's reason for separation still holds.
- `route serve` binds to `127.0.0.1` only by default; no telemetry.
- `route build` downloads nothing implicitly; it takes a local `.osm.pbf` path (the docs
  explain where to get one responsibly). DEM fetching for user builds is an explicit,
  documented step with a cache.
- When the hosted site hits limits (429 / quota), it degrades to: cached tiles → mirrors →
  "import archive" / "get the app" — never to a paid service.
- Distribution of binaries: GitHub Releases (Linux, macOS, Windows) and `cargo install`;
  package managers (winget, Homebrew, Scoop) in Phase 5.

## Consequences

- Hosting bandwidth stops being an existential risk: heavy and offline users move to
  channels 2–4. Risk R1 in the roadmap drops from High to Medium impact.
- Worldwide coverage becomes possible **without** us hosting the world (channel 3), keeping
  VISION §20 ("geographically limited free service") for the hosted site only.
- Extra work: archive format, `route build`, `route serve` (embedding the web build into the
  CLI release — CI must build web before CLI), import UI.
- Licensing: user-built tiles are the user's own derivative database (ODbL applies to
  them if *they* distribute); our archives carry the LICENSING.md notices.
- Revisit if build times for typical regions are too long on ordinary laptops
  (measure in M1.3 / M2.1), or if GitHub Releases' terms on bandwidth change.
