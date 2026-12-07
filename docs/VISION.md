# OpenGPX — Project Vision

> **Status:** Source of truth for project intent. Changes to this document are
> product decisions and should be made deliberately, not as a side effect of
> implementation work.
>
> Technical decisions that implement this vision live in
> [`ARCHITECTURE.md`](ARCHITECTURE.md) and [`decisions/`](decisions/).

**Project:** Open-source, zero-cost outdoor routing ecosystem.

## 1. Project vision

Build a completely free, open-source alternative to Komoot's route planning
functionality.

The project should allow anyone to create, customize, analyze and export
outdoor routes without paying, creating an account, logging in or installing
software.

This is not simply another web application wrapping an existing routing API.
The long-term vision is a complete, programmable geographical routing
ecosystem consisting of:

- A publicly accessible web application.
- A native command-line interface.
- A reusable Rust routing engine.
- WebAssembly bindings.
- Programmatic interfaces for third-party developers.
- Advanced constraint-based route generation.

The project should be useful for ordinary athletes and hikers, while also
being technically interesting for developers, researchers and the open-source
community.

The underlying philosophy is:

> **Free. Open-source. Local-first. Fast. Private. Programmable. Independent.**

## 2. Non-negotiable financial constraints

This is an independently developed open-source project, not initially a
commercial business. The maintainer will not personally finance recurring
infrastructure expenses.

The project must be designed around these constraints:

- €0 recurring infrastructure costs.
- No mandatory paid APIs.
- No paid routing services.
- No paid map providers.
- No dedicated backend servers requiring payment.
- No paid databases.
- No mandatory user authentication.
- No services that can automatically generate unexpected bills.
- No dependence on temporary promotional credits.
- No dependence on public APIs whose usage policies prohibit our intended workload.
- No requirement to purchase a custom domain.

Free hosting tiers are acceptable, provided they have enforceable spending
limits or cannot incur charges.

Third-party community infrastructure is acceptable if its usage policies
explicitly permit our intended use.

The architecture must fail gracefully when free infrastructure limits are
reached rather than incur costs.

If the project becomes popular, optional donations or GitHub Sponsors may be
introduced. Paid infrastructure only becomes an option if community funding
sustainably covers it.

**Do not silently compromise these requirements for implementation convenience.**

## 3. Core architectural philosophy

The preferred architecture is a static, local-first application.

All computationally expensive operations should ideally execute on the
user's device:

- Route calculation.
- Graph traversal.
- Route optimization.
- Elevation processing.
- GPX parsing and generation.
- Route analysis.
- Alternative route generation.
- Route editing.
- Local route persistence.

The browser performs these operations through a combination of Rust,
WebAssembly, Web Workers and browser-native storage. The CLI executes the same
underlying algorithms natively. There is a **single shared routing core**
rather than independent implementations in JavaScript and Rust.

```
                    Open geographical data
                             |
                    Dataset processing tools
                             |
                    Regional routing datasets
                             |
            +----------------+----------------+
            |                                 |
       Web application                    Native CLI
            |                                 |
       WASM bindings                          |
            |                                 |
            +--------- Rust routing core -----+
```

The web application must not require an application server to perform
routing. External infrastructure primarily serves static assets, visual maps
and geographical datasets.

## 4. Technology preferences

These are preferences, not reasons to ignore better technical solutions. If
an alternative is significantly better, explain the trade-off (in an ADR)
before adopting it.

**Core engine:** Rust · Cargo workspaces · strongly typed geographical data
structures · memory-efficient graph representations · deterministic algorithms
where appropriate · native and WebAssembly compatibility · modular, testable
architecture.

**Web application:** React · TypeScript · Vite · pnpm · MapLibre GL JS ·
WebAssembly · Web Workers · IndexedDB or other browser-native storage.

**CLI:** Rust · Clap · cross-platform · human-readable and machine-readable
output · composable Unix-style commands.

