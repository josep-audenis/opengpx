# ADR-0011: Quality checks run locally in a pre-push hook, not in GitHub Actions CI

- **Status:** Accepted (2026-12-07, maintainer)
- **Date:** 2026-12-07
- **Milestone:** M1.1

## Context

M1.1 first added a GitHub Actions CI workflow: fmt, clippy, tests on Linux/Windows/macOS,
a wasm32 build and `cargo deny`. It was free for this public repo (INFRASTRUCTURE.md).
The maintainer prefers to run all checks locally before code reaches GitHub. That gives
faster feedback, no dependency on a hosted CI service, and nothing to maintain in a
workflow YAML.

## Options considered

1. **GitHub Actions CI.** Catches problems on all three OSes and runs even if a contributor skips local
   checks. It is one more external service, results arrive minutes after the push, and the
   broken commit is already public.
2. **Local pre-push hook (chosen).** Checks run before anything leaves the machine, using the same
   commands as the README. Only the maintainer's OS is covered, and the hook can be
   bypassed (`--no-verify`) or not installed.

## Decision

- The hook is tracked in the repo: `.githooks/pre-push`. It is enabled per clone with
  `git config core.hooksPath .githooks`, as documented in the README.
- It runs, and blocks the push on failure:
  - `cargo fmt --check`
  - `cargo clippy -D warnings`
  - `cargo test --workspace`
  - the `opengpx-core` wasm32 build
  - `cargo deny check`
- Agents and contributors never use `--no-verify` (CLAUDE.md).
- The `.github/workflows/ci.yml` workflow is removed.
- **Out of scope:** automation that *publishes* things, not checks. That covers the Pages deploy (M1.6),
  scheduled dataset builds (M2.1) and cross-OS release binaries (M2.6). Whether these use
  GitHub Actions or run locally is decided at those milestones.

## Consequences

- Linux and macOS are no longer tested automatically. Platform-specific bugs (paths, line
  endings, filesystem case) can go unnoticed until someone runs there. Mitigation: keep
  the core free of OS-specific code. The CLI milestone (M2.6) revisits cross-OS testing.
- The hook checks the **working tree**, not exactly the commits being pushed. It warns
  when there are uncommitted changes.
- Pull requests from contributors are not checked automatically. The maintainer runs the
  hook's commands on the PR branch before merging.
- Revisit if outside contributions become frequent, or if a platform bug slips through.
