# ADR-0009: Area-first data loading (the "planning area")

- **Status:** Accepted (2026-12-07, maintainer)
- **Date:** 2026-12-07
- **Milestone:** M2.1 (UI). It affects the M1.3 core API.
- **Refines:** ADR-0003 (tiles are still the storage and distribution unit)

## Context

ADR-0003 loads tiles lazily during the search. The worker fetches tiles around the
waypoints, A\* returns `NeedsTiles` when it reaches unloaded ones, and the worker fetches
them and retries. That works, but:

- download size and memory use are only known after the fact;
- the worker needs a fetch-retry loop in the middle of a search;
- on mobile, an unlucky search can keep pulling in tiles (RouteWasm, the only comparable
  product, documents ~53 MB for a cold 10 km route with Valhalla tiles; RESEARCH §1.1).

Proposal from the maintainer: show the big map first, **delimit the area** the route will
live in, and load only that section into memory.

Constraint: VISION §11 asks for "no onboarding requirement" and that the user can
"immediately start creating a route".

## Options considered

1. **Pure lazy loading** (ADR-0003 as written). This needs zero user steps. Download size
   and memory are unbounded and unpredictable.
2. **Mandatory explicit area selection.** The user draws a rectangle before routing. Download
   and memory are predictable, and the user consents to the download explicitly. It adds an
   onboarding step, which violates VISION §11.
3. **Planning area with an implicit default and optional explicit control.** This is the
   recommended option.

## Decision: option 3

- **Planning area** = a set of tiles. The engine routes **only inside the loaded planning
  area**. Memory is bounded by the area, not by the search.
- **Implicit default:**
  - When the user places the first waypoint, the area is the tiles covering a box around it
    (default radius ~10 km **[E]**).
  - Alternatively, it is the tiles covering the viewport once zoomed in past a threshold.
  - Loading starts immediately, with no dialog.
- **Visible and explicit when wanted:**
  - The area outline is drawn on the map.
  - A small status line shows tiles, MB and a cached/downloading state.
  - A "Select area" tool lets the user draw or resize it. This covers trip preparation,
    offline use and Phase 4 loop generation (the search radius).
- **Growing:**
  - A waypoint placed outside the area extends it to cover the new point. The added
    download size is shown in the status line, with no modal.
  - If the route search touches the area boundary (`NeedsTiles`), the result is returned
    with a "route may be better outside the planning area — extend?" hint.
  - The engine does not fetch silently mid-search.
- **Cap:**
  - A maximum area is set by a memory budget (to be measured in M2.1; initial guess
    ~64 MB of decoded graph **[E]**).
  - Beyond it, the app explains the limit and suggests the CLI, which has no such cap.
- **CLI:** `--area minlat,minlon,maxlat,maxlon` is optional. The default is all locally
  available tiles.

## Consequences

- **Core API (M1.3):**
  - `load_tiles(set)` and `route(request)`, where routing is confined to loaded tiles.
  - The search reports boundary contact instead of triggering I/O.
  - This is simpler than the fetch-retry loop in ADR-0003.
- **Worker (M1.5 / M2.1):** loading becomes a separate, cancellable, progress-reporting
  step ("loading area 3/6 tiles") before routing. Routing inside a loaded area is pure CPU
  and works offline.
- **Privacy:** the user can see which area is requested from the data host
  (INFRASTRUCTURE.md already notes that tile requests reveal the area of interest).
- **Phase 4:** loop generation naturally takes the planning area as its search space.
- **Risk:**
  - The best route can occasionally leave a too-small area. A default margin and the
    boundary hint mitigate it.
  - The default radius and cap must be measured, not guessed. That happens in M2.1.
- **Revisit if:** measured tiles are so small that loading all of Catalonia (est. 30–80 MB
  **[E]**) is cheap enough to skip the concept, or user testing shows the area outline
  confuses people.