**Deployment:** static hosting (Cloudflare Pages or GitHub Pages) · GitHub
Actions for CI/CD · GitHub Releases for binaries and appropriate datasets · no
mandatory paid cloud infrastructure.

## 5. Existing projects and infrastructure to investigate

OpenStreetMap · OpenFreeMap · MapLibre GL JS · Protomaps · PMTiles · BRouter ·
BRouter-web · Valhalla · GraphHopper · OSRM · RouteWasm · brx · gpx.studio ·
GPX Path · Geofabrik · OSM regional extracts · Copernicus DEM · SRTM ·
relevant Rust geographical and graph-processing libraries.

Determine what can be reused, adapted, or is worth implementing independently.
Investigate: licensing · commercial / non-commercial restrictions ·
attribution requirements · API and download usage policies · dataset
redistribution rights · browser compatibility · CORS · WASM compatibility ·
dataset sizes · memory requirements · processing requirements · data freshness
· free hosting restrictions · infrastructure sustainability.

- Do not assume open-source software implies free hosted infrastructure.
- Do not assume publicly downloadable data may be redistributed without restrictions.
- Verify current documentation rather than relying on potentially outdated knowledge.

Findings are recorded in [`RESEARCH.md`](RESEARCH.md).

## 6. Visual map infrastructure

Preferred initial map stack:

```
OpenStreetMap data
        |
OpenFreeMap vector tiles
        |
MapLibre GL JS
        |
React web application
```

The visual map layer must be abstracted enough to allow alternative providers
or self-hosted PMTiles archives in the future.

Three **separate** infrastructure problems:

1. Visual map tiles used to render the map.
2. Routing graphs used to calculate routes.
3. Elevation datasets used to calculate altitude and gradients.

Do not assume visual map tiles contain all information required to construct
a reliable routing graph.

## 7. Geographical data and routing datasets

OpenStreetMap is the primary geographical data source. The routing engine
should eventually support: road classifications · footpaths · hiking trails ·
cycleways · track types · surface types · access restrictions · one-way
restrictions · turn restrictions · bridges and tunnels · steps · incline ·
hiking difficulty (`sac_scale`) · trail visibility · cycling restrictions ·
private roads · ferries where appropriate.

Candidate distribution strategies: preprocessed regional graph files ·
spatially partitioned graph tiles · compressed binary graph formats · existing
compatible routing datasets · downloading and processing regional OSM extracts
locally · user-supplied datasets · incrementally loading graph partitions.

Compare by download size, processing time, browser memory, routing accuracy
and hosting requirements.

- Ideally a browser downloads only the data needed for a particular route.
- Downloaded data is cached locally and reused.
- Avoid downloading entire countries for a 20 km route.
- **Catalonia** is the initial development and validation region.
- Additional regions must be supported without fundamental redesign.
- Worldwide coverage is a long-term objective, not an MVP requirement.

## 8. Routing engine

**Basic routing:** point-to-point · multiple waypoints · snapping to the graph
· shortest-distance · sport-specific cost functions · geometry reconstruction
· alternative routes · elevation-aware routing.

**Activity profiles:** road running · trail running · hiking · road cycling ·
gravel cycling · mountain biking. Each defines preferences and restrictions
(e.g. trail running favours legally accessible unpaved paths; road cycling
avoids technical trails). Profiles are configurable, not hardcoded.

**Algorithms to investigate:** Dijkstra · A\* · bidirectional search ·
bidirectional A\* · contraction hierarchies · landmark heuristics (ALT) ·
multi-level routing · multi-objective search.

Start with the simplest correct implementation. Do not implement advanced
algorithms before correctness and performance benchmarks exist. Algorithms
must be replaceable.

## 9. Advanced constraint-based route generation

Intended main differentiator: users describe the route they want rather than
placing every waypoint.

```yaml
sport: trail_running
start:
  latitude: 41.3851
  longitude: 2.1734
circular: true
distance:
  target_km: 25
  tolerance_percent: 5
elevation:
  target_gain_m: 1000
  tolerance_percent: 10
surface:
  minimum_unpaved_percent: 80
gradient:
  maximum_percent: 25
overlap:
  maximum_percent: 5
alternatives: 5
```

