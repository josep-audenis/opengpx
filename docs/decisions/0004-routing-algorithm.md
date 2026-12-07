# ADR-0004: Query-time profile costs with A*; no preprocessing-based speedups yet

- **Status:** Accepted
- **Date:** 2026-12-07
- **Milestone:** M0

## Context

Profiles must be configurable rather than hardcoded (VISION §8). Users should eventually be able to adjust preferences
(avoid roads, prefer trails) without new datasets. Contraction hierarchies (CH) and
similar techniques bake edge weights in at preprocessing time (RESEARCH §1: `fast_paths`
README; OSRM's Lua profiles run at preprocessing). VISION §8 says to start with the simplest
correct implementation and benchmark before optimizing.

## Options considered

1. **Dijkstra.** Simplest. Explores a disc around the origin.
2. **A\* with a geographic heuristic.** Same correctness, explores far less for
   point-to-point. Needs an admissible heuristic: straight-line distance × the profile's
   minimum cost factor.
3. **Bidirectional A\* / ALT landmarks.** Faster, but more code. ALT needs per-profile
   landmark preprocessing.
4. **CH / CCH / multi-level (MLD).** Orders of magnitude faster on long routes. Weights are
   fixed per profile at preprocessing (CCH allows re-customization but is complex).
   Assumes the whole graph is available, which conflicts with lazy tile loading.

## Decision

- Edge cost = `length × cost_factor(profile, tag_set)` plus an optional elevation term.
  It is computed at query time and memoized per tag-set id when a tile loads.
- The search is **unidirectional A\*** with the heuristic above. **Dijkstra** is kept as
  the test oracle: on random synthetic graphs, A\* and Dijkstra must return identical
  costs.
- The search API takes a trait/enum so the algorithm can be swapped without touching
  callers.
- Faster algorithms are considered only when an M2 benchmark shows a typical route
  (≤ 50 km, within Catalonia) is slower than **500 ms in the browser on a mid-range
  laptop** **[target, not a measurement]**.

## Consequences

- Long routes (100 km+) may be slow. That is acceptable for the outdoor use case in Phase 1–2.
- Profiles stay fully dynamic, and Phase 4 route generation can reweight edges freely
  (penalize reused segments, reward unpaved), which CH would make hard.
