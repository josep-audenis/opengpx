# ADR-0007: Elevation sampled at build time from Copernicus GLO-30, stored in separate sidecar files

- **Status:** Accepted (smoothing parameters are calibrated in M2.2; ICGC is evaluated in Phase 3)
- **Date:** 2026-12-07
- **Milestone:** M0

## Context

VISION §10 covers elevation. RESEARCH §4 compares the sources:

- **Copernicus GLO-30:** free, redistributable, has mandatory notices and a liability
  sentence, worldwide, anonymous HTTPS on AWS Open Data. It is a **DSM** (canopy
  included). ~38–45 MB per 1° tile.
- **ICGC DTM 5 m:** CC BY 4.0, bare earth, RMSE ~0.9 m. Catalonia only. Download
  automation is unverified.
- **SRTM (NASA):** needs Earthdata login. CGIAR has likely non-commercial terms.
- DEM gain without a threshold overestimates (~33 % in one documented example).

## Options considered

1. Browser fetches DEM tiles and samples them itself. This is too heavy (40 MB per 1°
   tile) unless we re-tile and quantize, which could come later for imported GPX.
2. **Builder samples the DEM at graph nodes and geometry points and ships the values
   alongside the tiles.** Small, and identical on native and web.
3. Paid or public elevation API. Rejected under VISION §2 and §16.

## Decision

- Option 2, with **Copernicus GLO-30** as the source for Phase 1–2. We use one pipeline
  worldwide and accept the canopy bias.
- Elevation lives in a **separate sidecar file per tile**, never inside the ODbL graph
  file. This keeps the two licences cleanly separated, and the graph stays usable without
  elevation.
- Sampling is bilinear. Edges are densified so consecutive samples are ≤ ~20 m apart [E].
  Values are stored in decimetres (i16).
- Gain/loss are computed from route geometry with a documented, fixed algorithm:
  resample at a fixed step, then accumulate with a hysteresis threshold. Default
  parameters are calibrated in M2.2 against reference tracks (barometric recordings
  and ICGC-derived profiles), and recorded in `docs/` together with the test data.
- The UI and CLI label DEM values as **estimated**. Elevation from an imported GPX is
  **recorded**. They are never mixed without saying so.
- Phase 3: evaluate **ICGC 5 m DTM** for Catalonia (accuracy, licence workflow, download
  automation). If adopted, it gets a new ADR. The sidecar design allows swapping sources
  per region.

## Consequences

- Attribution and the Copernicus liability sentence must appear in the app's About/legal
  page and in the dataset README (see LICENSING.md).
- Imported GPX files without elevation get none until the browser has DEM access
  (Phase 3+). They show "no elevation data", never zeros.