Objectives: target distance · target elevation gain · surface composition ·
maximum gradient · circularity · minimal repeated segments · minimal traffic
exposure · trail preference · route diversity · scenic characteristics (when
data exists) · activity-specific difficulty.

Algorithms to investigate: heuristic waypoint generation · stochastic search ·
genetic algorithms · simulated annealing · beam search · multi-objective /
Pareto optimization.

Not required for the first functional release. When constraints cannot be
satisfied, return the closest feasible alternatives and explain which
constraints were missed. **Never fabricate route characteristics.**

## 10. Elevation system

Support: elevation profiles · total gain · total loss · min / max elevation ·
gradient estimation · climb identification · elevation-based routing
preferences.

Evaluate Copernicus DEM, SRTM and others on resolution, accuracy, licensing,
coverage, download size, redistribution conditions and browser suitability.

- Prefer local sampling over paid elevation APIs.
- Filter / smooth to avoid inflated gain from noisy samples.
- Calculations must be reproducible and documented.
- Clearly distinguish estimated terrain (DEM) elevation from measured GPS or
  barometric elevation.

## 11. Web application

Polished, minimal, professional — not a tech demo.

**Design principles:** map-first · fast interactions · minimal clutter ·
modern typography · responsive · desktop-first route creation · good mobile
compatibility · no onboarding · no login · no ads · no unnecessary modals · no
artificial premium limitations. The user opens the site and immediately starts
creating a route.

**Essential:** interactive map · add waypoints by clicking · drag and reorder
waypoints · delete waypoints · undo / redo · activity profile selection ·
routing along available paths · manual straight segments where appropriate ·
reverse route · circular route · GPX import · edit imported routes · GPX
export · distance · elevation statistics when available · interactive
elevation profile · surface breakdown when available · save routes locally ·
share via encoded URLs where practical.

**Future:** constraint-based generation · alternatives · difficulty estimation
· duration estimation · offline planning · more map styles · terrain
visualization · route comparison · climb analysis · multi-day segmentation.

No user-account system for saving routes; use browser-native storage.

## 12. CLI

A first-class product sharing the same Rust engine.

```
route regions list
route download catalonia
route plan --from 41.3851,2.1734 --to 41.4225,2.1180 --sport trail --output route.gpx
route loop --start 41.3851,2.1734 --distance 25km --elevation 1000m --surface trail --output longrun.gpx
route analyze ultra.gpx
route analyze ultra.gpx --format json
route convert route.gpx --format geojson
route validate route.gpx
route reverse route.gpx
```

- Coordinate-based routing must work without an external geocoding API.
  Place-name resolution only with a policy-compliant geocoder.
- Linux, macOS, Windows · offline with local datasets · JSON output ·
  meaningful errors · sensible exit codes · shell completions · config files ·
  stdin/stdout where appropriate.
- Suitable for scripts, coding agents and other AI agents.
- Never requires the web application to be online.

## 13. Import and export formats

GPX is primary. Eventually: GeoJSON · TCX · CSV · JSON · FIT (if practical).
Prioritize Garmin and common outdoor-platform compatibility. GPX exports carry
valid geometry and elevation when available. Imports are validated and
processed safely. Useful metadata is preserved where practical.

## 14. Repository architecture

Monorepo; illustrative layout (see [`ARCHITECTURE.md`](ARCHITECTURE.md) for
the adopted one):

```
crates/   geo-core, graph, osm, routing, elevation, optimizer, formats, dataset, wasm, cli
apps/web/
tools/dataset-builder/
profiles/  benchmarks/  tests/  docs/  .github/
```

Do not create crates or abstractions before they have a clear purpose. The
codebase must remain understandable and maintainable by a solo developer.

## 15. Performance and scalability

Investigate: compact graph representations · spatial indexing · binary
serialization · compression · lazy graph loading · memory-mapped files
(native) · browser memory constraints · worker messaging overhead · WASM init
time · incremental downloads · local caching · efficient geometry encoding.

