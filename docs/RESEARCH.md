# Phase 0 research findings

- **Date of research:** 2026-12-07
- **Method:** current documentation, LICENSE files, GitHub / crates.io APIs and
  live HTTP requests (`curl -I`), not recollection.
- **Legend:** **V** = verified on the cited source on that date ·
  **V\*** = seen only in a search excerpt from the cited source ·
  **U** = unverified (memory or inference) · **E** = our own estimate.

Facts change. Re-verify anything older than ~6 months before relying on it for
a decision, and update this file with the new date.

Legal readings are the maintainer's interpretation, not legal advice.

---

## 1. Routing engines and related projects

| Project | License | Lang | Browser / WASM | Status | Notes | |
|---|---|---|---|---|---|---|
| [BRouter](https://github.com/abrensch/brouter) | **MIT** (LICENSE + README) | Java | No upstream WASM | Very active (v1.7.10, 2026-07; commits today) | Most flexible outdoor profiles (`.brf` scripts). Older third-party listings say GPLv3 → relicensed at some point; check license at the exact commit used. | V |
| BRouter `.rd5` segments | ODbL data (OSM + SRTM) | — | — | Regenerated weekly, `diff/` updates | 5°×5° tiles at `brouter.de/brouter/segments4/`. **`E0_N40.rd5` (covers Catalonia) = 120,631,016 B (~121 MB).** No published download/usage policy. | V (license U) |
| brouter.de public server | — | — | — | — | Only a privacy policy (logs IP + coordinates 2 weeks). No permission for third-party app traffic. | V |
| [BRouter-web](https://github.com/nrenner/brouter-web) | MIT | JS | Front-end only, needs server | Last release 0.18.1 (2022-06) | | V |
| [GraphHopper](https://github.com/graphhopper/graphhopper) | Apache-2.0 | Java | Only a 2014 TeaVM experiment; offline browser routing not supported | Active (11.1, 2026-09) | JSON "custom models" for profiles (U) | V / U |
| [Valhalla](https://github.com/valhalla/valhalla) | **MIT** (in `COPYING`) | C++ | No official WASM; one experimental third-party npm package | Active (3.9.3, 2026-11) | | V / U |
| [OSRM](https://github.com/Project-OSRM/osrm-backend) | BSD-2-Clause | C++ | No WASM; Node bindings | Active (v26.11.0) | Lua profiles applied at preprocessing → profile change = rebuild | V / U |
| [gpx.studio](https://github.com/gpxstudio/gpx.studio) | MIT | TS/Svelte | — | Active | **Routes via its own GraphHopper server** (`graphhopper.gpx.studio`); uses public brouter.de only for `water`/`railway`. | V (source) |
| brx (Carreau/brx) | **No license** (all rights reserved) | JS | Yes: Overpass → typed-array graph → A\* in worker | New (2026-07), 0 stars | Not a Rust port. Design reference only, **not reusable**. | V |
| jb381/brouter-rust | MIT | Rust | README claims WASM core + `.rd5` reader | Created 2026-12-02, 0 stars | Claims unverified; appears machine-generated. Reference only after testing. | V (claims) / U (function) |
| "RouteWasm" | — | — | — | — | **Not found** on web, GitHub or crates.io. | V (absence) |
| "GPX Path" | — | — | — | — | **No matching project found.** | V (absence) |

### Rust crates (crates.io API)

| Crate | Version | License | Relevance |
|---|---|---|---|
| `osmpbf` | 0.3.8 | MIT OR Apache-2.0 | PBF parsing in dataset builder (native only; `memmap2`/`rayon` likely block wasm32 — U) |
| `petgraph` | 0.8.3 | MIT OR Apache-2.0 | Generic graphs; likely unnecessary for a CSR routing graph |
| `fast_paths` | 1.0.0 (dormant since 2024-05) | MIT/Apache-2.0 | Contraction hierarchies; bakes weights → conflicts with query-time profiles |
| `rstar` | 0.14.0 | MIT OR Apache-2.0 | R-tree for snapping (or a simple per-tile grid instead) |
| `geo` | 0.34.0 | MIT OR Apache-2.0 | Geometry algorithms |
| `gpx` | 0.10.0 | MIT | GPX read/write (last commit 2025-08) |
| `quick-xml` | 0.42.0 | MIT | XML for GPX/TCX |
| `osmpbfreader` | 0.19.1 | WTFPL | Avoid (license acceptability) |

**Conclusion:** no mainstream engine runs in the browser today; all major engines
are permissively licensed (no GPL contamination risk in code), but the
share-alike obligation that matters is **ODbL on the data** (§4).

## 2. Visual map infrastructure

| Fact | Value | Source | |
|---|---|---|---|
| OpenFreeMap cost / keys | Free, "no registration… no API keys, and no cookies" | https://openfreemap.org/ | V |
| OpenFreeMap limits | "no limits on the number of map views or requests"; bulk offline download capped (3,000 tiles / 50 MB, 4 parallel, unique UA) | https://openfreemap.org/tos/ | V |
| Use by public / commercial apps | Allowed | https://openfreemap.org/ | V |
| Guarantees | As-is, no SLA, "may discontinue the Site at any time without notice"; scraping prohibited | https://openfreemap.org/tos/ | V |
| Attribution | OpenMapTiles + OSM required; OpenFreeMap optional; MapLibre shows it automatically | https://openfreemap.org/ | V |
| Styles | `https://tiles.openfreemap.org/styles/{liberty,bright,positron}` | https://openfreemap.org/quick_start/ | V |
| CORS | `access-control-allow-origin: *` | curl | V |
| Funding | Donations / GitHub Sponsors | https://openfreemap.org/ | V |
| Self-host | MIT; weekly planet builds incl. PMTiles | https://openfreemap.org/ | V |
| MapLibre GL JS | BSD-3-Clause; latest v6.21.0 (5.x still patched) | GitHub releases | V |
| PMTiles | BSD-3 software, CC0 spec; `pmtiles extract --bbox/--region` works on remote URLs | https://docs.protomaps.com/pmtiles/cli | V |
| Protomaps basemap builds | Code BSD-3, style CC0, tiles ODbL Produced Work; daily builds; "hotlinking… discouraged", copy to own storage | https://docs.protomaps.com/basemaps/downloads | V |

## 3. Free hosting

| Fact | Value | Source | |
|---|---|---|---|
| GitHub Pages site size | ≤ 1 GB published | docs.github.com Pages limits | V |
| GitHub Pages bandwidth | 100 GB/month **soft** limit; may answer 429 | same | V |
| GitHub Pages usage policy | Not for commercial SaaS; free OSS app OK; "excessive" use may be throttled | same + Acceptable Use Policies | V |
| Git file size | Warn > 50 MiB, block > 100 MiB | docs.github.com large files | V |
| GitHub Pages CORS / Range | `Access-Control-Allow-Origin: *`, `206 Partial Content` | curl | V |
| GitHub Pages billing | No metered billing exists | — | U |
| GitHub Releases assets | < 2 GiB each, 1,000/release, "no limit on… bandwidth" | docs.github.com releases | V |
| **Releases from browser `fetch()`** | **Fails**: no ACAO on redirect or blob; preflight 404 | curl | V |
| Cloudflare Pages | 25 MiB/file, 20,000 files, 500 builds/month; static requests "free and unlimited" | developers.cloudflare.com | V |
| Cloudflare Pages Free needs card | Not stated | — | U |
| Cloudflare R2 | 10 GB free, but requires subscription checkout; overage billed; no spend cap | developers.cloudflare.com/r2 | V (cap U) |
| jsDelivr `/gh/` | ACAO `*`; files > 20 MB / packages > 150 MB unsupported by default | jsdelivr README | V |
| Hugging Face datasets | Best-effort free storage; aimed at ML datasets, not app CDN | HF docs | V |
| Codeberg Pages | FOSS only; Pages v2 disabled for new users | docs.codeberg.org | V |

## 4. Geographical data and licensing

### OpenStreetMap / ODbL

| Point | Finding | |
|---|---|---|
| Derivative Database | Extraction of a substantial part into a new DB is a Derivative Database (ODbL §4.4) | V |
| Share-alike | Publicly used Derivative Database must be offered under ODbL (§4.4) with full DB or machine-readable diff (§4.6) | V |
| Routing graph tiles | Derived from all of Catalonia → Derivative Database → must be ODbL. Shipping the tiles themselves satisfies the offer. | Inference from V |
| Routing results | "need not carry attribution, provided they do not form a Derivative Database"; the app itself must attribute OSM | V ([Attribution Guidelines](https://osmfoundation.org/wiki/Licence/Attribution_Guidelines)) |
| Single-route GPX | Probably insubstantial (< 100 features); repeated systematic extraction counts cumulatively. We attribute anyway. | V / U |
| Attribution form | "© OpenStreetMap contributors" linked to `openstreetmap.org/copyright`, visible without interaction (may collapse after 5 s / interaction) | V |

### OSM extracts and APIs

| Fact | Value | |
|---|---|---|
| Geofabrik Catalonia | `https://download.geofabrik.de/europe/spain/cataluna/cataluna-latest.osm.pbf` (307 → dated file, e.g. `cataluna-261206.osm.pbf`) → **275,308,512 B (~263 MB)** | V (HEAD) |
| Geofabrik Spain | 1,509,791,512 B (~1.4 GB) | V (HEAD) |
| Geofabrik freshness | Daily; `.osc.gz` diffs under `/updates` | V |
| Geofabrik policy | No numeric limit; "download responsibly": avoid repeated full downloads, prefer `pyosmium-up-to-date` | V ([blog, 2025-09](https://blog.geofabrik.de/index.php/2025/09/10/download-responsibly/)) |
| Overpass public instance | ~10k requests / ~1 GB per day per IP; apps for general audiences "should run their own instance" → **not usable at runtime from browsers** | V |

### Elevation

| Source | License | Resolution / accuracy | Access | |
|---|---|---|---|---|
| **Copernicus GLO-30** | Free, worldwide, redistribution + adaptation allowed; mandatory notices + liability sentence; downstream users bound by same terms | 1″ (~30 m); abs. vertical < 4 m LE90; **DSM** (includes canopy/buildings) | Anonymous HTTPS on AWS Open Data (`copernicus-dem-30m.s3.amazonaws.com/...COG...tif`); ~38–45 MB per 1°×1° tile; ~10–12 tiles for Catalonia (count U) | V |
| Copernicus GLO-90 | Free & open | 3″ (~90 m); ~4.6 MB/tile | same bucket pattern | V |
| NASA SRTMGL1 v003 | US Gov work, unrestricted | 1″; abs. < 16 m (90%) | Earthdata Login required | V\* |
| CGIAR-CSI SRTM v4 | Likely non-commercial | — | — | U → avoid |
| **ICGC (Catalonia)** | **CC BY 4.0** | Bare-earth **DTM** 0.5/1/5 m; 5 m RMSE ~0.9 m (V\*) | ICGC download viewer / datacloud; registration unknown | V / U |

**Elevation gain noise:** DEM-derived gain without a threshold overestimates
(GPSVisualizer example: ~33 % high on a 16 km loop; ~10 m threshold brings it
close to truth). Horizontal wobble on slopes inflates gain.
[GPSVisualizer tutorial](https://www.gpsvisualizer.com/tutorials/elevation_gain.html) (V).

## 5. Implications (summary)

1. **No existing engine can be reused as-is in the browser.** Running Java/C++
   engines server-side violates the €0 / no-backend constraint; public servers
   (brouter.de, graphhopper.gpx.studio) are not ours to use.
2. **BRouter `.rd5` files are too coarse for the browser** (121 MB for one
   5° tile vs. a 20 km route; > GitHub's 100 MiB file limit; no CORS / policy
   on brouter.de). They remain valuable as a **validation oracle** (run Java
   BRouter locally) and BRouter's profile model is a design reference.
3. **Dataset hosting is the binding constraint**, as anticipated: GitHub Pages
   (1 GB / site, 100 GB/month soft) is the only verified zero-billing host with
   CORS + Range. GitHub Releases is unusable from browsers; R2 carries billing risk.
4. **Licensing is about data, not code.** All candidate code dependencies are
   permissive. Our tiles are ODbL; DEM-derived values carry Copernicus or
   ICGC terms and should be kept in separate files.
5. **Elevation:** Copernicus GLO-30 is the simplest scriptable worldwide source;
   ICGC 5 m DTM is markedly better for Catalonia forest trails (bare earth).

## Open questions (to resolve in the milestone noted)

| Question | Resolve in |
|---|---|
| Real compressed size of a Catalonia routing graph at our attribute set (E: 30–80 MB total) | M1.3 |
| Best tile size (0.125° / 0.25° / 0.5°) for download vs. request count | M1.3 / M2.1 |
| Does `osmpbf` or any PBF reader compile to wasm32 (for user-supplied extracts)? | Phase 5 |
| Per-file size limit of Pages deployed via Actions artifact (vs. 100 MiB git limit) | M1.6 |
| Does Cloudflare Pages Free require a payment method? | before adding a mirror (Phase 3) |
| ICGC download: registration? automation allowed? | M3 elevation evaluation |
| Is jb381/brouter-rust functional? | optional, M1.2 (as cross-check only) |
| Exact tile count / bytes for Copernicus over Catalonia | M2.2 |
