# tools/

Offline tooling run by maintainers / CI, never by end users' browsers.

- `dataset-builder/` — native Rust binary: OSM `.osm.pbf` + DEM tiles →
  compressed routing tiles + manifest (format spec `docs/DATASET_FORMAT.md`, written in M1.3).
  Workspace member, kept out of `crates/` so heavy native-only dependencies
  (PBF parsing, GeoTIFF) never reach the wasm build. **Planned — milestone M1.**
