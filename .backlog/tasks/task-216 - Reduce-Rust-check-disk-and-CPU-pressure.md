---
id: TASK-216
title: Reduce Rust check disk and CPU pressure
status: Done
assignee: []
created_date: '2026-12-04T08:21:57Z'
updated_date: '2026-12-04T08:37:16Z'
labels: []
dependencies: []
modified_files:
  - Cargo.toml
  - .cargo/config.toml
  - Makefile
  - .github/workflows/ci.yml
priority: high
type: chore
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A Ralph review run exhausted a 49 GB workspace during make check, with target/ reported near 47 GB. Local builds used full DWARF while CI disabled it; high detected CPU parallelism could increase peak load. Make routine checks resource-conscious while preserving an explicit opt-in full-debug build.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Routine Cargo build, test, lint, doc, and CI use a no-debuginfo development profile with incremental compilation disabled.
- [x] #2 A named opt-in full-debug profile is available through the Makefile.
- [x] #3 Cargo build concurrency is capped across local, Ralph, and CI invocations.
- [x] #4 The full make check workflow refuses to start below a measured free-space floor.
- [x] #5 Both default-feature and no-default-feature test suites pass; formatting and documentation checks complete.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Move the lean no-debuginfo default into Cargo.toml while keeping a named full-debug opt-in through Makefile. 2. Bound Cargo build jobs in the existing .cargo/config.toml and make check reject insufficient free space; let CI inherit the lean default instead of repeating overrides. 3. Verify formatting, both feature-configurations' tests, docs, disk footprint and strict lint; record unrelated lint blockers before committing.

Current main includes the three Clippy simplifications already, so no source edit is necessary. Validate the space guard's rejection path by exposing its threshold as a Make variable with a 30 GiB default, then run make check with an intentionally impossible threshold. Run complete local checks on the current head; repair duplicate task ID without changing the existing release gate task.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implementation complete in Cargo.toml, .cargo/config.toml, Makefile, and .github/workflows/ci.yml. Default and no-default-feature cargo tests passed, cargo fmt --check and cargo doc --no-deps passed. make check successfully passed its preflight and stopped on three existing clippy::nonminimal_bool errors in unchanged source files. target/ reached 19 GB after both feature configurations; 30 GiB preflight chosen to include headroom. CI and independent review remain unverified; task stays In Progress.

On current main, low-space guard negative path verified with make check CHECK_MIN_FREE_KIB=999999999999: it stopped immediately with a free-space diagnostic before Cargo was invoked. Existing upstream source already contains all three previously failing Clippy simplifications. Backlog doctor safely reassigned this build task to TASK-216; the independently owned dialect release gate retains TASK-199 and all original references.

Completion evidence on current main: make check passed (fmt, strict all-target/all-feature Clippy, full Rust tests, cargo doc); cargo clippy --all-targets --no-default-features -- -D warnings, cargo test --no-default-features --quiet and cargo doc --no-deps --no-default-features all passed. Negative free-space check stopped before invoking Cargo. GitHub check-runs on committed build change b3f1186 show success for all 10 jobs including Rust checks, no-default-features checks and dbt Core E2E. User explicitly confirmed this standalone task is done. Current main subsequently integrated upstream TASK-180 and original TASK-199 is retained as its unrelated dialect release gate.
<!-- SECTION:NOTES:END -->

## Final Summary

<!-- SECTION:FINAL_SUMMARY:BEGIN -->
Changed routine Cargo builds to omit debug info, limited compilation to four jobs, provided make debug for full DWARF, and added a 30 GiB make check preflight. Verified its low-space rejection, passing full and no-default-feature local checks, and successful GitHub CI on the implementation commit. Renamed this task TASK-216 to preserve the separately merged TASK-199 dialect release gate.
<!-- SECTION:FINAL_SUMMARY:END -->
