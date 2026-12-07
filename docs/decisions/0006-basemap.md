# ADR-0006: MapLibre GL JS + OpenFreeMap behind a configurable style URL

- **Status:** Accepted
- **Date:** 2026-12-07
- **Milestone:** M0

## Context

We need a free basemap with no API key or registration (VISION §6). RESEARCH §2: OpenFreeMap
is free, needs no keys or cookies, has no request limits, allows commercial and public
apps, and sends CORS `*`. But it has **no SLA** and "may discontinue… without notice".
MapLibre GL JS is BSD-3. Protomaps/PMTiles builds can be self-hosted (they discourage
hotlinking).

## Decision

- Render with **MapLibre GL JS**. The default style is
  `https://tiles.openfreemap.org/styles/liberty` (with `positron` as an alternative light style).
- The style URL comes from a small app config list, so swapping providers is a
  configuration change, not code.
- Attribution comes from the style's sources (OpenMapTiles, © OpenStreetMap contributors).
  It is always visible, plus an About page.
- **Fallback plan:** a Catalonia PMTiles extract (`pmtiles extract` from a Protomaps
  build) self-hosted on the data site with a bundled style, if OpenFreeMap becomes
  unavailable. Its size and the per-file limits get checked before we rely on it.
- The routing UI must stay usable if the basemap fails. Route lines, waypoints and export
  keep working on a blank background.

## Consequences

- We depend on a donation-funded service. We should credit it and consider linking its
  sponsor page.
- Revisit if OpenFreeMap changes its terms, or if outages become noticeable.
