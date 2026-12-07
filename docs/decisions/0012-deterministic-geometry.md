# ADR-0012: Deterministic geometry math with `libm`; both edge directions stored, oneway decided by the profile

- **Status:** Accepted
- **Date:** 2026-12-07
- **Milestone:** M1.2

## Context

- M1.5 requires **byte-identical** results from the native CLI and the WASM build.
- Rust's `f64::sin`, `cos`, `asin`, `sqrt` and similar call the platform's math library on
  native targets and a bundled port on `wasm32-unknown-unknown`. Transcendental functions
  are not required to be correctly rounded, so results can differ in the last bit between
  platforms **[U: not observed yet, but not guaranteed]**. A 1-ulp difference in a distance or
  heuristic can change tie-breaking and therefore the chosen path.
- Basic IEEE-754 operations (`+ - * /`, `sqrt`) are deterministic, and Rust does not
  fuse multiply-adds implicitly.
- Oneway semantics depend on the activity (e.g. `oneway=yes` plus `oneway:bicycle=no`, or
  pedestrians ignoring car oneways). ADR-0003's "store edges once per allowed direction"
  would bake one interpretation into the data.

## Decision

1. All trigonometry in `opengpx-core` goes through the **`libm`** crate. It is a pure-Rust
   port of musl libm, licensed MIT/Apache-2.0, with no dependencies, maintained by the
   rust-lang organisation. Code calls `libm::sin` and friends, never `f64::sin` and friends.
2. The graph stores every way segment once, as an **undirected segment**, with adjacency
   half-edges for both directions (`segment << 1 | direction`). The **profile** decides
   per direction whether a segment is traversable and at what cost factor. This refines
   ADR-0003: tiles store segments, and the profile decides direction.
3. Search costs are `f64`. Ties in the priority queue are broken by node id, so the
   result does not depend on insertion order.

## Consequences

- One small dependency, justified by a hard acceptance criterion (M1.5 parity).
- Oneway handling can differ per profile without rebuilding data.
- The M1.5 parity test is the check that this decision is sufficient.
