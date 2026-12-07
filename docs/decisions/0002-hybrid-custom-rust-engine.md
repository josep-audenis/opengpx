# ADR-0002: Custom Rust routing core, reusing existing projects as references and validation oracles

- **Status:** Accepted
- **Date:** 2026-12-07
- **Milestone:** M0

## Context

Routing has to run on the user's device, in the browser through WebAssembly and in a
native CLI. There is no backend, so the €0 constraint applies (VISION §2–3). Evidence is in RESEARCH §1:

- Neither GraphHopper (Java), Valhalla (C++), OSRM (C++) nor BRouter (Java) has
  a maintained browser/WASM build. The only WASM ports found are experimental,
  third-party or unverified.
- Every one of them is permissively licensed (Apache-2.0 / MIT / BSD-2 / MIT), so
  **licensing does not prevent reuse**. Technical fit does.
- Hosting any of them as a server violates the no-backend / €0 constraint. The
  public instances (brouter.de, graphhopper.gpx.studio) do not grant us permission
  to send our app's traffic to them.

## Options considered

| | A. Reuse an existing engine | B. Custom Rust engine | C. Hybrid (chosen) |
|---|---|---|---|
| Runs in browser | Only by porting C++/Java to WASM (Emscripten/TeaVM): large binaries, memory-heavy, a fork to maintain | Yes, designed for wasm32 from day 1 | Yes |
| Native CLI shares code | Partially (different build per target) | Yes | Yes |
| Time to first route | Long (porting) or impossible without a server | Medium: A\* on a simple graph is small | Medium |
| Routing quality early on | High (mature profiles) | Lower: profiles and tag handling must be learned | Medium: BRouter/GraphHopper profile semantics are borrowed as design references, results are validated against them |
| Data format | Engine-specific, often large (BRouter: 121 MB per 5° tile) | Ours, designed for lazy loading in browsers | Ours |
| Maintenance | Track an upstream we don't control | All ours | Ours, with no runtime dependency on others |
| Fits "single shared core" | Poorly | Fully | Fully |

Option A also covers "use BRouter `.rd5` tiles directly". This was rejected because
the 5° tiles are far too coarse for on-demand browser loading, exceed GitHub's 100 MiB
file limit, and brouter.de has no download policy or CORS. See ADR-0003.

## Decision

Option C:

1. We write our own **Rust routing core** (`opengpx-core`), starting with the
   simplest correct algorithm (ADR-0004).
2. We reuse existing work **without runtime coupling**:
   - **BRouter (MIT)** and **GraphHopper (Apache-2.0)** serve as design references for
     profile semantics and OSM tag interpretation. If we copy any code, we keep its
     license notice and record it in `LICENSING.md`.
   - A **local** BRouter (Java, run by the maintainer or CI on its own weekly `.rd5`
     tiles) is the **validation oracle**. For a fixed set of Catalonia origin/destination
     pairs, our route length and tag mix are compared with BRouter's. Large deviations are
     investigated, not assumed to be bugs on either side.
   - We use Rust crates where they are a clear win: `osmpbf` in the builder, and
     `quick-xml` (or `gpx`) for formats.
3. The core never depends on any network service.

## Consequences

- Getting routing quality right (access, surface, profiles) is our work. That is the
  bulk of Phase 3 and the main risk to "useful product" (as opposed to "working demo").
- We control the data format. That is the key to the €0 hosting plan (ADR-0003, ADR-0005).
- Revisit if a maintained, permissively licensed WASM build of an established engine
  appears with an incremental-loading data format, or if after Phase 3 our route quality
  stays clearly below BRouter's on the validation set.
