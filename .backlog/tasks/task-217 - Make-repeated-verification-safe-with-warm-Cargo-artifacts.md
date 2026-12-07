---
id: TASK-217
title: Make repeated verification safe with warm Cargo artifacts
status: In Progress
assignee:
  - '@phdah'
created_date: '2026-12-07T14:36:00Z'
updated_date: '2026-12-07T15:00:00Z'
labels: []
dependencies: []
references:
  - .backlog/tasks/task-216 - Reduce-Rust-check-disk-and-CPU-pressure.md
  - Makefile
  - tests
modified_files:
  - .github/workflows/ci.yml
  - Makefile
  - docs/README.md
  - docs/task-217-acceptance-freeze.json
  - tests/make-check-space.sh
priority: high
type: chore
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Repeated loop verification can stop at the Makefile free-space preflight even when the real checks already passed. The sandbox workspace is 49 GiB; `make check` requires 30 GiB free before running, while prior Cargo build artifacts consume space and are reusable. Recent evidence shows the guard rejecting a repeated check at about 26.1 GiB free, while formatting, lint, test, and docs commands passed when run individually. Preserve the existing safety floor and avoid deleting non-Cargo caches such as the DuckDB library cache.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Freeze a finite, versioned TASK acceptance matrix for high-space, warm-artifact, preserved-cache, and genuinely-insufficient-space cases with exact expected outcomes before changing the Makefile.
- [ ] #2 When low free space is caused by reclaimable Cargo build artifacts, verification safely restores the configured free-space floor and then runs the full check; it does not lower or bypass the 30 GiB threshold.
- [ ] #3 When reclaiming artifacts cannot restore the required floor, the check exits before running fmt, lint, test, or doc commands and reports the measured free space and required floor; unrelated target files and caches remain untouched.
- [ ] #4 Regression tests cover cleanup/no-cleanup decisions, exact diagnostic/fail-closed behavior, and preservation of non-Cargo files without filling the real filesystem.
- [ ] #5 On a 49 GiB builder workspace, rerunning make check after default and no-default Cargo checks have warmed the target directory completes successfully when space can be reclaimed, and the DuckDB cache remains usable.
- [ ] #6 A real Ralph recovery run verifies coder and tester checks do not overlap, reaches an ITERATION SUMMARY, and records the reviewer/merge outcome without weakening checks.
- [ ] #7 Document the cleanup boundary and recovery behavior; run repository checks and the kit-content contract tests.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Freeze `docs/task-217-acceptance-freeze.json` with exact high-space, warm-artifact, cache-preservation, cleanup-failure and no-cleanup outcomes before changing `Makefile` or verification scripts.
2. Add low-space recovery to `Makefile` using `cargo clean --profile dev --package sql-semantic-protocol`; retain the 30 GiB floor, remeasure free space, and fail closed if still below the floor. Package-scoped cleanup preserves dependency build outputs including DuckDB's native cache.
3. Add a deterministic shell regression harness driven by the frozen matrix, covering cleanup/no-cleanup, diagnostics, check ordering and preservation without filling the filesystem.
4. Run repeated default/no-default checks in the 49 GiB builder sandbox and verify the DuckDB cache remains usable.
5. Run the updated Ralph loop on the parked SQL recovery with a long enough host timeout; verify coder/tester do not overlap, record an ITERATION SUMMARY, and report reviewer approval/merge gates separately.
6. Run Rust checks, kit-content tests and diff checks; record evidence in this ticket and commit/push the completed TASK-217 changes directly to `main` as requested.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implementation finding (2026-12-07): whole-profile `cargo clean --profile dev` removes the prebuilt libduckdb-sys artifact under target/debug/build and forces a network bootstrap. Cleanup is therefore narrowed to `cargo clean --profile dev --package sql-semantic-protocol`, preserving dependency build outputs including DuckDB while reclaiming project package artifacts. The deterministic harness now asserts the simulated DuckDB library/header remain present and that the project artifact is reclaimed. Verification: cargo fmt --check PASS; test harness PASS; JSON/shell syntax and git diff --check PASS. Initial all-features Clippy without DUCKDB_LIB_DIR failed because the prior profile clean had removed the target-local downloaded native library; rerunning with the already-existing pinned libduckdb from the PR-219 check worktree passed. Full test suite is still running; host filesystem available space is 8.1 GiB, so the real 30 GiB make check preflight cannot pass on this host.

Additional verification: `PATH=/usr/bin:/bin bash tests/kit-content.sh` in `/home/phdah/repos/privat/agent-workspace` passes all kit-content assertions. The unfiltered run failed only the two “groma missing” assertions because host-only `~/.local/bin/groma` was on PATH; reproducing the lane environment without that directory made the suite pass. PR #219 remains OPEN and labeled blocked with REVIEW_REQUIRED; no reviewer decision or merge was produced by the previous recovery run. The updated handoff instructions have not yet been exercised in a new live loop.

Completion of local Rust verification on 2026-12-07: `cargo test` PASS (all unit/integration/doc test groups; final doc-tests 0 failures), `cargo clippy --all-targets --all-features -- -D warnings` PASS using pinned existing DuckDB via DUCKDB_LIB_DIR, `cargo fmt --check` PASS, and `cargo doc --no-deps` PASS with four pre-existing unresolved-link warnings in src/constructive/types.rs. The regression harness, JSON parse, shell syntax and diff check PASS. Actual `cargo clean --profile dev --package sql-semantic-protocol` removed 6,848 files / 11.3 GiB; `target/debug/build/libduckdb-sys` and the external pinned DuckDB cache remained present. Actual `make check` then correctly cleaned 0 more files and failed closed at 11,780,272 KiB available vs 31,457,280 KiB required, before running check targets. This host has 49 GiB available only as total filesystem capacity and cannot execute the >30 GiB positive-floor scenario. The frozen simulated 27,395,300 KiB -> 36,700,160 KiB case passes and verifies all commands execute in order after recovery. TASK-217 remains open: the exact 49-GiB builder run and new live Ralph/reviewer outcome have not been verified.

Published partial implementation directly to main as requested: commit e181199 (`fix(TASK-217): reclaim package artifacts before checks`), pushed to origin/main. CI run 47848690233 was in progress at last inspection. Task remains In Progress because the 49-GiB builder positive-floor run and a fresh live Ralph recovery/reviewer outcome have not been verified; the previous PR 219 recovery remains parked/blocked. An earlier note saying the full cargo test was still running is superseded by the completed verification note above.
<!-- SECTION:NOTES:END -->