The main thread is never blocked by routing or preprocessing. Long-running
computations support cancellation and progress reporting.

**Do not optimize blindly.** Benchmarks: routing latency · memory · dataset
load time · dataset size · graph construction time · native vs WASM · short vs
long routes · optimizer performance.

## 16. Privacy and security

Private by default: no accounts · no mandatory analytics · no tracking IDs ·
no collection of route history · no server-side route storage · no
unnecessary cookies · no sale of data · no hidden transmission of route
coordinates to routing services.

Document every network request to map / data providers, and be transparent
that requesting tiles or datasets reveals approximate areas of interest to
those providers. Validate imported files and datasets; protect against
malformed input, oversized files and resource exhaustion.

## 17. Licensing and open-source philosophy

Code under a permissive license (MIT — see [`../LICENSE`](../LICENSE)),
provided it remains compatible with dependencies.

Clearly separate: source-code licensing · dataset licensing · derived
geographical database licensing · third-party dependency licensing · map
attribution. Licensing our code under MIT does **not** change the license of
geographical data. Attribution appears in the web app, exported formats where
required, documentation and dataset distributions.

The project should be easy to fork, build, self-host and contribute to.

## 18. Development roadmap (summary)

- **Phase 0** — Research and architecture validation.
- **Phase 1** — Technical proof of concept (local routing end-to-end).
- **Phase 2** — Functional MVP (Catalonia, waypoints, profiles, GPX, CLI, deploy).
- **Phase 3** — Routing quality.
- **Phase 4** — Intelligent route generation.
- **Phase 5** — Ecosystem expansion.

Detailed milestones, dependencies and acceptance criteria:
[`ROADMAP.md`](ROADMAP.md).

## 19. Testing and quality requirements

Rust unit tests · graph correctness tests · routing algorithm tests · GPX
import/export validation · integration tests · browser E2E tests · regression
tests · performance benchmarks · dataset integrity checks · CI/CD.

Small synthetic graphs for deterministic algorithm tests; real datasets for
integration tests. Difficult scenarios: disconnected graphs · unreachable
destinations · restricted paths · one-way roads · invalid coordinates ·
missing elevation · dataset boundaries · routes crossing partitions ·
interrupted downloads · insufficient browser storage.

Routes respect known access restrictions and communicate uncertainty when
data is incomplete. **Never advertise routes as guaranteed safe or accessible.**

## 20. Financial sustainability and failure modes

Maintain an infrastructure inventory ([`INFRASTRUCTURE.md`](INFRASTRUCTURE.md)).
For each external service: what it provides · why required · free limits ·
usage policy · whether billing can occur · attribution · behaviour if
unavailable · alternatives.

Explicit fallbacks, e.g.: hosting quota exhausted → manual dataset import; map
provider down → alternative map config; region too large → partition or
reduce coverage; insufficient browser memory → report it / recommend the CLI.

**Never solve scalability by automatically upgrading to paid services.** A
geographically limited free service beats a worldwide service with recurring
personal expenses.

## 21. Engineering principles

- Correctness before optimization.
- Working software before speculative architecture.
- Reuse existing technology when appropriate.
- Avoid unnecessary dependencies and abstractions.
- Keep the project maintainable by a solo developer.
- Prefer standards and interoperable formats.
- Make architectural decisions explicit; document assumptions.
- Benchmark before making performance claims.
- Never fabricate geographical or infrastructure capabilities.
- Never silently introduce paid dependencies.
- Native and browser implementations share as much code as possible.

The goal is a credible open-source engineering project, not a collection of
generated code with no coherent architecture.

## 22. Success criterion

> A user can visit a free static website, create a real outdoor route using
> their own device's computational resources, export it as GPX and leave
> without creating an account — while the project's maintainer incurs no
> recurring infrastructure expenses.

The proof of concept must demonstrate **actual local route calculation**, not
a map displaying a polyline or a frontend calling an external routing service.
