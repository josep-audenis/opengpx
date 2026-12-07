# ADR-0001: Record architecture decisions

- **Status:** Accepted
- **Date:** 2026-12-07
- **Milestone:** M0

## Context

The project is built step by step by a solo maintainer with help from coding
agents. Without written decisions, later sessions re-litigate settled choices or
silently drift from the constraints in `docs/VISION.md` (€0 cost, local-first,
licensing).

## Decision

- Significant decisions are recorded as ADRs in `docs/decisions/NNNN-title.md`
  using `0000-template.md`.
- "Significant" = adds/removes a crate, an external service or network request,
  a non-trivial dependency, a data format, a license-relevant component, or
  changes an accepted ADR.
- ADRs are immutable once Accepted, except for status changes. A change of mind
  is a new ADR that supersedes the old one.
- Each ADR distinguishes **verified facts** (with source and date) from
  **assumptions / estimates**.

## Consequences

Small overhead per decision; in exchange, agents and contributors can find why
things are the way they are, and `CLAUDE.md` can make ADRs binding.
