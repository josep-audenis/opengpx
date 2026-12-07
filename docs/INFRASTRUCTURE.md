# Infrastructure inventory

Required by VISION §20. **Every** external service the app, CLI or CI touches is listed
here. Adding a new network request without a row here is a bug.

Last reviewed: **2026-12-07** (facts: [`RESEARCH.md`](RESEARCH.md)).
Recurring cost to the maintainer: **€0**.

## Runtime services (contacted by users' browsers / CLI)

### GitHub Pages: app site
| | |
|---|---|
| Provides | Static hosting of the web app (HTML/JS/WASM/CSS) |
| Why | Zero-cost static host with CORS and no billing |
| Free limits | 1 GB per site; 100 GB/month bandwidth (**soft**); may return 429 |
| Usage policy | GitHub Pages limits + Acceptable Use Policies: no commercial SaaS; free OSS fine |
| Can it bill? | No metered billing known **[U]** |
| Attribution | None required |
| If unavailable | App unreachable; mirror build on Cloudflare Pages (Phase 3, once verified). Repo is forkable: anyone can redeploy. |
| Alternatives | Cloudflare Pages Free, Codeberg (policy-dependent) |
| Sees | Visitor IP, user agent, pages loaded |

### GitHub Pages: data site (`opengpx-data`)
| | |
|---|---|
| Provides | Routing tiles, elevation sidecars, `manifest.json` |
| Why | Same as above; CORS `*` and Range verified |
| Free limits | Same as above, separate 1 GB / site budget |
| Can it bill? | No **[U]** |
| Attribution | Data itself requires OSM/ODbL and DEM notices (served in the data README + manifest) |
| If unavailable / 429 | Use cached tiles → try manifest mirrors → "import tiles from file" → clear error. Routing never silently falls back to an online service. |
| Alternatives | Cloudflare Pages (25 MiB/file), jsDelivr `/gh/` (20 MB/file, policy-limited) |
| Sees | IP and which tiles (≈ 28 km squares) are requested → **approximate area of interest** |

### OpenFreeMap
| | |
|---|---|
| Provides | Basemap vector tiles, styles, fonts, sprites |
| Why | Free, no key, no cookies, no request limits, permits public/commercial apps |
| Free limits | No limits for normal map use; bulk/offline download capped |
| Usage policy | https://openfreemap.org/tos/: as-is, no SLA, may discontinue without notice, no scraping |
| Can it bill? | No (no account) |
| Attribution | OpenMapTiles + © OpenStreetMap contributors (mandatory), OpenFreeMap (optional) |
| If unavailable | Switch style URL (config); last resort self-hosted Catalonia PMTiles extract; routing keeps working without basemap |
| Alternatives | Self-hosted Protomaps PMTiles; OpenFreeMap self-host (MIT) |
| Sees | IP and the map area the user views |

### GitHub Releases (CLI only)
| | |
|---|---|
| Provides | CLI binaries; optionally zipped dataset archives for `route download` and manual import |
| Free limits | < 2 GiB/asset, no bandwidth limit stated |
| Note | **Not fetchable from browsers** (no CORS); never used by the web app |

## Build-time services (contacted by CI / maintainer only)

### Geofabrik downloads
| | |
|---|---|
| Provides | `europe/spain/cataluna/cataluna-latest.osm.pbf` (~263 MB, daily) |
| Usage policy | "Download responsibly": one download per build, no repeated fetching, prefer replication diffs (`pyosmium-up-to-date`) |
| Can it bill? | No |
| License | ODbL 1.0 (OSM contributors) |
| If unavailable | Use previous dataset version; alternative: planet.openstreetmap.org extracts, other extract providers |

### Copernicus DEM on AWS Open Data
| | |
|---|---|
| Provides | GLO-30 COG tiles, anonymous HTTPS (`copernicus-dem-30m.s3.amazonaws.com`) |
| Usage | ~10–12 tiles (~400 MB) per full Catalonia build **[E]**; cache between builds |
| Can it bill? | No (anonymous public bucket; requester does not pay) |
| License | Copernicus DEM licence: notices + liability sentence (see LICENSING.md) |
| If unavailable | Reuse cached DEM; alternative: Copernicus Data Space Ecosystem, ICGC (Catalonia) |

### GitHub Actions
| | |
|---|---|
| Provides | Not used since ADR-0011, which moved checks to a local pre-push hook. Candidate for app deploy (M1.6) and dataset builds (M2.1) |
| Free limits | "Use of the standard GitHub-hosted runners is free and unlimited on public repositories" (V 2026-12-07, docs.github.com runners reference). Standard Linux/Windows runner: 4 CPU, 16 GB RAM, **14 GB SSD**; 6 h per job; 10 GB cache per repo |
| Can it bill? | Not for standard runners in public repos (V). **Larger runners are billed even for public repos** (V), so never use them. Without a payment method, usage beyond the included amount is blocked, not billed (V) |
| Constraint | 14 GB disk rules out planet-scale builds in CI; region builds (Catalonia ~263 MB PBF) fit |
| If unavailable | Maintainer builds locally and deploys manually |

## Candidate mirrors / archives (not yet in use)

Each needs its own row above, and a check against its current terms, before it goes live.
Evidence: RESEARCH §3.1.

| Candidate | Role | Blocker |
|---|---|---|
| Source Cooperative | Browser tile mirror (CORS + Range verified) and > 1 GB regions | Gated publishing beta; terms not public |
| Cloudflare Pages | Browser tile mirror (unlimited static) | Card-at-signup unverified |
| GitLab Pages | 1 GB browser mirror (no Range) | — |
| Zenodo | Versioned region archives with a DOI (CLI / manual import) | 100 files per record, so it fits archives, not tiles |
| Internet Archive | Permanent archive copy of releases (CLI only, no CORS) | Slow |
| AWS Open Data Sponsorship | Large-scale hosting once there is demand | Application; AWS account normally holds a card |

## Explicitly not used

| Service | Why not |
|---|---|
| brouter.de / graphhopper.gpx.studio / any hosted routing API | No permission for our traffic; violates local-first & privacy |
| Overpass API at runtime | Policy: general-audience apps must run their own instance |
| Cloudflare R2 | Requires subscription checkout, no spending cap |
| Any analytics, error-reporting SaaS, CDN with billing | Privacy + billing risk |
| Geocoding services | None chosen yet; coordinates only |
| Google Drive | No CORS, download-quota blocks, policy says it is not a CDN |
| YouTube or other "creative" storage | Violates their terms; risks account loss |
| Supabase Free | 5 GB egress; pauses when inactive |
| Vercel Hobby | 100 MB deploy cap, pause at limit, non-commercial clause |
| IPFS public gateways | Rate-limited (429) and being sunset for app traffic |

## Review checklist (each release)

- [ ] Re-check usage policies of OpenFreeMap, GitHub Pages, Geofabrik (dates above).
- [ ] Pages bandwidth trend vs. 100 GB/month soft limit (GitHub does not expose usage
      for Pages; watch for 429s reported by users).
- [ ] Data site size vs. 1 GB.
- [ ] No new network request without a row in this file.
