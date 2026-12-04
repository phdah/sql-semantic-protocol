---
id: TASK-199
title: Reduce Rust check disk and CPU pressure
status: In Progress
assignee: []
created_date: '2026-12-04T08:21:57Z'
updated_date: '2026-12-04T08:23:00Z'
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
- [ ] #4 The full make check workflow refuses to start below a measured free-space floor.
- [x] #5 Both default-feature and no-default-feature test suites pass; formatting and documentation checks complete.
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Move the lean no-debuginfo default into Cargo.toml while keeping a named full-debug opt-in through Makefile. 2. Bound Cargo build jobs in the existing .cargo/config.toml and make check reject insufficient free space; let CI inherit the lean default instead of repeating overrides. 3. Verify formatting, both feature-configurations' tests, docs, disk footprint and strict lint; record unrelated lint blockers before committing.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Implementation complete in Cargo.toml, .cargo/config.toml, Makefile, and .github/workflows/ci.yml. Default and no-default-feature cargo tests passed, cargo fmt --check and cargo doc --no-deps passed. make check successfully passed its preflight and stopped on three existing clippy::nonminimal_bool errors in unchanged source files. target/ reached 19 GB after both feature configurations; 30 GiB preflight chosen to include headroom. CI and independent review remain unverified; task stays In Progress.
<!-- SECTION:NOTES:END -->
