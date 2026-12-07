# ADR-0005: GitHub Pages for the app and datasets; no billable services

- **Status:** Accepted
- **Date:** 2026-12-07
- **Milestone:** M0

## Context

€0 recurring cost, no billing risk, no custom domain required (VISION §2). Facts are in RESEARCH §3.

## Options considered

| Host | Billing risk | CORS for data | Limits | Verdict |
|---|---|---|---|---|
| GitHub Pages | None known (no metered billing) | `*` + Range (V) | 1 GB/site, 100 GB/mo soft, 100 MiB/file in git | **Primary** |
| Cloudflare Pages Free | Static requests free/unlimited (V); card requirement unverified | U | 25 MiB/file, 20k files | **Future mirror**, once "no card" is verified |
| GitHub Releases | None | **No CORS** (V) | — | CLI downloads and binaries only, never browser data |
| Cloudflare R2 | **Checkout + overage billing, no cap** | — | 10 GB free | Rejected |
| jsDelivr (`/gh/`) | None | `*` | 20 MB/file, 150 MB/package; binary hosting is a "custom" case | Emergency mirror only, subject to their policy |
| Hugging Face datasets | None | Mirrors origin | Aimed at ML datasets | Rejected (policy fit) |
| Own VPS / serverless | Recurring cost / billing | — | — | Rejected |

## Decision

- **Web app:** GitHub Pages from this repo, deployed by GitHub Actions
  (`actions/deploy-pages`). Build output is never committed. Default URL
  `https://<user>.github.io/opengpx/`, so no domain is needed.
- **Datasets:** a **separate repository** (`opengpx-data`) with its own Pages site, deployed
  by a scheduled GitHub Actions workflow that runs the dataset builder and uploads the
  result as a Pages artifact. Data files are **not committed to git**, so history does not
  grow. This keeps the app site and the data site each within their own 1 GB budget.
- **CLI binaries:** GitHub Releases (fine because CLI downloads are not subject to CORS).
- The manifest lists **mirrors**. The app tries them in order.
- Bandwidth budget **[E]**: at ~3 MB of tiles per new visitor (tiles are cached afterwards),
  100 GB/month ≈ 30k first visits/month. Beyond that we add mirrors (Cloudflare Pages,
  once verified), shrink tiles, or reduce coverage. **We never upgrade to a paid tier.**

## Consequences

- Dataset freshness is bounded by the build schedule. The plan is weekly or monthly, and
  Geofabrik should be downloaded responsibly (one download per build, or replication
  diffs).
- Depends on GitHub's Acceptable Use. "Excessive" use can mean throttling, so INFRASTRUCTURE.md
  tracks this risk and the fallbacks.
- To verify in M1.6: the per-file size limit for artifact-deployed Pages sites, and the
  Actions minutes/runner resources for a Catalonia build (expected free for public repos **[U]**).
